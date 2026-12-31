//! Adressage commun à la préparation des graphismes et à la cartouche.
use ir68_fps::planes::shared_banks;
pub const PLAN_BASE: usize = 360448;
pub const SHOTS: usize = 357376;
static INDEX: [[u16; 64]; 8] = shared_banks(24, 44);
#[inline(always)]
pub fn object(theme: usize, id: usize) -> usize {
    262144 + INDEX[theme & 7][id & 63] as usize * 132
}
const _: () = {
    assert!(262144 + (44 * 8 + 20) * 256 == SHOTS);
    assert!(SHOTS + 48 * 32 == 360448 - 1536);
    assert!(PLAN_BASE + 8 * ir68_fps::world::PER_THEME <= 524288);
};

pub const COMPASS: ir68_fps::dial::Dial = ir68_fps::dial::Dial::new(256, 64, 4, 4);
const _: () = assert!(COMPASS.end() + 12 <= 1376);

pub const LARGE: [usize; 10] = [144, 160, 176, 192, 208, 224, 256, 288, 320, 352];
pub const fn large(theme: usize, id: usize) -> usize {
    311296 + ((5 * theme + id) << 10)
}
const _: () = {
    assert!(262144 + 372 * 132 <= large(0, 0));
    assert!(large(7, 4) + 1024 <= SHOTS);
};

/// 80 silhouettes de 128 tuiles dans chacune des deux pages des murs.
#[inline(always)]
pub fn actor(theme: usize,id:usize)->usize {
    (theme>>2)*65536+55296+(((theme&3)*20+id-44)<<7)
}

/// 32 poses mobiles, trois largeurs. Les numéros restent dans C2.
#[inline(always)]
pub fn walking(theme: usize,id:usize,n:usize)->usize {
    let pose = pose(theme,id);
    131072 + pose*240 + match n {4=>0,5=>64,6=>144,_=>return actor(theme,id)}
}
const _: () = assert!(131072+32*240 <= 139264);

pub const fn pose(theme:usize,id:usize)->usize {
    (theme<<2) | (((id-44)>>2)&2) | (id&1)
}
pub const fn trimmed(index:usize)->usize {
    SHOTS+48*32+(index-1)*80
}
const _: () = assert!(352256+5120==SHOTS && trimmed(19)+80<=PLAN_BASE);
