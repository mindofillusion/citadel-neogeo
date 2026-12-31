//! Adressage commun à la préparation des graphismes et à la cartouche.
use ir68_fps::planes::shared_banks;
pub const PLAN_BASE: usize = 360448;
pub const SHOTS: usize = 357376;
static INDEX: [[u16; 64]; 8] = shared_banks(24, 44);
#[inline(always)]
pub fn object(theme: usize, id: usize) -> usize {
    262144 + ((INDEX[theme & 7][id & 63] as usize) << 8)
}
const _: () = {
    assert!(262144 + (44 * 8 + 20) * 256 == SHOTS);
    assert!(SHOTS + 48 * 32 == 360448 - 1536);
    assert!(PLAN_BASE + 8 * ir68_fps::world::PER_THEME <= 524288);
};

pub const COMPASS: ir68_fps::dial::Dial = ir68_fps::dial::Dial::new(256, 64, 4, 4);
const _: () = assert!(COMPASS.end() + 12 <= 1376);
