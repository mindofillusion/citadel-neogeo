//! Import de la disposition des huit thèmes. Le dictionnaire appartient à IR68.
use ir68_fps::detail;
fn main() {
    let raw = std::fs::read("wall_pixels.bin").unwrap();
    let (mut atlas, coverage) =
        detail::pack_compact(&raw, 55296, |i| (0x93 >> (i >> 15)) & 1, 74);
    let zoom=detail::contact_tiles::expand(&mut atlas, |i| (0x93 >> (i >> 15)) & 1);
    std::fs::write("extreme.bin", detail::contact_tiles::extreme_paired(&atlas)).unwrap();
    detail::verify(&raw, |i| (0x93 >> (i >> 15)) & 1, &atlas.0, &atlas.1, &atlas.2, 75);
    println!("Symmetric contact rows {}", detail::contact_tiles::symmetric_edges(&mut atlas));
    let (pages, words, centers)=atlas;
    std::fs::write("wall_zoom.bin", zoom).unwrap();
    let mut csv = String::from("theme;material;exact;eligible\n");
    for (i, c) in coverage.iter().enumerate() {
        csv.push_str(&format!("{};{};{};{}\n", i / 32, i % 32, c.exact, c.eligible));
    }
    std::fs::write("detail27.csv", csv).unwrap();
    std::fs::write("centers.bin", centers).unwrap();
    for (b, page) in pages.iter().enumerate() {
        std::fs::write(format!("wall{b}.bin"), page).unwrap();
    }
    std::fs::write("wall_map.bin", words).unwrap();
}
