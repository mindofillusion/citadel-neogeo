# Citadel 18 et 19 · Tests de non-régression

Banc Geo-Lith instrumenté en modes AES et MVS, 68000 émulé à 12 MHz. Les essais suivent le même parcours et injectent des commandes de jeu. Aucune mesure sur matériel physique ni comparaison de vitesse avec l’Amiga. Les [fichiers CSV](../validation) permettent de recalculer les résultats avec `python3 tools/report.py`.

## Cadence visible / Display pacing

| ROM | Changements | Rafraîchissements en jeu | Images modifiées/s | Moyennes par niveau | Fenêtres lentes en mouvement |
|---|---:|---:|---:|---:|---:|
| 18 initiale | 211 652 | 537 060 | 23,32468 | 22,689 à 23,565 | 478 / 511 987 |
| 18 recompilée | 211 652 | 537 043 | 23,32542 | 22,689 à 23,564 | 438 / 511 967 |
| 19 expérimentale | 211 653 | 537 718 | 23,29625 | 22,689 à 23,565 | 1 766 / 512 341 |

Le compteur compare deux images successives, hors octet alpha. Il retire les répétitions immédiates. La cadence est le nombre de changements multiplié par 15 625 / 264 et divisé par le nombre de rafraîchissements en jeu. Une fenêtre glissante de 60 rafraîchissements compte comme mobile à partir de 20 changements de pose et comme lente sous 20 changements d’image par seconde. Les fenêtres se chevauchent. Leur nombre ne représente ni des secondes ni des ralentissements indépendants.

**La 19 ne passe pas le seuil historique de régularité.** Ses moyennes par niveau restent dans la cible de 20 à 25 ips, mais 0,345 % des fenêtres mobiles sont lentes, contre 0,086 % en 18 recompilée. Le niveau 17 en concentre 859. La 18 reste le choix conseillé pour privilégier la cadence.

**English summary.** Both ROMs complete the 21 levels and five training maps on emulated AES and MVS. The 19 build meets the per-map average target. Its moving windows below 20 fps exceed the historical threshold. Use 18 for steadier pacing. Physical consoles and optical accuracy remain unverified.

## Contrôles effectués

* Les sources recompilées produisent les deux empreintes du [manifeste](../SHA256SUMS.txt). La suite de la 19 regroupe 531 tests Rust et 68 tests Python, complétés par huit tests de l’audit vidéo. Le binaire de la 19 présente 169 sites contrôlés et deux au démarrage.
* La 18 recompilée reproduit les empreintes des 21 séquences d’images de la 18 initiale, répétitions immédiates retirées. Les images de la 19 changent intentionnellement. Les traces d’affichage de la 19 sont identiques sur AES et MVS.
* Les deux campagnes de la 19 ont validé chacune 1 707 197 rayons sans écart avec le vérificateur de grille. Le dernier niveau se termine avec six pièces, 755 points de vie et 152 éliminations sur cette carte.
* Face à la 18 initiale, la 19 reproduit 213 087 états communs et 26 442 paires de grilles échantillonnées. Le prélèvement au retour vertical ne voit pas toutes les phases. Il manque 708 observations côté 18 et 1 322 côté 19. Deux changements de vie ont été observés à un pas de décalage, aux niveaux 6 et 18. Le mode échantillonné accepte un pas. Aucun état commun divergent n’a été relevé.
* Le contrôle historique des captures de fin de carte échoue sur le nouveau décor. La 19 vérifie séparément le panneau opaque par rapport à la référence historique, les chiffres par lecture des tuiles et l’instrument par reconstruction. Les empreintes des 21 images complètes de la 19 ont été établies sur AES, puis vérifiées sur MVS. Elles servent de référence pour les prochaines modifications.
* 26 cartes contrôlées pour les mécanismes, cinq entraînements terminés, 21 codes de reprise relus, 11 inventaires impossibles rejetés. Les options de tir et de changement automatique d’arme ont été rejouées sur les deux dernières cartes. 1 289 projectiles contrôlés par système sans échantillon manquant. Le test tient compte d’une salve terminée entre deux observations.
* Les tests du réticule couvrent 18 029 images de séquences sélectionnées par système. Sur la campagne, 10 932 demandes de son ont donné 10 923 envois et neuf remplacements dans la file. Elle est vide à l’arrivée.
* [Comparaison interne à la 19](../validation/ir68-19-generic.csv) sur un extrait du niveau 1 à 12 MHz. Les chemins générique et spécialisé produisent les 770 mêmes vues successives, première vue comprise. La cadence visible passe de 18,264 à 23,352, avec 652 poses communes vérifiées. Cette comparaison isole le coût des optimisations de la 19.

## Image et limites

Le [comparatif vidéo](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-18-19.mp4) place la 18 recompilée à gauche. Les deux parties reçoivent les mêmes commandes aux mêmes instants. Le montage conserve les rafraîchissements répétés et les décalages de simulation. Il montre deux extraits sans audio. Les comparaisons de pixels utilisent les captures brutes avant encodage.

Le test de rotation détecte 32 transitions synchronisées en 19. Les 262 144 entrées logiques de murs correspondent aux tuiles avant déduplication. Les deux pages vidéo ont été lues pendant 700 rafraîchissements sur chaque système, soit 392 000 mots contrôlés et 181 poses distinctes, en marche avant, arrière, rotation et pas de côté.

La mesure optique expérimentale de [scroll_check.py](../port/citadel/scroll_check.py) reste **non concluante** pour le sol à l’image 407. La corrélation vaut 0,307 pour un minimum de 0,35. Cette mesure et le seuil de régularité restent distincts des vérifications de mémoire vidéo et du rejeu fonctionnel. La perspective repose sur des tuiles quantifiées. Des glissements locaux restent possibles.
