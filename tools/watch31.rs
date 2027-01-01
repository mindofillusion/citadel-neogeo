//! Synchronous host callback after the last write of a completed back page.
//! The emulator owns both buffers. The monitor has no write access to them.
mod grid_audit;
use ir68_fps::{bake::ray, Map, Ray};
use std::sync::OnceLock;
static RAYS: OnceLock<Vec<Ray>> = OnceLock::new();
static WALLS: &[u8;524288] = include_bytes!(env!("WALL_MAP"));
static CENTERS: &[u8;110592] = include_bytes!(env!("WALL_CENTERS"));

fn word(b: &[u8],i:usize)->usize { u16::from_be_bytes([b[i],b[i+1]]) as usize }

// Independent of the folded ROM table. Re-evaluate the distance
// threshold using the same unfolded ray as the scalar grid audit.
fn use_edges(ray: &Ray, angle: usize, edge: usize, depth: usize) -> bool {
    let frontal = ((angle+32)&64 != 0) == (edge&1 == 0);
    if !cfg!(footprint) { return !frontal; }
    let normal = if edge&1==0 { ray.dy } else { ray.dx };
    (!cfg!(gate) || !frontal) && depth*256 > 208*normal.unsigned_abs() as usize
}

fn audit(a: &[u8;65536], v: &[u16;34816]) -> [u32;6] {
    let get=|i|word(a,i);
    let angle=get(0x308);
    let theme=get(0x316);
    assert!(angle<256 && theme<8);
    let rays=RAYS.get_or_init(||(0..256).flat_map(|angle|
        (0..64).map(move |x|ray(angle,x,64,41.6))).collect());
    // Map is an array of byte arrays. No native word casts or padding.
    let map: &Map = unsafe { &*a.as_ptr().add(0x1000).cast::<Map>() };
    grid_audit::verify(map,(get(0x304) as u16,get(0x306) as u16),
        &rays[angle*64..angle*64+64],&a[0xb000..0xb200]).unwrap();
    let first=21+get(0x3da);
    let front=get(0xb600);
    assert!(matches!(front,0|96) && first<=32);
    let bank=(0x93usize>>theme)&1;
    let mut counts=[0;6];
    for col in 0..64 {
        let base=0xb000+8*col;
        let z=get(base);
        let id=first+col;
        let slot=id+96-front;
        let height=get(0xb602+2*id);
        if z>=4096 {
            assert_eq!(height,0);
            counts[0]+=1;
            continue;
        }
        let u=get(base+2);
        let edge=get(base+4);
        let face=get(base+6);
        let material=(face&62)/2-1;
        assert!(material<32 && u<64);
        let wall=(((theme*32+material)*64+u)*16)*2;
        let attr=(material+if z>=1050 || edge&1!=0 {48} else {16})<<8;
        let step=if z>208 {1} else if z>104 {2} else {4};
        let expected=if step==1 {53248/z} else {255.min((53248/step+z/2)/z.max(1))};
        assert_eq!(v[0x8000+slot] as usize,1023+expected,"zoom col {col} z {z}");
        assert_eq!(height,if step==1 {((384+expected/2)<<7)|16} else {0xc020});
        let flip=if step==1 {
            let side=if angle%64==32 {((angle+32)&64!=0)==(edge%2==0)}
                else {((angle+128-64*(1-(edge&1))+64)%128).abs_diff(64)<32};
            (face&1)|usize::from(z<260 && side)
        } else {usize::from(step==4)};
        let mut category=match step {1=>1,2=>2,_=>4};
        for r in 0..if step==1 {16} else {32} {
            let ix=if step==1 {r} else {(r/step+16/step)%(32/step)+8-16/step};
            let key=word(WALLS,wall+2*ix);
            let mut attributes=attr|(bank<<4)|flip;
            let number=if step==1 { key }
            else if use_edges(&rays[angle*64+col],angle,edge,z) && (256..1280).contains(&key) {
                let (base,flags)=if step==2 {(61440,112)} else {(22528,80)};
                attributes=attr|flags|(face&1);
                category=if step==2 {3} else {5};
                base+step*(1024*bank+key-256)+r%step
            } else {
                let bits=16/step;
                (word(CENTERS,2*key)>>(16-bits*(r%step+1)))&((1<<bits)-1)
            };
            let at=slot*64+r*2;
            assert_eq!((v[at] as usize,v[at+1] as usize),(number,attributes),
                "col {col} z {z} slot {slot} row {r} key {key}");
        }
        counts[category]+=1;
    }
    counts
}

/// # Safety
/// Called synchronously by the local Geo-Lith build with contiguous, immutable
/// RAM and native-word VRAM for this callback, plus six writable counter words.
#[no_mangle]
pub unsafe extern "C" fn verify_page31(a:&[u8;65536],v:&[u16;34816],out:&mut [u32;6])->i32 {
    match std::panic::catch_unwind(||audit(a,v)) {
        Ok(stats)=>{ *out=stats; 0 }
        Err(_)=>{ eprintln!("level {} tick {}",word(a,0x302)+1,word(a,0x30c)); 1 }
    }
}
