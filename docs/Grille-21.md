# IR68 FPS · Traversée des cellules et cadence

## Importer le parcours dans un autre jeu

Conserver le point d’entrée Rust `port/ir68_fps/strip.rs` du kit IR68 épinglé. Le programme peut l’importer depuis le même emplacement relatif que [Citadel](../port/citadel/main.rs). Fournir des positions en Q8, une grille de 64 × 64 cellules de huit octets et 32 rayons. Le moteur produit les impacts dans l’ordre des rayons. Appeler deux fois la fonction pour 64 colonnes avec le même `Sight`, vidé une seule fois avant la première moitié de la vue.

```rust
#[path = "../ir68_fps/strip.rs"]
mod strip;

fn demi_vue(map: &ir68_fps::Map, x: u16, y: u16,
            rays: &[ir68_fps::Ray; 32],
            out: &mut [ir68_fps::Hit; 32],
            seen: &mut ir68_fps::Sight) {
    let pose = (u32::from(x) << 16) | u32::from(y);
    strip::ir68_fps_strip32(map, rays, out, seen, pose);
}
```

[Le compilateur](../port/ir68_codegen/fps68.py) contrôle la fonction Rust, ses relocalisations et la table des faces franchissables. Il conserve le chemin générique si le corps est inconnu. Avec un corps reconnu, il assemble les variantes pour le 68000, contrôle les résultats et sélectionne le coût mesuré le plus faible. Une divergence dans un candidat testé bloque la compilation. Le choix et les coûts figurent dans [link.json](../validation/link.json). Ces ajouts s’appliquent aux programmes qui utilisent ce point d’entrée et cette distribution locale du compilateur.

## Ce que signifie une cellule vide

Les octets 0 à 3 décrivent les quatre faces. Les octets 4 à 7 forment le mot long de métadonnées lu en ordre fort. Si ce mot vaut zéro, la visite peut éviter le masque de sélection des objets. Sinon le test reste `meta & 0x00ff_1fff != 0`. L’octet 4 et les trois bits hauts de l’octet 6 ne déclenchent pas l’inscription. La liste contient au plus 128 indices distincts.

**Une cellule sans objet peut contenir un mur.** Dans les deux chemins, on examine toujours la face traversée. La profondeur reste limitée à 4 095, avec 24 franchissements au maximum et priorité à X à égalité. Les entrées hors carte produisent la sentinelle. Les faces 0, 16, 19 et 27 de la table des matériaux restent franchissables après extraction de l’indice `(face & 62) >> 1`.

La [variante faces](../port/ir68_codegen/grid_faces68.s) prépare à chaque rayon les deux adresses de face selon le signe de ses composantes. L’index de cellule reste partagé. Les pas de grille sont dans les mots bas de D3 et D4. Le numéro de face n’est extrait du mot haut qu’à l’impact. D5 porte les compteurs de rayons et d’itérations. Faire évoluer les deux tests d’axe ensemble, en particulier le rétablissement des bits d’orientation après le test du matériau.

| Parcours | Cycles émulés sur 4 864 rayons |
|---|---:|
| Rust générique | 27 181 806 |
| Spécialisation de la 20 | 8 204 858 |
| Test anticipé et masque | 8 056 694 |
| Test anticipé et adresses précalculées | 7 691 490 |

Les 8 192 rayons supplémentaires contrôlent toutes les valeurs d’un octet de face avec différents masques, listes et axes. Ils sont exclus du chronométrage historique. Le banc compare les impacts, la liste et ses marqueurs, les registres préservés et la pile. [Le test négatif](../port/ir68_codegen/test_fps68.py) simule une traversée fautive du mur et exige un rejet avant modification de l’objet.

## Réguler deux vues sur cinq retours vidéo

Le module Rust [cadence](../port/ir68_fps/cadence.rs) conserve `pair_ready` pour les jeux qui utilisent les paires fixes. Les deux nouvelles fonctions permettent de compenser jusqu’à deux vues longues. Conserver un mot `u16` initialisé à zéro. L’appelant termine le calcul de la vue et le transfert vers la page masquée avant la décision.

```rust
use ir68_fps::cadence::{ready_5_2, after_5_2};

fn autoriser_vue(elapsed: u16, credit: &mut u16) -> bool {
    if !ready_5_2(elapsed, *credit) {
        return false;
    }
    *credit = after_5_2(elapsed, *credit);
    true
}
```

Mesurer `elapsed` par `vbl.wrapping_sub(last_presented)`. Appeler la fonction uniquement pour une vue prête, publier exactement une fois quand elle renvoie vrai et avancer la simulation d’un seul pas. Remettre le crédit à zéro lors d’un changement de scène. La première vue de Citadel ne crée aucun crédit de chargement.

Une vue de trois retours ou davantage autorise une vue ultérieure de deux retours. Le crédit est plafonné à deux. Ainsi, après 3 puis 3, le jeu peut afficher 2 puis 2. Aucune vue n’est présentée en un seul retour. Le budget depuis la remise à zéro garantit au moins cinq retours pour deux vues en moyenne. La cadence instantanée varie et certaines images peuvent être identiques même lorsque la simulation avance.

[Procédure de compilation et tests](Compilation.md) · [Mesures de la 21](Tests-21.md) · [Plans UV5 et rendu des murs](Rendu.md)
