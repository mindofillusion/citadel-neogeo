# Citadel · Credits and distribution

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

The original game, maps, graphics and sounds are by Virtual Design and their contributors. The [Amiga project](https://github.com/pawelmat/Amiga-Citadel) credits Virtual Design (1995, 2022). This independent adaptation is not affiliated with or endorsed by Virtual Design, Arrakis Software, Black Legend or SNK.

The [authors' original version page](https://www.citadel-universe.com/versions.html) identifies the original releases as GNU GPL version 3 and asks anyone planning commercial use to contact the authors. See [GNU GPL v3](LICENSE) for the distribution terms of this adaptation. This notice does not change the license of the separate toolchain, BIOS or emulator.

The files in `assets/` are working data extracted from the supplied Amiga disks, used as inputs to the Rust asset compiler. The manifest is [validation/assets.sha256](validation/assets.sha256). The source of the importer is [import.rs](port/citadel/import.rs). The Neo Geo port includes in-game sound effects. It contains no music, original disk images or BIOS. The font and sound driver inputs come from [Ion Rift](https://github.com/mindofillusion/ion-rift-neogeo). The release also includes control logs and reference results for regression tests. Screenshots are from the emulated Neo Geo build.

Le jeu d’origine, les cartes, les graphismes et les sons sont de Virtual Design et de ses collaborateurs. Cette conversion indépendante est distribuée sous [GNU GPL v3](LICENSE). Les auteurs demandent de les contacter pour toute exploitation commerciale. Les outils externes conservent leurs conditions propres. Les images de disquettes, les BIOS et la musique ne sont pas inclus.
