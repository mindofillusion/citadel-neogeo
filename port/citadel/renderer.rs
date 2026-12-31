//! Direction d'une vue, du relevé de caméra à la page complète.
use super::*;
use ir68_fps::{
    attributes::Column, candidates::Candidates, intersections::RayCache, publication::Publication,
    view::Pose, WorldView,
};

type Cache = RayCache<64, 64, 1, 0>;
pub type Roles = Candidates<12, 12, 12>;
const CACHE: usize = 0x10dc00;
const DIRTY: usize = 0x10bf00;
const PAGES: usize = 0x10b600;
const STRIPS: usize = 0x10bc00;
const _: () = {
    assert!(PAGES + core::mem::size_of::<Publication>() <= 0x10b700);
    assert!(0x10b700 + 2 * core::mem::size_of::<ir68_fps::history::History>() <= STRIPS);
    assert!(STRIPS + 22 * core::mem::size_of::<Column>() <= 0x10bd00);
    assert!(0x10bd00 + core::mem::size_of::<Roles>() <= DIRTY);
    assert!(CACHE + core::mem::size_of::<Cache>() <= 0x10df00);
};

#[inline(always)]
pub unsafe fn page() -> &'static mut Publication {
    &mut *(PAGES as *mut Publication)
}
#[inline(always)]
pub unsafe fn lists() -> &'static mut Roles {
    &mut *(0x10bd00 as *mut Roles)
}
#[inline(always)]
pub unsafe fn strip(slot: u16, back: u16) -> &'static mut Column {
    &mut *((STRIPS as *mut Column).add((slot - 85 + if back == 0 { 0 } else { 11 }) as usize))
}
#[inline(always)]
pub fn invalidate() {
    reg(DIRTY, 1);
}
pub unsafe fn reset() {
    (PAGES as *mut Publication).write(const { Publication::new() });
    (CACHE as *mut Cache).write(const { Cache::new(0) });
    (0x10bd00 as *mut Roles).write(const { Roles::new() });
    (STRIPS as *mut [Column; 22]).write([const { Column::new() }; 22]);
    reg(DIRTY, 0);
    reg(DIRTY + 2, 0xffff);
}
#[inline(always)]
pub unsafe fn camera(s: &Race) -> WorldView {
    // Axe optique au centre du joueur. Conserver les portes et le tir sur
    // le repère du niveau Q8 même quand une silhouette sort du champ.
    let pose = Pose {
        x: s.x,
        y: s.y,
        angle: s.angle as u8,
    };
    let (cos, sin) = (sine(s.angle + 64), sine(s.angle));
    match pose.camera(grid(), (cos, sin), 0, |x, y| x * y) {
        Some(camera) => camera.view,
        None => {
            let p = ir68_fps::WorldPoint { x: s.x, y: s.y };
            WorldView {
                eye: p,
                player: p,
                cos,
                sin,
            }
        }
    }
}

#[inline(never)]
pub unsafe fn cast(s: &Race, first: usize) {
    let sight = &mut *(0x10c000 as *mut ir68_fps::Sight);
    let hits = &mut *(HITS as *mut [Hit; 64]);
    let cache = &mut *(CACHE as *mut Cache);
    let eye = camera(s).eye;
    let key = Pose {
        x: eye.x,
        y: eye.y,
        angle: s.angle as u8,
    };
    if first == 0 {
        if page().begin().is_none() {
            page().cancel();
            page().begin();
        }
        if word(DIRTY) != 0 {
            cache.invalidate();
            reg(DIRTY, 0);
        }
        let stable =
            word(DIRTY + 2) == key.x && word(DIRTY + 4) == key.y && word(DIRTY + 6) == s.angle;
        if stable {
            if let Some(saved) = cache.recall(0, key, sight) {
                core::ptr::copy_nonoverlapping(saved.as_ptr(), hits.as_mut_ptr(), 64);
                reg(DIRTY + 8, 2);
                return;
            }
        }
        reg(DIRTY + 2, key.x);
        reg(DIRTY + 4, key.y);
        reg(DIRTY + 6, s.angle);
        reg(DIRTY + 8, stable as u16);
        sight.clear();
    } else if word(DIRTY + 8) == 2 {
        return;
    }
    let rays = RAYS.0.as_ptr().cast::<Ray>().add((key.angle as usize) << 6);
    strip::ir68_fps_strip32(
        grid(),
        &*rays.add(first).cast::<[Ray; 32]>(),
        &mut *hits.as_mut_ptr().add(first).cast::<[Hit; 32]>(),
        sight,
        ((key.x as u32) << 16) | key.y as u32,
    );
    if first != 0 && word(DIRTY + 8) == 1 {
        cache.store(0, key, hits, sight);
    }
}

#[inline(never)]
pub unsafe fn geometry(s: &mut Race) {
    cast(s, 0);
    display::ground(s);
    cast(s, 32);
    objects::prepare(s);
    if s.moving != [0, 0] {
        aperture::prepare(s);
    }
    wr(&mut s.phase, 2);
}

#[inline(never)]
pub unsafe fn paint(s: &mut Race) {
    display::walls(s);
    objects::draw(s);
    s.phase = 3;
}
