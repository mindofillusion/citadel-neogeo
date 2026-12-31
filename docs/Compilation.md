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
