//! Import de la disposition des huit thèmes. Le dictionnaire appartient à IR68.
use ir68_fps::detail;
fn main() {
    let raw = std::fs::read("wall_pixels.bin").unwrap();
    let ((pages, words, centers), coverage) =
        detail::pack_report(&raw, 55296, |i| (0x93 >> (i >> 15)) & 1, 70);
    let mut csv = String::from("theme;material;exact;eligible\n");
    for (i, c) in coverage.iter().enumerate() {
        csv.push_str(&format!("{};{};{};{}\n", i / 32, i % 32, c.exact, c.eligible));
    }
    std::fs::write("detail26.csv", csv).unwrap();
    std::fs::write("wall2.bin", []).unwrap();
    std::fs::write("centers.bin", centers).unwrap();
    for (b, page) in pages.iter().enumerate() {
        std::fs::write(format!("wall{b}.bin"), page).unwrap();
    }
    std::fs::write("wall_map.bin", words).unwrap();
}
