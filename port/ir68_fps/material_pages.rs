//! Regroupement de motifs par page, sans changer l'ordre des indices logiques.
#[path = "../ir68_2d/src/tile_pages.rs"]
pub mod tile_pages;
use std::vec::Vec;
use tile_pages::{pack, Error, PAGE, TILE};

/// Pages physiques consécutives à partir de zéro. Une tuile peut partager
/// son dessin dans sa page, jamais ses bits hauts avec une autre page.
pub fn dictionary<const N: usize>(
    source: &[u8],
    capacities: [usize; N],
    mut bank: impl FnMut(usize) -> usize,
) -> Result<([Vec<u8>; N], Vec<u8>), Error> {
    if source.is_empty() || source.len() % TILE != 0 {
        return Err(Error::BadBlock);
    }
    if N > 16 || capacities.iter().any(|&v| v > PAGE) {
        return Err(Error::BadPage);
    }
    let mut groups: [Vec<u8>; N] = std::array::from_fn(|_| Vec::new());
    let mut order = Vec::with_capacity(source.len() / TILE);
    for (i, tile) in source.chunks_exact(TILE).enumerate() {
        let b = bank(i);
        let chunk = groups.get_mut(b).ok_or(Error::BadPage)?;
        order.push((b, chunk.len() / TILE * 2));
        chunk.extend_from_slice(tile);
    }
    let mut words: [Vec<u8>; N] = std::array::from_fn(|_| Vec::new());
    for (b, group) in groups.iter_mut().enumerate() {
        if group.is_empty() {
            continue;
        }
        let packed = pack(group, 1, b * PAGE)?;
        if packed.planes.len() / TILE > capacities[b] {
            return Err(Error::Full);
        }
        *group = packed.planes;
        words[b] = packed.words;
    }
    let mut out = Vec::with_capacity(order.len() * 2);
    for (b, p) in order {
        out.extend_from_slice(&words[b][p..p + 2]);
    }
    Ok((groups, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interleaved_pages() {
        let mut src = [0; 5 * TILE];
        src[2 * TILE] = 1;
        let (p, w) = dictionary(&src, [2, 1, 0], |i| i & 1).unwrap();
        assert_eq!(p.map(|s| s.len()), [2 * TILE, TILE, 0]);
        assert_eq!(w, [0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(dictionary(&src, [1, 1], |i| i & 1), Err(Error::Full));
        assert_eq!(dictionary(&src, [10], |_| 1), Err(Error::BadPage));
    }
}
