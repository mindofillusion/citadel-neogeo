# Contrôles croisés de Citadel 23

[Empreintes avant et après](../validation/ir68-23-cross.csv) · [Interface Rust](../port/ir68_fps/SCENE23.md)

Les projets existants et la révision partagée d’IR68 ne sont pas modifiés. Le banc travaille sur des copies temporaires, l’une avec le sous-arbre `neogeo` de `3e0e78d`, l’autre avec ce même sous-arbre et le correctif `IR68-P48-Citadel23.patch`. Le correctif reprend les extensions de la 22, dont le contrôle des conditions du 68000. La comparaison porte sur les binaires produits dans chaque configuration.

## Ion Rift 08

Dans deux copies de la publication locale, pointer `IR68_REPO` vers la copie correspondante, puis lancer `bash tools/build.sh current`. Le test a redirigé le répertoire temporaire dans la zone de mesure. Chaque ROM a passé le manifeste du jeu et les deux SHA-256 sont égaux.

## Wolf3D

La copie locale du jeu associée à P48 contient les sources de jeu P47. Elle offre deux chemins de compilation.

1. Pour tester les ajouts ensemble, utiliser deux copies du jeu avec le chemin embarqué de `compiler.sh`. Dans chaque copie, préparer le répertoire local `ir68` à partir de `neogeo/port` du témoin ou du candidat. Copier aussi `ir68/ir68_3d/fixed/saturation.rs` sous `src` pour satisfaire la dépendance de `kernels.rs`. Avec le kit installé et `IR68_ROOT` non défini, lancer `bash compiler.sh aes` puis `bash compiler.sh mvs`. Comparer les cinq fichiers de chaque moteur, vérification VRAM incluse dans le script.
2. Pour isoler le compilateur sur le profil externe documenté, figer le dépôt à `b175c3a4b538554fc703640a3fe6c1cba1906dc3` (P44), définir `IR68_ROOT`, construire dans un kit isolé les métadonnées avec `metadata.sh`, Rust 1.85.1 et compiler_builtins 0.1.139. Compiler les deux variantes. Répéter avec le seul fichier `ir68_codegen/flags68.py` de la branche livrée. Comparer les cinq fichiers par variante.

Les cinq fichiers correspondent deux à deux dans chacun de ces tests. Les profils de compilation sont différents. Des binaires identiques entre profils ne sont pas attendus.

### Limite du contrôle externe

Le contrôle `guard_rlib68.py` du jeu connaît une liste précise d’objets 2D et 3D. Il rejette l’objet 2D produit par P48 avant même l’application des ajouts. La substitution de tout le module FPS actuel dans P44 modifie aussi cet objet car le module 2D réexporte des éléments de FPS. Les empreintes admises ont été conservées. Aucune validation complète de Wolf3D sur le profil externe P48 n’est revendiquée.

Ces contrôles de compilation ne couvrent pas de nouvelles parties sur Ion Rift ou Wolf3D. Les campagnes jouées et les vidéos de cette livraison concernent Citadel.
