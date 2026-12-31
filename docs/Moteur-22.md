# Citadel 22 · Construire une vue avec IR68 FPS

Le point d’entrée est [renderer.rs](../port/citadel/renderer.rs). Il remplace l’ordonnancement de la 21. La construction de la vue, les listes d’objets projetés, l’occultation, le format des silhouettes et la publication changent ensemble. Le jeu reste propriétaire de ses règles, de ses cartes, du son, des commandes et du HUD. Les noyaux IR68 validés pour les murs, les plans UV5, la projection groupée et la traversée de grille sont réutilisés.

## Ordre des opérations

1. Au changement de carte, appeler `reset`. Initialiser les deux pages, les historiques de murs et de plans et les caches. La première vue du chargement peut être construite en plusieurs rappels.
2. La pose en coordonnées Q8 et l’orientation sur 256 directions passent par `view::Pose::camera`. Dans ce jeu, le décalage optique vaut zéro. Les collisions, le tir et la vue partagent la position du joueur. Sur un autre projet, si l’œil est décalé, calculer les intersections depuis l’œil et conserver le joueur pour les interactions.
3. `geometry` réserve la page cachée, lance 32 rayons, émet les plans puis termine les 32 autres rayons. Le cache `RayCache<64,64,1,0>` ne sert qu’à pose strictement stable. Il conserve les impacts et les indices de cellules utiles. Si la liste déborde, recalculer la vue. Toute écriture de cellule ou déplacement d’un occupant doit appeler `invalidate` avant la prochaine vue. Ici le jeu invalide explicitement et utilise une génération constante.
4. `objects::prepare` rassemble les cellules et les projectiles, trie par profondeur et projette au plus douze candidats avec `ir68_3d::projection_batch`. `Candidates` construit trois listes distinctes dans ce même ordre. Le budget des bandes ne décide pas de la cible ni des ennemis à simuler. Les trois capacités valent le nombre maximal de candidats. Si vous les réduisez, prévoyez un repli explicite lorsque `complete()` retourne `None`.
5. `paint` émet les murs, résout les contacts et dessine les silhouettes. `billboard::strips` utilise `visible_runs` et compare la profondeur du mur au milieu utile de chaque bande. Le centre du sprite peut sortir du cadre. Une bande cachée ne décale jamais la texture suivante.
6. `attributes::Column` réemploie les attributs de la même colonne sur la même page physique. Quand un mur ou une porte reprend un emplacement, invalider la colonne correspondante. `Publication::publish_drawn` publie depuis le rappel synchrone après contrôle `ready_5_2`. La variante différée de P47 reste disponible pour un autre système d’interruptions. Ne pas modifier une page déjà armée.

## Préparer des silhouettes verticales

Le nouveau module [billboard](../port/ir68_fps/billboard.rs) travaille sans allocation. Un motif source fait 32 pixels de large et sa hauteur est passée à `texel`. Une silhouette affichée occupe une largeur de la moitié de sa taille de référence. Pour des tirs carrés, conserver `lookup::atlas`. Les coordonnées des bandes sont relatives à la silhouette entière.

```rust
use ir68_fps::billboard::{atlas, strips, Frame};
const LUT: [Frame; 353] = atlas(&[144,160,176,192,208,224,256,288,320,352]);
let f = LUT[320];
assert_eq!((f.strips, f.rows, f.height()), (10, 14, 224));
let first = f.texel(0, 0, 64).unwrap();
assert_eq!(first, 9 * 32);
let mut visible = 0;
strips(160, 170, f.size / 2, |_| 200, |a,b| visible += b - a);
assert_eq!(visible, 10);
```

Les tailles sont croissantes, multiples de quatre et comprises entre 4 et 512. La somme des longueurs doit tenir dans un décalage de 16 bits. Le générateur et le jeu partagent les mêmes tables. Ranger les tuiles d’abord par bande, puis de haut en bas. Le début de la bande `i` est `base + f.offset + i * f.rows`. Au-delà de 224 lignes, la fenêtre centrale du motif est échantillonnée à l’échelle demandée. La source conserve sa résolution. Les gros pixels restent donc visibles de près.

| Plage en tuiles C, fin exclue | Usage |
|---|---|
| 262144 à 311248 | 372 jeux de 132 tuiles, quinze tailles de 8 à 128 |
| 311296 à 352256 | 8 thèmes × 5 colonnes × 1024 tuiles réservées, dix tailles supplémentaires |
| 357376 à 358912 | 48 projectiles de 32 tuiles |
| à partir de 360448 | Plans et motifs des sols et plafonds |

La suppression des marges transparentes libère 46 128 tuiles avant réaffectation. Le générateur vérifie les bornes et les objets communs. [check_billboards.py](../tools/check_billboards.py) relit les quatre plans binaires des tuiles, contrôle les 5 980 variantes et, avec la 21, rétablit les marges pour comparer tous les anciens motifs.

## Limites matérielles et choix de cette version

La sortie est en 320 × 224. Les murs conservent 64 rayons de cinq pixels. Une page occupe 96 emplacements, dont le premier reste caché. Les 20 bandes des plans et les 64 murs laissent au maximum 11 bandes aux objets. Une ouverture derrière une porte peut en consommer une partie. Les objets proches sont servis en premier. Un grand motif peut donc masquer ou évincer un voisin, voire être coupé en fin de budget. La profondeur est testée par bande de 16 pixels et ne donne pas une découpe au pixel près.

Le seuil de proximité vaut 152 unités pour les cinq premières colonnes de chaque thème. À une distance inférieure, la colonne sort de la liste de dessin. Ce choix évite de maintenir encore une taille fixe en traversant l’objet. La transition vers la colonne suivante peut être brusque. Les ennemis et autres objets conservent le plafond de 128 pixels. Aucun identifiant de carte, de tuyau ou de pas de la vidéo ne commande le rendu.

## Mémoire et compilateur

Les tampons sont statiques dans les 64 Kio du 68000. Les adresses de départ et les assertions de taille sont dans `renderer.rs`. La publication démarre à `0x10b600`, les attributs à `0x10bc00`, les rôles à `0x10bd00`, les marqueurs à `0x10bf00` et le cache d’intersections à `0x10dc00`. Le jeu réserve l’accès à ces régions à sa boucle de rendu. Dans un autre moteur, ne pas reprendre les adresses sans vérifier le plan de mémoire.

LLVM 19 peut générer un `BMI` suivi de deux sauvegardes `MOVEM.L`, puis d’une copie `MOVE.W` et d’un `BEQ` réutilisant le test initial. La copie modifie Z. La protection de [flags68.py](../port/ir68_codegen/flags68.py) refait le test uniquement si le registre et l’unique jonction sont vérifiables. Un rechargement, une réaffectation ou un saut supplémentaire sont exclus. Le nouvel objet corrigé est reconnu par son empreinte et ses trois relocalisations. L’audit de [fps68.py](../port/ir68_codegen/fps68.py) exécute les variantes sur le 68000 émulé avant de choisir la plus rapide. Le code divergent du scénario 39 n’est pas admis.

Ces extensions sont locales à la livraison. Pour les reprendre dans IR68, partir de la révision P47 indiquée dans [Compilation](Compilation.md), intégrer les différences dans les deux répertoires `port/ir68_fps` et `port/ir68_codegen`, puis lancer les tests des projets consommateurs. La branche de travail Wolf3D reste indépendante.
