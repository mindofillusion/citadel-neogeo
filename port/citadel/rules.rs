//! Interactions du jeu. Tous les offsets de commandes sont relatifs à la carte.
use super::*;
#[path = "combat.rs"]
pub mod combat;
#[inline(always)]
#[cfg(target_arch = "m68k")]
unsafe fn put(i: usize, v: u8) {
    renderer::invalidate();
    wr((MAP + i) as *mut u8, v)
}
fn announce(s: &mut Race, n: u16) {
    s.notice = n;
    s.wait = 29;
}
unsafe fn door(k: usize, open: bool) {
    let w = byte(MAP + k);
    let id = match w & 62 {
        56 | 58 => 34,
        60 | 62 => 40,
        v => v,
    };
    if id < 30 || id > 40 {
        return;
    }
    let mut t = if id < 36 { 30 } else { 36 };
    if open {
        t += 2;
    }
    put(k, (w & 193) | t);
    if let Some(other) = ir68_fps::neighbour(k >> 3, (k & 3) as u16) {
        let j = other * 8 + ((k & 3) ^ 2);
        put(j, (byte(MAP + j) & 193) | t);
    }
}
#[cfg(target_arch = "m68k")]
#[inline(never)]
pub(super) unsafe fn locate(s: &Race, addr: usize, reverse: bool) -> usize {
    let level = s.level as usize;
    let first = *TRIGGER_START.get_unchecked(level) as usize;
    let end = *TRIGGER_START.get_unchecked(level + 1) as usize;
    let off = ir68_fps::triggers::find(TRIGGERS.get_unchecked(first..end), addr as u16, reverse);
    if off == 0 {
        0
    } else {
        MAP + off as usize
    }
}
#[cfg(not(target_arch = "m68k"))]
unsafe fn locate(_: &Race, addr: usize, reverse: bool) -> usize {
    commands(addr, reverse)
}
#[cfg(not(target_arch = "m68k"))]
#[inline(never)]
pub(super) unsafe fn commands(addr: usize, reverse: bool) -> usize {
    let mut k = MAP + 36904;
    while k < MAP + 39992 {
        if word(k) == 65535 && word(k + 2) as usize == addr {
            k += 4;
            if reverse {
                while k < MAP + 39992 && word(k) != 65534 {
                    if word(k) == 65535 {
                        return 0;
                    }
                    k += 2;
                }
                k += 2;
            }
            return k;
        }
        k += 2;
    }
    0
}
#[inline(never)]
pub(super) unsafe fn use_wall(s: &mut Race, k: usize) {
    if k >= 32768 {
        return;
    }
    let w = byte(MAP + k);
    let id = w & 62;
    let lock = (byte(MAP + (k & !7) + 4) >> ((3 - (k & 3)) * 2)) & 3;
    if id == 30 || id == 36 {
        if byte(MAP + (k & !7) + 6) & 64 != 0 {
            announce(s, 5);
            return;
        }
        start_door(s, k, id);
        s.opened += 1;
        sound(if id == 36 {
            10
        } else if word(LEVEL + 26) == 0 {
            9
        } else {
            16
        });
        return;
    }
    if id != 44 && id != 46 && lock != 1 {
        return;
    }
    let mut i;
    if lock == 1 {
        i = locate(s, (k & !7) + 5, false);
        if i == 0 || i >= MAP + 39992 {
            announce(s, 5);
            return;
        }
        let color = word(i) as usize;
        if color == 0 || color > 3 {
            announce(s, 5);
            return;
        }
        if *s.keys.get_unchecked(color) == 0 {
            announce(s, 5 + color as u16);
            return;
        }
        *s.keys.get_unchecked_mut(color) -= 1;
        i += 2;
        s.cards -= 1;
        let a = (k & !7) + 4;
        let shift = (3 - (k & 3)) * 2;
        put(a, (byte(MAP + a) & !(3 << shift)) | (2 << shift));
    } else {
        put(k, w ^ 2);
        i = locate(s, k, id == 46);
    }
    announce(s, 4);
    sound(if lock == 1 { 21 } else { 2 });
    s.used += 1;

    while i != 0 && i < MAP + 39996 {
        let flag = word(i);
        let a = word(i + 2) as usize;
        let Some(effect) = ir68_fps::links::Effect::decode(flag, a as u16, 32768) else {
            return;
        };
        let v = effect.value;
        let b = a & !7;
        match effect.code {
            0 => door(a, true),
            1 => door(a, false),
            2 => put(b + 6, byte(MAP + b + 6) | 64),
            3 => put(b + 6, byte(MAP + b + 6) & 191),
            4 => put(a, v),
            5 => put(b + 6, (byte(MAP + b + 6) & 224) | v),
            6 => put(b + 5, (byte(MAP + b + 5) & 224) | v),
            _ => return,
        }
        i += 4;
    }
}
#[inline(never)]
pub(super) unsafe fn collect(s: &mut Race, i: usize) {
    let a = i * 8 + 6;
    let w = byte(MAP + a);
    let item = w & 31;
    if item == 0 || item > 20 {
        return;
    }
    put(a, w & 192);
    s.items += 1;
    announce(s, 2);
    if item >= 2 && item <= 7 {
        s.gun = item as u16 - 1;
        s.flags |= 1 << s.gun;
        s.ammo = *s.stock.get_unchecked(s.gun as usize);
        announce(s, 1);
    } else if item >= 8 && item <= 13 {
        let j = (item - 7) as usize;
        let ammo = s.stock.get_unchecked_mut(j);
        *ammo = (*ammo + *([0, 10, 5, 15, 5, 5, 1] as [u16; 7]).get_unchecked(j)).min(999);
        if s.gun as usize == j {
            s.ammo = *ammo;
        }
    } else if item >= 14 && item <= 16 {
        *s.keys.get_unchecked_mut((item - 13) as usize) += 1;
        s.cards += 1;
        announce(s, 3);
    } else if item == 17 {
        s.hp = (s.hp + 30).min(999);
    } else if item == 18 {
        s.timer = 144;
    } else if item == 19 {
        s.dizzy = 90;
    } else if item == 20 {
        s.parts = ir68_fps::progress::single_part(s.entry.parts, 6);
        announce(s, 13);
    }
    sound(match item {
        8..=13 => 12,
        17..=19 => 15,
        _ => 23,
    });
}
/// Au plus 16 fûts partiellement endommagés, indice de case décalé de un.
#[inline(never)]
pub(super) unsafe fn barrel(s: &mut Race, cell: usize, gun: u16) {
    if gun == 0 || gun == 4 {
        return;
    }
    let mut j = 0;
    let mut free = 0;
    while j < 16 {
        let entry = s.barrels.get_unchecked(j);
        if entry[0] == cell as u16 + 1 {
            free = j;
            break;
        }
        if entry[0] == 0 {
            free = j;
        }
        j += 1;
    }
    let slot = s.barrels.get_unchecked_mut(free);
    if slot[0] != cell as u16 + 1 {
        slot[0] = cell as u16 + 1;
        slot[1] = 0;
    }
    slot[1] += if gun == 1 { 5 } else { 30 };
    if slot[1] < 30 {
        return;
    }
    *slot = [0, 0];
    s.blasts += 1;
    put(cell * 8 + 5, byte(MAP + cell * 8 + 5) & 224);
    put(cell * 8 + 6, byte(MAP + cell * 8 + 6) & 192);
    s.target = 0;
    at_distance(11,(s.x,s.y),(((cell as u16 & 63)<<8)+128,((cell as u16 >>6)<<8)+128));
    announce(s, 12);
    let mut f = 0;
    while f < 4 {
        if ir68_fps::open(byte(MAP + cell * 8 + f)) {
            if let Some(k) = ir68_fps::neighbour(cell, f as u16) {
                if k == index(s.x, s.y) {
                    let center = (
                        ((cell as u16 & 63) << 8) + 128,
                        ((cell as u16 >> 6) << 8) + 128,
                    );
                    s.bearing = ir68_fps::reticle::Bearing::from_points((s.x, s.y), center);
                    s.hp = s.hp.saturating_sub(20);
                    s.hurt = 6;
                }
                let e = byte(MAP + k * 8 + 7);
                if e != 0 {
                    combat::hit(s, k, e, 7);
                }
            }
        }
        f += 1;
    }
}
#[inline(never)]
unsafe fn shoot(s: &mut Race) {
    // Ne jamais retirer les poings à un joueur qui les a choisis.
    if s.auto_arm != 0 && s.gun != 0 && s.ammo == 0 {
        let next = ir68_fps::progress::cycle_ready(s.gun, s.flags, &s.stock, false);
        if next != 0 {
            s.gun = next;
            s.ammo = *s.stock.get_unchecked(next as usize);
        }
    }
    let gun = if s.ammo == 0 { 0 } else { s.gun };
    if gun >= 4 {
        let v = if gun == 4 { 64 } else { 96 };
        let dx = mul_shift::<12>(v, sine(s.angle + 64));
        let dy = mul_shift::<12>(v, sine(s.angle));
        if !combat::launch(s, s.x, s.y, dx, dy, gun as u8) {
            return;
        }
    }
    if gun != 0 {
        s.ammo -= 1;
        *s.stock.get_unchecked_mut(gun as usize) = s.ammo;
    }
    s.shots += 1;
    s.fire = match gun {
        3 => 2,
        2 | 6 => 9,
        _ => 5,
    };
    sound(match gun {
        1 => 7,
        2 => 25,
        3 => 24,
        4 => 6,
        5 => 5,
        6 => 3,
        _ => 8,
    });
    #[cfg(target_arch = "m68k")]
    if s.spread != 0 && (1..=3).contains(&gun) {
        objects::salvo(s, gun);
        return;
    }
    if gun >= 4 || s.target == 0 || gun == 0 && s.hitdist > 315 {
        return;
    }
    let i = s.target as usize - 1;
    let n = byte(MAP + i * 8 + 7);
    if n == 0 {
        if byte(MAP + i * 8 + 5) & 31 == 18 {
            barrel(s, i, gun);
        }
        return;
    }
    combat::hit(s, i, n, gun);
}
#[inline(never)]
pub unsafe fn step(s: &mut Race) {
    if s.wait > 0 {
        s.wait -= 1;
    }
    if s.hurt > 0 {
        s.hurt -= 1;
    }
    if s.timer > 0 {
        s.timer -= 1;
    }
    if s.fire > 0 {
        s.fire -= 1;
    }
    if s.bruised != 0 {
        s.bruised -= 1;
    }
    if s.dizzy != 0 {
        s.dizzy -= 1;
        s.angle = s.angle.wrapping_add(if s.dizzy & 8 == 0 { 1 } else { 255 }) & 255;
    }
    if s.moving[0] != 0 {
        advance(s, 0);
    }
    if s.moving[1] != 0 {
        advance(s, 1);
    }
    let key = s.down;
    let turn = if key & 4 != 0 {
        1
    } else if key & 8 != 0 {
        -1
    } else {
        0
    };
    let strafe = key & 64 != 0;
    if !strafe {
        s.angle = (s.angle.wrapping_add((turn * 4) as u16)) & 255;
    }
    let speed = if s.timer != 0 { 48 } else { 32 };
    let forward = if key & 1 != 0 {
        speed
    } else if key & 2 != 0 {
        -speed
    } else {
        0
    };
    if forward != 0 || strafe && turn != 0 {
        let side = if strafe { -turn * speed } else { 0 };
        let c = sine(s.angle + 64);
        let sn = sine(s.angle);
        let dx = mul_shift::<12>(forward, c) + mul_shift::<12>(side, sn);
        let dy = mul_shift::<12>(forward, sn) - mul_shift::<12>(side, c);
        let (x, y) = slide(grid(), s.x, s.y, dx, dy, 55);
        let next = index(x, y);
        let col = byte(MAP + next * 8 + 5) & 31;
        let near = ir68_fps::centered(x, y, 52);
        let enemy = byte(MAP + next * 8 + 7);
        let occupied = if enemy != 0 {
            let at = LEVEL + 40 + enemy as usize * 16;
            let body = (word(at + 4) >> 2, word(at + 6) >> 2);
            ir68_fps::approaching((s.x, s.y), (x, y), body, 152)
        } else {
            false
        } || objects::crowded(s, x, y);
        let block = occupied
            || (near
                && matches!(col, 1 | 2 | 18)
                && !ir68_fps::escaping_column((s.x, s.y), (x, y), 52));
        if !block {
            if x != s.x || y != s.y {
                s.step = s.step.wrapping_add(if forward < 0 { 65532 } else { 4 });
            }
            s.x = x;
            s.y = y;
            if col != 4 || !near {
                s.padlock = 0;
            } else if s.padlock == 0 {
                let addr = locate(s, next * 8 + 4, false);
                if addr != 0 {
                    let dst = word(addr) >> 3;
                    if dst < 4096 {
                        s.x = ((dst & 63) << 8) + 128;
                        s.y = ((dst >> 6) << 8) + 128;
                        s.padlock = 1;
                        sound(6);
                        announce(s, 9);
                    }
                }
            }
        }
    }
    let i = index(s.x, s.y);
    collect(s, i);
    let f = ((5 - ((s.angle + 32) >> 6)) & 3) as usize;
    let k = i * 8 + f;
    let id = byte(MAP + k) & 62;
    if (id == 30 || id == 36) && byte(MAP + i * 8 + 6) & 64 == 0 {
        start_door(s, k, id);
        sound(if id == 36 {
            10
        } else if word(LEVEL + 26) == 0 {
            9
        } else {
            16
        });
        s.opened += 1;
    }
    if s.press & 32 != 0 {
        let a = if s.facing != 65535 && s.hit < 375 {
            s.facing as usize
        } else {
            k
        };
        use_wall(s, a);
    }
    if s.press & 128 != 0 {
        s.gun = ir68_fps::progress::cycle::<7>(s.gun, s.flags, false);
        s.ammo = *s.stock.get_unchecked(s.gun as usize);
    }
    if (key | s.press) & 16 != 0 && s.fire == 0 {
        shoot(s);
    }
}

// Une paire animée par type. Une seconde ouverture du même type termine la précédente.
static PHASES: [[u8; 4]; 2] = [[34, 56, 58, 32], [40, 60, 62, 38]];
#[inline(never)]
unsafe fn advance(s: &mut Race, j: usize) {
    let motion = *s.moving.get_unchecked(j);
    if motion == 0 {
        return;
    }
    let pair = s.doors.get_unchecked_mut(j);
    if let Some((v, last)) = pair.advance(if j == 0 { &PHASES[0] } else { &PHASES[1] }, 1) {
        let front = pair.front;
        let back = pair.back;
        let ok = apply_panels(front, back, motion, v, 30 + 6 * j as u8);
        *s.moving.get_unchecked_mut(j) = if last || !ok { 0 } else { v };
    }
}
#[inline(never)]
unsafe fn apply_panels(a: u16, b: u16, motion: u8, v: u8, closed: u8) -> bool {
    let a = a as usize;
    let b = b as usize;
    let fa = byte(MAP + a);
    let fb = byte(MAP + b);
    let ok = fa & 62 == motion && fb & 62 == motion;
    let frame = if ok { v } else { closed };
    if fa & 62 == motion {
        put(a, ir68_fps::gate::Gate::replace(fa, frame));
    }
    if fb & 62 == motion {
        put(b, ir68_fps::gate::Gate::replace(fb, frame));
    }
    ok
}
#[inline(never)]
unsafe fn start_door(s: &mut Race, k: usize, id: u8) {
    let j = if id == 30 { 0 } else { 1 };
    if let Some(pair) = ir68_fps::gate::Gate::new(k as u16) {
        if byte(MAP + pair.back as usize) & 62 == id {
            if s.moving[j] != 0 {
                door(s.doors[j].front as usize, true);
            }
            s.doors[j] = pair;
            s.moving[j] = id;
            advance(s, j);
            return;
        }
    }
    door(k, true);
}
