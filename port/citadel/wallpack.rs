//! Import de la disposition des huit thèmes. Le dictionnaire appartient à IR68.
#[path = "../ir68_fps/relief.rs"]
mod relief;
fn main() {
    let raw = std::fs::read("wall_pixels.bin").unwrap();
    let (pages, words) =
        relief::pack(&raw, [55296,55296,8192], |i| {
            (0x93 >> (i >> 15)) & 1
        });
    for (b, page) in pages.iter().enumerate() {
        std::fs::write(format!("wall{b}.bin"), page).unwrap();
    }
    std::fs::write("wall_map.bin", words).unwrap();
}
