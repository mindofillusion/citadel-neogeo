# Citadel 32 · Neo Geo AES / MVS

**[Télécharger la ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C32-747afa7/Citadel-32-IR68.neo)** · [Vidéo 31 et 32](https://github.com/mindofillusion/citadel-neogeo/releases/download/C32-747afa7/Citadel-31-32.mp4) · [Commandes](Jouer.md) · [English](README.en.md)

Conversion indépendante en Rust avec IR68 de *Cytadela / Citadel*, développé par Virtual Design sur Commodore Amiga en 1995 et édité par Arrakis Software et Black Legend. [Générique et licence](NOTICE.md).

Les parois obliques vues de près présentent moins de stries verticales. Regarde le mur violet à 16 secondes dans la vidéo. Sur 25 728 vues, IR68 économise en moyenne 3,22 % des cycles de la passe complète des murs. Les 21 niveaux sous Geo-Lith AES et MVS à 12 MHz restent à 23,33 i/s en moyenne. Les deux versions comptent 113 fenêtres en mouvement sous 20 i/s, avec un minimum de 18,74 i/s. Le matériel réel reste à tester.

![Citadel 31 / Citadel 32](docs/images/citadel32.png)

[TNR](docs/Tests-32.md) · [API Rust](docs/IR68-32.md) · [Compilation](docs/Compilation.md)

---

# Citadel 31 · Neo Geo AES / MVS

**[Télécharger la ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C31-4a9aa45/Citadel-31-IR68.neo)** · [Vidéo 30 et 31](https://github.com/mindofillusion/citadel-neogeo/releases/download/C31-4a9aa45/Citadel-30-31.mp4) · [Commandes](Jouer.md) · [English](README.en.md)

Conversion indépendante en Rust avec IR68 de *Cytadela / Citadel*, développé par Virtual Design sur Commodore Amiga en 1995 et édité par Arrakis Software et Black Legend. [Générique et licence](NOTICE.md).

Les murs vus de face présentent moins de stries à courte distance. Dans le couloir du niveau 9, 100 pas prennent 4,33 s au lieu de 4,73 s. Sur les 21 niveaux sous Geo-Lith AES et MVS à 12 MHz, la moyenne reste de 23,33 i/s. Les fenêtres en mouvement sous 20 i/s passent de 296 à 113. Le minimum observé est de 18,74 i/s. Le matériel réel reste à tester.

![Citadel 30 / Citadel 31](docs/images/citadel31.png)

[TNR](docs/Tests-31.md) · [API Rust](docs/IR68-31.md) · [Compilation](docs/Compilation.md)

---

# Citadel 30 · Neo Geo AES / MVS

**[Télécharger la ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/Citadel-30-IR68.neo)** · [Vidéo 29 et 30](https://github.com/mindofillusion/citadel-neogeo/releases/download/C30-0e63579/Citadel-29-30.mp4) · [Commandes](Jouer.md) · [English](README.en.md)

Conversion indépendante en Rust avec IR68 de *Cytadela / Citadel*, développé par Virtual Design sur Commodore Amiga en 1995 et édité par Arrakis Software et Black Legend. [Générique et licence](NOTICE.md).

Le tuyau du niveau 17 retrouve ses proportions à 112 × 224 pixels. La 30 étend la banque de détails des murs et sépare la collecte des objets de celle des projectiles. À 12 MHz sous Geo-Lith AES, les fenêtres lentes en mouvement passent de 211 à 150 au niveau 9 et de 22 à 2 au niveau 17. Le minimum mesuré reste de 19,73 i/s. La campagne complète et le matériel réel restent à valider.

![Citadel 29 / Citadel 30](docs/images/citadel30.png)

[TNR](docs/Tests-30.md) · [API Rust](docs/IR68-30.md) · [Compilation](docs/Compilation.md)

---

# Citadel 29 · Neo Geo AES / MVS

**[Télécharger la ROM](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/Citadel-29-IR68.neo)** · [Vidéo 28 et 29](https://github.com/mindofillusion/citadel-neogeo/releases/download/C29-a6a9507/Citadel-28-29.mp4) · [Commandes](Jouer.md) · [English](README.en.md)

Conversion indépendante en Rust avec IR68 de *Cytadela / Citadel*, développé par Virtual Design sur Commodore Amiga en 1995 et édité par Arrakis Software et Black Legend. [Générique et licence](NOTICE.md).

Le premier plan conserve davantage de hauteur quand un garde occupe six bandes. Certaines textures gagnent en détail de très près. Sous Geo-Lith AES à 12 MHz, les niveaux 9 et 17 atteignent respectivement 23,01 et 23,60 i/s de moyenne. Les ralentissements ponctuels persistent. La campagne complète et le matériel réel restent à valider pour cette version.

![Citadel 28 / Citadel 29](docs/images/citadel29.png)

[TNR](docs/Tests-29.md) · [API Rust](docs/IR68-29.md) · [Compilation](docs/Compilation.md)

---

# Citadel 28 · Neo Geo AES et MVS

[Mesures et limites](docs/Tests-28.md) · [API Rust](docs/IR68-28.md) · [Compilation](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

La version 28 réserve une bande au premier plan, améliore une sélection de textures de près et partage le marquage de départ des rayons. Le niveau 17 illustre le nouveau compromis entre la taille du décor et celle du garde.

![27 à gauche et 28 à droite au pas 12 265](docs/images/citadel28.png)

# Citadel 27 · Neo Geo AES et MVS

[Résultats et limites](docs/Tests-27.md) · [API Rust](docs/IR68-27.md) · [Compilation](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Le moteur IR68 adapte le découpage des gardes à leur taille projetée, réutilise des emplacements de texture et sélectionne un parcours de grille plus rapide. La validation couvre en priorité les niveaux 9 et 17.

![À gauche, la 26. À droite, la 27. Niveau 17 au même pas de simulation](docs/images/citadel27.png)

# Citadel 26 · Neo Geo AES et MVS

[Validation](docs/Tests-26.md) · [API Rust](docs/IR68-26.md) · [Compilation](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Cette version utilise directement le compilateur et les bibliothèques FPS du dépôt commun IR68. Le générateur contrôle désormais le détail de chaque matériau. La ROM est identique à la 25. Le film du niveau 17 compare deux exécutions indépendantes de la cartouche AES.

![Captures du niveau 17 avant et après intégration](docs/images/citadel26.png)

# Citadel 25 · Neo Geo AES et MVS

[Mesures et limites](docs/Tests-25.md) · [Profils Rust](port/ir68_fps/SCENE25.md) · [Recompiler](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Les murs vus de biais peuvent retrouver les deux colonnes de texture voisines. Les vues rapprochées conservent le zoom centré et les silhouettes de la 24. Le passage du niveau 17 ci-dessous est extrait des trois ROM au même pas de simulation dans Geo-Lith à 12 MHz.

![De gauche à droite, Citadel 23, 24 et 25 au pas 12 302](docs/images/panneau-25.png)

## Citadel 24 · Neo Geo AES et MVS

[Contrôles et limites](docs/Tests-24.md) · [Bibliothèque Rust](port/ir68_fps/SCENE24.md) · [Compiler et vérifier](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Cette révision locale traite les murs vus de près et les silhouettes en combat. Le niveau 17 montre le nouveau zoom centré, le partage des bandes vidéo avec le décor et l’animation qui suit le dernier tir. Comparaison du même pas de simulation dans Geo-Lith à 12 MHz.

![Citadel 23 à gauche et Citadel 24 à droite](docs/images/approche-24.png)

## Citadel 23 · Neo Geo AES et MVS

[Essais et limites](docs/Tests-23.md) · [Intégrer le moteur Rust](docs/Moteur-23.md) · [Compiler et vérifier](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Citadel 23 transfère la gestion de la vue, des ouvertures, des silhouettes et du plan FIX dans IR68. La 22 est à gauche et la 23 à droite. Les deux cartouches sont exécutées dans Geo-Lith à 12 MHz.

![Citadel 22 / 23](docs/images/approche-23.png)

## Citadel 22

[Essais et limites](docs/Tests-22.md) · [Intégrer le moteur Rust](docs/Moteur-22.md) · [Compiler et vérifier](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Cette version locale reprend le rendu avec les modules de scène IR68 issus de Wolf3D P47. La projection des colonnes se poursuit au-delà de 128 pixels. L’image ci-dessous compare le même pas du niveau 17, dans la 21 à gauche et la 22 à droite.

![Même approche des tuyaux dans les deux ROM](docs/images/approche-22.png)

## Archives

# Citadel 21 · Neo Geo AES et MVS

[Résultats et limites](docs/Tests-21.md) · [Utiliser la bibliothèque Rust](docs/Grille-21.md) · [Compilation et tests](docs/Compilation.md) · [Commandes](Jouer.md) · [Crédits](NOTICE.md)

Cette version locale conserve les textures de la 20. IR68 prépare les deux adresses de face de chaque rayon avant de parcourir la grille et évite le traitement des métadonnées nulles. Le jeu répartit les présentations sur les retours vidéo disponibles. Avec le kit installé, lancer `bash tools/build.sh 21`. Les liens publics ci-dessous renvoient toujours aux versions 18 et 19.

[Travaux de la 20](docs/Tests-20.md) · [Plans UV5 et affichage des murs](docs/Rendu.md)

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
