# Citadel 26 · Validation sur le socle commun IR68

[Construction et TNR](Compilation.md) · [API Rust](IR68-26.md) · [Détail par matériau](../validation/ir68-26-detail.csv) · [Empreintes croisées](../validation/ir68-26-cross.csv)

**La cartouche 26 est identique à la 25.** Le changement porte sur les bibliothèques et la fabrication. Aucun gain de fréquence ou de qualité graphique n’est attribué à cette révision. La vérification a été effectuée dans Geo-Lith à 12 MHz sur le PC, sans essai physique.

![Deux captures AES du niveau 17 au pas 12 302](images/citadel26.png)

## Ce qui a changé

Le socle local IR68 bbe30cc reprend la branche principale 51491c8 et les quatre commits FPS jusque-là isolés. Il inclut aussi le parcours des cellules à faces orientées, les plans UV5, les politiques de cadence, les vérifications du transfert vidéo, la projection centrée, la réservation des silhouettes, les contrôles de pile et les tests. Les anciennes copies présentes dans le jeu servent aux reconstructions historiques. La compilation finale depuis l’archive commune a été faite sans ces copies et sans le dossier reference. Même résultat pour la ROM de 70 520 832 octets et le journal de liaison.

SHA-256 de la ROM 26 et de son témoin 25

```text
7248f618de484dc7978929bb00309f379a47bfa3ab33287b2a124e6d81f9a65c
```

Le nouveau générateur produit un CSV de 256 matériaux. Sur 262 144 groupes relus, 199 065 ont un voisin distinct. Parmi eux 146 807 conservent les deux voisins attendus, soit 73,75 %. Les autres replient le détail horizontal sur le centre. La couverture globale impose 70 % et la 26 vérifie également chaque ligne du CSV. Le matériau 1 du thème 1, numérotation à partir de zéro, obtient 439 groupes exacts sur 1 004. Les groupes mesurent le contenu disponible dans les tuiles. Ces chiffres ne mesurent ni la fréquence d’apparition de chaque matériau ni l’erreur visuelle.

## TNR exécutés

| Contrôle | Constat |
|---|---|
| Suite Citadel et IR68 | 589 tests Rust et 92 tests Python réussis. En complément, 3 tests ELF et 12 tests des outils de qualification réussis. |
| Transfert des murs | 96 cas, 216 869 écritures contrôlées. 5 637 526 cycles spécialisés et 19 667 114 cycles en Rust générique sur ce banc synthétique. |
| Silhouettes | 5 580 petites vues, 400 vues de proximité et 160 poses agrandies. Au niveau 17, continuité du garde et de l’impact contrôlée sur 48 pas, 260 pages vidéo complètes vérifiées. |
| Ion Rift 08 | ROM intégrale reconstruite sur 51491c8 et avec les évolutions du socle, mêmes 53 743 616 octets. |
| Wolf3D P49 | Cinq fichiers moteur par BIOS, dix comparaisons identiques. Sur P48 puis P49, 15 360 profils et 1 024 choix de contact vérifiés par version. |

Le banc P49 conserve ses bibliothèques 2D et 3D de référence b175c3a4 et son script d’origine. La tentative de substitution intégrale par la branche principale échoue déjà avant les modifications sur l’empreinte des objets. Le TNR compare les modules FPS et le compilateur sur ce socle de rendu figé. La mise à jour des modules change la section LLVM de l’objet 2D. Le code objet hors .llvmbc a été comparé avant ajout de son empreinte complète au contrôle de profil. Les contrôles de pile restent actifs. L’alerte conservatrice MOVEM dans la routine motion de Wolf3D signalée en 24 reste à examiner. Aucun changement dans les binaires comparés. Ces essais ne couvrent pas une partie complète de Wolf3D ou d’Ion Rift.

## Détail des mesures

Quatre relectures indépendantes de 31 730 rafraîchissements au niveau 17, deux ROM et deux BIOS. Les 1 300 images enregistrées par relecture sont identiques, soit 93 184 000 positions de pixels comparées par paire. Les données de simulation et le PCM concordent entre les deux versions pour un même BIOS. Les captures audio AES et MVS ont des empreintes distinctes et un écart de longueur d’un échantillon stéréo, déjà présent en 25. La cause n’a pas été établie.

Le film montre l’AES. Il conserve 900 rafraîchissements au rythme réel, puis quatre présentations de chaque image sur 160 rafraîchissements et un arrêt au pas 12 302. Le son provient de la 26 pendant le passage à vitesse réelle. Les 357 changements sur 900 rafraîchissements représentent 23,48 images modifiées/s. Le minimum est de 22 changements par fenêtre de 60. Les mesures portent sur les captures brutes avant montage et compression.

**Campagne réutilisée** — L’archive de traces de la 25 et les ROM ont été contrôlées par SHA-256 et les cartouches comparées octet par octet. La relecture des journaux AES/MVS confirme 214 699 pas de caméra, 211 607 vues y compris les débuts de niveau et les 21 bilans face au chemin générique. La moyenne de 23,3263 images modifiées/s et les 432 fenêtres glissantes sous 20 sur 511 891 en mouvement sont celles du parcours archivé. Les ralentissements des niveaux 9 et 17 restent à traiter. Les 21 niveaux n’ont pas été réémulés pendant cette livraison.
