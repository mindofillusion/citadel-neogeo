# Reproduire Citadel 32

[Tests](Tests-32.md) · [Guide Rust](IR68-32.md) · [Commandes](../Jouer.md)

Dans le kit Linux de l'atelier, utiliser le tag `C32-747afa7` du jeu et la
branche `citadel-32` du [bundle IR68](https://github.com/mindofillusion/citadel-neogeo/releases/download/C32-747afa7/IR68-32.bundle).
Le script de construction vérifie la révision du compilateur et les empreintes des
ressources et de la ROM. Pour la compilation seule, on peut aussi fournir le chemin
absolu de [ir68-32.tar](https://github.com/mindofillusion/citadel-neogeo/releases/download/C32-747afa7/ir68-32.tar)
dans `IR68_REPO`. Le bundle conserve les anciennes révisions utilisées par les
tests croisés. Prévoir ses propres BIOS pour les tests en émulation et le jeu de
commandes [Citadel-Replay.zip](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip)
pour les parcours. Vérifier les noms et empreintes de ce fichier dans le manifeste.

## ROM et tests

Depuis le dépôt Citadel, avec le dépôt IR68 à côté et les livraisons des autres
jeux sous `$other`, exécuter les commandes en série. Adapter les chemins à
l'atelier. Tous les exemples utilisent un seul processeur logique. Les tests de
campagne écrivent plusieurs Gio de traces dans le répertoire de construction.

```bash
set -euo pipefail
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=$(realpath ../ir68)
export IR68_JOBS=1
export GEOSRC="$IR68_KIT/geolith" BIOS_DIR="$IR68_KIT/bios"
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$IR68_KIT/tmp/pd-m31-bd29/pasmo/usr/bin:$PATH"
other=$(realpath ../..)
tools=$(realpath tools)
prev="$other/Publication-Citadel-25"
rom31="$other/Publication-Citadel-31"
log=$(mktemp)
python3 tools/light26.py bash tools/build.sh 32 | tee "$log"
build=$(sed -n 's/^Build directory: //p' "$log" | head -1)
test -s "$build/Citadel-32-IR68.neo"
python3 tools/light26.py bash tools/cross32.sh \
    "$other/Publication-Wolf3D-NeoGeo-P49/jeu" \
    "$other/Publication-Ion-Rift-08/ion-rift-neogeo"
python3 tools/light26.py bash tools/regression.sh "$build" "$prev/Citadel-Replay.zip" full
```

Sans les deux derniers arguments, `regression.sh` exécute seulement les tests
locaux de bibliothèques et de ressources. Utiliser un dossier de compilation
neuf pour chaque suite. Le mode complet exécute les parcours AES et MVS
puis compare la cadence, les empreintes RGB et les états de jeu.

## Contrôles supplémentaires

Après la suite complète, pour contrôler chaque fin de page, isoler les changements
de calcul de ceux des textures et reproduire les tableaux de validation, utiliser
la commande suivante. Elle compile une copie privée de Geo-Lith avec observateur.
Le script refuse les différences entre le rejeu normal et le rejeu instrumenté.
Les journaux intermédiaires sont volumineux et ces trois parcours sont facultatifs.

```bash
log31=$(mktemp)
IR68_REPO="$rom31/ir68-31.tar" python3 tools/light26.py bash tools/build.sh 31 | tee "$log31"
old=$(sed -n 's/^Build directory: //p' "$log31" | head -1)
python3 tools/light26.py bash tools/evidence32.sh "$build" "$old"
```

Pour la vidéo, utiliser une autre compilation neuve et FFmpeg avec libx264,
drawtext et la police DejaVu Sans Bold. La génération compare les poses et le
manifeste. Les octets de la compression peuvent varier suivant FFmpeg.

```bash
log=$(mktemp)
python3 tools/light26.py bash tools/build.sh 32 | tee "$log"
film=$(sed -n 's/^Build directory: //p' "$log" | head -1)
(cd "$film" && python3 "$tools/light26.py" bash "$tools/capture32.sh" \
    "$prev" "$rom31" "$film/comparison")
```

---

# Reproduire Citadel 31

[Tests](Tests-31.md) · [Guide Rust](IR68-31.md) · [Commandes](../Jouer.md)

Dans le kit Linux de l'atelier, utiliser le tag `C31-4a9aa45` du jeu et la
branche `citadel-31` du [bundle IR68](https://github.com/mindofillusion/citadel-neogeo/releases/download/C31-4a9aa45/IR68-31.bundle).
Le script de construction vérifie la révision du compilateur et les empreintes des
ressources et de la ROM. Pour la compilation seule, on peut aussi fournir le chemin
absolu de [ir68-31.tar](https://github.com/mindofillusion/citadel-neogeo/releases/download/C31-4a9aa45/ir68-31.tar)
dans `IR68_REPO`. Le bundle conserve les anciennes révisions utilisées par les
tests croisés. Prévoir ses propres BIOS pour les tests en émulation et le jeu de
commandes [Citadel-Replay.zip](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip)
pour les parcours. Vérifier les noms et empreintes de ce fichier dans le manifeste.

## ROM et tests

Depuis le dépôt Citadel, avec le dépôt IR68 à côté et les livraisons des autres
jeux sous `$other`, exécuter les commandes en série. Adapter les chemins à
l'atelier. Tous les exemples utilisent un seul processeur logique. Les tests de
campagne écrivent plusieurs Gio de traces dans le répertoire de construction.

```bash
set -euo pipefail
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=$(realpath ../ir68)
export IR68_JOBS=1
export GEOSRC="$IR68_KIT/geolith" BIOS_DIR="$IR68_KIT/bios"
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$IR68_KIT/tmp/pd-m31-bd29/pasmo/usr/bin:$PATH"
other=$(realpath ../..)
tools=$(realpath tools)
prev="$other/Publication-Citadel-25"
rom30="$other/Publication-Citadel-30"
log=$(mktemp)
python3 tools/light26.py bash tools/build.sh 31 | tee "$log"
build=$(sed -n 's/^Build directory: //p' "$log" | head -1)
test -s "$build/Citadel-31-IR68.neo"
python3 tools/light26.py bash tools/cross31.sh \
    "$other/Publication-Wolf3D-NeoGeo-P49/jeu" \
    "$other/Publication-Ion-Rift-08/ion-rift-neogeo"
python3 tools/light26.py bash tools/regression.sh "$build" "$prev/Citadel-Replay.zip" full
```

Sans les deux derniers arguments, `regression.sh` exécute seulement les tests
locaux de bibliothèques et de ressources. Utiliser un dossier de compilation
neuf pour chaque suite. Le mode complet exécute les parcours AES et MVS
puis compare la cadence, les empreintes RGB et les états de jeu.

## Contrôles supplémentaires

Après la suite complète, pour contrôler chaque fin de page, isoler les changements
de calcul de ceux des textures et reproduire les tableaux de validation, utiliser
la commande suivante. Elle compile une copie privée de Geo-Lith avec observateur.
Le script refuse les différences entre le rejeu normal et le rejeu instrumenté.
Les journaux intermédiaires sont volumineux et ces trois parcours sont facultatifs.

```bash
python3 tools/light26.py bash tools/evidence31.sh "$build" "$rom30/Citadel-30-IR68.neo"
```

Pour la vidéo, utiliser une autre compilation neuve et FFmpeg avec libx264,
drawtext et la police DejaVu Sans Bold. La génération compare les poses et le
manifeste. Les octets de la compression peuvent varier suivant FFmpeg.

```bash
log=$(mktemp)
python3 tools/light26.py bash tools/build.sh 31 | tee "$log"
film=$(sed -n 's/^Build directory: //p' "$log" | head -1)
(cd "$film" && python3 "$tools/light26.py" bash "$tools/capture31.sh" \
    "$prev" "$rom30" "$film/comparison")
```

---

# Reproduire Citadel 30

[Résultats](Tests-30.md) · [API](IR68-30.md)

Utiliser le kit Linux de l’atelier décrit ci-dessous. Sur GitHub, utiliser la révision C30-0e63579 du jeu. Récupérer [IR68-30.bundle](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/IR68-30.bundle) et lancer `git clone -b citadel-30 IR68-30.bundle ir68` à côté du dépôt du jeu. Seuls les dossiers citadel et ionrift8 du jeu sont placés sur le socle commun en 30. Le script préserve les reconstructions 18 à 29 avec leurs propres références.

Depuis le dépôt du jeu, exécuter les commandes en série. L’utilitaire light26.py s’applique aussi à la 30. Il fixe l’affinité à un seul processeur logique, réduit les priorités CPU et disque et limite les tâches de compilation.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=$(realpath ../ir68)
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$IR68_KIT/tmp/pd-m31-bd29/pasmo/usr/bin:$PATH"
lot=$(realpath ..)
other=$(realpath ../..)
tools=$(realpath tools)
python3 tools/light26.py bash tools/build.sh 30 | tee /tmp/build30.log
build=$(sed -n 's/^Build directory: //p' /tmp/build30.log | head -1)
test -s "$build/Citadel-30-IR68.neo"
python3 tools/light26.py bash tools/regression.sh "$build"
python3 tools/light26.py bash tools/cross30.sh \
    "$other/Publication-Wolf3D-NeoGeo-P49/jeu" \
    "$other/Publication-Ion-Rift-08/ion-rift-neogeo"
mkdir "$build/comparison"
(cd "$build" && python3 "$tools/light26.py" bash "$tools/capture30.sh" \
    "$other/Publication-Citadel-25" "$other/Publication-Citadel-29" "$build/comparison")
```

Pour la seule compilation, IR68_REPO accepte aussi le chemin absolu de [ir68-30.tar](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/ir68-30.tar). Les empreintes de l'archive et de la ROM sont contrôlées dans le script. Le TNR croisé nécessite l'historique Git et les deux projets de référence de l'atelier.

Le banc vidéo attend un dossier contenant [Citadel-Replay.zip](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip), un autre avec la ROM 29 et un dossier de sortie vide. Adapter les trois arguments de capture30.sh à l'installation. Utiliser ses propres BIOS AES et MVS. Garder les assertions Python actives. Les traces du film et du banc sont distinctes de la validation de campagne complète.

# Reproduire Citadel 29

[Résultats](Tests-29.md) · [API](IR68-29.md)

Utiliser le kit Linux de l’atelier décrit ci-dessous. Sur GitHub, utiliser la révision C29-a6a9507 du jeu. Récupérer [IR68-29.bundle](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/IR68-29.bundle) et lancer `git clone -b citadel-29 IR68-29.bundle ir68` à côté du dépôt du jeu. Seuls les dossiers citadel et ionrift8 du jeu sont placés sur le socle commun en 29. Le script préserve les reconstructions 18 à 28 avec leurs propres références.

Depuis le dépôt du jeu, exécuter les commandes en série. L’utilitaire light26.py s’applique aussi à la 29. Il fixe l’affinité à un seul processeur logique, réduit les priorités CPU et disque et limite les tâches de compilation.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=$(realpath ../ir68)
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$IR68_KIT/tmp/pd-m31-bd29/pasmo/usr/bin:$PATH"
lot=$(realpath ..)
other=$(realpath ../..)
tools=$(realpath tools)
python3 tools/light26.py bash tools/build.sh 29 | tee /tmp/build29.log
build=$(sed -n 's/^Build directory: //p' /tmp/build29.log | head -1)
test -s "$build/Citadel-29-IR68.neo"
python3 tools/light26.py bash tools/regression.sh "$build"
python3 tools/light26.py bash tools/cross29.sh \
    "$other/Publication-Wolf3D-NeoGeo-P49/jeu" \
    "$other/Publication-Ion-Rift-08/ion-rift-neogeo"
mkdir "$build/comparison"
(cd "$build" && python3 "$tools/light26.py" bash "$tools/capture29.sh" \
    "$other/Publication-Citadel-25" "$other/Publication-Citadel-28" "$build/comparison")
```

Pour la seule compilation, IR68_REPO accepte aussi le chemin absolu de [ir68-29.tar](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/ir68-29.tar). Les empreintes de l'archive et de la ROM sont contrôlées dans le script. Le TNR croisé nécessite l'historique Git et les deux projets de référence de l'atelier.

Le banc vidéo attend un dossier contenant [Citadel-Replay.zip](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip), un autre avec la ROM 28 et un dossier de sortie vide. Adapter les trois arguments de capture29.sh à l'installation. Utiliser ses propres BIOS AES et MVS. Garder les assertions Python actives. Les traces du film et du banc sont distinctes de la validation de campagne complète.

# Reproduire Citadel 28

[Résultats](Tests-28.md) · [API](IR68-28.md)

Utiliser le kit Linux de l’atelier décrit ci-dessous. Cloner les deux bundles sur la branche citadel-28 si les dépôts sont absents. Seuls les dossiers citadel et ionrift8 du jeu sont placés sur le socle commun en 28. Le script préserve les reconstructions 18 à 27 avec leurs propres références.

Depuis le dépôt du jeu, exécuter les commandes en série. L’utilitaire light26.py s’applique aussi à la 28. Il fixe l’affinité à un seul processeur logique, réduit les priorités CPU et disque et limite les tâches de compilation.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=$(realpath ../ir68)
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$IR68_KIT/tmp/pd-m31-bd29/pasmo/usr/bin:$PATH"
lot=$(realpath ..)
other=$(realpath ../..)
tools=$(realpath tools)
python3 tools/light26.py bash tools/build.sh 28 | tee /tmp/build28.log
build=$(sed -n 's/^Build directory: //p' /tmp/build28.log | head -1)
test -s "$build/Citadel-28-IR68.neo"
python3 tools/light26.py bash tools/regression.sh "$build"
python3 tools/light26.py bash tools/cross28.sh \
    "$other/Publication-Wolf3D-NeoGeo-P49/jeu" \
    "$other/Publication-Ion-Rift-08/ion-rift-neogeo"
mkdir "$build/comparison"
(cd "$build" && python3 "$tools/light26.py" bash "$tools/capture28.sh" \
    "$other/Publication-Citadel-25" "$other/Publication-Citadel-27" "$build/comparison")
```

Pour compiler à partir du seul instantané IR68, affecter le chemin absolu de ir68-28.tar à IR68_REPO. Le test croisé demande le dépôt complet et son historique. Le banc vidéo utilise les BIOS de l'atelier, Citadel-Replay.zip de la livraison 25 et la ROM 27 vérifiée. Il rejoue les parcours et compare le résultat aux CSV de validation. Laisser les optimisations de Python désactivées pour conserver les assertions. Les outils de campagne complète restent disponibles séparément.

# Reproduire Citadel 27

[Résultats](Tests-27.md) · [API](IR68-27.md)

Utiliser le kit Linux de l’atelier décrit ci-dessous. Cloner les deux bundles sur la branche citadel-27 si les dépôts sont absents. Seuls les dossiers citadel et ionrift8 du jeu sont placés sur le socle commun en 27. Le script préserve les reconstructions 18 à 26 avec leurs propres références.

Depuis le dépôt du jeu, exécuter les commandes en série. L’utilitaire light26.py s’applique aussi à la 27. Il fixe l’affinité à un seul processeur logique, réduit les priorités CPU et disque et limite les tâches de compilation.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=$(realpath ../ir68)
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$IR68_KIT/tmp/pd-m31-bd29/pasmo/usr/bin:$PATH"
lot=$(realpath ..)
other=$(realpath ../..)
tools=$(realpath tools)
python3 tools/light26.py bash tools/build.sh 27 | tee /tmp/build27.log
build=$(sed -n 's/^Build directory: //p' /tmp/build27.log | head -1)
test -s "$build/Citadel-27-IR68.neo"
python3 tools/light26.py bash tools/regression.sh "$build"
python3 tools/light26.py bash tools/cross27.sh \
    "$other/Publication-Wolf3D-NeoGeo-P49/jeu" \
    "$other/Publication-Ion-Rift-08/ion-rift-neogeo"
mkdir "$build/comparison"
(cd "$build" && python3 "$tools/light26.py" bash "$tools/capture27.sh" \
    "$other/Publication-Citadel-25" "$other/Publication-Citadel-26" "$build/comparison")
```

Le tar ir68-27.tar peut servir de variable IR68_REPO pour la compilation seule. La comparaison croisée exige l’historique Git. Le dernier script utilise les BIOS de l’atelier, le rejeu privé et les traces vérifiées par empreinte de la 25, dont la ROM est identique à la 26. Il compare les parcours AES, puis contrôle la VRAM et le film. Les tests de campagne longue restent séparés. Une reconstruction et un dossier vierge sont nécessaires avant chaque rejeu.

# Citadel 26 · Reproduire la livraison

[Résultats et limites](Tests-26.md) · [Guide Rust](IR68-26.md)

## Compilation

Utiliser le kit Rust 68000 Linux de l’atelier avec VASM, les binutils m68k, Python 3, NumPy et llvmlite. Pour la vidéo et les tests en émulation il faut aussi Geo-Lith, ses BIOS locaux, FFmpeg et DejaVu Sans. Les anciennes copies des dossiers ir68_codegen et ir68_fps du jeu restent uniquement pour les versions antérieures. Le chemin de la 26 ne copie que citadel et ionrift8. La compilation a aussi été vérifiée depuis un répertoire contenant seulement ces deux sous-dossiers de port.

Depuis le dépôt du jeu, définir le répertoire de livraison puis utiliser la copie IR68 fournie. Le fichier tar peut remplacer le chemin Git pour la compilation. Le script contrôle le commit ou l’empreinte de l’archive. Le répertoire de construction est neuf à chaque appel.

```bash
export IR68_KIT=/srv/ir68/atelier
lot=$(realpath ..)
export IR68_REPO="$lot/ir68"
export T25="$(realpath "$lot/../Publication-Citadel-25")"
export PATH="$IR68_KIT/tmp/ir68-as/usr/bin:$PATH"
python3 tools/light26.py bash tools/build.sh 26
```

La commande affiche « Build directory ». Reporter ce chemin dans la variable build ci-dessous. Le script refuse tout changement du bilan par matériau ou de l’empreinte de la ROM. Pour une nouvelle version, auditer les changements avant d’actualiser les références. Ne pas neutraliser les contrôles pour faire passer une nouvelle empreinte.

## Contrôle à faible charge

```bash
build=/chemin/citadel-26.XXXXXXXX
tools=$(realpath tools)
python3 tools/light26.py bash tools/regression.sh "$build"
python3 tools/light26.py bash tools/recheck26.sh "$build" "$T25"
```

Le premier appel vérifie les tuiles, les silhouettes, le code produit, les bibliothèques et la VRAM. Le second contrôle le ZIP des traces de la 25, les deux ROM et la copie du programme dans le banc avant toute réutilisation des mesures. Une ROM différente impose une nouvelle campagne. Le script historique complet reste accessible dans un autre dossier de construction neuf avec `bash tools/regression.sh "$build" "$T25/Citadel-Replay.zip" full`. Il sollicite davantage le poste.

## Film et deuxième BIOS

```bash
out=$(mktemp -d)
(cd "$T25" && grep '  Citadel-Replay.zip$' SHA256SUMS.txt | sha256sum -c -)
unzip -q "$T25/Citadel-Replay.zip" -d "$build/tmp/ir68_fps"
(
  cd "$build"
  python3 "$tools/light26.py" bash "$tools/capture26.sh" "$T25/Citadel-25-IR68.neo" "$out"
  python3 "$tools/light26.py" bash "$tools/mvs26.sh"
  python3 "$tools/light26.py" bash "$tools/mvs25-control.sh"
)
```

Les quatre lancements sont indépendants. Avant l’encodage, le comparateur exige les mêmes images, la même cadence et le même son entre les deux relectures AES. Les commandes MVS comparent les deux BIOS pour les images, puis les deux versions MVS pour le son. Chaque enregistrement exige un dossier cible neuf.

## TNR entre projets

Le dossier IR68 doit inclure son historique Git. Installer Pasmo dans le PATH et utiliser les chemins du jeu Wolf3D P49 et d’Ion Rift 08. Les données de campagne de Wolf3D sont inutiles pour cette comparaison du moteur.

```bash
base=$(dirname "$lot")
python3 tools/light26.py bash tools/cross26.sh \
  "$base/Publication-Wolf3D-NeoGeo-P49/jeu" \
  "$base/Publication-Ion-Rift-08/ion-rift-neogeo"
```

Le script fabrique des copies de travail, reconstruit les métadonnées Rust du profil Wolf3D et compare chaque fichier avec son témoin. Il ne modifie aucun des jeux installés. Pour la comparaison des profils, utiliser le dépôt Git IR68 dans IR68_REPO, rustc hôte dans le PATH, puis `python3 tools/check_profiles25.py /chemin/vers/jeu` pour chaque version P48 et P49. Le script historique lit désormais le profil du dépôt partagé si celui-ci est indiqué.

# Citadel 25 · Compilation et tests

[Résultats](Tests-25.md) · [API Rust et format de l’atlas](../port/ir68_fps/SCENE25.md)

Le dépôt fournit la surcouche complète pour le sous-arbre `neogeo` archivé à la révision 3e0e78d de P48. Le correctif séparé s’applique à la racine du dépôt IR68 de cette révision. Pour la compilation du jeu, partir de l’archive intacte. Utiliser un répertoire temporaire Linux avec au moins 20 Gio libres pour les contrôles complets, le kit de compilation, Geo-Lith et les BIOS personnels de l’atelier. Chaque compilation affiche sa racine temporaire. Adapter les trois chemins de sortie avant de lancer les tests.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=/chemin/ir68-3e0e78d.tar
bash tools/build.sh 23
bash tools/build.sh 24
bash tools/build.sh 25
build=/chemin/citadel-25.XXXXXXXX
rom23=/chemin/citadel-23.XXXXXXXX/Citadel-23-IR68.neo
rom24=/chemin/citadel-24.XXXXXXXX/Citadel-24-IR68.neo
bash tools/regression.sh "$build" /chemin/Citadel-Replay.zip full
bash tools/generic_ends.sh "$build" > generique.sha256
python3 -B tools/check_generic25.py "$build/tmp/ir68_fps" generique.csv
mkdir -p captures
tools=$(realpath tools)
out=$(realpath captures)
(cd "$build" && bash "$tools/capture25.sh" "$rom23" "$rom24" "$out")
```

La commande de capture contrôle les trois empreintes, rejoue les commandes sur le même BIOS et compare la VRAM, les poses de l’adversaire et les couleurs avant montage. Elle exige FFmpeg avec libx264, AAC et drawtext, DejaVu Sans et un dossier neuf. Le fichier CSV associe chaque image aux trois rafraîchissements et pas de simulation.

Pour vérifier les traces décompressées sans nouvelle émulation, exécuter `python3 -B tools/qualify25.py /chemin/traces` et `python3 -B tools/check_generic25.py /chemin/traces generique.csv`. Le test facultatif `python3 -B tools/check_profiles25.py /chemin/Wolf3D/jeu` utilise le générateur local de profils et rustc hôte. Il ne demande ni image du jeu ni ROM.

## Citadel 24 · Compilation et tests

[Passage du niveau 17](Tests-24.md) · [API du moteur](../port/ir68_fps/SCENE24.md)

Utiliser le kit Linux installé et le sous-arbre `neogeo` archivé de P48, sans lui appliquer préalablement le correctif. Le dépôt du jeu contient la surcouche requise. Chaque compilation affiche sa racine temporaire. Réserver plusieurs dizaines de Gio pour les tests. Les ROM et le rejeu sont vérifiés par empreinte. Les BIOS AES et MVS de l’atelier sont nécessaires à l’émulation.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=/chemin/ir68-3e0e78d.tar
bash tools/build.sh 23
bash tools/build.sh 24
build=/chemin/citadel-24.XXXXXXXX
bash tools/regression.sh "$build" /chemin/Citadel-Replay.zip full
bash tools/generic_ends.sh "$build" > generique.sha256
python3 -B tools/check_generic24.py "$build/tmp/ir68_fps" generique.csv
mkdir -p captures
tools=$(realpath tools)
out=$(realpath captures)
(cd "$build" && bash "$tools/capture24.sh" /chemin/Citadel-23-IR68.neo "$out")
```

La commande de capture s’exécute dans la racine temporaire du jeu. Utiliser un dossier de sortie neuf. Le script contrôle les deux versions de la cartouche, l’état des bandes et les tuiles dans la VRAM émulée. FFmpeg nécessite libx264, AAC et drawtext avec DejaVu Sans. Les paramètres du rejeu fixent le niveau et les commandes. La ROM fonctionne sans les enregistrements.

Le test de géométrie s’appuie sur les sources du cœur Geo-Lith du kit, GCC et les fichiers intermédiaires de `lab/work/audio29/build`. Il compile une copie privée et compare les données au passage en phase 2, puis vérifie aussi les échantillons des retours verticaux. Le cœur habituel continue de servir pour les campagnes et la vidéo. Les relevés condensés de campagne se vérifient avec `python3 -B tools/qualify24.py /chemin/traces`.

## Historique de la 23


[Architecture](Moteur-23.md) · [Contrats IR68](../port/ir68_fps/SCENE23.md) · [Bilan](Tests-23.md)

Avec les prérequis Linux et les BIOS personnels décrits plus bas, indiquer l’archive vérifiée de P48 ou le dépôt à la révision `3e0e78d5a3563fae05b59db1b59747dff1e58b01`. Le script applique la surcouche du projet dans un nouveau répertoire. Ne pas préappliquer le correctif autonome à cette base. La première ligne affiche la racine temporaire à réutiliser.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=/chemin/ir68-3e0e78d.tar
bash tools/build.sh 23
build=/chemin/citadel-23.XXXXXXXX
bash tools/regression.sh "$build" /chemin/Citadel-Replay.zip full
bash tools/compare_level.sh "$build"
bash tools/generic_ends.sh "$build" > generique.sha256
python3 -B tools/check_generic_ends.py "$build/tmp/ir68_fps" generique.csv
mkdir -p captures
bash tools/compare_video.sh "$build" /chemin/Citadel-22-IR68.neo captures
```

Lancer les mesures dans une racine neuve avec plusieurs dizaines de Gio disponibles. Le test ordinaire sans `full` s’arrête après les parcours courts, les entraînements et les reprises. Avec `full`, la qualification vérifie en plus les campagnes AES et MVS, les empreintes des poses et des pixels, les résultats et le débit par niveau. Les 21 tests génériques utilisent les codes de reprise communs. La capture exige FFmpeg avec libass, libx264 et AAC, NumPy et la police DejaVu Sans. Les outils de mesure tournent sur le PC.

Pour analyser les traces décompressées, exécuter `python3 -B tools/qualify23.py /chemin/traces`. Les fichiers condensés sont destinés à la qualification et à la cadence. Le contrôle intégral des grilles et les contrôles sonores demandent une nouvelle exécution en émulation.

## Historique de la 22

Les instructions ci-dessous documentent les révisions antérieures. Pour leur montage 21–22, utiliser les scripts de la révision 22. Le dossier `reference/22` préserve les fichiers remplacés.


La [documentation du moteur](Moteur-22.md) détaille les interfaces Rust. Les exécutables de production ne dépendent ni des entrées enregistrées ni de la vidéo.

## Construire la ROM 22

Utiliser le kit Linux x86-64 décrit dans les prérequis plus bas. Désigner comme `IR68_REPO` soit le dépôt IR68 à la révision `50455cbe94fa46542c88838ec4ae47b7ed9fb3fc`, soit le fichier `ir68-50455cb.tar` livré à côté de la ROM. Cette archive contient le sous-arbre `neogeo` exporté de P47 et vérifié fichier par fichier. Le script contrôle son SHA-256 avant extraction. Les sources Citadel apportent les extensions locales par-dessus cette base.

```bash
export IR68_KIT=/srv/ir68/atelier
export IR68_REPO=/chemin/ir68-50455cb.tar
bash tools/build.sh 22
```

Le chemin du répertoire temporaire apparaît en première ligne. Le manifeste contrôle les ressources, puis la cartouche. La reconstruction des versions 18 à 21 requiert le dépôt historique `73d962b` et un argument de version explicite.

## Contrôler et reproduire les captures

Remplacer les chemins d’exemple. Utiliser un répertoire de compilation neuf, les BIOS locaux et le fichier de commandes de la livraison. Le test complet vérifie également les empreintes des poses de la 21 et les nouvelles références visuelles de la 22. Il conserve les répétitions d’écran pour mesurer le débit. Les tests de capture demandent plusieurs Gio libres.

```bash
build=/chemin/citadel-22.XXXXXXXX
bash tools/regression.sh "$build" /chemin/Citadel-Replay.zip full
bash tools/compare_level.sh "$build"
bash tools/generic_ends.sh "$build" > generique.sha256
python3 -B tools/check_generic_ends.py "$build/tmp/ir68_fps" generique.csv
mkdir -p captures
bash tools/compare_video.sh "$build" /chemin/Citadel-21-IR68.neo captures
```

Le contrôle générique démarre chaque niveau depuis son code de reprise et utilise le même enregistrement des commandes. Il compare séparément la suite complète des vues modifiées, et l’écran de sortie au 25ᵉ rappel après la fin du niveau. Le script de comparaison vidéo inclut le contrôle de croissance des trois colonnes. Pour l’affichage de la cadence, lancer aussi `python3 -B tools/report22.py` afin de reconstruire les tableaux de synthèse.

Pour isoler la vérification des tuiles avec une ancienne construction, exécuter `python3 tools/check_billboards.py "$build/tmp/ir68_fps" "$build21/tmp/ir68_fps"`. Cette comparaison contrôle aussi les marges transparentes supprimées. Les scripts de vidéo emploient FFmpeg avec libass, libx264 et DejaVu Sans. Les mesures de la coulée viennent des sorties RVB brutes. Le montage montre deux passages à la fréquence réelle des rafraîchissements émulés. Il ne contient pas de son.

`tools/dashboard22.py` accepte les cinq répertoires `fullaes` des constructions 18 à 22, dans cet ordre, puis le nom du fichier HTML. Les outils de qualification 20 et 21 restent indépendants et exigent l’identité des rendus de ces versions.

---

# Citadel 21 · Compilation et tests

Les BIOS et la chaîne croisée restent externes. Le code de la 21 est fourni sous forme de modules pour la révision épinglée d’IR68. Le [guide de la grille](Grille-21.md) décrit leur intégration et les tests du compilateur.

## Reproduire la version 21

Une fois les variables `IR68_REPO` et `IR68_KIT` définies comme indiqué ci-dessous, lancer depuis la racine du dépôt.

```bash
bash tools/build.sh 21
```

Le script extrait la révision publique, copie les modules de la livraison puis vérifie la ROM par SHA-256. Les arguments 18, 19 et 20 restaurent les anciens parcours et la cadence de chaque version. Les quatre ROM sont contrôlées par le [manifeste](../SHA256SUMS.txt). La variable facultative `CITADEL_BUILD_ROOT` désigne un répertoire existant où créer la construction temporaire. Par défaut, le script utilise `/tmp`.

Le mode `full` de la [suite de tests](#tests) emploie les mêmes commandes de jeu pour les deux BIOS. Pour la 21, il exige les images et les poses de la 20, puis vérifie les seuils de la 18 initiale et recompilée. Les rapports du [comparateur](../tools/qualify.py) utilisent les fractions exactes. Conserver les fichiers CSV complets des campagnes pour les contrôles ci-dessous. Le nom `$build` indique le dossier imprimé au début de la construction.

```bash
python3 tools/test_qualify.py
python3 tools/qualify.py "$build/tmp/ir68_fps" --version 21 --require-18 --require-rebuilt-18
python3 tools/report.py
```

Pour la vidéo et le graphique, fournir des chemins absolus. Créer le répertoire de sortie au préalable. FFmpeg avec libass, libx264 et DejaVu Sans est nécessaire pour la vidéo. Utiliser une construction de la 21 avec les commandes de rejeu installées par la suite de tests. Chacun des quatre dossiers AES contient le fichier `display.frames.csv`.

```bash
bash tools/compare_video.sh "$build" "$rom20" "$dest"
python3 tools/dashboard.py "$aes18" "$aes19" "$aes20" "$aes21" "$dest/Cadence-18-21.html"
```

## Environnement de compilation

Les ROM sont prêtes à jouer. Pour recompiler sous Linux x86-64, utiliser la révision publique [IR68 73d962b](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad) et un atelier IR68 installé. Le dépôt seul ne contient pas la chaîne croisée.

The playable files require no compiler. Rebuilding requires the pinned IR68 checkout and a working Linux IR68 toolchain. The build uses the 69 supplied inputs in `assets`. No ADF or BIOS is needed to compile.

## Prérequis / Requirements

* Bash, Git, GNU coreutils, tar, unzip, Python 3, NumPy, Pillow and llvmlite. The validated environment used Rust 1.85.1, LLVM 19 and llvmlite 0.44.
* The IR68 installation must provide its Rust sysroot, m68k core and compiler builtins, VASM, GNU m68k binutils, emulated CPU objects and headers. See the [preflight list](../tools/build.sh).
* Emulator-based tests additionally require the instrumented Geo-Lith runner in `lab/work/audio29`, its support modules in `nas24` and `nas25`, and personal BIOS files `aes.zip` and `neogeo.zip`. These dependencies are external.

## Compilation

Depuis la racine du dépôt, adapter les chemins. From the repository root, set your installation paths.

```bash
git clone https://github.com/mindofillusion/ir68.git ../ir68-citadel
export IR68_REPO="$(realpath ../ir68-citadel)"
git -C "$IR68_REPO" checkout --detach 73d962b97e67491394afe46ae8df6d2de7923fad
export IR68_KIT=/path/to/installed/ir68
bash tools/build.sh 21
```

Chaque invocation crée un répertoire neuf. Le script extrait les sources de la révision indiquée, ajoute les fichiers de ce dépôt, compile, contrôle les accès vidéo et vérifie le SHA-256 de la ROM. Pour la 18 il applique en plus les sources de [reference/18](../reference/18). Les sources de la 20 sont restaurées depuis [reference/20](../reference/20) pour les fonctions qui ont changé en 21. Le contrôle final attend les sources de la livraison. Une modification volontaire du jeu peut produire une autre empreinte.

Each build prints its own **Build directory** and ROM path. The final checksum enforces a byte-for-byte match with this release. Your development edits may intentionally fail that last check.

## Tests

Choisir **une** commande par répertoire de compilation neuf. Use one command per fresh build directory. Download [Citadel-Replay.zip](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip) for the emulator runs. Allow several GB of temporary space for frame captures and logs.

```bash
export BIOS_DIR=/path/to/bios
build=/tmp/replace-with-the-printed-directory
bash tools/regression.sh "$build"
# Or run tests, inputs, rendering, weapons, codes, training and map links
bash tools/regression.sh "$build" /path/to/Citadel-Replay.zip
# Or include all of the above plus both full campaigns
bash tools/regression.sh "$build" /path/to/Citadel-Replay.zip full
```

Les traces restent dans `$build/tmp/ir68_fps`. Pour comparer deux campagnes intégrales, utiliser le script depuis la racine du second répertoire de compilation.

```bash
python3 port/citadel/chain_check.py --sampled /path/to/first/tmp/ir68_fps/fullaes tmp/ir68_fps/fullaes 21
```

[Bilan 21](Tests-21.md) · [Bilan 20](Tests-20.md) · [Bilans 18 et 19](Tests.md) · [Guide du moteur](Grille-21.md)
