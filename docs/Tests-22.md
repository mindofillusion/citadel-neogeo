# Citadel 22 · Essais sur Neo Geo

[Guide du moteur](Moteur-22.md) · [Reproduire](Compilation.md) · [Détail des niveaux](../validation/ir68-22-stages.csv) · [Tests](../validation/ir68-22-tnr.txt)

## Le tuyau au niveau 17

![Citadel 21 à gauche et Citadel 22 à droite](images/approche-22.png)

Le mouvement est rectiligne et les colonnes sont alignées. Un objet placé exactement sur l’axe reste centré pendant l’approche. La version 21 cessait de l’agrandir à 128 pixels. La 22 prolonge sa projection par paliers jusqu’à 352 pixels de hauteur virtuelle et découpe le motif sur 224 lignes. Les cinq types de colonnes concernés utilisent le même code dans tous les thèmes.

[Mesure des pixels](../validation/ir68-22-depth.csv) sur les trois passages à partir des pas 12 194, 12 210 et 12 226. Pour chacun, la région fixe sous le réticule contient des pixels rouges sur 20 colonnes pendant neuf pas dans la 21. Dans la 22, les largeurs successives sont 20, 23, 23, 25, 30, 33, 35, 36 et 37. Le test vérifie les poses, la croissance et le retour à l’objet suivant. Il ne pilote pas le rendu.

Le [montage](../tools/compare_video.py) aligne chaque passage sur son premier pas commun et conserve les rafraîchissements suivants à vitesse réelle. La capture silencieuse de 920 rafraîchissements dure 15,54 s. Le [journal](../validation/clip-21-22.csv) indique le pas et l’instant de chaque côté. Le cadrage à droite peut manquer de bandes pour certains objets voisins à très courte distance.

## Performances

Geo-Lith, AES et MVS, 68000 émulé à 12 MHz. Les 21 niveaux de campagne reçoivent les mêmes entrées par pas de jeu. Aucun essai sur borne physique. Une nouvelle image est comptée lorsque le RVB change. Les répétitions restent dans le dénominateur. Un changement de silhouette peut augmenter ce nombre même à cadence de simulation identique.

| Version | Images différentes/s | Pas de simulation/s | Fenêtres en mouvement sous 20 ips |
|---|---:|---:|---:|
| 18 recompilée | 23,3254 | 23,6555 | 438 / 511 967 |
| 21 | 23,3392 | 23,6694 | 348 / 511 754 |
| 22 | 23,3486 | 23,6688 | 359 / 511 728 |

Les fenêtres de 60 rafraîchissements se chevauchent et doivent contenir au moins 20 changements de position ou d’angle. À la fréquence de 15 625 / 264 Hz, 20 changements RVB en 60 rafraîchissements valent 19,73 ips. Un nombre de fenêtres ne représente donc ni des secondes ni des incidents indépendants.

Sur la 22, les moyennes par niveau vont de 22,74 à 23,60 ips. La durée cumulée augmente de 13 rafraîchissements par rapport à la 21, soit 0,22 s sur toute la campagne. La régularité recule de 11 fenêtres. Les niveaux 9 et 11 en ajoutent respectivement 8 et 9, tandis que les niveaux 4, 10 et 20 en retirent 6 au total. Les 359 fenêtres se répartissent en 27 groupes. 329 sont à 19,73 ips, 26 à 18,74 ips et 4 à 17,76 ips. Le seuil de 20 ips n’est donc pas tenu en permanence.

Sur les [21 niveaux rejoués avec les codes de reprise](../validation/ir68-22-generic-all.csv), la ROM construite avec `IR68_FPS_GENERIC=1` et la ROM accélérée produisent les mêmes 211 764 vues distinctes consécutives, première vue de chaque niveau comprise. Le débit visible pondéré passe de 19,23 à 23,35 ips à fréquence identique. Les 21 écrans de sortie sont comparés séparément. La 22 possède son propre jeu d’empreintes car la géométrie du fond a changé. Les références UV4 des versions 19 à 21 restent inchangées.

![Écrans de sortie des niveaux 1, 12, 14 et 21 dans les deux versions](images/bilans-22.png)

Le téléporteur peut disparaître sous le panneau de sortie quand le joueur a franchi son plan proche. La comparaison ci-dessus montre la 21 à gauche et la 22 à droite. Les chiffres, le panneau et les instruments sont contrôlés indépendamment.

Le [test du niveau 17](../validation/ir68-22-level17.csv) part du même code de reprise. Les 25 675 images présentées hors répétitions ont exactement les mêmes empreintes RVB entre les deux constructions de la 22. Du premier au dernier changement, la version générique effectue 81 174 intervalles de rafraîchissement et la version spécialisée 64 389, soit 18,72 et 23,60 ips. Ce gain compare deux chemins de compilation de la 22. La 21 atteignait déjà 23,60 ips sur ce niveau.

## Intégrité

Les [quatre reconstructions historiques](../validation/ir68-22-rebuilds.csv) correspondent à leurs SHA-256 publiés dans les manifestes locaux. Sur la 22, 554 tests Rust et 82 tests Python ont réussi dans la suite de base. La campagne contrôle les 21 sorties, les armes, les voix, le viseur et les grilles. Les cinq cartes d’entraînement sont rejouées en plus de la campagne.

Les 214 679 poses de la 21 sont retrouvées. Sur AES, les 205 850 états communs et 25 024 paires de grilles concordent. Les 24 décalages de prélèvement des variations de santé restent dans la tolérance d’un pas. Les 1 611 773 rayons contrôlés par le vérificateur de carte sont conformes.

Le [contrôle de trajectoire](../validation/ir68-21-trajectory.csv) conserve le dernier relevé de chaque pas, sans filtrer les images répétées. Le [contrôle interne](../validation/ir68-22-vs-21.csv) compare à part les états observés dans les phases de dessin communes à la 21 et à la 22. Certaines phases s’achèvent entre deux interruptions. Les colonnes `missing_before` et `missing_after` en donnent les effectifs. Les variations de santé doivent rester dans le même ordre et peuvent être relevées à un pas d’écart. Cette comparaison ne garantit pas l’identité de chaque octet de RAM à chaque instant.

Le scénario générique court contrôle 770 images, 549 poses communes et 84 608 rayons. Les tests de VRAM contrôlent les deux pages sur 700 rafraîchissements par BIOS. Le comparateur de tuiles confirme la conservation des motifs utiles de la 21 et des zones de murs, plans et projectiles. La cartouche reste à 70 520 832 octets.

## Pour intégrer les nouveautés dans IR68

Le fichier local `IR68-P47-Citadel22.patch` s’applique à la racine du dépôt IR68 P47 à la révision `50455cb`. Il regroupe le module de silhouettes, la publication synchrone, la protection de la jointure BMI/BEQ et leurs tests. Il ne contient pas les données du jeu ni les spécialisations historiques nécessaires pour reconstruire Citadel. Utiliser la livraison complète pour cette reconstruction. La vérification du correctif isolé a porté sur 100 tests de la bibliothèque, 9 tests de scène et 4 tests Python. Les autres jeux consommateurs de P47 requièrent leurs propres essais avant fusion.

## Vérifier les traces de la livraison sans relancer l’émulateur

L’archive locale `Citadel-22-traces.zip` contient les journaux des deux BIOS et les écrans de sortie bruts. Depuis les sources décompressées, les commandes suivantes contrôlent les deux séries de mesures et les 214 679 poses de chaque parcours. La vérification complète du contenu des grilles demande le rejeu dans Geo-Lith.

```bash
unzip /chemin/Citadel-22-traces.zip -d traces
python3 -B tools/qualify22.py traces
```
