//! Direction d'une vue, du relevé de caméra à la page complète.
use super::*;
use ir68_fps::{
    attributes::RunCache as Column, candidates::Candidates, intersections::RayCache, publication::Publication,
    view::Pose, WorldView,
};
use ir68_fps::{
    scene::{self, RayPass},
    sprites,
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
    assert!(STRIPS + 22 * core::mem::size_of::<Column>() <= 0x10bcf0);
    assert!(0x10bcf0 + core::mem::size_of::<sprites::Foreground>() <= 0x10bd00);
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
    &mut *((STRIPS as *mut Column).add(sprites::cache_index::<85>(slot, back)))
}
#[inline(always)]
pub fn invalidate() {
    unsafe {
        (&mut *(DIRTY as *mut RayPass)).invalidate();
    }
}
pub unsafe fn reset() {
    (PAGES as *mut Publication).write(const { Publication::new() });
    (CACHE as *mut Cache).write(const { Cache::new(0) });
    (0x10bd00 as *mut Roles).write(const { Roles::new() });
    (STRIPS as *mut [Column; 22]).write([const { Column::new() }; 22]);
    (DIRTY as *mut RayPass).write(RayPass::new());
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
    scene::centered(pose, cos, sin)
}
#[inline(never)]
pub unsafe fn cast(s: &Race, first: usize) {
    let sight = &mut *(0x10c000 as *mut ir68_fps::Sight);
    let hits = &mut *(HITS as *mut [Hit; 64]);
    let cache = &mut *(CACHE as *mut Cache);
    let key = Pose {
        x: s.x,
        y: s.y,
        angle: s.angle as u8,
    };
    if first == 0 && page().begin().is_none() {
        page().cancel();
        page().begin();
    }
    (&mut *(DIRTY as *mut RayPass)).half(
        first != 0,
        key,
        cache,
        hits,
        sight,
        |offset, dst, seen, pose| {
            let rays = RAYS
                .0
                .as_ptr()
                .cast::<Ray>()
                .add(((key.angle as usize) << 6) + offset);
            strip::ir68_fps_strip32(grid(), &*rays.cast::<[Ray; 32]>(), dst, seen, pose);
        },
    );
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
