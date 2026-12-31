# Intégrer le rendu de Citadel 19

Le jeu utilise [ir68_fps](../port/ir68_fps/README.md) et les contrôles du générateur de code IR68. L’exemple complet est dans [main.rs](../port/citadel/main.rs) et [display.rs](../port/citadel/display.rs). L’ancienne fonction de dessin de bandes reste disponible dans `wall64.rs`. La 19 importe [indexed.rs](../port/ir68_fps/indexed.rs) sous le nom local `wall64`.

## Déplacer un sol et un plafond

La 18 sélectionne 16 orientations et quatre phases de marche. Dans la 19, [world::pose](../port/ir68_fps/world.rs) combine le thème, l’angle sur 256 directions et les fractions X et Y du joueur. Un déplacement d’une case entière décale d’une période complète une texture répétée.

```rust
let page = ir68_fps::Pages::cache_index(back);
let pose = ir68_fps::world::pose(x, y, angle, theme);
if last[page] != pose {
    // Émettre les tuiles dans la page cachée, puis mémoriser la pose.
    draw_planes(back, pose);
    last[page] = pose;
}
```

Dans cet exemple d’intégration, fournir sa propre fonction `draw_planes` et initialiser les deux entrées à `u32::MAX`. Les bases de pages de Citadel valent 0 et 96. L’index est borné par un masque. Invalider les deux entrées lors d’un changement de scène, de table ou de projection.

[forge.py](../port/citadel/forge.py) prépare les motifs et les banques. [ground140](../port/ir68_fps/ground.rs) lit 140 couples de coordonnées et d’indices de base par angle. Chaque colonne de 16 pixels utilise sept tuiles en haut et sept en bas en ordre inversé. Chaque plan a ses propres attributs. Les 20 colonnes couvrent les 320 × 224 pixels. Une table de 256 × 140 × 4 octets occupe 140 Kio. Les coordonnées restent quantifiées, surtout au loin. Les fonctions historiques de calcul UV3 de `world.rs` ne décodent pas les entrées UV4.

## Murs et ouvertures

* Les 64 rayons principaux donnent des bandes de cinq pixels. Une table de 512 Kio dans la ROM programme associe les 262 144 entrées logiques aux tuiles graphiques. Les trois banques contiennent 63 670, 64 259 et 6 391 tuiles de murs. Les tuiles identiques sont partagées à l’intérieur de chaque banque. La place libérée dans les ROM graphiques accueille les plans.
* [Window::clipped](../port/ir68_fps/opening.rs) borne la portion à sonder derrière une porte. [aperture.rs](../port/citadel/aperture.rs) stocke au maximum onze impacts supplémentaires et restaure les faces avant la simulation suivante. Toujours réserver les emplacements du fond avant les murs.
* [History](../port/ir68_fps/history.rs) conserve 64 impacts et hauteurs par page, soit deux fois 640 octets. Quand le placement est stable, appeler `changes` avec une liste d’indices de taille fixe. `Some(0)` permet de réutiliser toutes les colonnes. Pour `Some(n)`, émettre les colonnes demandées puis appeler `commit_columns`. Cette dernière valide la liste entière avant écriture. Si elle échoue, invalider la page. Pour `None`, redessiner les 64 colonnes. Citadel limite la mise à jour partielle à huit colonnes.
* Réserver l’accès aux ports vidéo pendant une émission. Tester toute modification de la séquence 68000 avec l’audit VRAM et le banc. Le contrôle statique ne remplace pas un essai sur console.

## Correctifs fournis avec cette version

Le dossier [ir68_codegen](../port/ir68_codegen) se superpose à la révision indiquée dans [le guide de construction](Compilation.md). Le compilateur reconnaît la variante de code produite pour la sélection des objets proches. La spécialisation conserve ses vérifications d’équivalence et de coût. Le retour indirect d’une structure via A0 dans une fonction feuille ne doit pas dépiler quatre octets de l’appelant. Le test associé protège le passage de porte. La routine des plans espace les écritures vidéo. Les modifications restent locales à cette distribution.

Sur la cible émulée, [check_planes.py](../tools/check_planes.py) reconstruit les indices de murs puis recalcule les tuiles et les attributs attendus sur la page active à partir de la table UV et de la pose. Cette vérification révèle une erreur de sélection de page ou d’écriture. Elle ne prouve pas l’exactitude optique de la table UV elle-même.
