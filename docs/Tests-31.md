# Citadel 31 · performances et limites

[ROM et vidéo](https://github.com/mindofillusion/citadel-neogeo/releases/tag/C31-4a9aa45) · [Intégration Rust](IR68-31.md) · [Reconstruction et tests](Compilation.md)

Le gain le plus sensible concerne les couloirs. Dans le passage du niveau 9, la
30 avance de 100 pas en 4,73 s et la 31 en 4,33 s. Sur la campagne entière,
les deux versions restent très proches de 23,33 images différentes par seconde.
La comparaison porte sur les mêmes commandes rejouées sous Geo-Lith avec un
68000 à 12 MHz et une fréquence vidéo de 15 625 / 264 Hz. Elle couvre une
trajectoire par niveau. Les autres parcours et le matériel réel restent à tester.

## Lire la vidéo

La 30 occupe la gauche et la 31 la droite. Les deux cartouches AES tournent
séparément. Chaque extrait en temps réel commence au même pas de simulation,
puis défile à sa propre cadence avec les effets sonores de la 31. Le ralenti et
les arrêts sur image sont muets. Les images natives font 320 × 224 pixels.
Le montage utilise des agrandissements au plus proche voisin, sans interpolation.

| Début en secondes | Observation |
|---:|---|
| 0,00 | Niveau 9, pas 2 970 à 3 070 en 280 et 256 rafraîchissements |
| 5,41 | Détail de la porte au pas 1 034 |
| 8,41 | Approche du mur au niveau 18 |
| 20,92 | Passage entre les zooms au ralenti, six rafraîchissements par pas |
| 27,30 | Relief au pas 5 080, réduction des bandes verticales |
| 30,31 | Croisement du garde et de la conduite au niveau 17 |
| 45,52 | Contrôle du premier plan au pas 12 265 |
| 48,53 | Approche du mur au niveau 17, détail à 57,31 s |

![Détail du relief au niveau 18](images/citadel31.png)

Au pas 5 080, 17 315 pixels diffèrent entre les deux images complètes. Le
changement d'échantillonnage atténue les stries. Les texels restent larges.
Sur les extraits appariés, 74 des 396 poses du niveau 9 changent, 285 sur
1 352 au niveau 17 et 145 sur 637 au niveau 18.
[Mesures avant compression](../validation/Comparatif-30-31.json).

![Garde et conduite au niveau 17](images/garde31.png)

Au pas 12 265, les images natives sont identiques. Le garde atteint 170 pixels
de haut. Le test vérifie les jonctions de bandes, le changement de pose et
l'impact sur [48 vues](../validation/ir68-31-actor.csv). Le pic atteint
96 sprites actifs sur les 3 400 rafraîchissements observés dans ces extraits
du niveau 17. Cette marge est nulle au pic.

## Mesurer la régularité

Le débit global divise les changements RGB observés par le temps total de jeu,
hors menus et bilans. Chaque fenêtre glissante de 60 intervalles de
rafraîchissement dure environ 1,014 s. Elle compte comme mobile à partir de
20 changements de position ou d'angle. Vingt images différentes en 60 intervalles
donnent 19,73 i/s et se situent donc sous le seuil de 20.

| Campagne de 21 niveaux | 30 | 31 |
|---|---:|---:|
| Intervalles observés | 536 701 | 536 646 |
| Changements RGB | 211 580 | 211 580 |
| Débit pondéré en i/s | 23,33234 | 23,33473 |
| Fenêtres sous 20 pas de simulation par seconde | 184 | 0 |
| Fenêtres mobiles sous 20 changements RGB par seconde | 296 / 511 769 | 113 / 511 725 |
| Plus longue série de pas durant trois rafraîchissements | 61 | 16 |

Les fenêtres mobiles lentes baissent de 61,8 %. Le minimum de la 31 sur une
fenêtre mobile est de 19 changements RGB, soit 18,74 i/s. La simulation tient
au minimum 21 pas par fenêtre, soit 20,72 pas/s. Les moyennes par niveau vont de
22,62 à 23,61 i/s. En incluant tous les arrêts, 15 557 fenêtres sur 535 407
restent sous les 20 changements RGB par seconde.

| Niveau | i/s 30 | i/s 31 | Fenêtres mobiles lentes 30 | 31 |
|---|---:|---:|---:|---:|
| 9 | 23,0449 | 23,1271 | 150 | 0 |
| 11 | 23,0178 | 23,0210 | 44 | 11 |
| 17 | 23,6099 | 23,6139 | 2 | 3 |
| 18 | 23,3894 | 23,3894 | 53 | 53 |

Le niveau 17 perd une fenêtre sur ce critère. Les trois fenêtres se
chevauchent sur la même séquence de quatre répétitions, à 24 pas par fenêtre.
Les 113 fenêtres de la 31 se regroupent en [17 épisodes](../validation/ir68-31-repeats.csv).
Les 75 pas sans changement RGB dans ces épisodes ont tous la même position
et le même angle que la pose précédente. [Fenêtres 30](../validation/ir68-30-windows.csv)
et [fenêtres 31](../validation/ir68-31-windows.csv).

Le [contrôle de présentation](../tools/motion31.py) associe chaque changement
RGB à son empreinte et à son rafraîchissement. Il classe 214 638 intervalles
complets par version. Le premier de chaque niveau sert d'origine et le dernier
pas, interrompu par la sortie, est exclu. Pour les deux versions, les 208 267
changements de pose comparables ont chacun entraîné un changement RGB.
À caméra fixe, 3 288 intervalles montrent une mise à jour et 3 062 conservent
l'image. Un changement RGB peut aussi venir du HUD ou d'un acteur.

Les intervalles complets durent tous deux ou trois rafraîchissements.
Le maximum de pas consécutifs de durée trois descend de 61 à 14 au niveau 9,
de 28 à 16 au niveau 11 et de 8 à 2 au niveau 17. La série la plus longue
sur la 31 appartient donc au niveau 11. [Intervalles 30](../validation/ir68-30-motion.csv)
et [intervalles 31](../validation/ir68-31-motion.csv).

## Distinguer vitesse et texture

Une cartouche témoin conserve toutes les données de la 30 hors programme P1.
Avec les optimisations de calcul de la 31, ses 211 601 images ordonnées,
premières images comprises, ont les mêmes empreintes RGB que celles de la 30.
L'ajout du nouveau traitement des murs change 51 971 de ces images.
Les [empreintes par niveau](../validation/ir68-31-pixels.csv) incluent les
décalages éventuels de pas, tous nuls. Les durées diffèrent.

Le test [uv31.rs](../tools/uv31.rs) recalcule les deux rayons de bord
de chaque bande de cinq pixels sur 25 728 vues enregistrées. Pour chaque bande
proche, il compare l'indice de palette aux coordonnées d'origine, pour les
bords restant sur la même face. Il écarte les changements de surface, les
profondeurs au-delà de 259 et les groupes hors dictionnaire de détail. Les
lignes sont comptées dans la texture avant découpe verticale et affichage du HUD.

| Variante | Écarts sur 5 107 440 échantillons |
|---|---:|
| 30 | 1 614 921 |
| Banques appariées, sans sélection par angle | 1 578 995 |
| Colonne centrale systématique | 1 998 966 |
| 31, choix selon l'incidence | 1 356 028 |

Le nombre d'écarts diminue de 16,0 % sur cet échantillon. Ce taux mesure un
écart de texels et ne représente pas une proportion de pixels corrigés à
l'écran. Le cas frontal 2× passe de 760 885 à 511 429. En incidence oblique
4×, entre 53 et 104 unités, le compte monte de 5 699 à 6 193. Ce cas mérite
un réglage distinct. [Résultats détaillés](../validation/ir68-31-uv.csv).

### Piste de travail hors ROM

Sur les seuls zooms 2× et 4×, le [banc de couverture](IR68-31.md#expérience-sur-pc-pour-les-zooms-2-et-4)
évalue l'étendue horizontale du rayon sur la texture. Il réduit les écarts de
925 712 à 804 124 sur 3 333 368 échantillons, soit 13,1 % de moins. Chacun
des 21 niveaux progresse sur ce critère. Ces [calculs sur PC](../validation/ir68-31-probes.csv)
utilisent les mêmes vues que le diagnostic précédent. La vidéo et la ROM
conservent la sélection par angle de la 31.

## Tests de non-régression

* Les ROM AES et MVS utilisent le même fichier de 70 520 832 octets. Les
  sorties, les traces d'affichage, les fenêtres et les empreintes des images
  concordent sur les 21 niveaux. Pour les deux versions, les 214 699 états
  comparés en fin de pas donnent les mêmes coordonnées, orientation, points
  de vie, munitions et nombre d'ennemis abattus. On observe 37 lectures de vie
  différentes entre 30 et 31 à une phase intermédiaire du rafraîchissement.
  [États et cadence](../validation/ir68-31-states.csv).
* Un observateur dans une compilation privée de Geo-Lith contrôle les
  [214 678 pages](../validation/ir68-31-pages.csv) dessinées, soit 13 739 392
  rayons, dont 160 712 sans impact. Il compare le calcul Rust scalaire et les
  commandes des sprites de mur en VRAM. Les traces AES de jeu et d'affichage
  sont identiques avec et sans l'observateur.
* Sur le banc AES du niveau 1, le mode générique de la 31 produit 16,976 i/s
  et la version spécialisée 23,352 i/s pour 769 changements RGB. Les 781 poses
  communes ont les mêmes cartes et les mêmes rayons. Cette mesure compare deux
  compilations de la 31. [Choix du compilateur et cycles](../validation/ir68-31-link.json).
* [Journal condensé](../validation/ir68-31-tnr.txt) de 606 tests Rust et
  115 tests Python, complétés par un test Rust de symétrie, cinq tests Python
  de présentation puis un nouveau
  contrôle des traces complètes. Les [11 comparaisons croisées](../validation/ir68-31-cross.csv)
  donnent des fichiers identiques octet par octet pour la ROM Ion Rift 08 et
  dix binaires du moteur de Wolf3D P49 en AES et MVS. Les parties complètes
  de ces deux autres jeux restent hors de ce contrôle.
* Les calculs du script facultatif `evidence31.sh` ont été effectués par
  étapes pendant le développement. Le script regroupé reste à exécuter d'une
  traite. Les calculs de diagnostic et les fichiers de rejeu restent sur PC.
