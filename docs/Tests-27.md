# Citadel 27 · Résultats sur Neo Geo émulée

[Guide Rust](IR68-27.md) · [Reconstruction](Compilation.md) · [Cadence](../validation/ir68-27-pacing.csv) · [Tests](../validation/ir68-27-tnr.txt)

Le gain principal concerne les ralentissements du niveau 17. Au niveau 9, le passage le plus chargé reste à travailler. La moyenne progresse de moins de 0,01 i/s sur chaque niveau.

![Garde au pas 12 265, 26 à gauche et 27 à droite](images/citadel27.png)

## Cadence à 12 MHz

Geo-Lith, AES, même séquence de commandes par pas de jeu. Le compteur retient les changements RGB effectifs à 15 625 / 264 rafraîchissements par seconde. Une fenêtre glissante de 60 rafraîchissements entre dans la mesure en mouvement dès 20 changements de pose. Les fenêtres se chevauchent. Leur nombre ne représente ni des secondes ni des incidents distincts.

| Niveau | i/s 26 | i/s 27 | Fenêtres en mouvement sous 20 i/s en 26 | En 27 | Images modifiées dans chaque version |
|---|---:|---:|---:|---:|---:|
| 9 | 22,9979 | 23,0053 | 222 / 8 560 | 217 / 8 557 | 3 618 |
| 17 | 23,5795 | 23,5864 | 59 / 64 334 | 23 / 64 315 | 25 676 |

Le minimum reste de 20 changements sur 60 rafraîchissements, soit 19,73 i/s. En incluant les poses immobiles, les fenêtres RGB sous le seuil passent de 759 à 754 et de 111 à 75. Au total les deux niveaux demandent 22 rafraîchissements de moins. La baisse de 61 % au niveau 17 concerne uniquement le compteur des fenêtres lentes en mouvement.

La 27 a parcouru les deux niveaux jusqu’au bilan. Pour la 26, le niveau 9 a été rejoué en entier et la séquence filmée du 17 a été recapturée. Les mesures complètes du 17 emploient la trace de campagne de la 25, dont la ROM a la même empreinte SHA-256 que la 26 reconstruite. Les numéros absolus de rafraîchissement diffèrent entre campagne et reprise par code. Le contrôle par pas porte sur la dernière caméra observée, la santé, les munitions et les victimes. Les 3 701 et 25 744 tuples concordent, bilan compris. Le rejeu MVS de la 27 au niveau 9 a produit les mêmes traces d’affichage, la même empreinte RGB et le même écran final que sur AES. La campagne de 21 niveaux de la 27 et le matériel physique restent à qualifier.

## Murs et silhouettes

La [couverture par matériau](../validation/ir68-27-detail.csv) passe de 146 807 à 150 047 groupes exacts sur 199 065 non uniformes, soit de 73,75 % à 75,38 %. Le contrôle de chaque tuile montre 3 240 gains, répartis sur 244 matériaux, et aucun triplet exact perdu. Les 12 autres matériaux sont stables. La mesure porte sur les entrées de l’atlas, indépendamment de leur fréquence à l’écran. Un essai sans marge frontale accentuait les stries. La version retenue conserve la politique d’incidence et les deux zooms centrés de la 26.

Les [48 vues du garde](../validation/ir68-27-actor.csv) contrôlent les adresses de tuiles réellement émises, les raccords du personnage, sa sortie du cadre, son retour et sa chute. Aux pas 12 263 à 12 266 les hauteurs sont de 136, 152, 170 et 192 pixels contre 128 à chaque fois en 26. Le dernier pas est limité à 192 pour une projection de 194. Les poses de marche utilisent 96 variantes supplémentaires dans 7 680 tuiles déjà disponibles, soit 960 Kio. La ROM reste à 70 520 832 octets. Les autres poses gardent les huit bandes ou la pose fixe de secours.

**Compromis visible.** Le décor de premier plan cède jusqu’à deux bandes supplémentaires pendant l’approche du garde. Le tuyau peut être plus petit. La taille des adversaires est encore plafonnée à 255 pixels. Le zoom de contact des murs conserve la résolution horizontale de la 26.

Le comparatif de 29,33 s démarre à la même pose. Chaque côté déroule ensuite ses 900 rafraîchissements à vitesse réelle, avec le son de la 27. Le ralenti montre dix rafraîchissements par pas de simulation synchronisé. Les deux arrêts comparent le garde et la paroi. Le CSV adjacent à la vidéo indique les deux caméras de chaque image. Les mesures sont faites avant compression.

## Contrôles communs

Les [noyaux installés dans P1](../validation/ir68-27-link.json) ont été contrôlés par rapport au Rust. Sur les cas du compilateur, le parcours de grille passe de 7 691 490 à 7 550 770 cycles. Les murs passent de 5 637 526 à 5 524 942 cycles à ordre de transfert identique sur 216 869 mots. Les deux résultats concernent des bancs isolés. Le contrôle [VRAM](../validation/ir68-27-vram.json) ne signale aucun risque sur les 216 sites détectés et les deux du démarrage. Il ne couvre pas tous les alias calculés.

Les suites du projet rapportent 591 tests Rust et 92 tests Python réussis. L’audit d’atlas inclut 5 580 petites vues, 400 vues proches, les 160 poses de base et les 96 variantes. Le contrôle dynamique porte sur 518 pages de murs échantillonnées dans la capture.

Les [11 comparaisons croisées](../validation/ir68-27-cross.csv) sont identiques octet pour octet après recompilation. Elles couvrent la cartouche Ion Rift 08 et cinq fichiers moteur par BIOS de Wolf3D P49. Le banc Wolf3D garde son socle 2D et 3D b175c3a4 et ne change que les modules FPS et le compilateur. L’avertissement MOVEM préexistant sur motion reste présent dans les deux configurations. Ce contrôle binaire ne couvre pas une partie complète des autres jeux.

Les essais ont utilisé un seul processeur logique, à priorité basse, sans changement de la protection du PC.
