# Citadel 20 · Compilation et tests

La [procédure de construction](#environnement-de-compilation) utilise le même kit Linux que les versions 18 et 19. Le dépôt fournit les données de travail nécessaires au jeu. Les BIOS et la chaîne croisée restent externes.

## Reproduire la version 20

Une fois les variables `IR68_REPO` et `IR68_KIT` définies comme indiqué ci-dessous, lancer depuis la racine du dépôt.

```bash
bash tools/build.sh 20
```

Le script extrait la révision publique épinglée, copie les modules de la livraison puis vérifie la ROM par SHA-256. Utiliser 18 ou 19 à la place de 20 pour restaurer le code du jeu et le transfert de murs propres à ces versions. Les trois numéros de version ont été recompilés et vérifiés. Les sources et les contrôles supplémentaires restent locaux à cette distribution.

Les [données de rejeu de la 19](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip) servent aux trois versions. Avec l’option `full`, la 20 compare également les deux traces AES/MVS et les empreintes des 21 séquences de la 19. L’outil [qualify.py](../tools/qualify.py) signale séparément l’objectif historique de la 18. Pour le rendre bloquant, relancer le contrôle dans ce mode.

```bash
python3 tools/qualify.py "$build/tmp/ir68_fps" --require-18
```

Pour reconstruire le rapport interactif, utiliser les dossiers des campagnes AES enregistrées. Chaque dossier doit contenir `display.frames.csv`.

```bash
python3 tools/dashboard.py "$aes18" "$aes19" "$aes20" Cadence.html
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
bash tools/build.sh 19
bash tools/build.sh 18
```

Chaque invocation crée un répertoire neuf sous `/tmp`. Le script extrait les sources de la révision indiquée, ajoute les fichiers de ce dépôt, compile, contrôle les accès vidéo et vérifie le SHA-256 de la ROM. Pour la 18 il applique en plus les sources de [reference/18](../reference/18). Les deux versions utilisent les correctifs locaux du générateur. Le contrôle final attend les sources de la livraison. Une modification volontaire du jeu peut produire une autre empreinte.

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

[Résultats de référence / Reference results](Tests.md) · [Guide du moteur](Rendu.md)
