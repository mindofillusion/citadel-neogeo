//! File commune au jeu et au banc de bruitages.
use super::wr;
#[path = "../audio68/src/voices.rs"]
mod voices;
#[path = "../audio68/src/distance.rs"]
mod distance;
use distance::Curve;
const CUTS: [u8;6] = [54,39,27,18,10,1];
static BLAST: Curve<6> = Curve::linear63(10000,9990,CUTS);
static SHOT: Curve<6> = Curve::linear63(8000,7990,CUTS);
static DEATH: Curve<6> = Curve::linear63(7000,6990,CUTS);
/// La distance est mesurée au départ du son. Conserver le même numéro de voie.
#[inline(never)]
pub fn at_distance(code:u8, ear:(u16,u16), pos:(u16,u16)) {
    let (curve,slot)= match code {
        11 => (&BLAST,0),
        17..=20 => (&DEATH,code-16),
        26..=31 => (&SHOT,code-21),
        _ => return,
    };
    let band=curve.band(ear,pos);
    if band>=6 {return}
    let id=if band==0 {code} else {32+(band-1)*11+slot};
    sound(id);
}
static ROUTE: [u8; 87] = *include_bytes!("../../tmp/ir68_fps/voices.bin");
pub const AUDIO: usize = 0x100500;
#[inline(never)]
pub fn sound(code: u8) {
    if code == 0 || code > 86 {
        return;
    }
    unsafe {
        let mixer = &mut *(AUDIO as *mut voices::Voices);
        mixer.schedule_bank::<86>(*ROUTE.get_unchecked(code as usize), code);
    }
}
#[inline(never)]
pub unsafe fn flush_audio() {
    let code = (&mut *(AUDIO as *mut voices::Voices)).take();
    if code != 0 {
        wr(0x320000 as *mut u8, 64 + code);
    }
}
