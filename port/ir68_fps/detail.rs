//! Dictionnaire partagé de textures 64². Hors cible, sans données propres au jeu.
//! Deux banques de tuiles peuvent employer le même identifiant si leurs
//! quatre échantillons centraux coïncident. Le zoom lit ce centre dans P.
#[path = "footprint.rs"]
pub mod footprint;
use footprint::Footprint;
use ir68_3d::tiles::sprite;
use std::{collections::BTreeMap, vec, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Pattern {
    tail: bool,
    left: u16,
    right: u16,
}
fn sample(p: u16, y: usize) -> u8 {
    ((p >> (12 - 4 * y)) & 15) as u8
}
fn tile(c: u16, p: Pattern) -> [u8; 128] {
    sprite(&std::array::from_fn(|i| {
        if p.tail && i >= 240 {
            return 0;
        }
        let column = match i % 16 {
            2 | 4 => p.left,
            12 | 14 => p.right,
            _ => c,
        };
        sample(column, i / 64)
    }))
    .unwrap()
}
fn flat(c: u16, tail: bool) -> Pattern {
    Pattern {
        tail,
        left: c,
        right: c,
    }
}
fn weight(c: u16, p: Pattern, n: usize) -> usize {
    n * (0..4)
        .map(|y| {
            let v = sample(c, y);
            [p.left, p.right]
                .iter()
                .filter(|&&s| sample(s, y) != v)
                .count()
        })
        .sum::<usize>()
}
/// Chaque banque réserve les tuiles 0..256 aux paires du zoom 2×.
/// Les 16 premières servent aussi pour les aplats du zoom 4× (vue retournée).
/// Renvoie les pages C, la table de tuiles et les centres, en ordre 68000.
/// La capacité inclut les 256 tuiles réservées. Les ex aequo sont stables.
pub fn pack(
    src: &[u8],
    capacity: usize,
    bank: impl Fn(usize) -> usize,
) -> ([Vec<u8>; 2], Vec<u8>, Vec<u8>) {
    pack_checked(src, capacity, bank, 0)
}
pub fn pack_checked(
    src: &[u8],
    capacity: usize,
    bank: impl Fn(usize) -> usize,
    min_percent: u8,
) -> ([Vec<u8>; 2], Vec<u8>, Vec<u8>) {
    assert!(src.len() % 4096 == 0 && (256..=65536).contains(&capacity));
    let px: Vec<u16> = src
        .chunks_exact(4)
        .map(|s| {
            s.iter().fold(0, |v, &p| {
                assert!(p < 16);
                (v << 4) | p as u16
            })
        })
        .collect();
    let mut groups = BTreeMap::<u16, [BTreeMap<Pattern, usize>; 2]>::new();
    let mut requested = Vec::new();
    for (i, &c) in px.iter().enumerate() {
        let x = (i / 16) % 64;
        let b = bank(i);
        assert!(
            b < 2 && b == bank(i - (i % 16)),
            "bank changes inside wall strip"
        );
        let cols = Footprint::TRIPLE.columns(x as u8, false);
        let base = i - 16 * x;
        let p = Pattern {
            tail: i % 16 == 15,
            left: px[base + 16 * cols[0]],
            right: px[base + 16 * cols[4]],
        };
        *groups.entry(c).or_default()[b].entry(p).or_default() += 1;
        requested.push((b, c, p));
    }
    let mut pages: [Vec<u8>; 2] = std::array::from_fn(|_| vec![]);
    let mut centers = vec![0u8; 512];
    for page in &mut pages {
        for v in 0..256 {
            page.extend(
                sprite(&std::array::from_fn(|i| {
                    if matches!(i % 16, 13 | 11 | 7 | 3 | 1) {
                        (v & 15) as u8
                    } else if i < 128 {
                        (v >> 4) as u8
                    } else {
                        (v & 15) as u8
                    }
                }))
                .unwrap(),
            );
        }
    }
    // Par centre et par banque, garantir une solution exacte pour chaque
    // extrémité. Lorsqu'il reste plusieurs motifs, réserver le centre seul.
    let mut queue = Vec::new();
    let mut choices = BTreeMap::new();
    for (c, banks) in groups {
        let mut rank: [Vec<(usize, Pattern)>; 2] = Default::default();
        for (b, patterns) in banks.iter().enumerate() {
            for tail in [false, true] {
                let set: Vec<_> = patterns.iter().filter(|(p, _)| p.tail == tail).collect();
                if set.is_empty() {
                    continue;
                }
                let base = if set.len() == 1 {
                    *set[0].0
                } else {
                    flat(c, tail)
                };
                rank[b].push((usize::MAX / 4, base));
                for (&p, &n) in set {
                    if p != base {
                        rank[b].push((weight(c, p, n), p))
                    }
                }
            }
            rank[b].sort_unstable_by(|a, b| b.cmp(a));
        }
        for j in 0..rank[0].len().max(rank[1].len()) {
            let score = rank
                .iter()
                .filter_map(|r| r.get(j))
                .map(|v| v.0)
                .sum::<usize>();
            queue.push((score, c, j));
        }
        choices.insert(c, rank);
    }
    queue.sort_unstable_by(|a, b| b.cmp(a));
    let mut ids = BTreeMap::new();
    for (score, c, j) in queue {
        let id = centers.len() / 2;
        if id == capacity {
            assert!(
                score < usize::MAX / 4,
                "insufficient space for exact centers"
            );
            break;
        }
        centers.extend(c.to_be_bytes());
        for b in 0..2 {
            let p = if let Some(&(_, p)) = choices[&c][b].get(j) {
                ids.insert((b, c, p), id as u16);
                p
            } else {
                flat(c, false)
            };
            pages[b].extend(tile(c, p));
        }
    }
    centers.resize(capacity * 2, 0);
    let mut words = Vec::new();
    for (b, c, p) in requested {
        let id = ids
            .get(&(b, c, p))
            .unwrap_or_else(|| &ids[&(b, c, flat(c, p.tail))]);
        words.extend(id.to_be_bytes());
    }
    verify(src, bank, &pages, &words, &centers, min_percent);
    (pages, words, centers)
}
/// Relire les vrais plans C et les centres P à chaque fabrication d'atlas.
/// Un repli peut répéter l'échantillon central, jamais un voisin étranger.
/// min_percent est la part minimale de groupes non uniformes à trois colonnes.
pub fn verify(
    src: &[u8],
    bank: impl Fn(usize) -> usize,
    pages: &[Vec<u8>; 2],
    words: &[u8],
    centers: &[u8],
    min_percent: u8,
) -> (usize, usize) {
    assert!(min_percent <= 100 && src.len() % 4096 == 0 && words.len() * 2 == src.len());
    fn pixel(page: &[u8], id: usize, x: usize, y: usize) -> u8 {
        let start = 128 * id + 64 * (1 - x / 8) + 4 * y;
        let planes = &page[start..start + 4];
        [0, 2, 1, 3].iter().enumerate().fold(0, |v, (shift, &k)| {
            v | (((planes[k] >> (x % 8)) & 1) << shift)
        })
    }
    let mut total = 0usize;
    let mut rich = 0usize;
    for page in pages {
        for id in 0..256 {
            for y in 0..16 {
                for x in [2, 4, 8, 12, 14] {
                    assert_eq!(
                        pixel(page, id, x, y),
                        if y < 8 { id as u8 >> 4 } else { id as u8 & 15 }
                    );
                    assert_eq!(pixel(page, id, 15 - x, y), id as u8 & 15);
                }
            }
        }
    }
    for (i, w) in words.chunks_exact(2).enumerate() {
        let id = u16::from_be_bytes([w[0], w[1]]) as usize;
        assert!(id >= 256);
        let page = &pages[bank(i)];
        let mut exact = true;
        let mut flat = true;
        for j in 0..4 {
            let at = i * 4 + j;
            let c = src[at];
            let u = at / 64 % 64;
            let left = if u > 0 { src[at - 64] } else { c };
            let right = if u < 63 { src[at + 64] } else { c };
            assert_eq!(centers[2 * id + j / 2] >> ((1 - j % 2) * 4) & 15, c);
            for x in 0..16 {
                let v = pixel(page, id, x, 4 * j);
                let tap = match x {
                    2 | 4 => left,
                    12 | 14 => right,
                    _ => c,
                };
                exact &= v == tap;
                flat &= v == c;
                for y in 1..4 {
                    let transparent = at % 64 == 63 && y == 3;
                    assert_eq!(
                        pixel(page, id, x, 4 * j + y),
                        if transparent { 0 } else { v }
                    );
                }
            }
        }
        assert!(exact || flat, "invalid horizontal samples in group {i}");
        total += usize::from(!(exact && flat));
        rich += usize::from(!flat);
    }
    assert!(
        rich * 100 >= total * min_percent as usize,
        "insufficient texture detail {rich}/{total}"
    );
    (rich, total)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic(expected = "insufficient texture detail")]
    fn rejects_flattening() {
        let mut pixels = [0; 4096];
        pixels[64..128].fill(9);
        let _ = pack_checked(&pixels, 260, |_| 0, 100);
    }
    #[test]
    #[should_panic(expected = "bank changes")]
    fn rejects_split_bank() {
        let _ = pack(&[0; 4096], 400, |i| i & 1);
    }
    #[test]
    fn both_pages_share_centers() {
        let v: Vec<u8> = (0..8192).map(|i| ((i / 64 + i % 4) % 16) as u8).collect();
        let (pages, ids, table) = pack(&v, 512, |i| i / 1024);
        assert!(pages.iter().all(|p| p.len() <= 512 * 128));
        for (p, w) in v.chunks_exact(4).zip(ids.chunks_exact(2)) {
            let at = u16::from_be_bytes(w.try_into().unwrap()) as usize * 2;
            assert_eq!(table[at..at + 2], [16 * p[0] + p[1], 16 * p[2] + p[3]]);
        }
    }
    #[test]
    fn shortage_preserves_column() {
        let mut pixels = [0; 4096];
        pixels[64..128].fill(9);
        let (page, ids, _) = pack(&pixels, 260, |_| 0);
        let id = u16::from_be_bytes(ids[..2].try_into().unwrap()) as usize;
        assert_eq!(&page[0][128 * id..128 * (id + 1)], &[0; 128]);
    }
    #[test]
    #[should_panic(expected = "insufficient space")]
    fn rejects_overflow() {
        pack(&[0; 4096], 257, |_| 0);
    }
    #[test]
    #[should_panic]
    fn rejects_bad_color() {
        pack(&[16; 4096], 300, |_| 0);
    }
    #[test]
    fn tail_clears_all_columns() {
        assert_eq!(
            tile(65535, flat(65535, true)),
            sprite(&std::array::from_fn(|i| if i < 240 { 15 } else { 0 })).unwrap()
        );
    }
}
