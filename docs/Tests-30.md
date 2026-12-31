# Citadel 30 · Mesures et limites

[Guide Rust](IR68-30.md) · [Compilation](Compilation.md) · [Cadence](../validation/ir68-30-pacing.csv) · [TNR](../validation/ir68-30-tnr.txt)

![Passage du niveau 17, 29 à gauche et 30 à droite](images/citadel30.png)

## Lire le comparatif

La [vidéo de 40,4 s](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/Citadel-29-30.mp4) montre deux exécutions indépendantes sur Geo-Lith AES à 12 MHz. Les 900 premiers rafraîchissements suivent le rythme de chaque ROM, avec les effets sonores de la 30. La suite est muette. Les agrandissements préservent les pixels.

| Début | Passage | Observation |
|---|---|---|
| 0 s | Niveau 17, temps réel | Approche du garde |
| 15,21 s | 48 pas appariés au ralenti | Croisement et impact |
| 23,32 s | Pas 12 265 | Tuyau de 96 à 112 pixels de large pour 224 de haut. Garde de 170 pixels dans les deux cas |
| 26,32 s | Niveau 9, 75 pas appariés | Mur vu de très près |
| 31,39 s | Pas 1 130 | Agrandissement du coin supérieur gauche, 46 pixels modifiés sur 71 680 |
| 34,40 s | Couloir, temps réel | 100 pas en 285 puis 280 rafraîchissements, gain de 84 ms |

[Comparaison RGB](../validation/Comparatif-29-30.json) sur les images natives avant compression. Les deux versions diffèrent sur 8 des 349 vues appariées du niveau 17 et 7 des 75 vues du niveau 9. Au croisement, le décor conserve ses proportions au prix d’un changement de palier. Le garde conserve sa hauteur, son échantillonnage horizontal peut différer. La limite de proximité et les autres paliers restent actifs. [Poses et bandes](../validation/ir68-30-actor.csv).

## Cadence à 12 MHz

| Niveau | i/s 29 | i/s 30 | Fenêtres lentes en mouvement 29 | En 30 |
|---|---:|---:|---:|---:|
| 9 | 23,0078 | 23,0449 | 211 / 8 556 | 150 / 8 541 |
| 17 | 23,5985 | 23,6099 | 22 / 64 282 | 2 / 64 251 |

Les moyennes comptent les changements RGB à 15 625 / 264 Hz. Les fenêtres de 60 rafraîchissements se chevauchent. Un minimum de 20 changements de pose qualifie le mouvement, et une cadence sous 20 i/s qualifie une fenêtre lente. Le minimum reste de 19,73 i/s. La majorité des fenêtres lentes du niveau 9 se situe encore dans le couloir vers les pas 2 980 à 3 059.

Le premier essai, avec les seuls changements graphiques, a reproduit la cadence de la 29. Séparer la collecte des objets et celle des tirs réduit le travail de la boucle qui parcourt jusqu’à 128 cases signalées par les rayons. Dans le couloir, on en a observé jusqu’à 73 sur les échantillons examinés. La sélection des douze objets les plus proches reste stable.

## Contrôles

La reconstruction depuis l’archive IR68 donne exactement la ROM de 70 520 832 octets utilisée en émulation. Les deux parcours AES de la 30 vont du code de reprise au bilan. Les traces complètes de la 29 proviennent de la livraison précédente, avec recapture des passages du film. Pour les 29 445 pas, position, angle, santé, munitions et victimes concordent en fin de pas. Trois lectures intermédiaires de la santé diffèrent à la frontière entre deux phases. Les états terminés confirment les mêmes valeurs. Sur le niveau 9, les traces d’affichage de la 30 et la dernière image concordent sur AES et MVS.

La suite locale comprend 599 tests Rust et 98 tests Python. Elle contrôle notamment les bornes du zoom, les marges transparentes, les clips gauche et droit, le tri stable et les transferts SCB.

Le [contrôle VRAM](../validation/ir68-30-vram.json) ne signale aucun risque sur les 228 sites identifiés et les deux sites du démarrage. Sur 1 700 rafraîchissements du niveau 17, le maximum atteint 96 sprites actifs parmi les 194 emplacements du moteur. Le contrôle porte aussi sur 339 pages arrière et 48 vues de l’adversaire.

La [vérification du compilateur](../validation/ir68-30-link.json) confronte 216 869 mots de transfert du profil mural à deux références sur 96 cas. Le noyau retenu coûte 6 077 264 cycles contre 14 311 728 pour la sortie Rust brute sur ce banc. Ces temps ne représentent pas une image complète. La ROM contient 5 120 tuiles de zoom 4×. Sur les 131 072 références de la moitié centrale, 11 965 utilisent désormais les voisins contre 9 199 en 29. Les deux orientations et les 19 variantes sans marges sont contrôlées directement dans la cartouche.

Les [11 comparaisons croisées](../validation/ir68-30-cross.csv) sont identiques octet pour octet après reconstruction de la ROM Ion Rift 08 et de cinq fichiers du moteur Wolf3D P49 pour chacun des BIOS AES et MVS. Le socle Wolf3D b175c3a4 reste fixe et seules les bibliothèques FPS et la génération de code changent. Après cette passe, seule une assertion de test Rust sur le bord gauche a été rectifiée dans IR68. Le code de production est identique. Les essais utilisent un seul processeur logique à basse priorité.

La campagne de 21 niveaux, les parties complètes des autres jeux et le matériel réel restent à valider sur cette version.
