# Citadel 32 · Neo Geo AES / MVS

**[Download the ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C32-747afa7/Citadel-32-IR68.neo)** · [31 vs 32 video](https://github.com/mindofillusion/citadel-neogeo/releases/download/C32-747afa7/Citadel-31-32.mp4) · [Controls](Playing.md) · [Français](README.md)

An independent Rust and IR68 conversion of *Cytadela / Citadel*, developed by Virtual Design for Commodore Amiga in 1995 and published by Arrakis Software and Black Legend. [Original credits and license](NOTICE.md).

Close, angled walls show less vertical striping. See the purple wall at 16 seconds in the video. IR68 uses 3.22% fewer cycles on average for a full wall pass across 25,728 views. The 21-level Geo-Lith replay still averages 23.33 fps at 12 MHz on AES and MVS. Both versions have 113 moving windows below 20 fps, with a low of 18.74 fps. Physical hardware remains untested.

![Citadel 31 / Citadel 32](docs/images/citadel32.png)

[TNR](docs/Tests-32.md) · [API Rust](docs/IR68-32.md) · [Compilation](docs/Compilation.md)

---

# Citadel 31 · Neo Geo AES / MVS

**[Download the ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C31-4a9aa45/Citadel-31-IR68.neo)** · [30 vs 31 video](https://github.com/mindofillusion/citadel-neogeo/releases/download/C31-4a9aa45/Citadel-30-31.mp4) · [Controls](Playing.md) · [Français](README.md)

An independent Rust and IR68 conversion of *Cytadela / Citadel*, developed by Virtual Design for Commodore Amiga in 1995 and published by Arrakis Software and Black Legend. [Original credits and license](NOTICE.md).

Close walls show less vertical striping when viewed head-on. In the level 9 corridor, 100 steps take 4.33 s instead of 4.73 s. The 21-level replay averages 23.33 fps on emulated AES and MVS at 12 MHz. Moving windows below 20 fps fell from 296 to 113. The lowest moving window reached 18.74 fps. Physical hardware remains untested.

![Citadel 30 / Citadel 31](docs/images/citadel31.png)

[TNR](docs/Tests-31.md) · [API Rust](docs/IR68-31.md) · [Compilation](docs/Compilation.md)

---

# Citadel 30 · Neo Geo AES / MVS

**[Download the ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/Citadel-30-IR68.neo)** · [29 vs 30 video](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/Citadel-29-30.mp4) · [Controls](Playing.md) · [Français](README.md)

An independent Rust and IR68 conversion of *Cytadela / Citadel*, developed by Virtual Design for Commodore Amiga in 1995 and published by Arrakis Software and Black Legend. [Original credits and license](NOTICE.md).

The foreground pipe now measures 112 × 224 pixels. This build expands the close wall atlas and gathers map objects separately from projectiles. On emulated AES at 12 MHz, moving windows under 20 fps fell from 211 to 150 on level 9 and from 22 to 2 on level 17. The minimum remained 19.73 fps. Full campaign and physical hardware testing remain outstanding.

![Citadel 29 / Citadel 30](docs/images/citadel30.png)

[TNR](docs/Tests-30.md) · [API Rust](docs/IR68-30.md) · [Compilation](docs/Compilation.md)

---

# Citadel 29 · Neo Geo AES / MVS

**[Download the ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/Citadel-29-IR68.neo)** · [28 vs 29 video](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/Citadel-28-29.mp4) · [Controls](Playing.md) · [Français](README.md)

An independent Rust and IR68 conversion of *Cytadela / Citadel*, developed by Virtual Design for Commodore Amiga in 1995 and published by Arrakis Software and Black Legend. [Original credits and license](NOTICE.md).

Version 29 improves foreground scaling, selected close wall details and sprite transfers. Geo-Lith AES at 12 MHz averaged 23.01 fps in level 9 and 23.60 fps in level 17. Brief dips remain. This release was tested on those two routes. Full campaign and physical hardware testing remain outstanding.

![Citadel 28 / Citadel 29](docs/images/citadel29.png)

[TNR](docs/Tests-29.md) · [API Rust](docs/IR68-29.md) · [Compilation](docs/Compilation.md)

---

# Citadel 28 · Neo Geo AES and MVS

This build reserves one foreground strip, adds selected close wall details and shares the starting cell mark across rays. [Results and limitations](docs/Tests-28.md) · [IR68 API](docs/IR68-28.md) · [Build guide](docs/Compilation.md)

![Level 17, builds 27 and 28](docs/images/citadel28.png)

# Citadel 27 · Neo Geo AES and MVS

Adaptive guard strips, compact wall textures and verified grid traversal. [Results and limitations](docs/Tests-27.md) · [IR68 API](docs/IR68-27.md) · [Build guide](docs/Compilation.md)

![Level 17, same camera pose in builds 26 and 27](docs/images/citadel27.png)

# Citadel 25 · Neo Geo AES and MVS

Oblique walls can now use both neighbouring texture columns. Close walls retain the centered zoom from version 24. [Measurements and limitations in French](docs/Tests-25.md) · [Rust API](port/ir68_fps/SCENE25.md) · [Build guide](docs/Compilation.md)

![Citadel 23, 24 and 25 at the same camera position in level 17](docs/images/panneau-25.png)

## Citadel 24 · Neo Geo AES and MVS

This local build changes close wall projection, actor scaling and the allocation of sprite strips during combat. [Test results and limitations in French](docs/Tests-24.md) · [Rust API](port/ir68_fps/SCENE24.md) · [Build guide](docs/Compilation.md)

![Citadel 23 on the left and Citadel 24 on the right, same simulation step](docs/images/approche-24.png)

## Citadel 23 · Neo Geo AES and MVS

[Validation](docs/Tests-23.md) · [Rust rendering guide](docs/Moteur-23.md) · [Rebuild](docs/Compilation.md) · [Controls](Playing.md) · [Credits](NOTICE.md)

Citadel 23 moves camera passes, openings, sprite rendering and the FIX layer into IR68. Citadel 22 is on the left and 23 on the right. Both ROMs run at 12 MHz in Geo-Lith.

![Citadel 22 / 23](docs/images/approche-23.png)

## Citadel 22

[Validation](docs/Tests-22.md) · [Rust rendering guide](docs/Moteur-22.md) · [Rebuild](docs/Compilation.md) · [Controls](Playing.md) · [Credits](NOTICE.md)

This local build uses the scene modules from IR68 P47. It keeps the original gameplay and projects five kinds of tall scenery at sizes up to 352 pixels. The comparison shows the same step on level 17 in Citadel 21 on the left and 22 on the right.

![Level 17 approach](docs/images/approche-22.png)

## Earlier versions

# Citadel 21 · Neo Geo AES and MVS

[Results](docs/Tests-21.md) · [Rust integration](docs/Grille-21.md) · [Build guide](docs/Compilation.md) · [Controls](Jouer.md) · [Credits](NOTICE.md)

This local build keeps the textures from Citadel 20. IR68 precomputes the two face addresses for each ray and skips the metadata mask on empty cells. The game balances frame presentations across vertical blanks. Run `bash tools/build.sh 21` with the installed kit. Public links below still refer to 18 and 19.

[Citadel 20 tests](docs/Tests-20.md) · [UV5 and wall rendering](docs/Rendu.md)

---

# Citadel for Neo Geo · 19

[Français](README.md) · **English** · [Player guide](Playing.md) · [Building](docs/Compilation.md) · [Test results](docs/Tests.md)

**[Citadel 19 · experimental renderer](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-19-IR68.neo)** · **[Citadel 18 · smoother pacing](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-18-IR68.neo)** · [Comparison video](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-18-19.mp4) · [SHA-256](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/SHA256SUMS.txt)

An unofficial **Neo Geo AES and MVS** conversion of *Cytadela / Citadel*, the [1995 Amiga first-person shooter by Virtual Design](https://www.citadel-universe.com/versions.html), written in Rust and compiled with IR68. Search for six bomb parts across 21 campaign maps. Five training maps are also included.

![Through the doorway](docs/images/c19537.png) ![Turning in the corridor](docs/images/c19660.png)

## Which build should I play?

* **19** ties floor and ceiling textures to the player's position and 256 headings. It shares identical wall tiles to make room for the new surfaces. Average rate across the campaign was **23.30 visual changes/s**. Brief dips are more frequent, particularly on level 17.
* **18** uses simpler surfaces with more consistent pacing. Rebuilt on the same toolchain, it averaged **23.33 visual changes/s** and matched the original 18 release across all 211,652 image changes.

Both runs used Geo-Lith at 12 MHz in AES and MVS mode. Physical hardware remains untested. AI, scripts, combat and storytelling are partial adaptations. The builds include sound effects and omit the original music.

## Quick start

Load a `.neo` file with your own BIOS. Select a map and press **A** or **Start**. **A** fires, **B** interacts, **C** plus left or right strafes, **D** switches weapons and **Start** opens the map. See the [player guide](Playing.md) for campaign codes and combat options.

[Rendering notes in French](docs/Rendu-19.md) · [Regression inputs](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip)

## Citadel / Cytadela · Commodore Amiga, 1995

[Virtual Design](https://www.citadel-universe.com/versions.html) · [Générique Amiga / Amiga credits](https://www.mobygames.com/game/13331/citadel/credits/amiga/) · [Sources Amiga / Amiga source](https://github.com/pawelmat/Amiga-Citadel)

| Rôle / Role | Équipe d’origine / Original team |
|---|---|
| Programmation / Programming | Paweł Matusz |
| Graphismes / Graphics | Artur Bardowski, Radosław « Radek » Czeczotka |
| Animation | Artur Bardowski |
| Musique originale et effets / Original music and effects | Artur Opala |
| Voix et bruitages / Voices and sound effects | Paweł Matusz, Zbigniew Matusz |
| Niveaux / Levels | Paweł Matusz, Artur Bardowski, Jakub Bardowski, R. Gancarz, M. Gancarz, Jan Różycki, Artur Opala, Marcin Stangel |
| Édition / Publishing | Arrakis Software (*Cytadela*, PL), Black Legend (*Citadel*, UK, DE) |

Neo Geo · [mindofillusion](https://github.com/mindofillusion) · [IR68](https://github.com/mindofillusion/ir68) · [Licence et provenance / License and provenance](NOTICE.md)
