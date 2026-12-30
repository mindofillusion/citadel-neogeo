#![no_std]
//! Sonde isolée. Aucun chemin d'entrée ajouté à la ROM jouable.
use core::ptr::{read_volatile as rd, write_volatile as wr};
mod mixer;
use mixer::*;
#[no_mangle]
pub unsafe extern "C" fn ir68_init() {
    wr(0x10021e as *mut u16, 0xc17a);
}
#[no_mangle]
pub unsafe extern "C" fn ir68_frame() {
    let key = !rd(0x300000 as *const u8);
    if key >= 1 && key <= 31 {
        sound(key);
    }
    if (34..=110).contains(&key) {
        let i=key-34;
        static IDS:[u8;11]=[11,17,18,19,20,26,27,28,29,30,31];
        let base=IDS[(i%11) as usize];
        let r=match base {11=>2500u16,17..=20=>1750,_=>2000};
        static RADII:[u16;7]=[0,4,8,10,12,14,16];
        let dx=(r>>4)*RADII[(i/11) as usize];
        at_distance(base,(300,300),(300+dx,300));
    }
    if key == 32 {
        sound(24);
        sound(11);
        sound(15);
        sound(10);
        sound(18);
        sound(31);
    }
    if key == 33 {
        sound(7);
        sound(25);
        sound(24);
    }
    if rd((AUDIO + 6) as *const u8) != 0 {
        flush_audio();
    }
}
