# Citadel 23 · Architecture du rendu

[Guide de la bibliothèque IR68](../port/ir68_fps/SCENE23.md) · [Validation](Tests-23.md) · [Compilation](Compilation.md)

Le moteur Neo Geo calcule la vue pendant la partie. Les ressources et les règles de Citadel restent dans le projet. Le 68000 exécute le programme Rust compilé et les routines spécialisées produites par IR68. Le banc Geo-Lith lit les entrées et observe la sortie. La cartouche ne dépend ni du banc, ni de la vidéo, ni d’un exécutable Amiga.

## Frontière entre la bibliothèque et le jeu

| Étape | API partagée | Décision gardée par Citadel |
| --- | --- | --- |
| Préparation sur PC | [material_pages](../port/ir68_fps/material_pages.rs) et tile_pages de P48 | [wallpack](../port/citadel/wallpack.rs) répartit huit thèmes et réserve les banques |
| Vue | [scene](../port/ir68_fps/scene.rs), RayCache, Publication | [renderer](../port/citadel/renderer.rs) fournit la mémoire, les directions et l’ordre des appels |
| Portes | opening, shift, rear | [aperture](../port/citadel/aperture.rs) identifie les matériaux et restaure les deux faces après le lancer secondaire |
| Objets | [sprites](../port/ir68_fps/sprites.rs), billboard, Candidates, projection_batch | [objects](../port/citadel/objects.rs) sélectionne les objets, les palettes, les projectiles, les armes et les dégâts |
| Plans et murs | planes, walls, History, Column | [display](../port/citadel/display.rs) relie les rappels aux registres, aux textures et aux seuils |
| Interface | [fix](../port/ir68_fps/fix.rs) | Police, messages, coordonnées du radar, menus et contenu des bilans |

Les cinq spécialisations sont repérables dans [la table de liaison](../validation/ir68-23-link.json). Les appels génériques restent utilisables pour tester les mêmes calculs. Le correctif de jonction des conditions du 68000 et les silhouettes de la 22 sont inclus dans la branche IR68 autonome.

## Paramètres de la 23

- L’image occupe 320 × 224 pixels. La page conserve l’emplacement 0 vide. Les plans prennent les 20 suivants. Le fond des portes prend de zéro à onze colonnes, avec une limite de sept dans le profil qui préserve quatre bandes. Viennent ensuite les 64 murs et les silhouettes. À pleine ouverture et avec onze colonnes utilisées, il ne reste aucune bande pour les objets. Ce compromis existait en 22.
- La liste de travail contient jusqu’à 134 points avant la sélection des 12 candidats proches. Pour les silhouettes disposant de la grande banque, la bascule est à 136 pixels, le plan proche à 152 unités et la table monte à 352 pixels. Le choix du motif reste attaché à l’objet. Les tirs conservent leur propre banque. Modifier la politique et les tables ensemble.
- Le cache des rayons est invalidé après une mutation de grille. Le cache des murs utilise une clé par page et tient compte du décalage aux portes. Les caches des bandes touchées par un décalage sont invalidés. Deux historiques de 640 octets et 22 caches de colonne résident dans les réserves existantes. Les assertions de taille sont vérifiées à la compilation.
- Pour le ciblage, conserver la table statique des 320 abscisses et le contrôle de borne. Une variante intermédiaire a modifié les combats aux niveaux 9 et 17 sur la cible. La cause exacte au niveau des instructions n’a pas été établie. Les parcours complets servent de garde-fou.

## Graphismes de murs

Le calcul de la banque dépend du thème et du matériau. Les trois capacités physiques sont 65 536, 65 536 et 8 192 tuiles. Le dictionnaire occupe respectivement 63 670, 64 259 et 6 391 motifs de 128 octets. Les 262 144 entrées logiques de deux octets restent dans leur ordre d’origine. La réduction concerne les dessins de murs avant bourrage des banques. Ces pages étaient déjà partagées en 22. Le gain de la 23 est de confier la construction au code Rust réutilisable de P48.

## Réutilisation

La branche locale `citadel-23-modules` du dépôt IR68 livré est basée sur `3e0e78d`. Depuis une copie de cette révision, appliquer une seule fois `git apply IR68-P48-Citadel23.patch` pour disposer des modules sans importer les données de Citadel. Le correctif a aussi été vérifié avec `git apply --check` sur `289ac8e`. La ROM est construite sur la base figée et les sources du projet, indépendamment de cette opération. Les deux dépôts de travail préexistants restent inchangés.
