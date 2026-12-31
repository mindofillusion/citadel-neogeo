# Citadel 24 · Niveau 17

[API IR68](../port/ir68_fps/SCENE24.md) · [Rejouer les tests](Compilation.md) · [Relevé de la VRAM](../validation/ir68-24-actor.csv) · [Tests croisés](../validation/ir68-24-cross.csv)

## Ce que montre la capture

Le mur à gauche porte un motif qui s’écrase en hauteur et se strie quand le joueur s’approche. La version 23 limite la hauteur à 255 pixels et emploie trois abscisses de texture dans une même colonne de cinq pixels. Les deux effets se cumulent. La nouvelle version reprend la projection centrée issue de Wolf3D et choisit un seul U par rayon. Une seconde échelle à très courte distance consacre les 32 tuiles au centre de la texture.

![Rotation au pas 12278, deux versions du même jeu](images/approche-24.png)

Les images du garde bleu de dos et du garde armé de face appartiennent au même adversaire. Les poses de marche de la 23 étaient prises du côté opposé à la pose de tir. De plus, la dernière taille de la banque ordinaire était 128 pixels. La nouvelle banque emploie les poses de face pendant l’approche et un zoom proportionnel, sans modifier la règle de visée.

| Pas affiché | Observation dans le rejeu AES |
|---|---|
| 12 264 | Le joueur passe près du tuyau. Le garde approche à droite. |
| 12 265 et 12 266 | Le tuyau prend sept bandes au maximum. Le garde conserve ses quatre bandes. |
| 12 270 à 12 273 | Le garde passe hors du champ lors du pivot. |
| 12 276 à 12 285 | Le garde revient et reste visible. Le second tir porte le compteur de 94 à 95. |
| 12 286 à 12 289 | Les poses 56, 57, 58, 58 prennent respectivement 8, 7, 5 et 1 bandes visibles. Le joueur dépasse la position du garde. |

![Début de l’animation d’impact au pas 12286](images/impact-24.png)

## Deux images avant le virage

La réservation des bandes à partir de la liste des objets visibles empêche le tuyau de consommer les dix premières bandes. Au pas 12 266 le garde tient dans les quatre dernières, et la forme du tuyau au centre est réduite. La caméra commence ensuite à le dépasser.

![Décor proche et garde au pas 12266](images/bandes-24.png)

Les deux premières poses d’impact très lumineuses font partie des données de l’édition Amiga. La succession et la durée sont des choix de ce portage. La position de la chute reste fixe dans le monde, sans hitbox, puis elle est reprojetée et intercalée en profondeur avant le décor plus lointain. Les prises de vue proviennent directement de Geo-Lith. Le montage se cale au début du passage puis conserve le rythme de chaque ROM. Le ralenti de quatre fois compare 120 rafraîchissements dont le pas, X, Y et l’angle concordent, sans interpolation. Seule la partie en temps réel conserve le son de la 24.

## Ce qui reste visible

- La scène garde 64 rayons sur 320 pixels. Les aplats de cinq pixels sont perceptibles sur les murs obliques ou éloignés. La projection verticale plafonne encore à l’extrême proximité. Le transfert simplifié de l’arrière-plan des ouvertures est distinct du nouveau chemin principal.
- Les silhouettes sources font 32 × 64 pixels. Le zoom conserve leur structure et les pixels restent visibles. Les huit bandes requièrent huit emplacements libres sur les onze partagés avec les ouvertures et les autres objets. En cas de manque, la banque ordinaire reprend le relais. Dans ce passage, le moteur plafonne le tuyau à 224 pixels pour conserver quatre bandes au garde. Une fois la voie libre, le garde passe de 128 à 226 pixels au bord droit. Ce changement de taille reste visible. Une bande entière peut être cachée par le test de profondeur en son milieu.
- Une seule chute est conservée à la fois, au maximum quinze pas. Une autre élimination la remplace. La caméra peut la dépasser avant sa fin. Les poses frontales conviennent à la poursuite et au tir. La sélection des orientations de profil et de dos selon le cap réel reste à faire.
- Le comportement du 68000 est mesuré dans Geo-Lith à 12 MHz. Les essais physiques sur borne restent à faire.

## Fluidité et intégrité

Les 21 niveaux de la 24 donnent les mêmes 211 607 vues après suppression des répétitions dans le moteur générique et le moteur spécialisé. Les 21 bilans ont été contrôlés séparément. La caméra suit les mêmes 214 699 pas de référence que dans la 23. Le nombre de changements visuels varie parce que le dessin a changé.

| Mesure de campagne | Citadel 23 | Citadel 24 |
|---|---:|---:|
| Changements d’image par seconde | 23,3487 | 23,3274 |
| Rafraîchissements en jeu | 536 739 | 536 829 |
| Fenêtres en mouvement sous 20 ips | 347 sur 511 778 | 398 sur 511 864 |
| Part des fenêtres en mouvement sous 20 ips | 0,0678 % | 0,0778 % |
| Niveau 17, changements par seconde | 23,6003 | 23,5846 |
| Niveau 17, fenêtres en mouvement sous 20 ips | 10 | 32 |

Le calcul utilise 15 625 / 264 rafraîchissements par seconde. Une fenêtre glissante de 60 intervalles dure environ 1,014 s. Les fenêtres se chevauchent. Les 398 fenêtres concernées se regroupent en 26 séquences. Les niveaux 9 et 17 expliquent chacun 22 fenêtres supplémentaires. Le niveau 17 présente cinq séquences sous le seuil. Aucune ne recouvre les 120 rafraîchissements de la rotation et du combat examinés au ralenti, avec 48 changements sur chacune des deux ROM.

Le noyau spécialisé des murs passe de 11 441 424 à 4 884 022 cycles sur le corpus de 96 tests, avec 217 509 mots vidéo contrôlés. Cette mesure compare uniquement deux implémentations de la 24. Le coût total du jeu inclut la gestion des silhouettes, des décors et de la simulation.

[Comparaison par niveau](../validation/ir68-24-stages.csv) · [Passages sous le seuil](../validation/ir68-24-sections.csv) · [Moteur générique et spécialisé](../validation/ir68-24-generic-all.csv) · [Tests](../validation/ir68-24-tnr.txt) · [Noyaux spécialisés](../validation/ir68-24-link.json)

## Contrôles de non-régression

1. Recompiler la 23 depuis les sources conservées. Comparer les cartouches aux empreintes publiées dans le projet. Contrôler aussi les cinq composants du moteur Wolf3D sur chacune des cibles AES et MVS ainsi que la ROM Ion Rift 08, produits sur P48 avec et sans le correctif. Les onze fichiers restent inchangés. Le diagnostic conservateur de pile signale dans Wolf3D une écriture immédiate à SP+18 près d’une sauvegarde à SP+16 de la routine de déplacement. Cette alerte mérite une vérification séparée sur les collisions de Wolf3D. Le jeu partagé n’a pas été modifié.
2. Relire le format physique des tuiles. Tester les deux vues des 262 144 groupes et comparer la totalité des 160 silhouettes de proximité à la banque standard. Vérifier 258 pages masquées complètement dessinées pendant le passage. Sur 16 512 colonnes, 626 sont masquées, 13 037 ordinaires, 2 822 centrées et 27 au second grossissement. Le test vérifie les adresses de tuiles, les palettes, le zoom et la position verticale de chaque colonne active.
3. Vérifier les états au moment de la fin de la géométrie. L’ancien observateur au retour vertical manquait les pas 432, 434 et 436 sur la version optimisée. Le nouveau test compile une copie privée du cœur. Il enregistre les données au passage en phase 2 et vérifie aussi chaque échantillon de l’ancien observateur. Les 781 états du parcours de tir sont identiques, les 770 images distinctes aussi. Sur les deux cartouches du test, les sorties RGB, l’audio PCM, les journaux du jeu et les rayons relevés aux retours verticaux sont identiques avec le cœur instrumenté et le cœur habituel.
4. Comparer la campagne aux trajectoires de référence et au jeu générique de la même version. La version générique exécute le même code Rust sans les cinq spécialisations de la cartouche. La différence visuelle entre 23 et 24 est attendue. Les empreintes de l’ancienne version sont conservées séparément.
