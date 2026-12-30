//! Même banque fixe et seconde fenêtre P que la cartouche Ion Rift 08.
use std::fs;
fn main() {
    let mut rom = fs::read("demo.neo").unwrap();
    let atlas = fs::read("atlas.bin").unwrap();
    let mut p = fs::read("levels.bin").unwrap();
    assert_eq!(atlas.len(), 67108864);
    assert_eq!(p.len(), 1048576);
    assert_eq!(&rom[..4], b"NEO\x01");
    assert_eq!(rom.len(), 3411968);
    rom.truncate(rom.len() - 1048576);
    rom[24..28].copy_from_slice(&(atlas.len() as u32).to_le_bytes());
    for a in p.chunks_exact_mut(2) {
        a.swap(0, 1)
    }
    rom.splice(4096 + 1048576..4096 + 1048576, p);
    rom[4..8].copy_from_slice(&2097152u32.to_le_bytes());
    rom.extend(atlas);
    fs::write("demo.neo", rom).unwrap();
}
