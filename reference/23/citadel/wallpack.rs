//! Import de la disposition des huit thèmes. Le dictionnaire appartient à IR68.
#[path = "../ir68_fps/material_pages.rs"]
mod material_pages;
fn main() {
    let raw = std::fs::read("raw_c.bin").unwrap();
    let (pages, words) =
        material_pages::dictionary(&raw[..262144 * 128], [65536, 65536, 8192], |i| {
            if (i >> 10) & 31 >= 29 {
                2
            } else {
                (0x93 >> (i >> 15)) & 1
            }
        })
        .unwrap();
    for (b, page) in pages.iter().enumerate() {
        std::fs::write(format!("wall{b}.bin"), page).unwrap();
    }
    std::fs::write("wall_map.bin", words).unwrap();
}
