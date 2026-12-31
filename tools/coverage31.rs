//! Host experiment for walls at depths 1..=208. The cartridge still uses
//! the angle flag. One byte per axis suffices after saturation to this range.
//! Each column stands for a five-pixel strip, sampled at x = 5*i + 2.
//! An odd face index means the wall normal is X, an even one means Y.
use ir68_fps::bake::ray;

pub type Table = [[[u8; 2]; 64]; 33];

pub fn bake() -> Table {
    let mut tab = [[[0; 2]; 64]; 33];
    let limit = |v:i16| ((v.unsigned_abs() as usize * 13 / 16).min(208)) as u8;
    for (angle, row) in tab.iter_mut().enumerate() {
        for (i, pair) in row.iter_mut().enumerate() {
            let r = ray(angle as u16, 5*i+2, 320, 208.);
            *pair = [limit(r.dy), limit(r.dx)];
        }
    }
    tab
}

/// Calculate once per view. A quarter turn swaps the axes. Reflection
/// around 45 degrees swaps them again and reverses the order of strips.
pub struct View<'a> {
    row: &'a [[u8; 2]; 64],
    reverse: usize,
    swap: usize,
}

impl<'a> View<'a> {
    pub fn new(table: &'a Table, angle: u8) -> Self {
        let q = usize::from(angle & 63);
        let reflected = q > 32;
        Self {
            row: &table[q.min(64-q)],
            reverse: if reflected { 63 } else { 0 },
            swap: usize::from((angle >> 6) & 1) ^ usize::from(reflected),
        }
    }

    pub fn threshold(&self, strip: usize, edge: usize) -> u8 {
        self.row[strip ^ self.reverse][(edge & 1) ^ self.swap]
    }
}

#[test]
fn every_angle_strip_and_axis_matches_full_ray_table() {
    let table = bake();
    assert_eq!(core::mem::size_of_val(&table), 4224);
    for angle in 0..=255 {
        let v = View::new(&table, angle);
        for strip in 0..64 {
            let r = ray(u16::from(angle), 5*strip+2, 320, 208.);
            for (axis, d) in [r.dy,r.dx].into_iter().enumerate() {
                let t = usize::from(v.threshold(strip, axis));
                let lim = 208 * d.unsigned_abs() as usize;
                assert!(t <= 208 && 256*t <= lim && (t == 208 || 256*(t+1) > lim),
                        "angle {angle} strip {strip} axis {axis} threshold {t}");
            }
        }
    }
}
