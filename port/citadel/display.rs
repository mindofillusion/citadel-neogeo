//! Pilote unifié FIX/SCB, dérivé du transfert de la course 08.
use super::*;
const A: usize = 0x3c0000;
const D: usize = 0x3c0002;
static PAL: Words<40960> = Words(*include_bytes!("../../tmp/ir68_fps/pal.bin"));
pub unsafe fn colors(n: u16) {
    let addr = PAL.0.as_ptr().cast::<u16>().add(n as usize * 2560);
    let mut i = 0;
    while i < 2560 {
        reg(0x400000 + i * 2, rd(addr.add(i)));
        i += 1;
    }
}
#[inline(always)]
pub unsafe fn pages() -> &'static mut ir68_fps::Pages {
    renderer::page().planes()
}
#[inline(never)]
pub unsafe fn present() {
    renderer::page().publish_drawn(|a|reg(A,a),|v|reg(D,v));
}
pub unsafe fn init() {
    colors(0);
    reg(0x401ffe, 0);
    for base in [0, 96] {
        reg(A, 0x8001 + base);
        for _ in 0..20 {
            reg(D, 0xfff);
        }
        reg(A, 0x8401 + base);
        for slot in 0..20 {
            reg(D, slot << 11);
        }
        reg(A, 0x8400 + base + 21);
        let mut i = 0;
        while i < 64 {
            reg(D, (5 * i) << 7);
            i += 1;
        }
    }
}
pub fn hide() {
    reg(A, 0x8201);
    let mut i = 0;
    while i < 191 {
        reg(D, 0);
        i += 1;
    }
}
#[inline(always)]
fn cell(x: u16, y: u16, t: u16) {
    reg(A, 0x7002 + (x << 5) + y);
    reg(D, t);
}
#[inline(never)]
pub fn page(start: u16, p: u16) {
    let mut x = 0;
    while x < 40 {
        reg(A, 0x7002 + (x << 5));
        let mut j = 0;
        while j < 28 {
            reg(
                D,
                if start == 0 {
                    0
                } else {
                    (p << 12) + start + x * 28 + j
                },
            );
            j += 1;
        }
        x += 1;
    }
}
#[inline(never)]
pub fn text(x: u16, y: u16, p: u16, txt: &[u8]) {
    let mut i = 0;
    while i < txt.len() {
        cell(x + i as u16, y, (p << 12) + txt[i] as u16);
        i += 1;
    }
}
#[inline(never)]
pub fn num(x: u16, y: u16, p: u16, mut n: u16, places: u16) {
    let mut j = 0;
    while j < places {
        let q = ((n as u32 * 52429) >> 19) as u16;
        cell(x + places - 1 - j, y, (p << 12) + 48 + n - q * 10);
        n = q;
        j += 1;
    }
}
pub fn msg(t: &[u8]) {
    text(12, 13, 2, t)
}
pub fn select(l: u16) {
    text(
        11,
        14,
        3,
        if l < 21 {
            b"  CAMPAIGN    00  "
        } else {
            b"  TRAINING    00  "
        },
    );
    num(25, 14, 2, if l < 21 { l + 1 } else { l - 20 }, 2);
}
pub fn shot_mode(enabled: u16) {
    text(
        12,
        20,
        2,
        if enabled != 0 {
            b" D SPREAD  ON   "
        } else {
            b" D SPREAD  OFF  "
        },
    );
}
pub fn arm_mode(enabled: u16) {
    text(
        12,
        21,
        2,
        if enabled == 0 {
            b" B AUTO ARM OFF "
        } else {
            b" B AUTO ARM ON  "
        },
    );
}
pub fn title(l: u16) {
    page(1376, 7);
    text(12, 9, 1, b" VIRTUAL DESIGN ");
    text(12, 10, 6, b"  AMIGA  1995   ");
    text(12, 12, 3, b"  IR68 NEO GEO  ");
    select(l);
    text(12, 16, 1, b" <  SELECT   >  ");
    text(12, 18, 2, b"  PRESS START   ");
    text(12, 19, 3, b" C ENTER CODE   ");
}
#[inline(always)]
pub unsafe fn strip(slot: u16, tile: usize, pal: u16, x: i16, y: i16, h: u16) {
    *pages().height.get_unchecked_mut(slot as usize) = ((496 - y as u16) << 7) | h;
    let back=pages().back();
    let column=renderer::strip(slot,back);
    let slot=slot+back;
    reg(A, 0x8000 + slot);
    reg(D, 0xfff);
    reg(A, 0x8400 + slot);
    reg(D, (x as u16) << 7);
    reg(A, slot << 6);
    let attr = (pal << 8) | (((tile >> 16) as u16) << 4);
    column.write(h,ir68_fps::attributes::Attributes::uniform(attr),
        |j|tile as u16+j,|step|reg(0x3c0004,step),|value|reg(D,value));
}
// Une seule évaluation UV pour deux tuiles en miroir vertical.
// L'ordre en VRAM reste plafond lointain en bas, sol lointain en haut.
static PLAN_SLOTS: Words<128> = Words(*include_bytes!("../../tmp/ir68_fps/plan_slots.bin"));
static WALL_MAP: Words<524288> = Words(*include_bytes!("../../tmp/ir68_fps/wall_map.bin"));
#[inline(always)]
pub unsafe fn wall_indices(theme:u16)->*const u16 {
    WALL_MAP.0.as_ptr().cast::<u16>().add(theme as usize*32768)
}
#[inline(always)]
pub fn wall_bank(theme:u16)->u16 {
    ((0x93u16>>theme)&1)<<4
}
static PLAN_UV: Words<{ ir68_fps::world::TABLE_BYTES }> =
    Words(*include_bytes!("../../tmp/ir68_fps/plan_uv5.bin"));

#[inline(never)]
pub unsafe fn ground(s: &mut Race) {
    use ir68_fps::world::{pose, PER_ANGLE};
    let back = pages().back();
    let key = pose(s.x, s.y, s.angle, s.theme);
    let last = &mut s.plane_pose[ir68_fps::Pages::cache_index(back)];
    if *last == key {
        return;
    }
    let table = PLAN_UV
        .0
        .as_ptr()
        .cast::<u16>()
        .add((s.angle as usize & 255) * PER_ANGLE * 2);
    let slots=PLAN_SLOTS.0.as_ptr().cast::<[u16;8]>().add(s.theme as usize);
    let heights = pages().height.as_mut_ptr();
    for slot in 1..=20 {
        heights.add(slot).write((496 << 7) | 14);
    }
    // Les emplacements 1 à 20 sont réservés aux plans sur les deux pages.
    reg(0x3c0004, 2);
    if (*last >> 24) != (key >> 24) {
        ground140::attributes(&*slots, back + 1);
    }
    ground140::ir68_fps_ground140(
        &*table.cast::<[u16; PER_ANGLE * 2]>(),
        key,
        &*slots,
        (back + 1) as u32,
    );
    reg(0x3c0004, 1);
    *last = key;
}
#[inline(never)]
pub unsafe fn walls(s: &mut Race) {
    use ir68_fps::history::History;
    // Deux blocs de 640 octets entre Pages et Sight. La liste des objets
    // commence toujours après le dernier sprite de mur de cette page.
    const HISTORY: usize = 0x10b700;
    const _: () = assert!(HISTORY + 2 * core::mem::size_of::<History>() <= 0x10c000);
    const _: () = assert!(0x10b600 + core::mem::size_of::<ir68_fps::Pages>() <= HISTORY);
    let first = 21 + aperture::paint(s);
    let back = pages().back();
    let page = ir68_fps::Pages::cache_index(back);
    // Les ouvertures peuvent déplacer la fin du groupe de murs.
    for i in 85..first+64 { renderer::strip(i,back).invalidate(); }
    let hits = &*(HITS as *const [Hit; 64]);
    let heights = &mut *pages()
        .height
        .as_mut_ptr()
        .add(first as usize)
        .cast::<[u16; 64]>();
    let history = (HISTORY as *mut History).add(page);
    let key = ir68_fps::world::pose(s.x, s.y, s.angle, s.theme) | ((s.rear as u32) << 27);
    let previous = s.wall_pose[page];
    let near = if cfg!(ir68_near18) { 375u32 } else { 0u32 };
    let destination = ((wall_bank(s.theme) as u32) << 16) | (first + back) as u32;
    let thresholds = (near << 16) | 1050;
    if previous == key {
        let mut changed = [0u8; 8];
        if let Some(n) = (*history).changes(hits, heights, &mut changed) {
            if n == 0 { return }
            let ids = changed.iter().take(n);
            wall64::emit(hits, heights, &HEIGHT, destination, thresholds,
                wall_indices(s.theme), ids.map(|&i| i as usize));
            // changes() ne renvoie que des colonnes de la page courante.
            if !(*history).commit_columns(hits, heights, &changed, n) {
                s.wall_pose[page] = u32::MAX;
            }
            return;
        }
    }
    wall64::ir68_fps_wall64(hits, heights, &HEIGHT, destination, thresholds,
        wall_indices(s.theme));
    // Sur une vue en mouvement, éviter aussi de remplir un cache inutile.
    if previous & 0x7fff_ffff != key {
        s.wall_pose[page] = key | 0x8000_0000;
        return;
    }
    core::ptr::copy_nonoverlapping(hits, core::ptr::addr_of_mut!((*history).hits), 1);
    core::ptr::copy_nonoverlapping(heights, core::ptr::addr_of_mut!((*history).heights), 1);
    s.wall_pose[page] = key;
}
#[inline(always)]
fn instrument(x: u16, base: u16) {
    reg(A, 0x7002 + (x << 5) + 22);
    reg(D, base);
    reg(D, base + 1);
    reg(D, base + 2);
    reg(D, base + 3);
}
/// Quatre cellules centrées sur la projection, puis les douze cellules
/// périphériques seulement si la direction de l'impact a changé.
#[inline(never)]
unsafe fn aim(s: &mut Race, invalid: bool) {
    use ir68_fps::reticle::{shape, RING};
    let mark = shape(
        s.bruised != 0,
        s.bruised != 0 && s.fatal != 0,
        s.fire > 1,
        s.gun != 0 && s.ammo == 0,
    );
    if invalid || mark != s.mark {
        let color = match mark {
            1 => 2,
            2 => 3,
            3 => 4,
            4 => 6,
            _ => 1,
        };
        let tile = (color << 12) + 4032 + 4 * mark;
        reg(A, 0x7002 + (19 << 5) + 13);
        reg(D, tile);
        reg(D, tile + 1);
        reg(A, 0x7002 + (20 << 5) + 13);
        reg(D, tile + 2);
        reg(D, tile + 3);
        s.mark = mark;
    }
    let dir = if s.hurt != 0 {
        s.bearing.sector(sine(s.angle + 64), sine(s.angle))
    } else {
        0
    };
    if invalid || dir != s.ring {
        for (i, &(x, y, k)) in RING.iter().enumerate() {
            if k == dir {
                cell(18 + x, 12 + y, 0x4000 + 4052 + i as u16)
            } else if k == s.ring && !invalid {
                cell(18 + x, 12 + y, 0)
            }
        }
        s.ring = dir;
    }
}
#[inline(never)]
pub unsafe fn hud(s: &mut Race) {
    let invalid = s.hud[0] == 65535;
    aim(s, invalid);
    let key = banks::COMPASS.tile(s.angle);
    if invalid || s.needle != key {
        for x in 0..4 {
            instrument(15 + x, 0x8000 + key + x * 4);
        }
        s.needle = key;
    }
    if invalid {
        // Trois bandes non contiguës, contournement du pliage LLVM des
        // indices d'un tableau local vers un déplacement de pile constant.
        let first = 0x8000 + banks::COMPASS.end();
        instrument(14, first);
        instrument(19, first + 4);
        instrument(24, first + 8);
    }
    if invalid || s.hud[3] != s.gun {
        let n = s.gun;
        for x in 0..4 {
            instrument(
                20 + x,
                ((9 + n) << 12) + 2560 + s.theme * 112 + n * 16 + x * 4,
            );
        }
    }
    let mut hint = 0;
    if s.facing < 32768 && s.hit < 375 {
        let k = s.facing as usize;
        let id = byte(MAP + k) & 62;
        if id == 44 || id == 46 {
            hint = 10;
        }
        if (byte(MAP + (k & !7) + 4) >> ((3 - (k & 3)) * 2)) & 3 == 1 {
            hint = 11;
        }
    }
    let notice = if s.wait > 0 { s.notice } else { hint };
    if s.hud[0] == s.hp
        && s.hud[1] == s.ammo
        && s.hud[2] == s.cards
        && s.hud[3] == s.gun
        && s.hud[4] == s.kills
        && s.hud[5] == notice
        && s.hud[6] == s.level
    {
        return;
    }
    s.hud = [s.hp, s.ammo, s.cards, s.gun, s.kills, notice, s.level];
    text(1, 26, 1, b"HP");
    num(3, 26, if s.hp < 30 { 4 } else { 5 }, s.hp, 3);
    text(7, 26, 1, b"KEY");
    num(10, 26, 2, s.cards, 1);
    text(27, 26, 1, b"GUN");
    num(30, 26, 3, s.gun, 1);
    text(32, 26, 1, b"AMMO");
    num(36, 26, 2, s.ammo, 3);
    if notice != 0 {
        text(
            11,
            26,
            2,
            match notice {
                1 => b" WEAPON READY  ",
                2 => b"   SUPPLIES    ",
                3 => b"  ACCESS KEY   ",
                4 => b"   ACTIVATED   ",
                5 => b"  DOOR LOCKED  ",
                6 => b"  NEED RED KEY ",
                7 => b" NEED GREEN KEY",
                8 => b" NEED BLUE KEY ",
                9 => b"  TELEPORTED   ",
                10 => b"   B SWITCH    ",
                11 => b"   B USE KEY   ",
                12 => b"   EXPLOSION   ",
                13 => b" BOMB PART 0/6 ",
                _ => b"    CITADEL    ",
            },
        );
        if notice == 13 {
            num(22, 26, 1, s.parts, 1);
        }
    } else {
        text(11, 26, 6, b"  L00 P0 K000  ");
        num(18, 26, 2, s.parts, 1);
        num(14, 26, 1, s.level + 1, 2);
        num(21, 26, 1, s.kills, 3);
    }
}

/// Lecture du seul bloc sélectionné. Ne déclenche jamais la commande.
#[inline(never)]
unsafe fn details(s: &Race) {
    let pos = ((s.cursor.y as usize) << 6) + s.cursor.x as usize;
    let base = pos * 8;
    let kind = byte(MAP + base + 5) & 31;
    let item = byte(MAP + base + 6) & 31;
    let mut label: &[u8] = b"FLOOR";
    let mut target = 65535;
    let mut card = 0;
    if pos == index(s.x, s.y) {
        label = b"PLAYER";
    }
    if item != 0 {
        label = match item {
            2..=7 => b"WEAPON",
            8..=13 => b"AMMO",
            14..=16 => b"CARD",
            17 => b"MEDKIT",
            18 => b"SPEED",
            19 => b"DRINK",
            20 => b"BOMB PART",
            _ => b"ITEM",
        };
    }
    if byte(MAP + base + 7) != 0 {
        label = b"HOSTILE";
    }
    if kind == 4 {
        label = b"TELEPORT";
        let ptr = rules::locate(s, base + 4, false);
        if ptr != 0 {
            target = word(ptr) >> 3;
        }
    } else if kind == 18 {
        label = b"BARREL";
    }
    let lock = byte(MAP + base + 4);
    for f in 0..4 {
        let w = byte(MAP + base + f) & 62;
        if lock >> (6 - f * 2) & 3 == 1 {
            let at = rules::locate(s, base + 5, false);
            if at != 0 {
                let v = word(at);
                if (1..=3).contains(&v) {
                    card = v;
                    label = b"READER";
                    if word(at + 2) < 65534 {
                        target = word(at + 4) >> 3;
                    }
                }
            }
            break;
        }
        if w == 44 || w == 46 {
            label = b"SWITCH";
            let at = rules::locate(s, base + f, w == 46);
            if at != 0 {
                target = word(at + 2) >> 3;
            }
            break;
        }
        if (w == 30 || w == 36) && item == 0 && kind == 0 && byte(MAP + base + 7) == 0 {
            label = b"DOOR";
        }
    }
    if pos == s.exit as usize {
        label = b"EXIT";
    }
    text(2, 2, 6, b"                                    ");
    text(2, 2, 3, label);
    if card != 0 {
        text(12, 2, 2, b"CARD 0");
        num(17, 2, 2, card, 1);
        text(19, 2, 1, b"HAVE");
        num(24, 2, 5, *s.keys.get_unchecked(card as usize), 2);
    }
    if target < 4096 {
        text(27, 2, 6, b"TO X00 Y00");
        num(31, 2, 2, target & 63, 2);
        num(35, 2, 2, target >> 6, 2);
    }
}

/// Une case de plan. La position du joueur et celle du pointeur sont distinctes.
#[inline(never)]
unsafe fn symbol(s: &Race, x: u16, y: u16, selected: bool) -> u16 {
    let pos = (y << 6) + x;
    if pos as usize == index(s.x, s.y) {
        return 0x1000 + 1356 + ir68_fps::survey::octant(s.angle);
    }
    let base = MAP + ((pos as usize) << 3);
    let mut mask = 0;
    let mut pal = 6;
    for i in 0..4 {
        let w = byte(base + i);
        if !ir68_fps::open(w) {
            mask |= 1 << i;
        }
        let id = w & 62;
        if id == 30 || id == 36 {
            pal = 3;
        }
        if id == 44 || id == 46 {
            pal = 2;
        }
    }
    if byte(base + 5) & 31 == 4 {
        pal = 3;
        mask |= 32;
    }
    if byte(base + 6) & 31 != 0 {
        mask |= 16;
        pal = 5;
    }
    if byte(base + 7) != 0 {
        mask |= 16;
        pal = 4;
    }
    if pos == s.exit {
        mask |= 32;
        pal = 2;
    }
    (pal << 12) + (if selected { 1292 } else { 2496 }) + mask
}
#[inline(never)]
unsafe fn board(s: &Race) {
    for x in 0..35 {
        reg(A, 0x7002 + ((x + 2) << 5) + 3);
        let a = s.west + x;
        for y in 0..21 {
            let b = s.south + 20 - y;
            reg(D, symbol(s, a, b, a == s.cursor.x && b == s.cursor.y));
        }
    }
}
#[inline(never)]
unsafe fn caption(s: &Race) {
    if s.browsing != 0 {
        text(2, 25, 1, b"A LINKS   B HOME ");
    } else {
        text(2, 25, 1, b"A RETRY   B MENU ");
    }
    num(7, 1, 3, s.cursor.x, 2);
    num(11, 1, 3, s.cursor.y, 2);
    details(s);
}
/// En pause, déplacer seulement deux motifs sauf au franchissement du cadre.
#[inline(never)]
pub unsafe fn pan(s: &mut Race, old_x: u16, old_y: u16) {
    use ir68_fps::survey::window;
    let x = s.cursor.x;
    let y = s.cursor.y;
    let west = window(x, s.west, 35, 64);
    let south = window(y, s.south, 21, 64);
    if west != s.west || south != s.south {
        s.west = west;
        s.south = south;
        board(s);
    } else {
        cell(
            2 + old_x - west,
            23 + south - old_y,
            symbol(s, old_x, old_y, false),
        );
        cell(2 + x - west, 23 + south - y, symbol(s, x, y, true));
    }
    caption(s);
}
/// La carte ne déclenche aucun événement.
#[inline(never)]
pub unsafe fn survey(s: &Race) {
    for x in 0..40u16 {
        reg(A, 0x7002 + (x << 5));
        for _ in 0..28 {
            reg(D, 0x3020);
        }
    }
    board(s);
    text(2, 1, 6, b"MAP X00 Y00  YOU 00 00  EXIT 00 00  ");
    num(19, 1, 1, s.x >> 8, 2);
    num(22, 1, 1, s.y >> 8, 2);
    num(31, 1, 2, s.exit & 63, 2);
    num(34, 1, 2, s.exit >> 6, 2);
    caption(s);
    text(2, 24, 1, b"MOVE  C ARSENAL        START RESUME ");
    if s.level < 21 {
        text(18, 24, 3, b"D CODE");
    }
    text(19, 25, 4, b"HOSTILE ");
    text(27, 25, 5, b"ITEM ");
    text(32, 25, 3, b"DOOR ");
    text(2, 26, 2, b"P0/6  EXIT / SWITCH");
    num(3, 26, 2, s.parts, 1);
    text(24, 26, 3, b"TELEPORT");
}

/// Inventaire sur le plan FIX, simulation suspendue. Les sept dessins
/// proviennent des mêmes tuiles que le HUD. Seule la sélection change.
#[inline(never)]
pub unsafe fn arsenal(s: &Race) {
    for x in 0..40u16 {
        reg(A, 0x7002 + (x << 5));
        for _ in 0..28 {
            reg(D, 0x3020);
        }
    }
    text(2, 1, 3, b"ARSENAL");
    text(17, 1, 1, b"HP");
    num(20, 1, 5, s.hp, 3);
    text(27, 1, 1, b"PARTS");
    num(33, 1, 2, s.parts, 1);
    text(34, 1, 1, b"/6");
    const NAMES: [&[u8; 9]; 7] = [
        b"HANDS    ",
        b"HANDGUN  ",
        b"SHOTGUN  ",
        b"MACHINE  ",
        b"FLAMER   ",
        b"BOLTER   ",
        b"LAUNCHER ",
    ];
    for n in 1..=6u16 {
        let x = 2 + 18 * ((n - 1) & 1);
        let y = 4 + 6 * ((n - 1) >> 1);
        let owned = s.flags & (1 << n) != 0;
        let active = s.gun == n;
        let color = if active {
            2
        } else if owned {
            1
        } else {
            6
        };
        let rows = if n == 6 { 3 } else { 2 };
        for j in 0..4 {
            reg(A, 0x7002 + ((x + j) << 5) + y + 3 - rows);
            let tile = ((9 + n) << 12) + 3616 + s.theme * 52 + (n - 1) * 8 + j * rows;
            for k in 0..rows {
                reg(D, tile + k);
            }
        }
        let name = *NAMES.get_unchecked(n as usize);
        text(x + 5, y, color, name);
        text(x + 5, y + 1, 6, b"AMMO");
        let ammo = *s.stock.get_unchecked(n as usize);
        num(x + 10, y + 1, if ammo == 0 { 4 } else { color }, ammo, 3);
        text(
            x + 5,
            y + 3,
            color,
            if active {
                b"SELECTED"
            } else if owned && ammo == 0 {
                b"EMPTY   "
            } else if owned {
                b"READY   "
            } else {
                b"LOCKED  "
            },
        );
    }
    text(2, 21, 6, b"ACTIVE");
    text(10, 21, 2, *NAMES.get_unchecked(s.gun as usize));
    text(21, 21, 1, b"KEYS");
    // Garder les couleurs en immédiats. Sur m68k LLVM 19 pouvait perdre
    // l'index d'une table locale et prendre la couleur dans la pile.
    num(27, 21, 4, s.keys[1], 2);
    num(30, 21, 5, s.keys[2], 2);
    num(33, 21, 3, s.keys[3], 2);
    text(2, 23, 3, b"UP/DN LOADED   L/R NEXT     C MAP");
    text(2, 25, 1, b"START RESUME     A RETRY     B MENU");
}

/// Les six poses originales de la bombe résident dans la banque FIX.
/// Elles ne consomment aucun des emplacements des sprites du monde.
#[inline(never)]
pub unsafe fn finished(s: &Race) {
    let mut col = 0;
    while col < 28 {
        reg(A, 0x7002 + ((6 + col) << 5) + 6);
        let edge = if col == 0 {
            0
        } else if col == 27 {
            2
        } else {
            1
        };
        let tile = 0x3000 + 3600 + edge;
        reg(D, tile);
        let mut y = 0;
        while y < 9 {
            reg(D, tile + 3);
            y += 1;
        }
        reg(D, tile + 6);
        col += 1;
    }
    text(8, 8, 6, if s.level >= 21 { b"TRAIN" } else { b"LEVEL" });
    num(
        9,
        9,
        1,
        if s.level >= 21 {
            s.level - 20
        } else {
            s.level + 1
        },
        2,
    );
    text(27, 8, 6, b"KILLS");
    num(28, 9, 1, s.kills, 3);
    if s.mode == 4 {
        text(15, 9, 4, b"GAME OVER");
        text(13, 12, 1, b" RETRY LEVEL  ");
        text(10, 15, 2, b" A RETRY     B MENU ");
        return;
    }
    if s.level >= 21 {
        msg(b" TRAINING CLEAR ");
        if s.level < 25 {
            text(8, 15, 1, b" A NEXT  C RETRY  B MENU ");
        } else {
            text(10, 15, 1, b" A RETRY     B MENU ");
        }
        return;
    }
    if s.parts > 0 && s.parts <= 6 {
        let mut x = 0;
        while x < 6 {
            reg(A, 0x7002 + ((17 + x) << 5) + 7);
            let start = 3456 + (s.parts - 1) * 24 + x * 4;
            reg(D, start);
            reg(D, start + 1);
            reg(D, start + 2);
            reg(D, start + 3);
            x += 1;
        }
    }
    text(13, 11, 1, b" BOMB PARTS 0/6");
    num(25, 11, 2, s.parts, 1);
    if s.level == 20 {
        if s.parts == 6 {
            msg(b" MISSION CLEAR  ");
        } else {
            msg(b" BOMB INCOMPLETE");
        }
        text(10, 15, 1, b" A RETRY     B MENU ");
    } else {
        let missed = *PIECES.get_unchecked(s.level as usize) != 0 && s.parts == s.entry.parts;
        if missed {
            text(12, 13, 4, b"  PART MISSED   ");
        } else {
            msg(b" LEVEL COMPLETE ");
        }
        text(8, 15, 1, b" A NEXT  C RETRY  B MENU ");
    }
}

/// Affichage sur le plan FIX uniquement. L'inventaire utilisé est celui de l'entrée.
fn symbols(panel: &ir68_fps::resume::Editor, y: u16) {
    let mut x = 8;
    for i in 0..20u16 {
        let c = if i < panel.used {
            let code = unsafe { *panel.symbols.get_unchecked(i as usize) };
            (unsafe { *ir68_fps::resume::ALPHABET.get_unchecked((code & 31) as usize) }) as u16
        } else {
            45
        };
        let pal = if i == panel.used {
            2
        } else if i < panel.used {
            1
        } else {
            6
        };
        cell(x, y, (pal << 12) + c);
        x += 1;
        if i == 4 || i == 9 || i == 14 {
            x += 1;
        }
    }
}

#[inline(never)]
pub fn keys(panel: &ir68_fps::resume::Editor) {
    symbols(panel, 6);
    for i in 0..32u16 {
        let c = unsafe { *ir68_fps::resume::ALPHABET.get_unchecked(i as usize) } as u16;
        let x = 5 + 4 * (i & 7);
        let y = 10 + 2 * (i >> 3);
        cell(x - 1, y, if i == panel.cursor { 0x203e } else { 0x3020 });
        cell(x, y, (if i == panel.cursor { 0x2000 } else { 0x1000 }) + c);
    }
    if panel.used == 20 {
        text(10, 19, 5, b" READY TO CONTINUE  ");
    } else {
        text(10, 19, 3, b" ENTER CODE   00/20 ");
        num(24, 19, 2, panel.used, 2);
    }
}
pub fn resume_screen(s: &Race) {
    for x in 0..40u16 {
        reg(A, 0x7002 + (x << 5));
        for _ in 0..28 {
            reg(D, 0x3020);
        }
    }
    if s.mode == 7 {
        text(12, 2, 3, b" CONTINUE GAME ");
        keys(&s.editor);
        text(5, 22, 1, b"A TYPE    B DELETE    C CANCEL");
        text(11, 25, 2, b" START TO LOAD ");
    } else {
        text(12, 3, 3, b" LEVEL RESTART ");
        text(5, 7, 1, b"LEVEL 00    HP 000    PARTS 0/6");
        num(11, 7, 2, s.level + 1, 2);
        num(20, 7, 5, s.entry.health, 3);
        num(33, 7, 2, s.entry.parts, 1);
        text(9, 11, 3, b" YOUR CONTINUE CODE ");
        symbols(&s.editor, 14);
        text(4, 18, 6, b" RESTORES THE START OF THE LEVEL ");
        text(4, 20, 1, b" PRESS C ON THE TITLE SCREEN ");
        text(7, 25, 2, b"B MAP        START RESUME");
    }
}
