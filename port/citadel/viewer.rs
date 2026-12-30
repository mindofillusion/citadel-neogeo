//! Lecture seule du lien entre un déclencheur et ses destinations.
//! Les positions d'origine sont des coordonnées de carte, jamais des pointeurs.
use super::*;
use ir68_fps::links::{Effect, Span};
use ir68_fps::survey::{window, Cursor};

const WARP: u8 = 7;
#[inline(never)]
unsafe fn preview(s: &Race, origin: u16, index: u16) -> Option<(Effect, u16)> {
    let base = (origin as usize) << 3;
    if base >= 32768 {
        return None;
    }
    if byte(MAP + base + 5) & 31 == 4 {
        let p = rules::locate(s, base + 4, false);
        if p != 0 && p <= MAP + 39998 && word(p) < 32768 {
            return Some((
                Effect {
                    code: WARP,
                    value: 0,
                    target: word(p),
                },
                1,
            ));
        }
    }
    let slots = byte(MAP + base + 4);
    let lvl = s.level as usize;
    let a = *TRIGGER_START.get_unchecked(lvl) as usize;
    let b = *TRIGGER_START.get_unchecked(lvl + 1) as usize;
    let entries = TRIGGERS.get_unchecked(a..b);
    for f in 0..4 {
        let id = byte(MAP + base + f) & 62;
        let reader = (slots >> (6 - 2 * f)) & 3 == 1;
        if !reader && id != 44 && id != 46 {
            continue;
        }
        let key = (base + if reader { 5 } else { f }) as u16;
        let entry = ir68_fps::triggers::lookup(entries, key)?;
        let span = Span::from_entry(
            entry,
            !reader && id == 46,
            if reader { 2 } else { 0 },
            40000,
        );
        let at = span.address(index);
        if at == 0 {
            return None;
        }
        let ptr = MAP + at as usize;
        let effect = Effect::decode(word(ptr), word(ptr + 2), 32768)?;
        return Some((effect, span.len()));
    }
    None
}

#[inline(never)]
unsafe fn show(s: &mut Race, n: u16) {
    let Some((effect, total)) = preview(s, s.origin, n) else {
        display::text(2, 25, 6, b"NO LINK   B HOME ");
        return;
    };
    s.mode = 9;
    s.link_index = n;
    s.link_count = total;
    let dest = effect.target >> 3;
    let x = dest & 63;
    let y = dest >> 6;
    s.cursor = Cursor::center(x, y);
    s.west = window(x, 65535, 35, 64);
    s.south = window(y, 65535, 21, 64);
    display::survey(s);
    display::text(2, 24, 1, b"LEFT RIGHT   B BACK    START RESUME ");
    display::text(2, 25, 6, b"LINK 00/00                          ");
    display::num(7, 25, 2, n + 1, 2);
    display::num(10, 25, 1, total, 2);
    let action: &[u8] = match effect.code {
        0 => b"OPEN",
        1 => b"CLOSE",
        2 => b"LOCK",
        3 => b"UNLOCK",
        4 => b"WALL",
        5 => b"ITEM",
        6 => b"COLUMN",
        WARP => b"WARP",
        _ => b"UNKNOWN",
    };
    display::text(14, 25, 3, action);
    if matches!(effect.code, 0 | 1 | 4) {
        display::text(
            21,
            25,
            1,
            match effect.target & 3 {
                0 => b"N",
                1 => b"E",
                2 => b"S",
                _ => b"W",
            },
        );
    }
    if matches!(effect.code, 4..=6) {
        display::num(23, 25, 2, effect.value as u16, 3);
    }
    display::text(27, 25, 6, b"TO X00 Y00");
    display::num(31, 25, 2, x, 2);
    display::num(35, 25, 2, y, 2);
    display::text(2, 26, 6, b"FROM X00 Y00        A NEXT          ");
    display::num(8, 26, 1, s.origin & 63, 2);
    display::num(12, 26, 1, s.origin >> 6, 2);
}

#[inline(never)]
pub unsafe fn handle(s: &mut Race, key: u16) {
    if s.mode == 9 {
        if key & 32 != 0 {
            s.mode = 5;
            s.cursor = Cursor::center(s.origin & 63, s.origin >> 6);
            s.west = s.origin_w;
            s.south = s.origin_s;
            display::survey(s);
        } else if key & (4 | 8 | 16) != 0 {
            let n = ir68_fps::links::cycle(s.link_count, s.link_index, key & 4 != 0);
            if n != s.link_index {
                show(s, n);
            }
        }
    } else if key & 32 != 0 {
        s.browsing = 0;
        s.cursor = Cursor::center(s.x >> 8, s.y >> 8);
        s.west = window(s.cursor.x, 65535, 35, 64);
        s.south = window(s.cursor.y, 65535, 21, 64);
        display::survey(s);
    } else if key & 16 != 0 {
        s.origin = s.cursor.x + 64 * s.cursor.y;
        s.origin_w = s.west;
        s.origin_s = s.south;
        show(s, 0);
    }
}
