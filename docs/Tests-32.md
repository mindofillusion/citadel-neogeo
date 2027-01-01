# Citadel 32 · mesurer la qualité des murs et la cadence

[ROM et film](https://github.com/mindofillusion/citadel-neogeo/releases/tag/C32-747afa7) · [Guide Rust](IR68-32.md) · [Reproduire les mesures](Compilation.md)

Les gros plans obliques sont le principal changement. Sur la paroi violette
du niveau 18, les stries de la partie gauche cèdent la place à des plages
plus uniformes. Les transitions restent visibles entre bandes de cinq pixels.
Les textures, les cartes, les personnages et les sons sont conservés.

![Citadel 31 à gauche, Citadel 32 à droite, même pose au niveau 18](images/citadel32.png)

## Regarder le comparatif

Les deux ROM AES tournent séparément dans Geo-Lith à 12 MHz. Les extraits
en temps réel démarrent au même pas puis défilent à leur cadence propre.
Les agrandissements utilisent les pixels natifs 320 × 224 au plus proche
voisin. Le ralenti et les pauses sont muets. Les effets des séquences en
temps réel proviennent de la 32. Le [manifeste](../validation/Comparatif-31-32.json)
décrit les scènes et les poses communes avant compression.

| Position | Point à observer |
|---|---|
| 0 s | Virage du niveau 18 à vitesse normale |
| 11 s | Mouvement au ralenti, dix rafraîchissements par pas |
| 16,4 s | Gros plan sur la paroi violette, pas 5 085 |
| 19,4 s | Même pose en vue complète, 7 075 pixels différents |
| 22,4 s | Niveau 9, encadrement métallique à droite |
| 32,3 s | Niveau 17, approche du garde près de la conduite |
| 53,8 s | Pas 12 265, images natives identiques au pixel près |
| 56,8 s | Niveau 17, paroi brune en très gros plan |

## Coût du dessin des murs

[Banc 68000](../tools/bench32.py) · [Mesures par niveau](../validation/ir68-32-cycles.csv) · [Sondes de texture](../validation/ir68-32-probes.csv)

Les quatre programmes reçoivent les mêmes 25 728 vues enregistrées.
Le banc force le dessin complet de 64 colonnes. Il compare les hauteurs,
les registres préservés et les 70 445 023 écritures de ports de chaque
variante à une référence par colonne. Les cycles concernent cette fonction
sur le 68000 émulé. La sélection de la ligne préalable, la logique de jeu,
les pages en cache et l'attente de synchronisation sont en dehors du banc.

| Profil | Cycles moyens | Écart moyen | Pire écart en cycles | Erreurs de texels |
|---|---:|---:|---:|---:|
| Citadel 31 | 72 634,67 | référence | 0 | 925 712 |
| strict, calcul seul | 71 827,91 | −1,11 % | 0 | 925 712 |
| direct, seuil seul | 71 899,80 | −1,01 % | +18 908 | 804 124 |
| gated, **Citadel 32** | **70 299,21** | **−3,22 %** | **−672** | **851 874** |

Le profil direct réduit davantage les écarts de texture mais coûte plus cher
que la 31 sur 4 963 vues. Le profil retenu économise entre 672 et 35 398
cycles sur chacune des vues du banc. Sur les 1 869 vues comportant au moins
une colonne en 4×, le coût moyen diminue de 5,55 %.

La mesure de texture porte sur 3 333 368 échantillons de bord aux zooms 2× et
4×. Un rayon indépendant doit toucher la même face que le rayon central et
l'indice doit appartenir au dictionnaire testé. Le test compare la couleur
logique au texel de la texture source avant découpe verticale et masquage
par les objets. Les 73 838 écarts évités représentent 7,98 % des erreurs de
la 31. Chaque niveau progresse sur ce critère. On ne peut pas déduire de
ce pourcentage une amélioration équivalente de l'image entière.

## Campagne de 21 niveaux

[États](../validation/ir68-32-states.csv) · [Empreintes](../validation/ir68-32-pixels.csv) · [Pages vidéo](../validation/ir68-32-pages.csv) · [Cadence](../validation/ir68-32-windows.csv)

La cadence moyenne pondérée compte les changements RGB divisés par la durée
des niveaux, à 15 625 / 264 Hz. Les fenêtres glissantes couvrent 60 intervalles.
Une fenêtre est en mouvement si la position ou l'angle change au moins 20 fois.
Les fenêtres peuvent se recouvrir.

| Indicateur | 31 | 32 |
|---|---:|---:|
| Rafraîchissements mesurés | 536 646 | 536 645 |
| Changements RGB | 211 580 | 211 580 |
| Images différentes par seconde | 23,33473 | 23,33478 |
| Fenêtres en mouvement sous 20 i/s | 113 / 511 725 | 113 / 511 723 |
| Minimum RGB en mouvement | 18,74 i/s | 18,74 i/s |
| Fenêtres sous 20 pas/s de simulation | 0 | 0 |
| Plus longue série de pas à trois rafraîchissements | 16 | 15 |

La moyenne de chaque niveau va de 22,62 à 23,61 i/s. La différence totale
est d'un seul rafraîchissement, au niveau 11. La première variante du seuil
coûtait cinq fenêtres supplémentaires sous 20 pas/s à cet endroit. Préparer
la palette sombre en début de passe et raccourcir le chemin des bandes
lointaines supprime ce surcoût. Les [17 groupes de fenêtres lentes](../validation/ir68-32-repeats.csv)
restants contiennent 75 répétitions, toutes à position et angle constants.
Les niveaux 18 et 20 concentrent respectivement 53 et 24 fenêtres.
Le [contrôle des intervalles](../validation/ir68-32-motion.csv) retrouve un
changement RGB pour les 208 267 mouvements de caméra vérifiés.

La version strict conserve les 211 601 images de référence, image initiale
de chaque niveau comprise. La 32 en modifie 38 985, aux mêmes pas. L'observateur
examine 214 678 pages et 13 739 392 colonnes. Le [contrôle du garde](../validation/ir68-32-actor.csv)
retrouve les 48 poses de contrôle de la 31. Dans les 3 400 rafraîchissements
de cet extrait, le maximum atteint 96 sprites actifs. Les 456 colonnes 4×
de ce passage utilisent le centre. La campagne complète couvre également
57 colonnes 4× avec voisins.

Les 214 699 états de fin de pas concordent pour la position, l'angle, les
points de vie, les munitions et les victimes. Au niveau 11,
[15 lectures intermédiaires](../validation/ir68-32-hp.csv) tombent de part
et d'autre de l'application de dégâts. Le test vérifie que les deux valeurs
sont exactement celles de la fin du pas précédent et du pas courant.

Les essais portent sur un parcours par niveau dans Geo-Lith. Une autre
trajectoire peut produire des coûts et des pics différents. Le matériel
Neo Geo réel reste à vérifier.

## Tests de non-régression

[Journal résumé](../validation/ir68-32-tnr.txt) · [Liaison 68000](../validation/ir68-32-link.json) · [Audit VRAM](../validation/ir68-32-vram.json) · [Comparaisons croisées](../validation/ir68-32-cross.csv)

* 609 tests Rust et 121 tests Python réussis dans la suite complète.
  Le noyau de murs de 1 206 octets passe 96 cas de liaison représentant
  216 869 écritures de ports. Le contrôle statique VRAM ne signale aucun risque.
* Le rendu générique et le rendu spécialisé concordent sur les cartes et
  les rayons de 781 poses communes. Sur le parcours court, la cadence RGB
  passe de 16,894 à 23,352 i/s entre ces deux configurations de la 32.
* En AES et en MVS, 392 000 mots de VRAM vérifiés par mode pour les plans.
  Les deux campagnes intégrales se terminent avec 1 668 925 rayons contrôlés
  chacune et aucun écart. Les empreintes RGB et les traces de présentation
  concordent. Les traces AES sont identiques avec et sans observateur.
* Les deux recompilations de la ROM Ion Rift 08 et des dix binaires moteur
  Wolf3D P49 AES et MVS produisent onze paires identiques à l'octet près.
  Le test croisé porte sur le code produit. Les campagnes jouées sont celles
  de Citadel.

Le banc de cycles et les sondes prennent la 31 comme source des 25 728 vues
communes. La 32 atteint parfois une autre phase au moment de la mesure. Une
comparaison de deux échantillonnages indépendants mélangerait alors le coût
du code et le changement de vues retenues.
