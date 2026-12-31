# Citadel 20 · Local build

**[Résultats de la 20](docs/Tests-20.md)** · [Rendu et cadence](docs/Rendu.md) · [Compiler et vérifier](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

La version 20 reprend les images de Citadel 19. Elle prépare les coordonnées des textures à la compilation, réutilise les attributs des tuiles dans chaque page de mémoire vidéo et ajuste l’attente entre deux vues. Le banc de test compare les images avant compression, en supprimant uniquement les répétitions immédiates. Les liens de téléchargement de la section suivante concernent les versions publiques 18 et 19.

**English.** This local build keeps the 19 renderer's image sequence. Run `bash tools/build.sh 20` with the installed IR68 toolchain. The download links below refer to the public 18 and 19 releases.

---

# Citadel sur Neo Geo · 19

**Français** · [English README](README.en.md) · [Guide de jeu](Jouer.md) · [Compiler](docs/Compilation.md) · [Tests](docs/Tests.md)

**[Citadel 19 · nouveau rendu](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-19-IR68.neo)** · **[Citadel 18 · fluidité de référence](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-18-IR68.neo)** · [Comparatif vidéo](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-18-19.mp4) · [SHA-256](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/SHA256SUMS.txt)

Conversion indépendante en Rust pour **Neo Geo AES et MVS** de *Cytadela / Citadel*, le jeu de tir en vue subjective de [Virtual Design sur Amiga en 1995](https://www.citadel-universe.com/versions.html). Explore 21 niveaux de campagne et cinq cartes d’entraînement. Récupère les six pièces de la bombe, cherche les cartes d’accès et utilise le plan pour suivre les mécanismes.

![Combat au premier niveau](docs/images/combat.png) ![Plan et mécanismes](docs/images/map.png)

## Choisir une version

* **19, expérimentale** · Les textures du sol et du plafond suivent la position du joueur et 256 directions. La mémoire graphique est partagée entre les motifs identiques des murs. Moyenne de **23,30 images modifiées/s** sur les 21 cartes. Les ralentissements brefs sont plus fréquents qu’en 18, surtout au niveau 17.
* **18, recompilée** · Défilement simplifié et cadence plus régulière. **23,33 images modifiées/s** sur le même trajet. Les 211 652 changements d’image sont identiques à ceux de la livraison 18 initiale.

| 18 · Même point de départ | 19 · Nouveau sol et plafond |
|---|---|
| ![Départ en 18](docs/images/final401.png) | ![Départ en 19](docs/images/c19401.png) |

Les chiffres proviennent de Geo-Lith à 12 MHz sur AES et MVS. Les deux versions sont jouables. L’IA, certains scripts, la narration et les combats restent des adaptations partielles. Les bruitages sont présents. La musique originale est absente. Aucun essai sur console physique n’est revendiqué.

## Jouer

Charger la ROM `.neo` dans un émulateur compatible avec son propre BIOS. Au titre, choisir une carte avec le levier puis appuyer sur **A** ou **Start**. En jeu, **A** tire, **B** actionne un mécanisme, **C** avec gauche ou droite permet un pas de côté, **D** change d’arme et **Start** ouvre le plan. Les [commandes complètes](Jouer.md) expliquent les codes de reprise et les options de combat.

[Guide de la bibliothèque Rust](docs/Rendu-19.md) · [Mesures et limites](docs/Tests.md) · [Données de rejeu](https://github.com/mindofillusion/citadel-neogeo/releases/download/C19-73d962b/Citadel-Replay.zip)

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
