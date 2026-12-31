//! Adaptation des deux fiches d'ennemis par carte. Les coordonnées Amiga
//! utilisent 1024 unités par case. La grille de mouvement IR68 en utilise 256.
use super::*;
use ir68_fps::combat as fight;

#[inline(always)]
unsafe fn profile(pos: usize) -> usize {
    if word(pos) & 1 != 0 {
        LEVEL + 4
    } else {
        LEVEL + 10
    }
}

// La salve regroupe les impacts sur la même cible, sans dispersion.
#[inline(always)]
fn volley(gun: u16) -> (u8, u16) {
    match gun {
        1 => (1, 5),
        2 => (1, 15),
        3 => (1, 10),
        4 => (2, 25),
        5 => (4, 20),
        6 => (8, 40),
        _ => (0, 0),
    }
}

/// Classe 7 réservée au souffle des fûts. La mêlée est une aide de ce portage.
#[inline(never)]
pub unsafe fn hit(s: &mut Race, cell: usize, e: u8, gun: u16) {
    let pos = LEVEL + 40 + 16 * e as usize;
    let stats = profile(pos);
    let impact = match gun {
        0 => 5,
        7 => 40,
        _ => {
            let (class, power) = volley(gun);
            fight::damage(byte(stats), class, power)
        }
    };
    if impact == 0 {
        return;
    }
    s.focus = e as u16;
    if s.bruised != 4 {
        s.fatal = 0;
    }
    s.bruised = 4;
    if let Some(left) = fight::remaining(word(pos + 2), impact) {
        reg(pos + 2, left);
        reg(pos + 12, 0);
        return;
    }
    s.fall=ir68_fps::upright::WorldEffect{
        place:ir68_fps::WorldPoint{x:word(pos+4)>>2,y:word(pos+6)>>2},
        start:s.tick,kind:if word(pos)&127==1 {44} else {54},
    };
    reg(pos + 2, 0);
    reg(pos + 12, 0x0248);
    let base = MAP + cell * 8;
    put(cell * 8 + 7, 0);
    s.fatal = 1;
    s.kills += 1;
    s.target = 0;
    at_distance(17 + ((s.tick as u8 ^ e) & 3), (s.x,s.y), (word(pos+4)>>2,word(pos+6)>>2));
    let weapon = byte(stats + 1);
    let item = byte(base + 6);
    if item & 31 == 0
        && weapon > 0
        && weapon <= 6
        && fight::loot(&mut s.rng, 20, s.flags & (1u16 << weapon) != 0)
    {
        put(cell * 8 + 6, (item & 192) | (weapon + 7));
        s.drops += 1;
    }
}

/// Appeler une fois par vue et par adversaire visible. Le temps de préparation
/// est invalidé si un mur ou un changement d'orientation rompt le contact.
#[inline(never)]
pub unsafe fn engage(s: &mut Race, cell: u16) {
    let e = byte(MAP + cell as usize * 8 + 7) as u16;
    if e == 0 || s.bruised != 0 && s.focus == e {
        return;
    }
    let pos = LEVEL + 40 + 16 * e as usize;
    let stats = profile(pos);
    if byte(pos + 12) == 4 {
        let phase = fight::advance((byte(pos + 13) - 56) >> 2, 3, word(pos + 14), s.tick);
        if phase == 0 {
            reg(pos + 12, 0);
            return;
        }
        reg(pos + 12, 0x0438 + 4 * phase as u16);
        reg(pos + 14, s.tick);
        if phase == 3 {
            s.volleys = s.volleys.wrapping_add(1);
            let gun = byte(stats + 1);
            if (1..=6).contains(&gun) {
                at_distance(25 + gun, (s.x,s.y), (word(pos+4)>>2,word(pos+6)>>2));
            }
            let start = (word(pos + 4) >> 2, word(pos + 6) >> 2);
            let vx = byte(pos + 8) as i8 as i16;
            let vy = byte(pos + 9) as i8 as i16;
            if gun >= 4 && gun <= 6 {
                launch(s, start.0, start.1, vx, vy, gun | 128);
                return;
            }
            // Écart perpendiculaire au tir, en Q8. Le déplacement latéral
            // pendant la préparation permet d'éviter l'impact.
            let ax = s.x as i16 - start.0 as i16;
            let ay = s.y as i16 - start.1 as i16;
            let lateral = mul_shift::<6>(ay, vx) - mul_shift::<6>(ax, vy);
            let dist = ir68_fps::distance(start, (s.x, s.y));
            let mut count = match gun {
                1 => 1,
                2 => 3,
                3 => 2,
                _ => 0,
            };
            let mut power = 0;
            while count > 0 {
                let scatter = ((fight::roll(&mut s.rng) & 15) as i16) - 8;
                if (lateral + mul_shift::<5>(dist as i16, scatter)).abs() < 62 {
                    power += 5;
                }
                count -= 1;
            }
            if power != 0 && s.hurt == 0 {
                s.bearing = ir68_fps::reticle::Bearing::from_points((s.x, s.y), start);
                s.hp = s.hp.saturating_sub(power);
                s.hurt = 6;
                s.wounds = s.wounds.wrapping_add(1);
                sound(13);
            }
        }
        return;
    }
    if s.tick.wrapping_add(e) & 7 != 0 {
        return;
    }
    let distance = ir68_fps::distance((word(pos + 4) >> 2, word(pos + 6) >> 2), (s.x, s.y));
    let policy = fight::FirePolicy {
        bias: word(stats + 2),
        aggression: word(stats + 4),
        far_threshold: 5000,
    };
    if policy.decide(distance << 2, fight::roll(&mut s.rng)) {
        let (vx, vy) = ir68_fps::ballistic::velocity(
            (word(pos + 4) >> 2, word(pos + 6) >> 2),
            (s.x, s.y),
            byte(stats + 1) >= 5,
        );
        reg(pos + 8, ((vx as u16) << 8) | (vy as u8 as u16));
        reg(pos + 12, 0x043c);
        reg(pos + 14, s.tick);
    }
}

/// Le bit 7 sépare les projectiles hostiles de ceux du joueur.
#[inline(never)]
pub fn launch(s: &mut Race, x: u16, y: u16, dx: i16, dy: i16, kind: u8) -> bool {
    for b in &mut s.bolts {
        if b.life == 0 {
            *b = ir68_fps::ballistic::Shot {
                x,
                y,
                dx,
                dy,
                kind,
                life: if kind & 127 == 4 { 18 } else { 20 },
            };
            s.launched = s.launched.wrapping_add(1);
            s.flying += 1;
            return true;
        }
    }
    s.overflow = s.overflow.wrapping_add(1);
    false
}

#[inline(never)]
unsafe fn collision(s: &mut Race, b: &ir68_fps::ballistic::Shot) -> bool {
    let cell = index(b.x, b.y);
    let col = byte(MAP + cell * 8 + 5) & 31;
    let gun = (b.kind & 127) as u16;
    if matches!(col, 1 | 2 | 18) && ir68_fps::centered(b.x, b.y, 48) {
        if col == 18 {
            barrel(s, cell, gun);
        }
        return true;
    }
    if b.kind & 128 != 0 {
        if b.overlaps(s.x, s.y, 62) {
            if s.hurt == 0 {
                s.bearing = ir68_fps::reticle::Bearing::incoming(b.dx, b.dy);
                s.hp = s.hp.saturating_sub(volley(gun).1);
                s.hurt = 6;
                s.wounds = s.wounds.wrapping_add(1);
                sound(13);
            }
            return true;
        }
    } else {
        // Les quatre coins du carré de contact couvrent les cases voisines.
        let mut j = 0;
        while j < 4 {
            let x = if j & 1 == 0 {
                b.x.saturating_sub(49)
            } else {
                (b.x + 49).min(16383)
            };
            let y = if j & 2 == 0 {
                b.y.saturating_sub(49)
            } else {
                (b.y + 49).min(16383)
            };
            let k = index(x, y);
            let e = byte(MAP + 8 * k + 7);
            if e != 0 {
                let p = LEVEL + 40 + 16 * e as usize;
                if b.overlaps(word(p + 4) >> 2, word(p + 6) >> 2, 50) {
                    hit(s, k, e, gun);
                    return true;
                }
            }
            j += 1;
        }
    }
    false
}

#[inline(never)]
pub unsafe fn fly(s: &mut Race) {
    let mut i = 0;
    while i < 6 {
        let mut b = *s.bolts.get_unchecked(i);
        if b.life != 0 {
            if b.step(grid()) && collision(s, &b) {
                s.impacted = s.impacted.wrapping_add(1);
                b.life = 0;
            }
            if b.life == 0 {
                s.flying -= 1;
            }
            *s.bolts.get_unchecked_mut(i) = b;
        }
        i += 1;
    }
}
