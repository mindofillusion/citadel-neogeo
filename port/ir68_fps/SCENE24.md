# IR68 FPS 24 · Murs centrés et silhouettes

## Murs

Le calcul emploie les primitives de Wolf3D déjà présentes dans `ir68_3d::zoom5`. À la préparation de la ROM, fournir à `relief::pack` les colonnes d’indices de palette dans l’ordre thème, matériau, U, Y. Une colonne contient 64 texels. L’appelant fixe le plafond de chacune des trois banques et choisit une banque stable par thème. Un groupe de quatre texels verticaux produit cinq tuiles C. La table retournée contient les adresses locales des groupes, codées en mots gros-boutistes. Le générateur refuse de déborder d’une banque. Ce module utilise la bibliothèque standard sur l’hôte. L’inclure avec `#[path]` comme dans `port/citadel/wallpack.rs`.

Chaque rayon couvre cinq pixels de large et prélève une seule abscisse U. Les deux vues de `zoom5::pair` sont indépendantes. Le bit HFLIP sélectionne le second échantillonnage. Ne pas l'employer pour retourner la texture. Avec une focale F de 208 et une distance positive z exprimée en unités de cellule Q8, les trois plages sont les suivantes.

| z | SCB1 | SCB2 vertical, avant soustraction de 1 | SCB3 |
|---|---|---|---|
| 209 à 4095 | 16 tuiles, texture entière | partie entière de 256 F / z | sommet à mi-hauteur au-dessus de l’horizon |
| 105 à 208 | 32 tuiles, texture entière | arrondi de 128 F / z | origine à l’horizon |
| 1 à 104 | 32 tuiles, moitié centrale | arrondi de 64 F / z | origine à l’horizon, HFLIP dans SCB1 |

Les deux dernières plages utilisent `zoom5::centered_wall` avec F puis F/2, horizon matériel 128 et décalage 0. Le code consomme la table des hauteurs préparée par l’hôte. La valeur zéro signale une colonne masquée. La hauteur de chaque demi-colonne sature à 255. En dessous de 53 unités la perspective verticale plafonne. Les plans et les objets gardent leurs propres tables.

Sur cible, importer `centered.rs` une seule fois à la place du transfert historique du même nom. Fournir 64 impacts valides, profondeur ≤ 4096, U < 64 et matériau 1 à 31 pour toute colonne visible. Le mot haut de page contient les bits de banque vidéo, le mot bas le premier emplacement. Le mot haut de thresholds contient la focale, le bas le seuil d’ombre. Les mots de la table d’indices doivent être alignés à deux octets. L’appel à `emit` sur indices modifiés et le noyau complet doivent utiliser la même table. Publier les hauteurs seulement après le dernier transfert. Seule une empreinte Rust connue est admissible à la spécialisation. Les traces de ports sont comparées avant substitution.

## Silhouettes

`upright::upright` reçoit le centre X signé, la profondeur, une hauteur de 16 à 255 pixels, les 64 impacts et les bornes du groupe de sprites. La borne supérieure est exclusive. Réserver huit emplacements. L’appel retourne la nouvelle borne. Chaque appel du rappel fournit l’emplacement, l’indice de bande de 0 à 7, X et le mot SCB2. Le test d’occultation emploie le milieu de la portion visible de chaque bande. Le ratio largeur sur hauteur vaut 1/2, arrondi au pixel. Sur une page trop chargée, l’appelant doit choisir une représentation plus petite avant d’appeler la fonction.

```rust
let next = ir68_fps::upright::upright(x, z, height, hits, free, limit,
    |slot, i, left, zoom| {
        let tile = base + 16 * usize::from(i);
        // Écrire la colonne de seize tuiles avec sprites::scaled_column.
        submit(slot, tile, left, horizon - (height / 2) as i16, zoom);
    });
```

Pour assurer la priorité d’un personnage derrière un décor proche, `fit_height(size, free, reserve)` plafonne la taille d'un objet au nombre de bandes disponibles après réservation. Il suppose un ratio 1/2, des bandes de seize pixels et une limite de onze emplacements. L'atlas du jeu doit contenir les paliers multiples de 32, ou arrondir vers le bas. Par exemple, avec onze bandes et une réservation de quatre, un objet de 320 pixels passe à 224. Conserver son centre vertical en ajoutant la moitié de la différence à son sommet. Dans Citadel, la réservation protège le premier adversaire projeté dans le champ élargi contre les objets de décor plus proches. Elle ne s'applique pas aux projectiles et ne garantit pas de place à un deuxième adversaire.

La source mesure 128 × 256 pixels, huit bandes de seize tuiles rangées verticalement. Laisser la dernière ligne transparente. Conserver un cache distinct par page et emplacement. `sprites::column` reste disponible pour les objets sans zoom.

`WorldEffect::camera` reprojette une position Q8 avec une base orthonormée Q12 et une focale positive. Comme dans le sélecteur rapide, utiliser une carte 64 × 64 et des coordonnées entre 0 et 16383. La sortie est un triplet pour `projection_batch::project_many`. La hauteur de référence de la demi-silhouette vaut 128. L’effet est indépendant des collisions. Comparer sa profondeur aux objets triés avant de consommer les emplacements vidéo. Les seuils de la caméra des effets sont fixes dans cette révision. La durée et le choix des poses restent à l’application.

## Compilateur et tests

Le déplacement des sauvegardes MOVEM.L tient compte des écritures MOVE.L à l’adresse d’un objet local passée par LEA. Après correction, un diagnostic signale la séquence sauvegarde, écriture deux octets plus loin, restauration. `IR68_STRICT_SPILLS=1` en fait une erreur dans la compilation de Citadel 24. Cette analyse textuelle est conservatrice et ne démontre pas la sûreté de toutes les piles. Les fichiers `test_spill24.py`, `test_wall68.py` et `tests/upright24.rs` exercent le compilateur, les ports vidéo et les limites du découpage.
