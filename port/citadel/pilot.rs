//! Manette d'essai Geo-Lith sur PC. Lit uniquement la RAM, renvoie un masque de boutons.
#![allow(dead_code)]
use ir68_3d::fixed::mul_shift;
use ir68_fps::{
    approaching,
    ballistic::Shot,
    centered,
    dodge::{choose, Threat},
    escaping_column, index, slide, Map,
};
include!("../../tmp/ir68_fps/tables.rs");

/// Le pointeur doit désigner les 64 Kio du 68000, stables pendant cet appel.
#[no_mangle]
pub unsafe extern "C" fn ir68_steer(data: *const u8, key: u16, profile: u16) -> u16 {
    let ram = &*(data as *const [u8; 65536]);
    let map = &*(data.add(0x1000) as *const Map);
    let word = |i: usize| u16::from_be_bytes([ram[i], ram[i + 1]]);
    let player = (word(0x304), word(0x306));
    let tick = word(0x30c);
    let angle = (word(0x308) & 255) as usize;
    if player.0 >= 16384 || player.1 >= 16384 || key & 32 != 0 {
        return key;
    }
    let mut list = [Threat::EMPTY; 18];
    let mut len = 0;
    for off in (0x3f0..0x42c).step_by(10) {
        let kind = ram[off + 8];
        if kind & 128 == 0 || ram[off + 9] == 0 {
            continue;
        }
        list[len].shot = Shot {
            x: word(off),
            y: word(off + 2),
            dx: word(off + 4) as i16,
            dy: word(off + 6) as i16,
            kind,
            life: ram[off + 9],
        };
        len += 1;
    }
    let mut nearby = [(0, 0); 12];
    let mut used = 0;
    for i in 0..word(0x22e).min(12) as usize {
        let cell = word(0xb300 + 12 * 18 + 2 * i) as usize;
        if cell >= 4096 || !(44..64).contains(&word(0xb300 + 12 * 16 + 2 * i)) {
            continue;
        }
        let id = map[cell][7] as usize;
        if id == 0 {
            continue;
        }
        let offset = 0x9028 + 16 * id;
        let x = word(offset + 4) >> 2;
        let y = word(offset + 6) >> 2;
        nearby[used] = (x, y);
        used += 1;
        if profile & 2 == 0 || ram[offset + 12] != 4 || tick.wrapping_sub(word(offset + 14)) > 1 {
            continue;
        }
        let gun = ram[if word(offset) & 1 == 1 {
            0x9005
        } else {
            0x900b
        }];
        let pose = ram[offset + 13];
        if !(4..=6).contains(&gun) || !(60..=64).contains(&pose) {
            continue;
        }
        let dx = ram[offset + 8] as i8 as i16;
        let dy = ram[offset + 9] as i8 as i16;
        list[len] = Threat {
            shot: Shot {
                x,
                y,
                dx,
                dy,
                kind: gun | 128,
                life: 18,
            },
            delay: if pose == 60 { 2 } else { 1 },
        };
        len += 1;
    }
    if len == 0 || profile & 1 == 0 {
        return key;
    }
    let speed = if word(0x34c) > 0 { 48 } else { 32 };
    let (c, s) = (SIN[angle + 64], SIN[angle]);
    let radius = if profile & 8 != 0 { 80 } else { 62 };
    let horizon = if profile & 16 != 0 {
        8
    } else if profile & 32 != 0 {
        4
    } else {
        6
    };
    let mut keys = [key & 79, 68, 72, 1, 2, 0, 69, 73, 70, 74];
    if profile & 64 != 0 {
        keys.swap(1, 2);
    }
    let choices = if profile & 4 == 0 { 6 } else { 10 };
    let mut crosses = [false; 10];
    let result = choose(map, player, &list, choices, horizon, radius, |i, _t, p| {
        let k = keys[i];
        let f = if k & 1 != 0 {
            speed
        } else if k & 2 != 0 {
            -speed
        } else {
            0
        };
        let r = if k & 68 == 68 {
            -speed
        } else if k & 72 == 72 {
            speed
        } else {
            0
        };
        let dx = mul_shift::<12>(f, c) + mul_shift::<12>(r, s);
        let dy = mul_shift::<12>(f, s) - mul_shift::<12>(r, c);
        let next = slide(map, p.0, p.1, dx, dy, 55);
        if i != 0 && profile & 256 == 0 && index(next.0, next.1) != index(player.0, player.1) {
            if _t == 1 {
                crosses[i] = true;
            }
            return p;
        }
        let cell = &map[index(next.0, next.1)];
        if matches!(cell[5] & 31, 1 | 2 | 18)
            && centered(next.0, next.1, 52)
            && !escaping_column(p, next, 52)
        {
            return p;
        }
        if nearby[..used].iter().any(|&a| approaching(p, next, a, 152)) {
            return p;
        }
        if cell[7] != 0 {
            let at = 0x9028 + cell[7] as usize * 16;
            if approaching(p, next, (word(at + 4) >> 2, word(at + 6) >> 2), 152) {
                return p;
            }
        }
        next
    });
    let best = result.map_or(0, |v| v.index);
    if best == 0 || crosses[best] || (profile & 128 != 0 && result.unwrap().impact != 0) {
        key
    } else {
        (key & !79) | keys[best]
    }
}
