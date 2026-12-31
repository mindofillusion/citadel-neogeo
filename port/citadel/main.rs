#![no_std]
//! Adaptation Citadel. Couche manette et composition à deux temps héritées d’Ion Rift.
use core::ptr::{read_volatile as rd, write_volatile as wr};
use ir68_3d::fixed::mul_shift;
use ir68_fps::{index, slide, Hit, Map, Ray};
use pad68::{Buttons, Profile};
mod aperture;
mod banks;
mod continue_game;
mod display;
mod objects;
mod rules;
#[path = "../ir68_fps/strip.rs"]
mod strip;
#[path = "../ir68_fps/indexed.rs"]
mod wall64;
#[path = "../ir68_fps/packed.rs"]
mod ground140;
mod viewer;
include!("../../tmp/ir68_fps/tables.rs");
#[repr(C,align(2))]
struct Words<const N: usize>([u8; N]);
static RAYS: Words<131072> = Words(*include_bytes!("../../tmp/ir68_fps/rays.bin"));
#[inline(always)]
fn reg(a: usize, n: u16) {
    unsafe { wr(a as *mut u16, n) }
}
mod mixer;
use mixer::*;
#[inline(always)]
unsafe fn word(a: usize) -> u16 {
    rd(a as *const u16)
}
#[inline(always)]
unsafe fn byte(a: usize) -> u8 {
    rd(a as *const u8)
}
include!("state.rs");
const MAP: usize = 0x101000;
const LEVEL: usize = MAP + 32768;
const HITS: usize = 0x10b000;
#[inline(always)]
unsafe fn grid() -> &'static Map {
    &*(MAP as *const Map)
}
#[inline(always)]
unsafe fn sine(i: u16) -> i16 {
    *SIN.get_unchecked(i as usize)
}
#[inline(never)]
unsafe fn scan(s: &mut Race, first: usize) {
    let seen = &mut *(0x10c000 as *mut ir68_fps::Sight);
    if first == 0 {
        seen.clear();
    }
    let rays = RAYS.0.as_ptr().cast::<Ray>().add((s.angle as usize) << 6);
    strip::ir68_fps_strip32(
        grid(),
        &*rays.add(first).cast::<[Ray; 32]>(),
        &mut *(HITS as *mut Hit).add(first).cast::<[Hit; 32]>(),
        seen,
        ((s.x as u32) << 16) | s.y as u32,
    );
}
#[inline(never)]
unsafe fn load(s: &mut Race) {
    if s.load == 0 {
        reg(0x10c000, 0);
        let mut i = 0;
        while i < 2048 {
            reg(0x10c102 + 2 * i, 0);
            i += 1;
        }
        s.load += 1;
        return;
    }
    if s.load < 11 {
        let offset = (s.load as usize - 1) * 4000;
        let mut from = (0x200000 + s.level as usize * 40000 + offset) as *const u16;
        let mut to = (MAP + offset) as *mut u16;
        let mut n = 500;
        while n != 0 {
            to.write(from.read());
            to.add(1).write(from.add(1).read());
            to.add(2).write(from.add(2).read());
            to.add(3).write(from.add(3).read());
            from = from.add(4);
            to = to.add(4);
            n -= 1;
        }
        s.load += 1;
        return;
    }
    if s.load == 11 {
        s.x = (word(LEVEL + 16) << 8) + 128;
        s.y = (word(LEVEL + 18) << 8) + 128;
        s.angle = (word(LEVEL + 20) >> 1) & 255;
        s.exit = word(LEVEL + 22) + (word(LEVEL + 24) << 6);
        s.theme = *THEMES.get_unchecked(s.level as usize) as u16;
        if s.preserve == 0 {
            s.hp = 225;
            s.ammo = 0;
            s.gun = 0;
            s.stock = [0; 7];
            s.flags = 0;
            s.parts = 0;
        }
        // 0 sélection directe, 1 niveau suivant, 2 reprise depuis l'entrée.
        if s.preserve != 2 {
            s.entry =
                ir68_fps::progress::Loadout::enter(s.hp, 500, s.gun, s.flags, s.parts, s.stock);
        }
        s.hp = s.entry.health;
        s.gun = s.entry.selected;
        s.flags = s.entry.unlocked;
        s.parts = s.entry.parts;
        s.stock = s.entry.stock;
        s.ammo = s.entry.ammo();
        s.rng = 0x9e37 ^ s.level;
        s.pellet_seed = 0x59d1 ^ s.level;
        s.pellets = 0;
        s.hits = 0;
        s.blocked = 0;
        s.volleys = 0;
        s.wounds = 0;
        s.drops = 0;
        s.launched = 0;
        s.impacted = 0;
        s.overflow = 0;
        s.flying = 0;
        s.bolts = [ir68_fps::ballistic::Shot::EMPTY; 6];
        s.preserve = 0;
        s.dizzy = 0;
        s.padlock = 0;
        s.bruised = 0;
        s.barrels = [[0; 2]; 16];
        s.blasts = 0;
        s.moving = [0; 2];
        s.shift = [65535; 2];
        s.rear = 0;
        s.focus = 0;
        s.keys = [0; 4];
        s.cards = 0;
        s.hurt = 0;
        s.bearing = ir68_fps::reticle::Bearing::NONE;
        s.fire = 0;
        s.items = 0;
        s.tick = 0;
        s.pace_credit = 0;
        s.phase = 0;
        s.down = 0;
        s.press = 0;
        s.kills = 0;
        s.step = 0;
        s.wait = 0;
        s.plane_pose = [u32::MAX;2];
        s.wall_pose = [u32::MAX;2];
        s.last = 65535;
        s.notice = 0;
        s.timer = 0;
        s.flash = 0;
        s.fatal = 0;
        s.target = 0;
        s.facing = 65535;
        s.shots = 0;
        s.used = 0;
        s.opened = 0;
        s.age = 0;
        s.screen = 65535;
        s.hud[0] = 65535;
        *display::pages() = ir68_fps::Pages::new();
        display::colors(s.theme);
        s.load += 1;
        return;
    }
    if s.load == 12 {
        scan(s, 0);
        s.load += 1;
        return;
    }
    if s.load == 13 {
        scan(s, 32);
        s.load += 1;
        return;
    }
    if s.load == 14 {
        display::page(0, 0);
        display::ground(s);
        display::walls(s);
        s.load += 1;
        return;
    }
    display::present();
    display::hud(s);
    s.mode = 2;
    s.press = 0;
    s.phase = 0;
}
#[no_mangle]
pub unsafe extern "C" fn ir68_init() {
    display::init();
    display::title(0);
    display::shot_mode(0);
    display::arm_mode(0);
    reg(0x10021e, 0xc17a);
}
#[no_mangle]
pub unsafe extern "C" fn ir68_frame() {
    let s = &mut *(0x100300 as *mut Race);
    if byte(AUDIO + 6) != 0 {
        flush_audio();
    }
    let raw = (!byte(0x300000)) as i32 | ((!byte(0x380000) & 1) as i32) << 8;
    const PAD: Profile = Profile::preset(0);
    s.input.update(PAD.remap(raw));
    s.down = s.input.held as u16;
    let key = s.input.pressed as u16;
    s.press |= key;
    reg(0x100220, word(0x100220) + 1);
    if s.mode == 7 || s.mode == 8 {
        continue_game::handle(s, key);
        return;
    }
    if s.mode == 5 && s.level < 21 && key & 128 != 0 {
        if ir68_fps::resume::write(s.level, &s.entry, &mut s.editor.symbols) {
            s.mode = 8;
            s.editor.used = 20;
            display::resume_screen(s);
        }
        return;
    }
    if s.mode == 0 {
        if key & 32 != 0 {
            s.auto_arm ^= 1;
            display::arm_mode(s.auto_arm);
        }
        if key & 128 != 0 {
            s.spread ^= 1;
            display::shot_mode(s.spread);
        }
        if key & 64 != 0 {
            s.mode = 7;
            s.editor.used = 0;
            s.editor.cursor = 0;
            display::resume_screen(s);
            return;
        }
        if key & 4 != 0 {
            s.level = if s.level == 0 { 25 } else { s.level - 1 };
            display::select(s.level);
        }
        if key & 8 != 0 {
            s.level = if s.level == 25 { 0 } else { s.level + 1 };
            display::select(s.level);
        }
        if key & 0x110 != 0 {
            s.mode = 1;
            s.load = 0;
            display::msg(b"     LOADING    ");
            sound(2);
        }
        return;
    }
    if s.mode == 1 {
        load(s);
        return;
    }
    if matches!(s.mode, 5 | 6 | 9) && key & 256 != 0 {
        s.mode = 2;
        s.press = 0;
        s.hud[0] = 65535;
        display::page(0, 0);
        display::hud(s);
        return;
    }
    if s.mode == 9 || (s.mode == 5 && s.browsing != 0 && key & 48 != 0) {
        viewer::handle(s, key);
        return;
    }
    if s.mode == 5 && key & 64 != 0 {
        s.mode = 6;
        display::arsenal(s);
        return;
    }
    if s.mode == 5 && key & 48 == 0 {
        let held = s.down;
        let dx = ((held >> 3) & 1) as i16 - ((held >> 2) & 1) as i16;
        let dy = (held & 1) as i16 - ((held >> 1) & 1) as i16;
        let old = s.cursor;
        if s.cursor
            .move_by(dx, dy, key & 15 != 0, word(0x100200), [63, 63], [15, 5])
        {
            s.browsing = 1;
            display::pan(s, old.x, old.y);
        }
        return;
    }
    if s.mode == 6 {
        if key & 64 != 0 {
            s.mode = 5;
            display::page(0, 0);
            s.hud[0] = 65535;
            display::hud(s);
            display::survey(s);
            return;
        }
        if key & 3 != 0 {
            let next = ir68_fps::progress::cycle_ready(s.gun, s.flags, &s.stock, key & 1 != 0);
            if next != 0 {
                s.gun = next;
                s.ammo = *s.stock.get_unchecked(next as usize);
                display::arsenal(s);
            } else {
                display::text(2, 23, 4, b"NO LOADED WEAPON           C MAP   ");
            }
            return;
        }
        if key & (4 | 8 | 128) != 0 {
            s.gun = ir68_fps::progress::cycle::<7>(s.gun, s.flags, key & 4 != 0);
            s.ammo = *s.stock.get_unchecked(s.gun as usize);
            display::arsenal(s);
            return;
        }
    }
    if s.mode >= 3 {
        // Un dernier appui de tir peut arriver pendant le dessin du bilan.
        // Ignorer ses fronts, puis attendre un nouvel appui.
        if s.delay != 0 {
            s.delay -= 1;
            return;
        }
        if key & 0x110 != 0 || s.mode == 3 && key & 64 != 0 {
            if s.mode == 3 && key & 64 == 0 && s.level < 25 && s.level != 20 {
                s.level += 1;
                s.preserve = 1;
            } else {
                s.preserve = 2;
            }
            s.mode = 1;
            s.load = 0;
            display::hide();
            display::msg(b"     LOADING    ");
            sound(2);
        } else if key & 32 != 0 {
            s.mode = 0;
            display::hide();
            display::title(s.level);
            display::arm_mode(s.auto_arm);
            display::shot_mode(s.spread);
        }
        return;
    }
    if s.phase == 2 {
        display::walls(s);
        objects::draw(s);
        s.phase = 3;
        return;
    }
    if s.phase == 3 {
        let elapsed = word(0x100200).wrapping_sub(word(0x100222));
        if !ir68_fps::cadence::ready_5_2(elapsed, s.pace_credit) {
            return;
        }
        s.pace_credit = if s.tick == 0 {0} else {ir68_fps::cadence::after_5_2(elapsed, s.pace_credit)};
        display::present();
        s.tick += 1;
        s.phase = 0;
        reg(0x100222, word(0x100200));
        display::hud(s);
        if s.hp == 0 {
            s.mode = 4;
            s.press = 0;
            s.delay = 8;
            display::finished(s);
            return;
        } else if index(s.x, s.y) == s.exit as usize {
            s.mode = 3;
            s.press = 0;
            s.delay = 8;
            display::finished(s);
            return;
        }
    }
    if s.press & 256 != 0 {
        s.mode = 5;
        s.browsing = 0;
        s.cursor = ir68_fps::survey::Cursor::center(s.x >> 8, s.y >> 8);
        s.west = ir68_fps::survey::window(s.cursor.x, 65535, 35, 64);
        s.south = ir68_fps::survey::window(s.cursor.y, 65535, 21, 64);
        s.press = 0;
        display::survey(s);
        return;
    }
    s.phase = 1;
    rules::step(s);
    objects::think(s);
    if s.flying != 0 {
        rules::combat::fly(s);
    }
    s.press = 0;
    scan(s, 0);
    display::ground(s);
    scan(s, 32);
    if s.moving == [0, 0] {
        wr(&mut s.phase, 2);
        objects::prepare(s);
    } else {
        objects::prepare(s);
        aperture::prepare(s);
        wr(&mut s.phase, 2);
    }
    // Si le calcul a déjà consommé un retour vertical, la page masquée
    // est libre. Ne pas perdre le reste de cette trame à attendre.
    if word(0x100200).wrapping_sub(word(0x100222)) >= 1 && s.tick != 0 {
        display::walls(s);
        objects::draw(s);
        s.phase = 3;
    }
}
