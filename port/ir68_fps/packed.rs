//! UV5. Les deux plans ont des bases indépendantes dans les banques C.
use core::ptr::write_volatile;
use ir68_fps::world::PER_ANGLE;
#[inline(always)]
unsafe fn put(v: u16) {
    write_volatile(0x3c0002 as *mut u16, v);
}
/// # Safety
/// Table et descripteurs UV5 grand-boutistes, 20 colonnes et pas vidéo 2, attributs déjà chargés.
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn ir68_fps_ground140(
    table: &[u16; PER_ANGLE * 2],
    pose: u32,
    slots: &[u16; 8],
    first: u32,
) {
    let mut col = 0;
    while col < 20 {
        let p = table.as_ptr().add(col * 14);
        write_volatile(0x3c0000 as *mut u16, ((first as u16) + col as u16) << 6);
        macro_rules! read {
            ($n:expr) => {{
                let ux = u16::from_be(p.add(2 * $n).read());
                let vy = u16::from_be(p.add(2 * $n + 1).read());
                let x = (ux as u8).wrapping_add((pose >> 8) as u8);
                let y = (vy as u8).wrapping_add(pose as u8);
                let packed = (ux & 0xff00) | x as u16;
                if $n == 0 {
                    (packed & 0xfff0) | (y >> 4) as u16
                } else {
                    ((packed & 0xffe0) >> 2) | (y >> 5) as u16
                }
            }};
        }
        macro_rules! emit {
            ($n:expr,$i:expr) => {{
                put(u16::from_be(slots[$n]).wrapping_add($i));
            }};
        }
        let g = read!(0);
        let top = if (pose >> 24) == 7 {
            ((g & 0x3f00) >> 2) | ((g & 112) >> 1) | (g & 7)
        } else {
            g
        };
        emit!(0, top);
        let f = read!(1);
        emit!(4, f);
        let e = read!(2);
        emit!(4, e);
        let d = read!(3);
        emit!(4, d);
        let c = read!(4);
        emit!(4, c);
        let b = read!(5);
        emit!(4, b);
        let a = read!(6);
        emit!(4, a);
        emit!(6, a);
        emit!(6, b);
        emit!(6, c);
        emit!(6, d);
        emit!(6, e);
        emit!(6, f);
        emit!(2, g);
        col += 1;
    }
}

/// Initialise les 280 mots impairs d'une page réservée aux plans.
/// # Safety
/// Pas vidéo 2, accès exclusif et 20 sprites disponibles à partir de first.
/// Refaire cette passe si le thème ou les descripteurs changent.
#[inline(never)]
pub unsafe fn attributes(slots: &[u16;8], first:u16) {
    for column in 0..20u16 {
        write_volatile(0x3c0000 as *mut u16, ((first + column) << 6) + 1);
        put(u16::from_be(slots[1]));
        for _ in 0..6 {put(u16::from_be(slots[5]));}
        for _ in 0..6 {put(u16::from_be(slots[7]));}
        put(u16::from_be(slots[3]));
    }
}
