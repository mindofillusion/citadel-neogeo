# Citadel 20 · Bilan du rejeu

Sur 21 niveaux, **1 207 fenêtres sous 20 ips en moins** que la 19. Les séquences d’images brutes restent identiques après retrait des répétitions immédiates. La cadence moyenne atteint celle de la 18 recompilée. La régularité de la 18 reste à atteindre.

| Version | Changements visibles/s | Fenêtres sous 20 ips en mouvement | Part | Passages regroupés |
|---|---:|---:|---:|---:|
| [18 recompilée](../validation/ir68-18-windows.csv) | 23,3254 | 438 / 511 967 | 0,0856 % | 39 |
| [19](../validation/ir68-19-windows.csv) | 23,2962 | 1 766 / 512 341 | 0,3447 % | 80 |
| [20](../validation/ir68-20-windows.csv) | 23,3287 | 559 / 511 921 | 0,1092 % | 41 |

Le même parcours est exécuté sous Geo-Lith avec un 68000 émulé à 12 MHz. Les séries AES et MVS de la 20 sont identiques, y compris les horodatages. Les moyennes par niveau vont de 22,69 à 23,57 ips. Le banc ne mesure ni une console physique ni la version Amiga.

## Lire les ralentissements

Chaque fenêtre couvre 60 retours vidéo à 15 625 / 264 Hz et avance d’un retour à la fois. On garde pour la régularité celles qui contiennent au moins 20 changements de position ou d’angle. Les répétitions consécutives consomment du temps sans compter comme nouvelles images. Les fenêtres se chevauchent. Le [regroupement](../port/ir68_fps/tools/slow_sections.py) réunit celles qui se recouvrent ou se touchent. Les 559 fenêtres représentent donc [41 passages](../validation/ir68-20-sections.csv).

| Changements visibles sur 60 retours | Cadence | 18 recompilée | 19 | 20 |
|---:|---:|---:|---:|---:|
| 18 | 17,76 | 4 | 4 | 4 |
| 19 | 18,74 | 25 | 28 | 27 |
| 20 | 19,73 | 409 | 1 734 | 528 |

La baisse de 68,3 % porte presque entièrement sur les fenêtres à 19,73 ips. Sous 19,7 ips, les comptes passent de 32 à 31. L’objectif historique de la 18 initiale, 478 / 511 987, échoue encore. Le test strict `--version 20 --require-18` le signale. La 18 recompilée est un second repère, légèrement plus exigeant.

## Effet des optimisations

Sur le [niveau 17](../validation/17-comparison.csv), les 25 674 changements visibles ont la même empreinte à chaque étape. Le nombre de fenêtres lentes passe de 859 à 430 avec les coordonnées UV5 préparées en ROM et le maintien des attributs de tuiles en VRAM. Il descend à 380 en adaptant l’attente entre deux vues, puis à 141 avec le transfert des murs optimisé. Les deux premières modifications ont été mesurées ensemble. Sur le parcours complet, la [variante avant optimisation des murs](../validation/ir68-20-before-walls.csv) comptait 932 fenêtres lentes.

Le niveau 9 en conserve 195 contre 317 en 19. Les niveaux 12 et 20 reculent légèrement, de 2 à 6 et de 26 à 27. Sur les 121 fenêtres d’écart net avec la 18 recompilée, **115 proviennent du niveau 17**. La [variante de parcours des cellules vides](../experiments/empty/README.md) reste hors de la ROM. Elle doit encore passer le banc complet.

## Contrôles de non-régression

* Les [empreintes AES](../validation/ir68-20-aes.csv) et [MVS](../validation/ir68-20-mvs.csv) couvrent les 211 653 changements visibles en 536 971 rafraîchissements. Chaque niveau a la même empreinte BGR que la 19. La vidéo compressée sert à observer la cadence. La comparaison de pixels se fait avant compression.
* Les deux BIOS terminent les 21 cartes avec les six pièces. Sur chacun, 1 709 949 rayons ont été contrôlés sans écart. Le [relevé des états](../validation/ir68-20-vs-19.csv) valide 212 829 états communs et 26 396 paires de grilles. Le prélèvement au retour vertical manque 1 322 observations en 19 et 1 197 en 20. Deux variations de vie apparaissent à un pas de décalage aux niveaux 6 et 18, dans la tolérance du test échantillonné.
* Les trois constructions 18, 19 et 20 reproduisent les [sommes attendues](../SHA256SUMS.txt). La suite comprend 535 tests Rust, 68 tests Python, 8 contrôles de l’audit vidéo et 5 tests supplémentaires du comparateur. Les essais incluent les entraînements, les codes de reprise, les inventaires invalides, le tir, le viseur et la file audio.
* Le [banc interne à la 20](../validation/ir68-20-generic.csv) compare le chemin générique et le chemin spécialisé sur le même extrait du premier niveau. Les 770 vues, image initiale comprise, coïncident. On passe de 18,532 à 23,352 ips sur cet extrait.

## Reproduire les mesures

Suivre la [procédure de compilation et de rejeu](Compilation.md). Pour relire les tableaux livrés, lancer `python3 tools/report.py`. Pour recréer le graphique interactif avec Python et NumPy, donner dans l’ordre les quatre dossiers de captures de la distribution 21 contenant chacun `display.frames.csv`.

```bash
python3 tools/dashboard.py "$build18/tmp/ir68_fps/fullaes" "$build19/tmp/ir68_fps/fullaes" "$build20/tmp/ir68_fps/fullaes" "$build21/tmp/ir68_fps/fullaes" Cadence-18-21.html
```

[Utiliser les fonctions Rust et les contrôles du compilateur](Rendu.md) · [Détail des deux extraits vidéo](../validation/clip-19-20.csv)
