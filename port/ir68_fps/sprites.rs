//! Placement, profondeur, sélection de silhouette et émission SCB Neo Geo.
use crate::{
    attributes::{Attributes, Column},
    billboard::{self, Frame},
    lookup,
    rank::Ranked,
    Hit, Pages,
};

/// Résultats de la projection groupée. Les identifiants sont opaques pour IR68.
#[repr(C)]
pub struct Projected<const N: usize> {
    pub p: [[i32; 3]; N],
    pub xy: [u32; N],
    pub id: [u16; N],
    pub cell: [u16; N],
    pub rank: [Ranked; N],
}

/// Zone temporaire pour les points avant tri. Les trois mots restent au jeu.
#[repr(C)]
pub struct Scratch<const N: usize> {
    pub input: [[i16; 2]; N],
    pub xs: [i32; N],
    pub info: [[u16; 3]; N],
}

#[derive(Clone, Copy)]
pub enum Anchor {
    Floor,
    Ceiling,
    Full,
    Projectile,
}
#[inline(always)]
pub fn extent<const MID: i16>(half: i16, anchor: Anchor) -> (i16, i16) {
    match anchor {
        Anchor::Floor => (half, MID),
        Anchor::Ceiling => (half, MID - half),
        Anchor::Full => (half * 2, MID - half),
        Anchor::Projectile => {
            let s = (half >> 1).clamp(8, 32);
            (s, MID - s / 2)
        }
    }
}

/// Tables indexées par hauteur projetée. Les bases sont en tuiles C.
#[derive(Clone, Copy)]
pub struct Shape {
    pub tile: usize,
    pub width: u16,
    pub rows: u16,
    pub height: i16,
}
impl Shape {
    #[inline(always)]
    pub fn tall(base: usize, f: Frame) -> Self {
        Self {
            tile: base + f.offset as usize,
            width: f.size >> 1,
            rows: f.rows,
            height: f.height() as i16,
        }
    }
    #[inline(always)]
    pub fn square(base: usize, f: lookup::Frame) -> Self {
        Self {
            tile: base + f.offset as usize,
            width: f.pixels as u16,
            rows: f.tiles as u16,
            height: f.pixels as i16,
        }
    }
}
/// Règle de changement d'échelle. Le plan proche ne touche que la grande banque.
#[derive(Clone, Copy)]
pub struct Lod {
    pub switch: i16,
    pub near: u16,
}
impl Lod {
    #[inline(always)]
    pub fn select(
        self,
        size: i16,
        z: u16,
        extended: bool,
        small: impl FnOnce() -> Shape,
        large: impl FnOnce() -> Shape,
    ) -> Option<Shape> {
        if size <= 0 {
            return None;
        }
        if extended && size >= self.switch {
            if z < self.near {
                return None;
            }
            Some(large())
        } else {
            Some(small())
        }
    }
}
pub const BANDS: [u8; 320] = lookup::bands(64);
#[inline(always)]
pub fn depth(hits: &[Hit; 64], x: u16) -> u16 {
    if x >= 320 {
        return 0;
    }
    // La table est calculée à la compilation pour 64 rayons.
    const MAP: &[u8; 320] = &BANDS;
    unsafe {
        hits.get_unchecked(*MAP.get_unchecked(x as usize) as usize)
            .depth
    }
}
/// Émet les bandes visibles de gauche à droite, du dernier emplacement libre
/// vers le premier. Un emplacement réservé au fond n'est jamais réutilisé.
#[inline(always)]
pub fn draw(
    shape: Shape,
    x: i16,
    top: i16,
    size: i16,
    z: u16,
    mut slot: u16,
    limit: u16,
    hits: &[Hit; 64],
    mut emit: impl FnMut(u16, usize, i16, i16, u16),
) -> u16 {
    let Shape {
        tile,
        width,
        rows,
        height,
    } = shape;
    let left = x.wrapping_sub((width >> 1) as i16);
    if left >= 320 || left.wrapping_add(width as i16) <= 0 {
        return slot;
    }
    let y = top + (size - height) / 2;
    billboard::strips(
        x,
        z,
        width,
        |px| depth(hits, px),
        |mut i, end| {
            while i < end && slot > limit {
                slot -= 1;
                emit(
                    slot,
                    tile + (i * rows) as usize,
                    left + (i << 4) as i16,
                    y,
                    rows,
                );
                i += 1;
            }
        },
    );
    slot
}
#[inline(always)]
pub fn hide_tail(heights: &mut [u16; 96], mut end: u16, first: u16) {
    while end > first && end <= 96 {
        end -= 1;
        heights[end as usize] = 0;
    }
}
/// # Safety
/// slot dans la réserve [FIRST,96[, back dans {0,96}, sorties VRAM exclusives.
/// Le motif doit tenir dans une page de 65 536 tuiles et dans 32 lignes.
#[inline(always)]
pub unsafe fn column<const FIRST: u16>(
    pages: &mut Pages,
    cache: &mut Column,
    slot: u16,
    tile: usize,
    pal: u16,
    x: i16,
    y: i16,
    h: u16,
    mut address: impl FnMut(u16),
    mut data: impl FnMut(u16),
    stride: impl FnMut(u16),
) {
    scaled_column::<FIRST>(pages,cache,slot,tile,pal,x,y,h,0xfff,address,data,stride)
}

/// # Safety
/// Contrat de column. Les douze bits bas de zoom contiennent SCB2.
#[inline(always)]
pub unsafe fn scaled_column<const FIRST: u16>(
    pages: &mut Pages,
    cache: &mut Column,
    slot: u16,
    tile: usize,
    pal: u16,
    x: i16,
    y: i16,
    h: u16, zoom:u16,
    mut address: impl FnMut(u16),
    mut data: impl FnMut(u16),
    stride: impl FnMut(u16),
) {
    debug_assert!(slot >= FIRST && slot < 96 && h > 0 && h <= 32);
    *pages.height.get_unchecked_mut(slot as usize) = 496u16.wrapping_sub(y as u16) << 7 | h;
    let slot = slot + pages.back();
    address(0x8000 + slot);
    data(zoom);
    address(0x8400 + slot);
    data((x as u16) << 7);
    address(slot << 6);
    let attr = (pal << 8) | (((tile >> 16) as u16) << 4);
    cache.write(
        h,
        Attributes::uniform(attr),
        |j| tile as u16 + j,
        stride,
        data,
    );
}

/// Sépare les deux caches, y compris lorsque la porte décale la première bande.
#[inline(always)]
pub const fn cache_index<const FIRST: u16>(slot: u16, back: u16) -> usize {
    (slot - FIRST + if back == 0 { 0 } else { 96 - FIRST }) as usize
}

/// Le tir exige une cible strictement devant le mur. Le dessin accepte
/// l'égalité, pour les éléments posés contre une paroi.
#[inline(always)]
pub fn visible(hits: &[Hit; 64], columns: &[u8; 320], x: i16, z: u16) -> bool {
    if x < 0 || x >= 320 {
        return false;
    }
    let i = unsafe { *columns.get_unchecked(x as usize) };
    i < 64 && unsafe { hits.get_unchecked(i as usize).depth > z }
}
