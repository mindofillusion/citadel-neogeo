//! Même projection groupée que les navettes d’Ion Rift. Occultation par bande.
use super::*;
#[path = "../ir68_fps/nearest.rs"]
mod nearest;
use ir68_3d::projection_batch::project_many;
use ir68_fps::rank;
const N: usize = 12;
use ir68_fps::sprites::{self, Anchor, Lod, Shape};
type Pool = sprites::Projected<N>;
#[inline(never)]
unsafe fn gather(s: &Race, p: &mut Pool) -> usize {
    let view = renderer::camera(s);
    let (c, sn) = (view.cos, view.sin);
    let list = (&*(0x10c000 as *const ir68_fps::Sight)).iter();
    type Work = sprites::Scratch<134>;
    const _: () = assert!(core::mem::size_of::<Work>() <= 2144);
    let work = &mut *(0x10d200 as *mut Work);
    let mut count = 0usize;
    let mut it = 0;
    // Les six positions supplémentaires sont réservées aux tirs après la liste.
    let stop = if s.flying == 0 {
        list.len()
    } else {
        list.len() + 6
    };
    while it < stop {
        let cur = it;
        it += 1;
        let (k, v, col, ox, oy, shot) = if cur >= list.len() {
            let b = s.bolts.get_unchecked(cur - list.len());
            if b.life == 0 {
                continue;
            }
            let sprite = 64 + ((b.kind as u16 & 127) - 4) * 2 + (s.tick & 1);
            (index(b.x, b.y) as u16, 0, 0, b.x, b.y, sprite)
        } else {
            let k = *list.get_unchecked(cur);
            let z = MAP + k as usize * 8;
            let v = word(z + 6);
            let col = byte(z + 5) & 31;
            if v & 0x1fff == 0 && col == 0 {
                continue;
            }
            let enemy = v & 255;
            let (ox, oy) = if enemy != 0 {
                let a = LEVEL + 40 + enemy as usize * 16;
                (word(a + 4) >> 2, word(a + 6) >> 2)
            } else {
                (((k & 63) << 8) + 128, ((k >> 6) << 8) + 128)
            };
            (k, v, col, ox, oy, 0)
        };
        *work.input.get_unchecked_mut(count) = [
            (ox as i16).wrapping_sub(view.eye.x as i16),
            (oy as i16).wrapping_sub(view.eye.y as i16),
        ];
        *work.info.get_unchecked_mut(count) = [k, v, if shot != 0 { shot } else { col as u16 }];
        count += 1;
    }
    let n = nearest::ir68_fps_nearest(&work.input, &mut p.rank, &mut work.xs, count as u16, c, sn)
        as usize;
    let mut i = 0;
    while i < n {
        let rank = *p.rank.get_unchecked(i);
        let ix = rank.id() as usize;
        let [k, v, col] = *work.info.get_unchecked(ix);
        let shot = if col >= 64 { col } else { 0 };
        let enemy = v & 255;
        let point = [
            *work.xs.get_unchecked(ix),
            26624,
            (rank.depth() as i32) << 8,
        ];
        let item = (v >> 8) & 31;
        let id = if shot != 0 {
            shot
        } else if enemy != 0 {
            let ty = word(LEVEL + 40 + enemy as usize * 16);
            let anim = if s.bruised != 0 && s.focus == enemy {
                8
            } else if byte(LEVEL + 40 + enemy as usize * 16 + 12) == 4 {
                if byte(LEVEL + 40 + enemy as usize * 16 + 13) >= 64 {
                    7
                } else {
                    6
                }
            } else {
                (s.tick >> 2) & 1
            };
            if ty & 127 == 1 {
                44 + anim
            } else {
                54 + anim
            }
        } else if item > 0 && item <= 20 {
            23 + item
        } else if col > 0 && col <= 24 {
            col as u16 - 1
        } else {
            0
        };
        *p.p.get_unchecked_mut(i) = point;
        *p.id.get_unchecked_mut(i) = id;
        *p.cell.get_unchecked_mut(i) = k;
        i += 1;
    }
    n
}
#[inline(never)]
unsafe fn visible(x: i16, z: u16) -> bool {
    static COLUMNS: [u8; 320] = sprites::BANDS;
    sprites::visible(&*(HITS as *const [Hit; 64]), &COLUMNS, x, z)
}
static SMALL: [ir68_fps::billboard::Frame; 129] =
    ir68_fps::billboard::atlas(&ir68_fps::lookup::SIZES);
static NEAR: [ir68_fps::billboard::Frame; 353] = ir68_fps::billboard::atlas(&banks::LARGE);
static BOLTS: [ir68_fps::lookup::Frame; 33] = ir68_fps::lookup::atlas(&[8, 12, 16, 20, 24, 28, 32]);
#[inline(never)]
unsafe fn draw_one(s: &Race, id: u16, x: i16, top: i16, size: i16, z: u16, slot: u16) -> u16 {
    let limit = 85 + s.rear;
    if slot <= limit || size <= 0 {
        return slot;
    }
    if (44..64).contains(&id) && size>80 {
        let mut height=size.min(255) as u16;
        let compact=matches!(id,44|45|54|55);
        if compact {height=ir68_fps::upright::fit_walk(x,height,slot-limit);}
        let Some(plan)=ir68_fps::upright::layout(height,compact) else {return slot};
        let n=plan.count;
        let base=if n==8 {banks::actor(s.theme as usize,id as usize)}
            else {banks::walking(s.theme as usize,id as usize,n as usize)};
        let y=112-(height>>1) as i16;
        if let Some(next)=ir68_fps::upright::scaled(x,z,height,compact,&*(HITS as *const [Hit;64]),slot,limit,
            |n,i,left,zoom|display::actor(n,base+((i as usize)<<4),80+id,left,y,zoom)) {
            return next
        }
    }
    draw_standard(s,id,x,top,size,z,slot)
}

#[inline(never)]
unsafe fn draw_standard(s: &Race, id: u16, x: i16, top: i16, size: i16, z: u16, slot: u16) -> u16 {
    let limit = 85 + s.rear;
    let shape = if id >= 64 {
        let f = *BOLTS.get_unchecked(size.min(32) as usize);
        Shape::square(
            banks::SHOTS + ((s.theme as usize * 6 + id as usize - 64) << 5),
            f,
        )
    } else {
        const POLICY: Lod = Lod {
            switch: 136,
            near: 152,
        };
        let Some(f) = POLICY.select(
            size,
            z,
            id < 5,
            || {
                Shape::tall(
                    banks::object(s.theme as usize, id as usize),
                    *SMALL.get_unchecked(size.min(128) as usize),
                )
            },
            || {
                Shape::tall(
                    banks::large(s.theme as usize, id as usize),
                    *NEAR.get_unchecked(size.min(352) as usize),
                )
            },
        ) else {
            return slot;
        };
        f
    };
    sprites::draw(
        shape,
        x,
        top,
        size,
        z,
        slot,
        limit,
        &*(HITS as *const [Hit; 64]),
        |slot, tile, x, y, rows| display::strip(slot, tile, 80 + id, x, y, rows),
    )
}

/// La disponibilité de bandes vidéo ne décide ni de la cible ni de l'IA.
#[inline(never)]
pub unsafe fn prepare(s: &mut Race) {
    let p = &mut *(0x10b300 as *mut Pool);
    let n = gather(s, p).min(N);
    reg(0x10022c, word(0x100200));
    reg(0x10022e, n as u16);
    project_many::<160, 112>(p.p.get_unchecked(..n), p.xy.get_unchecked_mut(..n));
    renderer::lists().rebuild(n as u16, |j| {
        let i = j as usize;
        let id = *p.id.get_unchecked(i);
        let x = (*p.xy.get_unchecked(i) >> 16) as i16;
        let enemy = id >= 44 && id < 64;
        ir68_fps::candidates::Roles {
            visible: x >= -88 && x < 408,
            target: (enemy || id == 17) && x >= -32 && x < 352,
            simulate: enemy,
        }
    });
    reg(0x100230, word(0x100200));
}

#[inline(never)]
unsafe fn contacts(s: &mut Race, p: &Pool) {
    let center = &*(HITS as *const Hit).add(32);
    s.facing = center.edge;
    s.hit = center.depth;
    let mut target = 0;
    for &j in renderer::lists().targets.complete().unwrap_or(&[]) {
        let i = j as usize;
        let xy = *p.xy.get_unchecked(i);
        let x = (xy >> 16) as i16;
        let half = 112 - xy as i16;
        let z = p.rank.get_unchecked(i).depth();
        let id = *p.id.get_unchecked(i);
        let cell = *p.cell.get_unchecked(i);
        if half <= 0 {
            continue;
        }
        if id == 17 {
            if target == 0 && (x - 160).abs() < half / 2 + 6 && visible(x, z) {
                target = cell + 1;
                s.hitdist = z;
            }
        } else if visible(x.clamp(0, 319), z) {
            if target == 0 && (x - 160).abs() < half / 2 + if z <= 250 { 48 } else { 4 } {
                target = cell + 1;
                s.hitdist = z;
            }
            if z < 1800 && x >= 0 && x < 320 {
                rules::combat::engage(s, cell);
            }
        }
    }
    s.target = target;
}
// L’adversaire mort ne rejoint pas la liste des cibles. Seule sa dernière
// position alimente l’animation. Reprojeter à chaque rotation de caméra.
#[inline(never)]
unsafe fn collapse(s:&mut Race,slot:u16)->u16{
    let Some(point)=s.fall.camera(renderer::camera(s),208) else {return slot};
    let mut xy=[0u32;1];
    if !project_many::<160,112>(core::slice::from_ref(&point),&mut xy) {return slot}
    // Lire les deux mots après la projection. LLVM m68k peut élargir
    // un temporaire u16 à quatre octets sur la pile du projecteur.
    let age = core::ptr::read_volatile(&s.tick)
        .wrapping_sub(core::ptr::read_volatile(&s.fall.start));
    static FRAMES:[u8;16]=[2,3,4,4,5,5,5,9,9,9,9,9,9,9,9,9];
    let offset = FRAMES[(age & 15) as usize] as u16;
    let half=112-xy[0] as i16;
    let x=(xy[0]>>16) as i16;
    draw_one(s,s.fall.kind+offset,x,112-half,2*half,(point[2]>>8) as u16,slot)
}

#[inline(never)]
pub unsafe fn draw(s: &mut Race) {
    let p = &*(0x10b300 as *const Pool);
    contacts(s, p);
    // Insérer l'effet dans l'ordre de profondeur, avant les décors lointains.
    // Le tir est résolu avant la collecte. Dessiner dès le pas de l'impact.
    let mut fall_z = 0;
    if s.fall.kind != 0 {
        let age = s.tick.wrapping_sub(s.fall.start);
        if age >= 15 {
            s.fall.kind = 0;
        } else {
            if let Some(point) = s.fall.camera(renderer::camera(s), 208) {
                fall_z = (point[2] >> 8) as u16;
            }
        }
    }
    let mut slot = 96;
    let visible = renderer::lists().visible.complete().unwrap_or(&[]);
    let mut priority = 0;
    let mut reserve = 4;
    for &j in visible {
        let i = j as usize;
        let id = *p.id.get_unchecked(i);
        if (44..64).contains(&id) {
            let x = (*p.xy.get_unchecked(i) >> 16) as i16;
            if x >= -32 && x < 352 {
                priority = p.rank.get_unchecked(i).depth();
                let size=2*(112-(*p.xy.get_unchecked(i) as i16));
                if size>96 && matches!(id,44|45|54|55) {reserve=6;}
                break;
            }
        }
    }
    for &j in visible {
        if slot <= 85 + s.rear {
            break;
        }
        let i = j as usize;
        let xy = *p.xy.get_unchecked(i);
        let x = (xy >> 16) as i16;
        let half = 112 - xy as i16;
        if half <= 0 {
            continue;
        }
        let id = *p.id.get_unchecked(i);
        let z = p.rank.get_unchecked(i).depth();
        if fall_z != 0 && fall_z < z {
            slot = collapse(s, slot);
            fall_z = 0;
        }
        let anchor = if id >= 64 {
            Anchor::Projectile
        } else if id >= 44 || id < 8 {
            Anchor::Full
        } else if id >= 16
            && (id < 24 || byte(MAP + *p.cell.get_unchecked(i) as usize * 8 + 6) & 32 == 0)
        {
            Anchor::Floor
        } else {
            Anchor::Ceiling
        };
        let (size, top) = sprites::extent::<112>(half, anchor);
        if priority > z && id < 44 {
            let head=sprites::with_foreground(slot,85+s.rear,reserve,size);
            let cap = ir68_fps::upright::fit_height(size,head-(85+s.rear),reserve);
            if cap <= 0 || (id < 5 && size >= 136 && z < 152) {
                continue;
            }
            if id < 5 {
                if let Some(zoom)=sprites::six_strip_zoom(size,head-(85+s.rear),reserve) {
                    let shape=Shape {
                        tile:banks::pressure(s.theme as usize,id as usize),
                        width:96,rows:16,height:(zoom&255) as i16+1,
                    };
                    slot=sprites::draw(shape,x,top,size,z,head,85+s.rear,
                        &*(HITS as *const [Hit;64]),
                        |n,tile,left,y,_|display::front_zoom(n,tile,80+id,left,y,zoom)).min(96);
                    continue;
                }
            }
            slot = draw_one(s, id, x, top+((size-cap)>>1), cap, z, head).min(96);
        } else {
            slot = draw_one(s, id, x, top, size, z, slot);
        }
    }
    if fall_z != 0 {slot=collapse(s,slot)}
    sprites::hide_tail(&mut display::pages().height, slot, 85 + s.rear);
}

/// Ennemis découverts lors du passage précédent. Le premier passage ne lit aucun ancien état.
#[inline(never)]
pub unsafe fn think(s: &Race) {
    if s.tick == 0 {
        return;
    }
    let p = &*(0x10b300 as *const Pool);
    let mut work = 0;
    for &id in renderer::lists().simulation.complete().unwrap_or(&[]) {
        if work >= 5 {
            break;
        }
        let j = id as usize;
        let x = (*p.xy.get_unchecked(j) >> 16) as i16;
        let dist = p.rank.get_unchecked(j).depth();
        if dist > 2100 || !visible(x.clamp(0, 319), dist) {
            continue;
        }
        let k = *p.cell.get_unchecked(j) as usize;
        let e = byte(MAP + k * 8 + 7);
        if e == 0 {
            continue;
        }
        let pos = LEVEL + 40 + e as usize * 16;
        let loc = (word(pos + 4) >> 2, word(pos + 6) >> 2);
        if ir68_fps::distance(loc, (s.x, s.y)) < 180 {
            continue;
        }
        let speed = word(pos + 10);
        if speed == 0
            || s.bruised != 0 && s.focus == e as u16
            || (byte(pos + 12) == 4 && s.tick.wrapping_sub(word(pos + 14)) == 1)
        {
            continue;
        }
        let (dx, dy) = ir68_fps::chase(loc, (s.x, s.y), ((speed + 8) >> 4).max(1) as i16);
        let (nx, ny) = slide(grid(), loc.0, loc.1, dx, dy, 48);
        let next = index(nx, ny);
        if next != k {
            let other = MAP + next * 8;
            if next == index(s.x, s.y) || byte(other + 7) != 0 || byte(other + 5) & 31 != 0 {
                continue;
            }
            renderer::invalidate();
            wr((MAP + k * 8 + 7) as *mut u8, 0);
            wr((other + 7) as *mut u8, e);
        }
        reg(pos + 4, nx << 2);
        reg(pos + 6, ny << 2);
        work += 1;
    }
}

/// Ne pas franchir le plan proche d'un adversaire occupant la case voisine.
#[inline(never)]
pub unsafe fn crowded(s: &Race, x: u16, y: u16) -> bool {
    if s.tick == 0 {
        return false;
    }
    let p = &*(0x10b300 as *const Pool);
    let mut i = (word(0x10022e) as usize).min(N);
    while i > 0 {
        i -= 1;
        if !(44..64).contains(p.id.get_unchecked(i)) || p.rank.get_unchecked(i).depth() > 325 {
            continue;
        }
        let e = byte(MAP + *p.cell.get_unchecked(i) as usize * 8 + 7);
        if e == 0 {
            continue;
        }
        let pos = LEVEL + 40 + 16 * e as usize;
        let a = word(pos + 4) >> 2;
        let b = word(pos + 6) >> 2;
        if ir68_fps::approaching((s.x, s.y), (x, y), (a, b), 152) {
            return true;
        }
    }
    false
}

/// Salve du joueur sur la vue présentée. Les rayons sont écartés avant le
/// test de profondeur. Les tirs de la même salve ne traversent pas la cible.
#[inline(never)]
pub unsafe fn salvo(s: &mut Race, gun: u16) {
    use ir68_fps::burst::{angle8, count, Lane};
    if s.tick == 0 {
        return;
    }
    let nr = match gun {
        1 => 1,
        2 => 3,
        _ => 2,
    };
    s.shotscan.reset(nr, if gun == 1 { 2000 } else { 2500 });
    s.pellets = s.pellets.wrapping_add(nr);
    // Focale 208 px, |angle| <= 4/256 de tour. Les arrondis
    // de 208 tan(2 pi k/256) sont 0,5,10,15,20.
    for i in 0..nr {
        let deviation = if gun == 1 {
            0
        } else {
            angle8(ir68_fps::combat::roll(&mut s.pellet_seed))
        };
        let col = (32 + deviation) as usize;
        let x = 160 + 5 * deviation;
        let wall = (*(HITS as *const Hit).add(col)).depth;
        *s.shotscan.rays.get_unchecked_mut(i as usize) = Lane { x, wall };
    }
    let p = &*(0x10b300 as *const Pool);
    let len = (word(0x10022e) as usize).min(N);
    for j in 0..len {
        if s.shotscan.free == 0 {
            break;
        }
        let z = p.rank.get_unchecked(j).depth();
        if z > s.shotscan.range {
            break;
        }
        let id = *p.id.get_unchecked(j);
        if !(44..64).contains(&id) && id != 17 && id > 1 {
            continue;
        }
        let xy = *p.xy.get_unchecked(j);
        let x = (xy >> 16) as i16;
        let half = 112i16.wrapping_sub(xy as i16);
        if half <= 0 || x < -32 || x > 351 {
            continue;
        }
        // Rayon ennemi 50 unités Q8, colonne 47,5. La hauteur de
        // référence du demi-sprite vaut 104 unités avant projection.
        let mask = s.shotscan.take(x, (half as u16 >> 1).max(1), z);
        if mask == 0 {
            continue;
        }
        let cell = *p.cell.get_unchecked(j) as usize;
        let mut contacts = count(mask);
        if id <= 1 {
            s.blocked = s.blocked.wrapping_add(contacts);
            continue;
        }
        let enemy = byte(MAP + 8 * cell + 7);
        while contacts != 0 {
            if id == 17 && byte(MAP + 8 * cell + 5) & 31 == 18 {
                rules::barrel(s, cell, 1);
            } else if id >= 44 && enemy != 0 && byte(MAP + 8 * cell + 7) == enemy {
                rules::combat::hit(s, cell, enemy, 1);
            } else {
                break;
            }
            s.hits = s.hits.wrapping_add(1);
            contacts -= 1;
        }
    }
}
