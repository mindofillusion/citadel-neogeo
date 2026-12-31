//! Silhouettes verticales avec zoom natif et projection d'un effet hors simulation.
use crate::{sprites::depth, Hit, WorldView, WorldPoint};
use ir68_3d::fixed::mul_shift;

/// Répartit la largeur arrondie sur huit bandes jointives de seize texels.
/// Les bornes sont exclusives à droite. Le centre de la partie visible
/// détermine la profondeur même si la bande dépasse du cadre.
#[inline(always)]
pub fn upright(x:i16, z:u16, height:u16, hits:&[Hit;64], mut slot:u16, limit:u16,
    mut emit:impl FnMut(u16,u16,i16,u16)) -> u16 {
    if height<16 || height>255 || slot<limit || slot-limit<8 {return slot}
    let width=(height+1)>>1;
    let mut left=x as i32-(width>>1) as i32;
    if left>=320 || left+width as i32<=0 {return slot}
    let mut phase=4u16;
    for i in 0..8 {
        phase+=width;
        let span=phase>>3;
        phase&=7;
        let right=left+span as i32;
        if left<320 && right>0 {
            let at=((left.max(0)+right.min(320))>>1) as u16;
            if z<=depth(hits,at) {
                slot-=1;
                emit(slot,i,left as i16,((span-1)<<8)|(height-1));
            }
        }
        left=right;
    }
    slot
}

/// Une animation ancrée dans le monde, sans hitbox ni influence sur l'IA.
#[repr(C)]
pub struct WorldEffect {
    pub place:WorldPoint,
    pub start:u16,
    pub kind:u16,
}
impl WorldEffect {
    pub const fn empty()->Self {Self{place:WorldPoint{x:0,y:0},start:0,kind:0}}
    #[inline(always)]
    pub fn camera(&self,eye:WorldView, focal:i16)->Option<[i32;3]> {
        let dx=self.place.x as i16-eye.eye.x as i16;
        let dy=self.place.y as i16-eye.eye.y as i16;
        let z=mul_shift::<12>(dx,eye.cos)+mul_shift::<12>(dy,eye.sin);
        if z<=40 || z>=4096 {return None}
        let side=mul_shift::<12>(dx,eye.sin)-mul_shift::<12>(dy,eye.cos);
        if side.abs()>z+128 {return None}
        Some([side as i32*focal as i32,128*focal as i32,(z as i32)<<8])
    }
}
/// Protect a later silhouette in a front-to-back pass. Sizes for 1:2
/// billboards in units of 32 px give exact bounds on sixteen-pixel strips.
/// The caller must provide these sizes in its atlas or round down.
#[inline(always)]
pub fn fit_height(size: i16, free: u16, reserve: u16) -> i16 {
    let count = free.saturating_sub(reserve).min(11);
    size.min((count << 5) as i16)
}
