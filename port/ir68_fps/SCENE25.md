# IR68 FPS · Échantillonnage horizontal et zoom centré

La largeur de la bande, son contenu et sa taille verticale se règlent séparément. Une bande Neo Geo au zoom horizontal 4 mesure cinq pixels. Cinq lectures de la même abscisse donnent cinq couleurs identiques, même avec une projection verticale correcte. Le moteur peut préparer plusieurs abscisses dans les tuiles C à partir de la texture source.

## Préparer une cartouche à deux banques

Compiler ce code sur l’hôte. L’entrée est une suite de matériaux de 64 × 64 indices de palette, compris entre 0 et 15. L’ordre est thème, matériau, colonne U, ligne Y. Une banque est choisie par groupe de quatre lignes. Elle doit rester stable sur la colonne, y compris au dernier groupe. Le rendu par thème attend 32 matériaux dans une même banque.

```rust
use ir68_fps::detail;

fn fabriquer(texture: &[u8]) -> ([Vec<u8>; 2], Vec<u8>, Vec<u8>) {
    // Exemple pour huit thèmes de 32 matériaux. Garder les 10 240
    // dernières tuiles de chaque banque disponibles pour les objets.
    assert_eq!(texture.len(), 8 * 32 * 64 * 64);
    detail::pack_checked(texture, 55_296, |i| (0x93 >> (i >> 15)) & 1, 70)
}
```

Les résultats sont les deux pages de tuiles C de 128 octets, la table de 16 mots par colonne et les centres de quatre couleurs par identifiant. Les deux tables P sont en ordre gros-boutiste, à aligner sur deux octets. La première occupe 512 Kio pour huit thèmes, la seconde 108 Kio pour 55 296 identifiants. Elles se lisent directement en ROM. Les 256 premières tuiles de chaque banque encodent les paires verticales de couleurs. La vue retournée des 16 premières donne les aplats du zoom maximal.

Le dictionnaire partage un numéro entre les deux banques lorsque les quatre couleurs centrales coïncident. Une priorité plus élevée va aux combinaisons fréquentes dont les voisins changent plusieurs lignes. Les cas non retenus réutilisent le centre exact. Les bords de chaque matériau sont bloqués. Le dernier rang matériel de la vue entière reste transparent pour la répétition de la ligne 255.

`pack_checked` relit les plans de bits encodés sur chaque fabrication et refuse une mauvaise couleur, un débordement, un mauvais centre, une combinaison étrangère ou une couverture insuffisante. Le dernier argument est le pourcentage minimal de groupes non uniformes qui doivent conserver les deux voisins. Ce pourcentage concerne le dictionnaire, avant le choix de vue par le jeu. `pack` conserve les contrôles d’intégrité et fixe le seuil à zéro. Les deux fonctions interrompent la fabrication en cas d’erreur.

## Sélectionner la vue sur le 68000

Importer `adaptive.rs` une seule fois dans la cartouche avec `#[path]`, à la place du module `centered.rs`. Les deux exportent le même symbole C avec une signature différente. Voici la préparation des paramètres.

```rust
let flags = wall64::incidence(angle); // tour de 256 unités
let page = (u32::from(bank | flags) << 16) | u32::from(first_slot);
let thresholds = (u32::from(focal) << 16) | u32::from(shadow_depth);
unsafe {
    wall64::ir68_fps_wall64(hits, heights, sizes, page, thresholds,
                             theme_indices, centers);
}
```

Utiliser le premier sprite libre de la page, et 0 ou 0x10 pour la banque. Les bits 1 et 2 de flags identifient la famille de faces la plus frontale selon l’axe dominant de la caméra. Cette approximation coûte un calcul par pose. Elle ne mesure pas l’angle continu de chaque rayon. Inclure l’angle dans la clé du cache. Les appels partiels à `emit` prennent les mêmes tables et les numéros de colonnes modifiées.

Pour chaque impact visible, fournir un matériau de 1 à 31 dans les bits 1 à 5 de face, U dans 0 à 63 et une profondeur de 0 à 4 096. Le pointeur de thème doit couvrir 32 768 mots et le pointeur des centres tous les numéros de tuile référencés. Conserver le contrat des hauteurs de [SCENE24.md](SCENE24.md) et publier les 64 hauteurs après le dernier transfert.

| Distance avec F = 208 | Contenu horizontal | Projection verticale |
|---|---|---|
| 1 à 104 | Centre | Quart centré, 32 tuiles |
| 105 à 208 | Centre | Demi-hauteur centrée, 32 tuiles |
| 209 à 259 | Centre sur l’axe frontal, détail sur l’autre axe | Mur entier, 16 tuiles |
| 260 à 4095 | Détail disponible | Mur entier, 16 tuiles |

Les seuils sont F/2, F et F + ⌊F/4⌋. La table de 4 097 tailles doit être construite avec la même focale. La taille zéro masque la bande. La vue détaillée lit U−1, U−1, U, U+1, U+1. Une face inversée conserve le centre, car HFLIP sélectionne une autre vue au zoom 4. Pour une ouverture de 15 pixels, la tuile régulière garde ses colonnes centrales hors des quatre positions de détail.

## Profils à cinq positions

`ir68_fps::detail::footprint::Footprint` expose aussi le calcul de profils employé pour Wolf3D. Ces calculs ont lieu sur l’hôte. Pour une focale de 219, construire 128 tranches de profondeur et huit phases par texel. Le profil de contact se choisit par distance quadratique à un petit jeu de profils autorisés.

```rust
use ir68_fps::detail::footprint::{Footprint, FILTERS};
let profil = Footprint::from_bin(10, 3, 219, &FILTERS).unwrap();
let colonnes = profil.columns(63, true); // répétition d’un motif
let couche = profil.filter;
let contact = profil.closest(&[Footprint::CENTER, Footprint::TRIPLE]).unwrap();
```

Le profil indique les décalages et l’indice de filtre. Le générateur du jeu fournit les images filtrées, les pentes et la disposition de ses propres tuiles. Un matériau découpé utilise `columns(u, false)` pour éviter de ramener le bord opposé. Le dictionnaire compact de Citadel emploie le profil TRIPLE et un repli au centre. Les 30 variantes de Wolf3D demanderaient une autre répartition de la ROM.

## Contrôle du compilateur

`adaptive68.py` reconnaît l’empreinte de la fonction Rust non liée et refuse les relocalisations inattendues. Il exécute le Rust et le transfert spécialisé dans un cœur 68000, contrôle les registres, la pile, les hauteurs, toutes les écritures de ports et les cycles face à une référence indépendante. L’option `IR68_FPS_GENERIC=1` garde la version Rust de contrôle. Une fonction inconnue reste sur le chemin générique. Ce test prouve l’équivalence du transfert sur les cas exercés. La conservation du détail est vérifiée séparément lors de la fabrication des textures.
