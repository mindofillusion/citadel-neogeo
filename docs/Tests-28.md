# Citadel 28 · Résultats et limites

[API IR68](IR68-28.md) · [Reconstruction](Compilation.md) · [Cadence](../validation/ir68-28-pacing.csv) · [Tests](../validation/ir68-28-tnr.txt)

![Niveau 17 au pas 12 265, version 27 à gauche et 28 à droite](images/citadel28.png)

## Ce que montre le film

Les deux ROM ont été jouées séparément sous Geo-Lith AES à 12 MHz. Les 900 premiers rafraîchissements démarrent sur la même pose. Chaque version conserve son rythme, avec le son de la 28. Vers 15,21 s, 48 vues sont appariées par pas de simulation et répétées dix fois. Les arrêts à 23,32 s et 26,32 s montrent respectivement le tuyau et la paroi à l'interrupteur. Aucune interpolation. Le ralenti et les arrêts sont muets. Sur 349 poses appariées, 151 vues diffèrent. Un changement de pixel à lui seul ne mesure pas la qualité.

Au pas 12 265, la 27 publie cinq bandes de dix tuiles pour le tuyau. La 28 en publie six de douze, soit 192 pixels de haut au lieu de 160. Le garde conserve ses six bandes et sa projection de 170 pixels. Le tuyau peut encore changer de taille selon le budget restant. L'audit sur 1 700 rafraîchissements relève un maximum de 96 sprites actifs parmi les 194 emplacements du moteur. La bande additionnelle intervient sur 59 rafraîchissements. [Détail du passage](../validation/ir68-28-actor.csv).

À courte distance, 26 653 références sur 262 144 accèdent à la nouvelle table, qui occupe les derniers 512 Kio libres de la ROM C. Les 4 096 tuiles sont contrôlées dans les deux sens. Toutes les références ne présentent pas un contraste visible. Le changement est discret et le zoom extrême conserve son échantillon central. Les deux cartouches pèsent chacune 70 520 832 octets.

## Cadence

| Niveau | i/s 27 | i/s 28 | Fenêtres lentes en mouvement 27 | En 28 |
|---|---:|---:|---:|---:|
| 9 | 23,0053 | 23,0053 | 217 / 8 557 | 216 / 8 557 |
| 17 | 23,5864 | 23,5952 | 23 / 64 315 | 22 / 64 291 |

Les fenêtres de 60 rafraîchissements se chevauchent. Le compteur retient les changements RGB effectifs à 15 625 / 264 Hz et exige au moins 20 changements de pose pour qualifier le mouvement. Le minimum de 20 images sur 60 rafraîchissements correspond à 19,73 i/s. La moyenne est stable au niveau 9, le 17 gagne 24 rafraîchissements sur le parcours entier. Les ralentissements ponctuels demeurent.

## Vérifications

Le niveau 9 utilise le code de reprise et atteint le bilan sur AES et MVS avec les mêmes traces d'affichage et la même dernière image. Le niveau 17 atteint le bilan sur AES. Les captures de la 27 ont été refaites pour le film et les mesures complètes proviennent des deux traces AES archivées avec la 27.

Les 29 445 états comparés concordent sur la position, l'angle, la santé, les munitions et les victimes après publication. Les lectures brutes de santé du niveau 9 divergent aux pas 2 655, 2 700 et 2 974. Un VBlank peut passer directement de la phase 1 à la phase 0, où le compteur a déjà avancé. Le test signale les trois différences, garde les contrôles bruts des cinq autres champs et compare la santé de la vue terminée. Les valeurs sont respectivement 460, 455 et 450 dans les deux versions.

Les [mesures du compilateur](../validation/ir68-28-link.json) donnent 7 266 762 cycles au parcours entry contre 7 550 770 pour indexed sur 4 864 rayons, avec 8 192 rayons supplémentaires de contrôle. Le nouveau profil de murs demande 5 762 472 cycles contre 5 524 942 pour le profil précédent qui ne réalisait pas ce zoom. Les 96 cas contrôlent 216 869 mots de transfert. Les coûts isolés ne prédisent pas directement la cadence de jeu. L'[analyse VRAM](../validation/ir68-28-vram.json) ne signale aucun risque sur les 237 sites reconnus et deux au démarrage. Sa portée reste limitée aux accès identifiés.

La suite locale compte 593 tests Rust et 93 tests Python. Elle comprend la libération de la bande, le passage d'une page à l'autre, les rayons hors portée et le rejet d'une adresse de tuile corrompue. Le contrôle dynamique couvre 338 pages arrière complètes de 64 colonnes. La campagne de 21 niveaux et le matériel réel restent à valider.

Les [11 comparaisons binaires croisées](../validation/ir68-28-cross.csv) sont identiques octet pour octet après recompilation. Elles couvrent la cartouche Ion Rift 08 et les cinq fichiers du moteur Wolf3D P49 pour chacun des BIOS AES et MVS. Pour Wolf3D, le socle b175c3a4 reste fixe et seules les bibliothèques FPS et la génération de code changent. Les deux autres jeux n'ont pas fait l'objet de parties complètes.

Les essais ont utilisé un seul processeur logique à basse priorité sous Linux, en série, sans modification de l'antivirus.
