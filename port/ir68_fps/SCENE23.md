# IR68 FPS · Construire une vue Neo Geo en Rust

Ce profil de rendu vise 320 × 224 pixels, 64 rayons de cinq pixels, deux pages de 96 emplacements et une caméra sur grille Q8. Les modules de la cible fonctionnent en `no_std`. Le jeu réserve les zones de travail et fournit les rappels pour la VRAM. Aucune adresse de RAM du jeu, table de monstres ou ressource graphique ne figure dans ces modules.

## Une vue, du relevé à la publication

1. Initialiser `Publication::new()`, `RayPass::new()`, `RayCache::<64, 64, 1, 0>::new(0)`, les historiques et les caches de colonnes. Initialiser les clés de plans et de murs à `u32::MAX`. Réserver cet état pour les clés invalides. Garder un historique par page physique.
2. Appeler `Publication::begin`. Si la page est occupée, attendre sa présentation ou l’annuler explicitement. `scene::centered` réunit position du joueur et œil. Pour une caméra déportée, prendre la pose optique comme clé.
3. Appeler `RayPass::half` avec `false` puis `true`, à pose et carte constantes. Le rappel remplit 32 impacts et complète `Sight`. On peut préparer les plans entre les deux appels. Après un changement de pose, la première répétition mémorise le résultat. Les répétitions suivantes restaurent aussi les cellules visibles. Appeler `invalidate()` avant la vue suivante dès qu’une cellule, une porte, un occupant pertinent ou les tables de rayons changent.
4. Consommer la liste de visibilité primaire avant de lancer les rayons secondaires. Préparer les objets puis le fond des ouvertures. Affecter à chaque page son propre décalage. Émettre les murs puis les silhouettes. Enfin masquer les emplacements inutilisés.
5. Pour une boucle synchrone, publier avec `publish_drawn` lorsque la cadence l’autorise. En mode différé, respecter l’état armé de `Publication`. Ne jamais réécrire une page en attente ou un cache qui ne lui appartient pas.

### Dessiner sans connaître les registres du jeu

```rust
use ir68_fps::{sprites, Hit};

fn cible(hits: &[Hit; 64], x: i16, profondeur: u16) -> bool {
    static COLONNES: [u8; 320] = sprites::BANDS;
    sprites::visible(hits, &COLONNES, x, profondeur)
}
```

Le tir exige une profondeur strictement inférieure à celle du mur. Une cible hors écran ou un indice de colonne supérieur à 63 est rejeté. Le dessin accepte une surface à égalité avec le mur. Utiliser une table statique nommée sur 68000. Rejouer les tests de ciblage sur la cible après toute modification de cette table.

### Plans, murs et arrière-plan

- `scene::planes` réserve les emplacements 1 à 20. Mettre le thème dans l’octet haut de la clé. Le rappel reçoit un booléen qui indique si les attributs sont à renvoyer. La clé doit changer pour toute modification visible des plans.
- `scene::walls` traite 64 impacts. Réserver le bit 31 de la clé au premier passage. Inclure la pose de la texture, le thème et le décalage des murs. Les deux premiers passages à clé stable préparent l’historique. Ensuite zéro colonne modifiée ne déclenche aucune émission. De une à huit, le rappel partiel reçoit les indices. Au-delà, le rappel intégral prend le relais. Les deux rappels doivent produire les mêmes hauteurs pour une même colonne.
- `scene::opening` agrège les colonnes transparentes en une fenêtre bornée. `Window::sample` renvoie la première bande et l’indice du rayon choisi. Le profil de fond couvre trois bandes par échantillon. La limite géométrique de 22 échantillons ne garantit aucune place dans la page. Pour un premier mur à 21, réserver au maximum 11 échantillons, moins le budget des objets.
- `scene::rear` est une fonction non sûre. Lui confier un impact valide par échantillon, une profondeur de 0 à 4096, une abscisse de texture de 0 à 63, un matériau visible de 1 à 31, une table alignée de 32 768 mots grand-boutistes et des emplacements libres. Une hauteur nulle efface la colonne. `scene::shift` met à jour les abscisses si le décalage change. Invalider les caches des silhouettes recouvertes par les murs décalés.

### Objets et écritures

`sprites::Scratch<N>` prépare les points et trois mots libres par candidat. `Projected<N>` contient les résultats et le classement. Choisir les capacités en fonction de la RAM disponible. `extent::<112>` gère les ancrages au sol, au plafond, sur toute la hauteur et le projectile. `Lod::select` reçoit le seuil en pixels, le plan proche en unités du monde et deux constructeurs paresseux. Prévoir des tables de tailles valides dans le jeu.

`sprites::draw` distribue les bandes visibles en descendant depuis la borne exclusive 96. La limite basse est le premier emplacement libre après les murs. Il renvoie le curseur pour l’objet suivant. `hide_tail` masque le reliquat. `column::<FIRST>` attend une colonne dans [FIRST, 96[, une base de page de 0 ou 96, au plus 32 tuiles dans une même banque et un accès exclusif à la VRAM. Prévoir deux fois (96 − FIRST) caches `Column`. Les rappels règlent adresse, données et pas. Le pas revient à un.

`fix::at` adresse une fenêtre de 40 × 28 cases à partir de la ligne physique 2. `page` écrit 1 120 tuiles en ordre colonne, une base nulle efface la page. `text` consomme des codes de glyphes, `decimal` conserve les chiffres de poids faible avec des zéros en tête, `column` émet une colonne contiguë. Vérifier les coordonnées, le numéro de palette sur quatre bits et les indices sur douze bits avant l’appel. Ces fonctions ne font aucun retour automatique à la ligne.

### Préparer les graphismes sur le PC

Inclure [material_pages.rs](material_pages.rs) côté hôte avec le module voisin `ir68_2d/src/tile_pages.rs`. `dictionary` reçoit des motifs de 128 octets, les capacités physiques et un rappel transformant un indice logique en numéro de page. Il partage les motifs identiques à l’intérieur de chaque page, conserve l’ordre logique des mots de 16 bits et laisse au jeu le choix des bits de banque. Une page invalide ou pleine provoque une erreur. Relire chaque index et comparer les 128 octets source avant de signer la cartouche.

### Vérifier sur le PC

Les [tests de contrat](tests/scene23.rs) montrent les rappels et ne demandent aucun fichier de jeu. Construire les deux rlib hôtes du kit dans `$d`, puis lancer les essais depuis le dossier `neogeo`.

```bash
q=port/ir68_fps
for t in tests/scene23 tests/pipeline material_pages; do
  rustc --edition 2021 --test -O -L "$d" \
    --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" \
    "$q/$t.rs" -o "$d/contrat" && "$d/contrat" || exit 1
done
```

Tester aussi la ROM compilée. Une suite hôte ne détecte pas à elle seule une erreur de sélection d’instruction, d’adresse ou de condition du 68000.
