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
    let (mut lo, mut hi) = (64u16, 0u16);
    for i in 0..64u16 {
        let h = &*(HITS as *const Hit).add(i as usize);
        let x = h.u.abs_diff(32);
        if match h.face & 62 {
            34 | 56 | 58 => x <= 20,
            40 => x <= 7,
            60 => x <= 13,
            62 => x <= 19,
            _ => false,
        } {
            lo = lo.min(i);
            hi = i + 1;
        }
    }
    Window::clipped(lo, hi, if word(0x10022e) == 0 { 11 } else { 7 })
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
    let mut j = 0usize;
    while let Some((lo, _)) = window.sample(j as u16) {
        let h = &*(BEHIND as *const Hit).add(j);
        let slot = 21 + j;
        let height = *HEIGHT.get_unchecked(h.depth as usize) as u16;
        let out = display::pages().height.get_unchecked_mut(slot);
        *out = 0;
        if height != 0 {
            *out = ((384 + (height >> 1)) << 7) | 16;
            let m = ((h.face & 62) >> 1) - 1;
            let tile = ((m as usize) << 10) + ((h.u as usize) << 4);
            let pal = if h.depth >= 1050 || h.edge & 1 != 0 {
                48
            } else {
                16
            };
            let attr = ((pal + m) << 8) | (if m>=29 {32} else {display::wall_bank(s.theme)}) | (h.face & 1);
            let v = slot as u16 + display::pages().back();
            reg(A, 0x8000 + v);
            reg(D, 0xe00 | (height - 1));
            reg(A, 0x8400 + v);
            reg(D, (lo as u16 * 5) << 7);
            reg(A, v << 6);
            let mut k = 0;
            while k < 16 {
                reg(D,u16::from_be(display::wall_indices(s.theme).add(tile+k as usize).read()));
                reg(D, attr);
                k += 1;
            }
        }
        j += 1;
    }
    j as u16
}
#[inline(never)]
pub unsafe fn paint(s: &mut Race) -> u16 {
    let n = if s.moving == [0, 0] { 0 } else { layer(s) };
    s.rear = n;
    let back = display::pages().back();
    let shift = if back == 0 {
        &mut s.shift[0]
    } else {
        &mut s.shift[1]
    };
    if *shift != n {
        *shift = n;
        reg(A, 0x8400 + back + 21 + n);
        let mut i = 0;
        while i < 64 {
            reg(D, (i * 5) << 7);
            i += 1;
        }
    }
    n
}
