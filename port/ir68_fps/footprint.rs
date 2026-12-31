//! Profils horizontaux pour bandes de cinq pixels. Génération de tables sur l'hôte.
//! Les positions sont exprimées en texels relatifs au rayon central.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Footprint {
    pub du: [i16; 5],
    pub filter: u8,
}
/// Modes lointains. Le pas est en centièmes de texel par pixel, suivi de
/// l'indice de la couche filtrée. Le code appelant fournit les six couches.
pub const FILTERS: [(u16, u8); 6] = [(135, 1), (185, 2), (255, 2), (335, 3), (450, 4), (650, 5)];

impl Footprint {
    pub const CENTER: Self = Self {
        du: [0; 5],
        filter: 0,
    };
    pub const TRIPLE: Self = Self {
        du: [-1, -1, 0, 1, 1],
        filter: 0,
    };

    /// Huit phases par texel et tranches de seize unités de profondeur.
    /// Les divisions signées arrondissent vers le bas pour les pixels à gauche.
    pub fn from_bin(bin: u16, phase: u8, focal: u16, filters: &[(u16, u8)]) -> Option<Self> {
        if phase >= 8 || focal == 0 {
            return None;
        }
        let z = 16 * i32::from(bin) + 8;
        let f = i32::from(focal);
        if 100 * z <= 104 * f {
            let du = core::array::from_fn(|i| {
                (((2 * i32::from(phase) + 1) * f + 16 * (i as i32 - 2) * z).div_euclid(16 * f))
                    as i16
            });
            return Some(Self { du, filter: 0 });
        }
        let &(step, filter) = filters
            .iter()
            .min_by_key(|&&(s, _)| (100 * i64::from(z) - i64::from(f) * i64::from(s)).abs())?;
        // Arrondi au pair, également aux demi-texels négatifs.
        let du = core::array::from_fn(|i| {
            let x = (i as i32 - 2) * i32::from(step);
            let q = x.div_euclid(100);
            let r = x.rem_euclid(100);
            (q + i32::from(r > 50 || (r == 50 && q % 2 != 0))) as i16
        });
        Some(Self { du, filter })
    }

    /// Une porte utilise des bords bloqués, un motif répétitif peut boucler.
    pub fn columns(self, u: u8, repeat: bool) -> [usize; 5] {
        self.du.map(|offset| {
            let n = i32::from(u) + i32::from(offset);
            if repeat {
                n.rem_euclid(64) as usize
            } else {
                n.clamp(0, 63) as usize
            }
        })
    }

    /// Index du profil de contact le plus proche par écart quadratique.
    /// Les égalités conservent le premier profil, y compris au centre.
    pub fn closest(self, options: &[Self]) -> Option<usize> {
        (0..options.len()).min_by_key(|&i| {
            self.du
                .iter()
                .zip(options[i].du)
                .map(|(&a, b)| (i64::from(a) - i64::from(b)).pow(2))
                .sum::<i64>()
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges() {
        assert_eq!(Footprint::TRIPLE.columns(0, false), [0, 0, 0, 1, 1]);
        assert_eq!(Footprint::TRIPLE.columns(0, true), [63, 63, 0, 1, 1]);
        assert_eq!(Footprint::TRIPLE.columns(63, false), [62, 62, 63, 63, 63]);
        assert_eq!(Footprint::CENTER.columns(63, true), [63; 5]);
    }
    #[test]
    fn boundaries() {
        assert!(Footprint::from_bin(0, 8, 219, &FILTERS).is_none());
        assert!(Footprint::from_bin(0, 0, 0, &FILTERS).is_none());
        assert!(Footprint::from_bin(16, 0, 219, &[]).is_none());
        assert_eq!(
            Footprint::from_bin(127, 0, 219, &FILTERS).unwrap().du,
            [-13, -6, 0, 6, 13]
        );
        assert_eq!(Footprint::CENTER.closest(&[]), None);
    }
    #[test]
    fn ordered_phases() {
        for focal in [128, 208, 219, 256, 512] {
            for b in 0..128 {
                let mut prev = [i16::MIN; 5];
                for phase in 0..8 {
                    let p = Footprint::from_bin(b, phase, focal, &FILTERS).unwrap();
                    assert_eq!(p.du[2], 0);
                    assert!(p.du.windows(2).all(|x| x[0] <= x[1]));
                    assert!(p.du.iter().zip(prev).all(|(&x, y)| x >= y));
                    prev = p.du;
                }
            }
        }
    }
}
