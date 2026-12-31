# Citadel 29 · Résultats et limites

[Guide Rust](IR68-29.md) · [Compilation](Compilation.md) · [Traces de cadence](../validation/ir68-29-pacing.csv) · [TNR](../validation/ir68-29-tnr.txt)

![Passage du niveau 17, 28 à gauche et 29 à droite](images/citadel29.png)

## Lecture de la vidéo

La [vidéo de 34,4 s](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/Citadel-28-29.mp4) montre deux parties indépendantes sur Neo Geo AES émulée à 12 MHz. La séquence démarre à la même pose. Les 900 premiers rafraîchissements avancent au rythme propre de chaque ROM, avec les effets sonores de la 29. Le ralenti et les arrêts sont muets. Les images du jeu sont agrandies sans interpolation.

| Début | Passage | Observation |
|---|---|---|
| 0 s | Niveau 17, temps réel | Approche du garde |
| 15,21 s | 48 pas appariés au ralenti | Le premier plan atteint la hauteur d'écran |
| 23,32 s | Pas 12 265 | 192 pixels en 28, 224 en 29. Garde à 170 dans les deux cas |
| 26,32 s | Niveau 9, 75 pas appariés | Vue de très près de la paroi |
| 31,39 s | Pas 1 120 | Le nouveau zoom mural modifie 308 pixels sur 71 680 |

Les deux captures diffèrent sur 5 des 349 vues appariées du niveau 17 et 9 des 75 vues du niveau 9. Au croisement, la largeur du premier plan reste à 96 pixels. Le choix de privilégier la hauteur peut donc affiner la silhouette. La limite de proximité et les autres paliers de taille restent actifs. [Détail des poses et des bandes](../validation/ir68-29-actor.csv).

## Cadence à 12 MHz

| Niveau | i/s 28 | i/s 29 | Fenêtres lentes en mouvement 28 | En 29 |
|---|---:|---:|---:|---:|
| 9 | 23,0053 | 23,0078 | 216 / 8 557 | 211 / 8 556 |
| 17 | 23,5952 | 23,5985 | 22 / 64 291 | 22 / 64 282 |

Le compteur suit les changements RGB effectifs à 15 625 / 264 Hz. Les fenêtres de 60 rafraîchissements se chevauchent et doivent contenir au moins 20 changements de pose pour qualifier le mouvement. Une fenêtre lente passe sous 20 i/s. Le minimum reste de 19,73 i/s. Les gains sont modestes. Le principal passage lent du niveau 9, autour des pas 2 980 à 3 059, demeure.

## Reproductibilité

Une reconstruction depuis le socle IR68 archivé produit la même ROM de 70 520 832 octets que les essais. Les deux parcours AES de la 29 vont jusqu'au bilan. Les traces complètes de la 28 proviennent de la livraison précédente, avec recapture des passages du film. Les 29 445 états concordent sur position, angle, santé, munitions et victimes. Au niveau 9 les traces d'affichage AES et MVS et la dernière image sont identiques.

Le [contrôle VRAM](../validation/ir68-29-vram.json) ne relève aucun risque sur les 232 sites identifiés et les deux sites du démarrage. L'observation de 1 700 rafraîchissements compte au plus 96 sprites actifs parmi les 194 emplacements du moteur. Elle vérifie 337 pages arrière complètes et 48 vues du garde.

## Compilation et bibliothèques

Les [mesures du compilateur](../validation/ir68-29-link.json) donnent 7 214 814 cycles pour le parcours limit contre 7 266 762 pour entry sur 4 864 rayons chronométrés et 8 192 autres rayons de contrôle. Le nouveau profil de murs demande 6 077 044 cycles contre 5 762 472 précédemment pour une charge différente. Les 96 cas vérifient 216 869 mots de transfert, dont les adresses de tuiles en zoom 4×. Les mesures de noyaux isolés ne s'additionnent pas pour prédire la cadence du jeu.

La suite locale compte 597 tests Rust et 97 tests Python. Elle contrôle notamment le cache, les paliers, la sélection de banque, le miroir et la conservation des indicateurs de comparaison du 68000. L'inspection de la ROM couvre les 40 images de premier plan et les 2 816 tuiles du zoom 4×. Parmi les 131 072 références de la moitié centrale des matériaux, 9 199 accèdent à la nouvelle table.

Les [11 comparaisons binaires](../validation/ir68-29-cross.csv) sont identiques octet pour octet après recompilation de la ROM Ion Rift 08 et de cinq fichiers du moteur Wolf3D P49 pour chacun des BIOS AES et MVS. Pour Wolf3D le socle b175c3a4 reste fixe et seules les bibliothèques FPS et la génération de code changent. Cette vérification ne remplace pas une partie complète des autres jeux. Les essais ont été exécutés en série à basse priorité sur un seul processeur logique.
