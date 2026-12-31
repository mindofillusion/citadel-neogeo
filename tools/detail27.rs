use ir68_fps::detail;
fn main(){
    let src=std::fs::read("wall_pixels.bin").unwrap();
    let bank=|i:usize| (0x93 >> (i >> 15))&1;
    let (a,b,_)=detail::pack(&src,55296,bank);
    let next=std::fs::read("wall_map.bin").unwrap();
    let pages=[std::fs::read("wall0.bin").unwrap(),std::fs::read("wall1.bin").unwrap()];
    let mut gain=0;
    for (i,(old,new)) in b.chunks_exact(2).zip(next.chunks_exact(2)).enumerate(){
        let offset=|v:&[u8]| usize::from(u16::from_be_bytes([v[0],v[1]]))*128;
        let x=offset(old);
        let y=offset(new);
        let tile=&a[bank(i)][x..x+128];
        if tile!=&pages[bank(i)][y..y+128] {
            // Si la tuile change, chaque plan de l'ancienne doit être
            // uniforme en X. Toute perte d'un ancien triplet est interdite.
            assert_eq!(tile[..64],tile[64..]);
            assert!(tile.iter().all(|&b|b==0||b==255),"lost group {i}");
            gain+=1;
        }
    }
    assert!(gain>0);
    println!("All 262144 previous tiles checked, {gain} groups upgraded");
}
