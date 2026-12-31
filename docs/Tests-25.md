# Citadel 25 · Mesures sur Neo Geo à 12 MHz

[Guide de compilation](Compilation.md) · [Bibliothèque IR68](../port/ir68_fps/SCENE25.md) · [Données de chaque niveau](../validation/ir68-25-stages.csv)

## Ce que montre la capture

![23, 24 et 25, niveau 17 au pas 12 302](images/panneau-25.png)

La 23 conservait les colonnes voisines de la texture, mais présentait des défauts de projection à courte distance. La 24 a corrigé la projection verticale avec le zoom centré commun à Wolf3D et utilisait une seule colonne de texture pour cinq pixels de largeur. La 25 garde cette projection. Les bandes obliques ou éloignées peuvent maintenant lire les texels voisins de part et d’autre du centre. Le matériau du panneau utilise les mêmes règles que les autres.

Les onze vues vont du pas 12 296 au pas 12 306. Les coordonnées sont celles des captures AES en 320 × 224 avant encodage, avec la borne supérieure exclue. Les Y vont de 45 à 173. Pour chaque canal rouge, vert et bleu, l’erreur est la valeur absolue de la différence avec la 23 sur une échelle de 0 à 255. L’autre mesure compte les pixels dont les trois canaux coïncident. La 23 sert ici de témoin local du détail. Ce test ne prend pas sa géométrie rapprochée pour référence.

| Zone | Écart 24 | Écart 25 | Pixels identiques à la 23 en 24 | En 25 |
|---|---:|---:|---:|---:|
| Panneau et bord, X 0 à 96 | 13,69 | 6,45 | 40,84 % | 73,28 % |
| Centre, X 35 à 90 | 12,78 | 1,15 | 42,69 % | 93,77 % |
| Bord proche, X 0 à 35 | 15,65 | 15,65 | 37,46 % | 37,46 % |

Le [contrôle RGB](../tools/check_texture25.py) exige que l’erreur diminue sur chaque vue de la zone entière, qu’elle soit divisée par plus de quatre sur le centre et que le bord proche reste identique à la 24. Sur 509 vues de caméra communes, les 7 288 960 échantillons RGB centraux restent identiques entre 24 et 25. Ce contrôle lit la page affichée pour identifier les 18 bandes de 15 pixels en arrière-plan des portes. [Relevé des onze vues](../validation/ir68-25-textures.csv)

Le film aligne les trois versions au pas 11 990, puis conserve 900 rafraîchissements au rythme de chacune. Les écarts de temps restent visibles. Le ralenti au quart de la vitesse reprend les 160 rafraîchissements à partir du pas 12 254, avec contrôle du même pas, des deux coordonnées et de l’angle sur les trois ROM. L’image finale maintient le pas 12 302. Seule la partie en temps réel utilise le son de la 25. [Synchronisation](../validation/ir68-25-clips.csv)

## Cadence de la campagne

Geo-Lith émule le 68000 à 12 MHz. Le débit présenté compte les changements RGB, chaque rafraîchissement répété restant dans le temps écoulé. La campagne utilise les mêmes commandes que les versions précédentes. Les fenêtres de 60 rafraîchissements sont glissantes et se recouvrent. Une fenêtre en mouvement contient au moins 20 changements de pose. À 15 625 / 264 Hz, 20 images en 60 rafraîchissements correspondent à 19,73 images/s. Plusieurs fenêtres lentes peuvent donc désigner le même ralentissement.

| Version | Changements RGB | Rafraîchissements | Images/s | Fenêtres en mouvement sous 20 images/s |
|---|---:|---:|---:|---:|
| 23 | 211 743 | 536 739 | 23,3487 | 347 sur 511 778 (0,0678 %) |
| 24 | 211 586 | 536 829 | 23,3274 | 398 sur 511 864 (0,0778 %) |
| 25 | 211 586 | 536 856 | 23,3263 | 432 sur 511 891 (0,0844 %) |

La 25 ajoute 27 rafraîchissements à la 24 sur la campagne. Les 34 fenêtres lentes supplémentaires se répartissent entre les niveaux 9 (+6), 15 (+1) et 17 (+27). Au niveau 17, la cadence passe de 23,5846 à 23,5795 images/s et le minimum en mouvement reste de 20 changements par tranche de 60 rafraîchissements. La séquence à vitesse normale du comparatif reste au-dessus du seuil sur les trois ROM. Les deux versions récentes y descendent à 22 changements par tranche. La moyenne générale reste dans la plage demandée de 20 à 25 images/s. Le seuil instantané n’est pas garanti.

[Résumé](../validation/ir68-25-summary.csv) · [Localiser les passages lents](../validation/ir68-25-sections.csv) · [Mesures de la version générique](../validation/ir68-25-generic-all.csv)

## Contrôles de non-régression

- Les ROM 23 et 24 reconstruites conservent leurs empreintes antérieures. Le code source de la 24 reste accessible sous `reference/24`. Les branches historiques conservent leur chemin de compilation.
- La bibliothèque vérifie les deux banques C et tous les centres P à la fabrication. L’audit indépendant des 262 144 groupes relit aussi les plans physiques. Sur 199 065 groupes où le voisinage change, 146 807 conservent les deux voisins exacts. Le reste revient au centre. Les deux modes proches et 160 poses agrandies sont vérifiés. Le plancher de couverture configuré pour ce jeu est de 70 %.
- Le compilateur compare 216 869 écritures de ports sur 96 cas. Le noyau spécialisé consomme 5 637 526 cycles contre 19 667 114 pour le Rust générique de la 25 sur ces entrées synthétiques. Le résultat porte sur le transfert des murs uniquement. Le contrôle comporte des mutations volontaires du masque de banque et de la couleur du zoom.
- Les 21 niveaux sur AES et MVS reproduisent les 214 699 pas de caméra attendus. Les traces d’affichage des deux BIOS sont identiques. Les 211 607 vues après suppression des répétitions et les 21 écrans de bilan concordent avec les relectures de la ROM générique. Chaque campagne vérifie 1 639 677 rayons, les tirs, le viseur et les voix. [Journal condensé](../validation/ir68-25-tnr.txt)
- Le [test VRAM](../tools/check25.py) relit 260 pages de 64 colonnes. Il contrôle également la continuité des bandes du garde sur 48 pas, y compris les poses après le tir. [Trace du garde](../validation/ir68-25-actor.csv)
- Le [contrôle des profils](../tools/check_profiles25.py) compare les décalages et l’indice de filtre à Wolf3D P48 et P49 sur 128 tranches, huit phases et quinze pentes, plus 1 024 choix de contact par version. Les pentes et les images filtrées restent à la charge du générateur du jeu. Citadel utilise le profil compact. La ROM ne contient pas les 30 variantes de Wolf3D.
- Sur la base P48, la ROM Ion Rift 08 et les cinq fichiers du moteur Wolf3D pour chaque BIOS restent identiques avec le correctif cumulatif. Le kit embarqué P49 diffère de P48. Sur deux copies isolées de P49, le test ajoute uniquement les trois modules de la 25, leur export et la spécialisation adaptative. Les dix fichiers du moteur sont aussi inchangés. [21 paires d’empreintes](../validation/ir68-25-cross.csv)
- La table des centres utilise 108 Kio supplémentaires dans la fenêtre P fixe. La capacité de la cartouche et le nombre de sprites restent inchangés. Les bandes au contact conservent leur rendu plus grossier. La 25 ne rétablit pas chaque détail de la 23. Les essais ont été effectués sur émulateur.

Les traces de campagne, les journaux et les images de bilan sont fournis séparément. Les empreintes de la 25 servent de référence pour les prochaines compilations. Les contrôles croisés utilisent le rendu générique de la même version, les états des campagnes antérieures et les lectures indépendantes des plans de bits.
