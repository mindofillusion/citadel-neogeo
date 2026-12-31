# Citadel 20 · Local build

**[Résultats de la 20](docs/Tests-20.md)** · [Rendu et cadence](docs/Rendu.md) · [Compiler et vérifier](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

La version 20 reprend les images de Citadel 19. Elle prépare les coordonnées des textures à la compilation, réutilise les attributs des tuiles dans chaque page de mémoire vidéo et ajuste l’attente entre deux vues. Le banc de test compare les images avant compression, en supprimant uniquement les répétitions immédiates. Les liens de téléchargement de la section suivante concernent les versions publiques 18 et 19.

**English.** This local build keeps the 19 renderer's image sequence. Run `bash tools/build.sh 20` with the installed IR68 toolchain. The download links below refer to the public 18 and 19 releases.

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
