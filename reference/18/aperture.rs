//! Arrière-plan visible dans la découpe des portes. Les deux faces sont restaurées avant les collisions et la présentation.
use super::*;
const A: usize = 0x3c0000;
const D: usize = 0x3c0002;
// Après le tri, la liste des cases visibles est libre. Les 32 rayons
// pairs réemploient la zone de tri pour un second plan sans allocation.
const BEHIND: usize = 0x10b200;
#[inline(never)]
pub unsafe fn prepare(s: &Race) {
    let rays = RAYS.0.as_ptr().cast::<Ray>().add(s.angle as usize * 64);
    let half = 0x10d200 as *mut Ray;
    let mut i = 0;
    while i < 32 {
        half.add(i).write(rays.add(i * 2).read());
        i += 1;
    }
    let a = s.doors[0].front as usize + MAP;
    let b = s.doors[1].front as usize + MAP;
    let va = byte(a);
    let vb = byte(b);
    if s.moving[0] != 0 {
        wr(a as *mut u8, 32);
    }
    if s.moving[1] != 0 {
        wr(b as *mut u8, 38);
    }
    let seen = &mut *(0x10c000 as *mut ir68_fps::Sight);
    seen.clear();
    strip::ir68_fps_strip32(
        grid(),
        &*half.cast::<[Ray; 32]>(),
        &mut *(BEHIND as *mut [Hit; 32]),
        seen,
        ((s.x as u32) << 16) | s.y as u32,
    );
    if s.moving[1] != 0 {
        wr(b as *mut u8, vb);
    }
    if s.moving[0] != 0 {
        wr(a as *mut u8, va);
    }
}
#[inline(never)]
unsafe fn layer(s: &Race) -> u16 {
    let mut lo = 64usize;
    let mut hi = 0usize;
    for i in 0..64 {
        let h = &*(HITS as *const Hit).add(i);
        let w = h.face & 62;
        let x = h.u.abs_diff(32);
        if match w {
            34 | 56 | 58 => x <= 20,
            40 => x <= 7,
            60 => x <= 13,
            62 => x <= 19,
            _ => false,
        } {
            if lo > i {
                lo = i;
            }
            hi = i + 1;
        }
    }
    if lo == 64 {
        return 0;
    }
    let count = if word(0x10022e) == 0 { 11usize } else { 7 };
    if hi - lo > count * 3 {
        lo += (hi - lo - count * 3) >> 1;
    }
    let mut j = 0;
    while j < count && lo < hi {
        let i = (lo + 1).min(hi - 1);
        let h = &*(BEHIND as *const Hit).add(i >> 1);
        let slot = 21 + j;
        let height = *HEIGHT.get_unchecked(h.depth as usize) as u16;
        let out = display::pages().height.get_unchecked_mut(slot);
        *out = 0;
        if height != 0 {
            *out = ((384 + (height >> 1)) << 7) | 16;
            let m = ((h.face & 62) >> 1) - 1;
            let tile = ((s.theme as usize) << 15) + ((m as usize) << 10) + ((h.u as usize) << 4);
            let pal = if h.depth >= 1050 || h.edge & 1 != 0 {
                48
            } else {
                16
            };
            let attr = ((pal + m) << 8) | (((tile >> 16) as u16) << 4) | (h.face & 1);
            let v = slot as u16 + display::pages().back();
            reg(A, 0x8000 + v);
            reg(D, 0xe00 | (height - 1));
            reg(A, 0x8400 + v);
            reg(D, (lo as u16 * 5) << 7);
            reg(A, v << 6);
            let mut k = 0;
            while k < 16 {
                reg(D, tile as u16 + k);
                reg(D, attr);
                k += 1;
            }
        }
        j += 1;
        lo += 3;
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
