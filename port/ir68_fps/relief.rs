//! Atlas des murs centrés. Les quatre variantes voisines gardent la banque du motif.
use std::collections::BTreeMap;
use ir68_3d::{tiles::sprite,zoom5};
/// Une tuile uniforme selon X, quatre pixels selon Y. Les vues rapprochées
/// utilisent les deux jeux de cinq colonnes de zoom5, à échelles 2 et 4.
pub fn expand(pixel:[u8;4],tail:bool) -> [[u8;128];5] {
    let mut group=[[0u8;128];5];
    group[0]=sprite(&std::array::from_fn(|i|if tail && i>=240 {0} else {pixel[i/64]})).unwrap();
    for k in 0..4 {
        let half=std::array::from_fn(|i|pixel[(k&1)*2+i/40]);
        group[1+k]=zoom5::pair(&half,&[pixel[k];80]).unwrap();
    }
    group
}
/// Une entrée de 16 mots par abscisse et matériau. Les indices d'une même
/// colonne ne changent jamais de banque, même pour les quatre sous-tuiles.
pub fn pack(src:&[u8], caps:[usize;3], bank:impl Fn(usize)->usize)->([Vec<u8>;3],Vec<u8>){
    let mut out:[Vec<u8>;3]=std::array::from_fn(|_|vec![]);
    let mut idx:[BTreeMap<([u8;4],bool),u16>;3]=std::array::from_fn(|_|BTreeMap::new());
    let mut words=vec![];
    assert_eq!(src.len()%64,0);
    for (i,p) in src.chunks_exact(4).enumerate(){
        let key=(p.try_into().unwrap(),i%16==15);
        let b=bank(i);
        let id=idx[b].entry(key).or_insert_with(||{
            let base=out[b].len()/128;
            assert!(base+5<=caps[b].min(65536),"page {b} pleine à {base}");
            for tile in expand(key.0,key.1){out[b].extend(tile)}
            base as u16
        });
        words.extend(id.to_be_bytes());
    }
    (out,words)
}
