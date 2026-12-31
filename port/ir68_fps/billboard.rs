//! Atlas de silhouettes 1:2. Même contrat de découpe au four et sur la console.
use crate::{view::visible_runs, Placement};

#[derive(Copy, Clone, Default, PartialEq, Debug)]
#[repr(C)]
pub struct Frame {
    pub offset: u16,
    pub size: u16,
    pub rows: u16,
    pub strips: u16,
}

impl Frame {
    pub const fn new(offset: u16, size: u16) -> Self {
        assert!(size >= 4 && size <= 512 && size % 4 == 0);
        Self {
            offset,
            size,
            rows: (if size > 224 { 224 } else { size } + 15) / 16,
            strips: (size + 31) / 32,
        }
    }
    pub const fn end(self) -> u16 {
        self.offset + self.rows * self.strips
    }
    /// Découper au centre pour les plans verticaux dépassant la hauteur écran.
    pub const fn height(self) -> u16 {
        if self.size > 224 {
            224
        } else {
            self.size
        }
    }
    pub fn texel(self, x: usize, y: usize, h: usize) -> Option<usize> {
        let size = self.size as usize;
        if x >= size / 2 || y >= self.height() as usize {
            return None;
        }
        let v = y + (size - self.height() as usize) / 2;
        Some((v * h / size) * 32 + x * 64 / size)
    }
}

/// Indice direct par taille souhaitée. À égalité choisir le dessin supérieur.
pub const fn atlas<const N: usize>(sizes: &[usize]) -> [Frame; N] {
    assert!(!sizes.is_empty() && N > 0);
    let mut out = [Frame::new(0, 8); N];
    let (mut i, mut k, mut offset) = (0, 0, 0);
    while i < sizes.len() {
        let w = sizes[i];
        let f = Frame::new(offset, w as u16);
        let stop = if i + 1 == sizes.len() {
            N
        } else {
            assert!(w < sizes[i + 1]);
            (w + sizes[i + 1] + 1) / 2
        };
        while k < stop && k < N {
            out[k] = f;
            k += 1;
        }
        offset = f.end();
        i += 1;
    }
    out
}

/// Une unité de découpe = une bande de 16 px. Tester le milieu de sa
/// partie utile et conserver son indice original même si le pivot sort.
#[inline(always)]
pub fn strips(
    x: i16,
    depth: u16,
    width: u16,
    mut wall: impl FnMut(u16) -> u16,
    emit: impl FnMut(u16, u16),
) {
    let count = (width + 15) >> 4;
    let left = x - ((width >> 1) as i16);
    visible_runs(
        Placement { center: 0, depth },
        0,
        count,
        count,
        |i| {
            let dx = i << 4;
            let center = left + (dx + ((width - dx).min(16) >> 1)) as i16;
            if center < 0 || center >= 320 {
                0
            } else {
                wall(center as u16)
            }
        },
        emit,
    )
}

#[cfg(test)]
mod tests {
    extern crate std;
    use self::std::vec::Vec;
    use super::*;
    #[test]
    fn pivot_off_screen_keeps_texture_indices() {
        let mut spans = Vec::new();
        strips(-6, 200, 64, |_| 201, |a, b| spans.push((a, b)));
        assert_eq!(spans, [(2, 4)]);
    }
    #[test]
    fn wall_in_front_splits_a_strip_run() {
        let mut spans = Vec::new();
        strips(
            160,
            150,
            80,
            |x| if x == 160 { 149 } else { 151 },
            |a, b| spans.push((a, b)),
        );
        assert_eq!(spans, [(0, 2), (3, 5)]);
    }
    #[test]
    fn tall_shapes_are_cropped_without_squashing() {
        let f = Frame::new(0, 352);
        assert_eq!((f.strips, f.rows), (11, 14));
        assert_eq!(f.texel(0, 0, 64), Some(11 * 32));
        assert_eq!(f.texel(175, 223, 64), Some(52 * 32 + 31));
        assert_eq!(f.texel(176, 0, 64), None);
    }
    #[test]
    fn packing_has_no_overlaps() {
        let f = atlas::<129>(&crate::lookup::SIZES);
        assert_eq!(f[128].end(), 132);
        for p in f.windows(2) {
            assert!(p[0] == p[1] || p[0].end() == p[1].offset);
        }
    }
}
