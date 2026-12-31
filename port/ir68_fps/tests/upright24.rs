//! Contrat de découpage sur les bords, zoom continu et occultation.
use ir68_fps::{upright::{upright,WorldEffect},Hit,WorldPoint,WorldView};

const FREE:Hit = Hit {depth:500,u:0,edge:0,face:2};

#[test]
fn seams() {
    for h in 16..=255 {
        let w = ((h+1)/2) as i16;
        let mut next = 160-w/2;
        let end = upright(160,500,h,&[FREE;64],96,88,|n,i,x,zoom|{
            assert_eq!(n,95-i);
            assert_eq!(x,next);
            assert_eq!(zoom&255,h-1);
            assert!(zoom < 4096);
            next += (zoom>>8) as i16+1;
        });
        assert_eq!(end,88);
        assert_eq!(next,160-w/2+w);
    }
}

#[test]
fn clipped() {
    for x in -68..390 {
        let mut got=vec![];
        upright(x,101,255,&[FREE;64],96,85,|_,_,a,_|got.extend(a.max(0)..(a+16).min(320)));
        assert_eq!(got,((x-64).max(0)..(x+64).min(320)).collect::<Vec<_>>());
    }
}

#[test]
fn depth_and_reserve() {
    let mut hits=[FREE;64];
    hits[..32].fill(Hit{depth:99,..FREE});
    assert_eq!(upright(160,100,255,&hits,96,85,|_,i,x,_|{
        assert!(i>=4 && x>=160);
    }),92);
    for (h,start) in [(255,92),(255,84),(15,96),(256,96)] {
        assert_eq!(upright(160,100,h,&hits,start,85,|_,_,_,_|unreachable!()),start);
    }
}

#[test]
fn death_in_world_coordinates() {
    let p=WorldPoint{x:15744,y:8832};
    let mut v=WorldView{eye:p,player:p,cos:0,sin:-4096};
    let effect=WorldEffect{place:WorldPoint{x:15820,y:8696},kind:54,start:12285};
    assert_eq!(effect.camera(v,208),Some([-76*208,128*208,136<<8]));
    v.eye.y-=32;
    assert_eq!(effect.camera(v,208).unwrap()[2],104<<8);
    v.eye.y-=64;
    assert_eq!(effect.camera(v,208),None);
    v.eye.y=p.y;
    v.sin=4096;
    assert_eq!(effect.camera(v,208),None);
}
#[test]
fn decor_reserves_room_for_an_actor() {
    use ir68_fps::upright::fit_height;
    assert_eq!(fit_height(320,11,4),224);
    for free in 0..=11 {
        for reserve in 0..=11 {
            for size in 1..=352 {
                let pixels = fit_height(size,free,reserve);
                assert!(pixels <= size);
                let used = (pixels as u16 + 31)/32;
                assert!(used + reserve.min(free) <= free);
            }
        }
    }
}
