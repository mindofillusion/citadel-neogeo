# Intégrer le rendu de Citadel 20

La version 20 garde la géométrie, les angles et les textures de la 19. Les trois modifications ci-dessous se réutilisent indépendamment. Les fichiers [packed.rs](../port/ir68_fps/packed.rs) et [ground.rs](../port/ir68_fps/ground.rs) exportent le même point d’entrée pour le 68000. Importer **un seul** des deux dans la cartouche.

## 1. Préparer les coordonnées à la compilation

[world::pack_uv5](../port/ir68_fps/world.rs) reçoit l’indice dans la table UV4, le mot contenant X puis Y et la base locale du motif. L’indice avance du bord le plus proche à l’horizon par groupes de sept. Le premier rang utilise une grille de 16 × 16 et 64 groupes. Les six autres utilisent une grille de 8 × 8 et 96 groupes.

```rust
for (i, p) in table.chunks_exact_mut(4).enumerate() {
    let xy = u16::from_be_bytes([p[0], p[1]]);
    let base = u16::from_be_bytes([p[2], p[3]]);
    let [gx, y] = ir68_fps::world::pack_uv5(i, xy, base)
        .expect("base de motif invalide");
    p[..2].copy_from_slice(&gx.to_be_bytes());
    p[2..].copy_from_slice(&y.to_be_bytes());
}
```

Le mot haut contient le groupe et le X local. Le mot bas contient Y. Les additions sur octets font revenir les coordonnées à zéro sans propager de retenue dans le groupe. La préparation rejette une base mal alignée ou hors plage. La table occupe toujours 143 360 octets. Le banc conserve une copie UV4 sur le PC pour recalculer les résultats attendus. La cartouche 20 embarque uniquement la table UV5.

## 2. Séparer indices et attributs de tuiles

[display::ground](../port/citadel/display.rs) réserve vingt sprites par page. Leur organisation reste fixe. Chaque tuile emploie deux mots en VRAM, un numéro et un attribut qui définit notamment la palette et la banque graphique.

1. Initialiser les deux clés de page à `u32::MAX`. Construire la clé à partir du thème, de la position et de l’angle. Sortir immédiatement pour une clé inchangée sur cette page.
2. Prendre l’accès exclusif au port vidéo. Régler le pas d’écriture à 2. À la première utilisation de la page ou si le thème a changé, appeler `attributes` pour écrire les mots impairs.
3. Émettre les mots pairs avec `ir68_fps_ground140`. Rétablir le pas 1 avant de céder le port au reste du moteur et publier la clé en dernier. Ne pas interrompre la séquence par un autre utilisateur du port.
4. Si le jeu réaffecte les sprites ou modifie les descripteurs sans changer le thème, invalider explicitement les deux clés. Un changement du contenu de palette seul ne modifie pas les numéros de banque.

Coût mesuré sur 256 cas 68000, hors appelant et initialisation des pages. Une mise à jour ordinaire demande **300 écritures de ports dans le noyau** au lieu de 580. Les deux écritures du pas VRAM sont à la charge de l’appelant. Le premier remplissage demande les deux passes. Les 280 attributs restent en VRAM. Aucune copie par tuile n’est nécessaire en RAM du 68000.

[Analyse de réutilisation](../tools/reuse.py) sur la campagne 19. Sur 207 234 changements de pose observés sur une même page, le numéro des deux tuiles d’un couple sol/plafond reste réutilisable dans 0,60 % des cas. Pour les colonnes entières, ce taux tombe à 0,22 %. Ce calcul écarte les poses manquantes et les pages déjà réutilisées intégralement. La 20 évite le coût d’une comparaison logicielle pour chacun de ces couples.

## 3. Répartir les attentes entre deux vues

[cadence::pair_ready](../port/ir68_fps/cadence.rs) décide si une page déjà dessinée peut être présentée. Le moteur doit avoir terminé les deux phases de calcul et garantir au moins deux retours vidéo avant cette décision. Le compteur `elapsed` utilise une soustraction circulaire sur 16 bits.

```rust
let elapsed = current_vbl.wrapping_sub(presented_at);
if !ir68_fps::cadence::pair_ready(tick, elapsed, previous_span) {
    return;
}
previous_span = if tick == 0 { 0 } else { elapsed };
present();
```

Sur une paire de pas pair puis impair, une durée de 2 impose ensuite au moins 3. Après un premier pas de 3 ou plus, le second peut être présenté dès 2. La simulation ne saute aucun pas. Réinitialiser `previous_span` au chargement. La variable occupe deux octets. Une séquence de calculs coûteux peut toujours demander 3 puis 3.

## 4. Contrôles dans IR68

[ground68.py](../port/ir68_codegen/ground68.py) reconnaît séparément les corps Rust UV4 et UV5. Le compilateur conserve le code générique si la forme est inconnue. Le banc vérifie l’ordre des transferts, les valeurs, la pile, les registres et le coût avant de retenir [packed68.s](../port/ir68_codegen/packed68.s). [indexed68.s](../port/ir68_codegen/indexed68.s) conserve l’adresse du port dans A3. Une instruction d’attente maintient l’intervalle entre deux mots. Le test négatif détourne séparément une écriture et la base du port pour vérifier les deux rejets.

Les coûts mesurés sont des cycles du cœur émulé. Les 96 cas de murs passent de 4 839 918 à 3 839 816 cycles au total. Les 256 cas de plans passent de 6 211 584 à 4 057 088. Les gains des noyaux ne se traduisent pas proportionnellement en images par seconde car la console présente les pages au retour vertical.

[Guide de la 19](Rendu-19.md) · [Compiler et tester](Compilation.md) · [Campagne](Tests-20.md)
