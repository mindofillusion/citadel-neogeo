//! Point d'entrée du niveau. La mémoire sauvegardée ne contient ni clé ni état local.
use super::*;
use ir68_fps::resume;

#[inline(never)]
fn valid(s: &mut Race) -> bool {
    let mut entry = s.entry;
    let mut level = 0;
    if s.editor.used != 20 || !resume::read(&s.editor.symbols, &mut level, &mut entry) {
        return false;
    }
    if level >= 21 || entry.health > 500 {
        return false;
    }
    let mut parts = 0;
    for i in 0..level {
        parts += unsafe { *PIECES.get_unchecked(i as usize) } as u16;
    }
    if entry.parts > parts {
        return false;
    }
    let a = &entry.stock;
    if a[1] > 999 || a[2] > 999 || a[3] > 999 || a[4] > 999 || a[5] > 999 || a[6] > 999 {
        return false;
    }
    s.entry = entry;
    s.level = level;
    true
}

#[inline(never)]
pub unsafe fn handle(s: &mut Race, key: u16) {
    if key == 0 {
        return;
    }
    if s.mode == 8 {
        if key & 256 != 0 {
            s.mode = 2;
            s.press = 0;
            s.hud[0] = 65535;
            display::page(0, 0);
            display::hud(s);
        } else if key & (32 | 128 | 64) != 0 {
            s.mode = 5;
            display::page(0, 0);
            s.hud[0] = 65535;
            display::hud(s);
            display::survey(s);
        }
        return;
    }
    if key & 64 != 0 {
        s.mode = 0;
        display::title(s.level);
        display::arm_mode(s.auto_arm);
        display::shot_mode(s.spread);
        return;
    }
    if key & 256 != 0 {
        if valid(s) {
            s.mode = 1;
            s.load = 0;
            s.preserve = 2;
            display::page(0, 0);
            display::msg(b"     LOADING    ");
            sound(2);
        } else {
            display::text(10, 19, 4, b" CHECK YOUR CODE    ");
        }
        return;
    }
    if key & 32 != 0 {
        s.editor.back();
    } else if key & 16 != 0 {
        s.editor.add();
    } else {
        let dx = if key & 4 != 0 {
            -1
        } else if key & 8 != 0 {
            1
        } else {
            0
        };
        let dy = if key & 1 != 0 {
            -1
        } else if key & 2 != 0 {
            1
        } else {
            0
        };
        s.editor.move_by(dx, dy);
    }
    display::keys(&s.editor);
}
