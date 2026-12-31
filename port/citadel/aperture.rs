//! Arrière-plan visible dans la découpe des portes. Les deux faces sont restaurées avant les collisions et la présentation.
use super::*;
const A: usize = 0x3c0000;
const D: usize = 0x3c0002;
use ir68_fps::opening::Window;
// Jusqu'à onze résultats contigus dans l'ancienne réserve de 32 impacts.
const BEHIND: usize = 0x10b200;
const WINDOW: usize = BEHIND + 11 * core::mem::size_of::<Hit>();
#[inline(never)]
unsafe fn visible() -> Window {
    ir68_fps::scene::opening(
        &*(HITS as *const [Hit; 64]),
        if word(0x10022e) == 0 { 11 } else { 7 },
        |h| {
            let x = h.u.abs_diff(32);
            match h.face & 62 {
                34 | 56 | 58 => x <= 20,
                40 => x <= 7,
                60 => x <= 13,
                62 => x <= 19,
                _ => false,
            }
        },
    )
}
#[inline(never)]
pub unsafe fn prepare(s: &Race) {
    let window = visible();
    (WINDOW as *mut Window).write(window);
    // Ancien impact 12, profondeur impossible, signature du relevé compact.
    wr((BEHIND + 96) as *mut u16, 0x5752);
    // gather a déjà consommé la liste primaire. Le fond ne fournit aucun objet.
    (&mut *(0x10c000 as *mut ir68_fps::Sight)).clear();
    if window.limit == 0 {
        return;
    }
    let rays = RAYS.0.as_ptr().cast::<Ray>().add(s.angle as usize * 64);
    let a = MAP + s.doors[0].front as usize;
    let b = MAP + s.doors[1].front as usize;
    let va = byte(a);
    let vb = byte(b);
    if s.moving[0] != 0 {
        wr(a as *mut u8, 32)
    }
    if s.moving[1] != 0 {
        wr(b as *mut u8, 38)
    }
    let mut j = 0;
    while let Some((_, ray)) = window.sample(j) {
        let hit = ir68_fps::cast(grid(), s.x, s.y, &*rays.add(ray as usize));
        (BEHIND as *mut Hit).add(j as usize).write(hit);
        j += 1;
    }
    if s.moving[1] != 0 {
        wr(b as *mut u8, vb)
    }
    if s.moving[0] != 0 {
        wr(a as *mut u8, va)
    }
}
#[inline(never)]
unsafe fn layer(s: &Race) -> u16 {
    let window = (WINDOW as *const Window).read();
    ir68_fps::scene::rear(
        window,
        BEHIND as *const Hit,
        display::pages(),
        21,
        &HEIGHT,
        display::wall_indices(s.theme),
        |h, m| {
            let pal = if h.depth >= 1050 || h.edge & 1 != 0 {
                48
            } else {
                16
            };
            ((pal + m) << 8)
                | (if m >= 29 {
                    32
                } else {
                    display::wall_bank(s.theme)
                })
                | (h.face & 1)
        },
        |v| reg(A, v),
        |v| reg(D, v),
    )
}
#[inline(never)]
pub unsafe fn paint(s: &mut Race) -> u16 {
    let n = if s.moving == [0, 0] { 0 } else { layer(s) };
    s.rear = n;
    let back = display::pages().back();
    ir68_fps::scene::shift(&mut s.shift, back, 21, n, |v| reg(A, v), |v| reg(D, v));
    n
}
