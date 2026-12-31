# Citadel 23 · Mesures et non-régression

[Architecture](Moteur-23.md) · [Bibliothèque IR68](../port/ir68_fps/SCENE23.md) · [Reconstruction](Compilation.md) · [Autres projets](TNR-croises-23.md)

## Résultat

Les deux versions affichent **la même suite de 211 764 vues de jeu** sur les 21 niveaux de campagne. Cette mesure inclut la première vue de chaque carte et les 211 743 changements de pixels. Une image répétée reste dans la durée mesurée. Les deux cartouches n’affichent donc pas systématiquement la même pose au même instant vidéo. Le bénéfice principal de la 23 est le transfert dans IR68.

| Version | Changements par seconde | Rafraîchissements en jeu | Fenêtres en mouvement sous 20 ips | Part |
| --- | ---: | ---: | ---: | ---: |
| 18 | 23,325417 | 537 043 | 438 / 511 967 | 0,0856 % |
| 21 | 23,339217 | 536 728 | 348 / 511 754 | 0,0680 % |
| 22 | 23,348576 | 536 741 | 359 / 511 728 | 0,0702 % |
| 23 | 23,348663 | 536 739 | 347 / 511 778 | 0,0678 % |

[Mesures consolidées](../validation/ir68-23-summary.csv) · [Détail des niveaux](../validation/ir68-23-stages.csv) · [Passages lents](../validation/ir68-23-sections.csv)

Les 21 moyennes par niveau vont de 22,74 à 23,60 ips. La 23 gagne deux rafraîchissements sur l’ensemble de la campagne, soit environ 34 ms. L’écart de débit moyen est négligeable. Les 12 fenêtres lentes en moins représentent une baisse de 3,34 % de leur nombre. Ces fenêtres glissent d’un rafraîchissement et se chevauchent. Elles ne représentent ni des incidents distincts ni des secondes cumulables.

**Régression locale au niveau 9.** Le nombre de fenêtres lentes passe de 184 à 194, soit 10 de plus. Le niveau 17 passe de 11 à 10 et le 12 de 7 à 0. Le minimum de la 22 était de 18 changements sur 60 rafraîchissements (17,76 ips). Le minimum relevé en mouvement en 23 est de 19 changements sur 60 rafraîchissements, environ 18,74 ips. Le plancher de 20 ips n’est donc pas garanti à chaque instant.

## Protocole

- Geo-Lith sur PC, 68000 émulé à 12 MHz, 15 625 / 264 rafraîchissements par seconde. Les résultats décrivent les sorties émulées. La vitesse d’exécution du PC ne sert pas au calcul. Aucun essai physique ni comparaison Amiga dans ce lot.
- Même entrée au même pas logique. Les campagnes complètes AES et MVS de la 23 sont exécutées séparément. Les traces visuelles, les fenêtres et les mesures de niveau sont comparées. La référence 22 est issue du rejeu archivé, dont la ROM a été recompilée et vérifiée.
- Une fenêtre est active si elle contient au moins 20 changements de position ou d’orientation en 60 intervalles. Avec 20 changements d’image, le débit vaut 19,73 ips. Les écrans de bilan et les menus sont exclus de ce calcul. Les 21 bilans sont vérifiés séparément.
- Les empreintes de couleur portent sur les trois plans BGR visibles, sans l’octet alpha. Les empreintes des poses visibles incluent le pas logique associé. Les contrôles de grille et d’états sont échantillonnés. Les tests de réticule et de son portent sur les traces, avec contrôle des captures disponibles.
- Le compteur logique peut être lu entre la publication et le passage au bilan. Le premier banc s’arrêtait à cette frontière en fin de niveau 21. Le rejeu exige désormais une entrée nulle, la bonne sortie, la phase zéro, le dernier pas attendu et les compteurs exacts. La victoire doit être visible au rafraîchissement suivant. La qualification compare chaque pose en incluant le bilan des deux côtés et vérifie qu’il n’y a pas de déplacement terminal. Les observations réelles restent dans les CSV, y compris le rafraîchissement de transition. L’ancien compteur d’intervalles bruts observe donc un intervalle de plus en 23 au niveau 21. Les 214 699 positions indexées par niveau et pas, bilans inclus, concordent avec la 22.

## Contrôles de compilation et de rendu

- [Versions 18 à 23](../validation/ir68-23-rebuilds.csv) recompilées et vérifiées par SHA-256. La 23 passe 567 tests Rust et 86 tests Python de compilation, bibliothèque et VRAM. S’ajoutent les tests de qualification et les rejeux. Les tests autonomes IR68 recoupent ceux du projet et ne sont pas additionnés.
- Cinq spécialisations du compilateur. Le volume compilé indiqué par le constructeur passe de 908 004 à 908 168 octets, soit 164 octets supplémentaires. Le fichier cartouche reste de même taille. Comparaison exacte des fichiers de motifs, indices de murs, plans UV5, FIX, programme audio et échantillons. Vérification des 262 144 tuiles sources et des 35 840 descripteurs UV5. Sur chaque BIOS, le contrôle des plans compare 392 000 mots VRAM en 700 rafraîchissements sur 181 poses.
- [Comparaison à options constantes](../validation/ir68-23-generic.csv) sur le trajet court de la 23. Le chemin générique atteint 18,427 ips visibles et le spécialisé 23,352 ips pour les mêmes 769 changements. Ces valeurs isolent l’effet des spécialisations existantes. Elles ne mesurent pas le progrès entre les versions 22 et 23.
- [21 parcours génériques](../validation/ir68-23-generic-all.csv) depuis les codes de reprise avec mêmes vues et bilans. Au niveau 17, [25 675 empreintes individuelles](../validation/ir68-23-level17.csv) sont vérifiées dans l’ordre entre les versions générique et optimisée. Contrôles supplémentaires des cinq entraînements, des commandes, des options de tir et de sélection d’arme, des reprises et des liaisons.

[Journal de synthèse](../validation/ir68-23-tnr.txt) · [Comparaison d’états 22–23](../validation/ir68-23-vs-22.csv) · [Audit VRAM](../validation/ir68-23-vram.json)

## Vidéo de contrôle

![Niveau 17, Citadel 22 à gauche et 23 à droite](images/approche-23.png)

Trois passages de 460 rafraîchissements au niveau 17. Chaque extrait commence au même pas et à la même pose dans les deux ROM. Le montage conserve ensuite chaque rafraîchissement sans interpolation. L’indicateur de chaque côté compte les changements sur les 60 derniers intervalles. Le son stéréo vient de la 23 seule. Les 1 380 images durent 23,316 s. Deux exécutions ont produit le même MP4 et les mêmes deux CSV de contrôle.

À partir de 7,77 s, observer la lave sous le tuyau. Sur chacune des trois approches, la largeur mesurée sous le réticule passe de 20 à 37 pixels, puis retombe. Les [27 relevés](../validation/ir68-23-depth.csv) et les masques de couleur concordent entre les deux versions. Ce contrôle local complète la comparaison des vues entières sur toute la campagne.
