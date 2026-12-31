# Citadel 21 · Tests de non-régression

[Reproduire les essais](Compilation.md) · [Guide Rust et IR68](Grille-21.md) · [Comparaison par niveau](../validation/ir68-21-stages.csv)

## Fluidité

Deux campagnes complètes sur Geo-Lith avec les BIOS AES et MVS, 68000 émulé à 12 MHz. Le banc injecte les commandes au même pas de simulation. Il mesure les images réellement modifiées en jeu, sur les 21 cartes. Aucune mesure sur console physique ou sur Amiga.

| Version | Changements visibles/s | Fenêtres sous 20 ips | Part des fenêtres en mouvement | Passages |
|---|---:|---:|---:|---:|
| 18 recompilée | 23,3254 | 438 / 511 967 | 0,0856 % | 39 |
| 19 | 23,2962 | 1 766 / 512 341 | 0,3447 % | 80 |
| 20 | 23,3287 | 559 / 511 921 | 0,1092 % | 41 |
| 20 avec test des métadonnées nulles | 23,3323 | 485 / 511 860 | 0,0948 % | 37 |
| Ajout des adresses de face précalculées | 23,3389 | 350 / 511 751 | 0,0684 % | 28 |
| **21 avec régulation** | **23,3392** | **348 / 511 754** | **0,0680 %** | **28** |

Les deux variantes intermédiaires ont chacune effectué le parcours AES complet. Leurs empreintes d’image correspondent également à la 20. L’effet de chaque étape est mesuré dans cet ordre. Le test des métadonnées évite 74 fenêtres, les adresses de face en évitent encore 135 et le réglage de cadence en évite deux sur ce trajet. Les optimisations du parcours expliquent donc 209 des 211 fenêtres gagnées.

Le [tableau des mesures](../validation/ir68-21-summary.csv) distingue les fenêtres des passages. Une fenêtre dure 60 retours vidéo à 15 625 / 264 Hz et se décale d’un retour à chaque mesure. On retient pour la régularité celles qui comportent au moins 20 changements de position ou d’angle. Les fenêtres consécutives peuvent couvrir la même baisse. On regroupe les intervalles en contact ou en chevauchement en [passages](../validation/ir68-21-sections.csv).

Le seuil est strict. 20 changements sur 60 retours correspondent à 19,73 ips. Le rapport interactif permet de déplacer le seuil et de comparer les versions en nombre ou en proportion. Il ne modifie aucun paramètre de jeu.

La 21 compte 37,7 % de fenêtres lentes en moins que la 20 et 20,5 % de moins que la 18 recompilée. Les critères fondés sur les proportions sont satisfaits pour la 18 initiale (478 / 511 987) et recompilée. Sur le niveau 17, la 21 passe de 141 à 11 fenêtres par rapport à la 20. Le niveau 13 passe de 54 à 5. Le niveau 9 en conserve 176 à lui seul, dont 148 dans le même passage. Les niveaux 10 et 12 régressent légèrement par rapport à la 20, respectivement de 1 à 2 et de 6 à 7.

**Limite** · Sous 19,7 ips, on observe 32 fenêtres contre 31 en 20 et 29 en 18 recompilée. Dans la 21, cinq fenêtres comptent 18 changements, 27 en comptent 19 et 316 en comptent 20. La réduction concerne les passages juste sous 20 ips. Le plancher de 20 ips à chaque instant reste hors de portée sur ce rejeu.

## Qualité et déroulement

* [AES](../validation/ir68-21-aes.csv) et [MVS](../validation/ir68-21-mvs.csv) produisent les mêmes traces de présentation, y compris les horodatages. La comparaison avec la 20 utilise le SHA-256 des canaux BGR bruts dans l’ordre de présentation. Seules les répétitions immédiates sont éliminées pour cette comparaison, jamais pour calculer la durée. Les premières vues des 21 niveaux s’ajoutent aux 211 653 changements visibles.
* Le [contrôle de mouvement](../tools/qualify.py) compare pour chaque vue retenue le pas de simulation, X, Y et l’angle, encodés sur quatre mots de 16 bits en ordre fort. Les [empreintes de référence](../validation/ir68-20-motion.csv) proviennent du parcours intégral de la 20.
* Le [contrôle échantillonné](../validation/ir68-21-vs-20.csv) valide 213 270 états communs et 26 528 paires de grilles. Le prélèvement au retour vertical omet 1 197 observations en 20 et 458 en 21. Les variations de vie ont les mêmes valeurs, avec 23 décalages d’un pas de mesure aux niveaux 8, 9, 11 et 17, dans la tolérance existante. Les deux BIOS terminent avec les six pièces. Les 1 722 557 rayons contrôlés par BIOS concordent avec le calcul de référence.
* Le [banc interne](../validation/ir68-21-generic.csv) compare la compilation Rust générique et la compilation spécialisée sur un extrait du niveau 1. Les 770 vues, image initiale comprise, coïncident. Le rendu passe de 18,554 à 23,352 ips sur cet extrait. Il s’agit d’un autre essai que la comparaison des versions.

## Vérification de la chaîne

* Les [quatre reconstructions](../validation/ir68-21-rebuilds.csv) produisent les ROM attendues octet pour octet. Chaque version passe sa suite unitaire et son audit VRAM. Les anciens programmes retrouvent leur code de parcours d’origine.
* Pour la 21, [538 tests Rust et 78 tests Python](../validation/ir68-21-tnr.txt), dont huit contrôles de l’audit vidéo, sont complétés par neuf tests du comparateur. Les tests de spécialisation incluent un raccourci volontairement erroné qui laisse passer un mur et doit être rejeté.
* Sur chaque BIOS, 21 codes de reprise relus, 11 inventaires impossibles rejetés, 26 cartes contrôlées pour les mécanismes et cinq entraînements terminés. Les options de tir et de changement automatique d’arme ont été rejouées sur les deux dernières cartes.
* Contrôle de 262 144 entrées de murs, 35 840 descripteurs UV5 et 392 000 mots de VRAM sur 181 poses par BIOS. L’[audit statique](../validation/vram.json) couvre 159 sites et deux sites au démarrage.
* Les contrôles de tir vérifient 1 289 projectiles par BIOS. Sur chaque système, les compteurs audio enregistrent 10 932 demandes, neuf remplacements et 10 923 envois. La file termine vide. Les captures audio des extraits de campagne ne saturent pas. Elles diffèrent d’un échantillon stéréo en longueur entre les BIOS. La comparaison à l’identique porte sur l’image et les poses.
* La [vidéo](../validation/clip-20-21.csv) couvre deux extraits choisis du niveau 17, en AES. Les deux côtés démarrent sur la même image de chaque extrait. Aucune interpolation ni correction de vitesse. Le compteur indique la cadence des 60 derniers rafraîchissements. La 20 compte 33 puis 42 fenêtres sous 20 ips dans les extraits. La 21 n’en compte aucune. La vidéo reste muette. Les contrôles audio sont indépendants du montage.
