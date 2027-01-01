//! Offline horizontal sample audit. For each of the 64 column centres,
//! cast the two *outer* rays of the corresponding five-pixel strip at
//! native resolution. Reject changes of surface before comparing palette
//! indices. Counts are texture samples, not screen pixels or a frame score.
//! Usage from tmp/ir68_fps: uv31 <campaign-directory> <observer-pages.csv> [probes.csv]
mod coverage31;
use ir68_fps::{Map,Hit,cast,bake::ray};
use std::io::{BufReader,BufRead,Read};
use std::fs::{File,read};
fn get(s:&[u8],i:usize)->usize {u16::from_be_bytes([s[i],s[i+1]]) as usize}
fn ink(a:&[u8],tile:usize,x:usize,y:usize)->u8 {
 let i=tile*128+64*(1-x/8)+4*y;
 [0,2,1,3].iter().enumerate().fold(0,|v,(n,&k)|v|(((a[i+k]>>(x%8))&1)<<n))
}
fn main(){
 let mut args=std::env::args_os().skip(1);
 let run=std::path::PathBuf::from(args.next().unwrap());
 let pages=std::path::PathBuf::from(args.next().unwrap());
 let open=|s|BufReader::new(File::open(s).unwrap());
 let mut themes=[8;22];
 for l in open(run.join("run.csv")).lines().skip(1) {
  let l=l.unwrap();let mut it=l.split(';').skip(4);
  if it.next()!=Some("2"){continue}
  let n=it.next().unwrap().parse::<usize>().unwrap()+1;
  if themes[n]==8 {themes[n]=it.nth(9).unwrap().parse::<usize>().unwrap();}
 }
 let mut seq=open(pages).lines().skip(1);
 let mut data=open(run.join("verify.bin"));
 let mut grid=[0u8;33288];
 let a=read("atlas.bin").unwrap();let m=read("wall_map.bin").unwrap();let pixels=read("wall_pixels.bin").unwrap();
 let rays:Vec<_>=(0..256).map(|d|(0..320).map(|i|ray(d,i,320,208.)).collect::<Vec<_>>()).collect();
 for theme in &themes[1..] { assert!(*theme<8); }
 let coverage=coverage31::bake();
 #[cfg(ir68_coverage)]
 let limits=ir68_fps::coverage::bake(208);
 let mut probes=[[[0u64;6];4];22];
 let mut sum=[[[0u64;5];2];4];let mut records=0;
 assert_eq!(std::fs::metadata(run.join("verify.bin")).unwrap().len()%33288,0);
 while !data.fill_buf().unwrap().is_empty(){
  data.read_exact(&mut grid).unwrap();
  let w=|i| get(&grid,i);
  let (x,y,o,k)=(w(0),w(2),w(4),w(6));
  let p=loop{
    let l=seq.next().unwrap().unwrap();
    let vals:Vec<usize>=l.split(';').take(5).map(|z|z.parse().unwrap()).collect();
    if vals[1..]==[k,x,y,o]{break vals}
  };
  records+=1;
  let t=themes[p[0]];assert!(t<8);let b=(0x93usize>>t)&1;
  let map:&Map=unsafe{&*grid.as_ptr().add(520).cast::<Map>()};
  let view=coverage31::View::new(&coverage,o as u8);
  #[cfg(ir68_coverage)]
  let projected=ir68_fps::coverage::View::new(&limits,o as u8,if (o+32)&64!=0 {2} else {4});
  for i in 0..64 {
    let at=8+8*i;
    let (z,u,e,f)=(w(at),w(at+2),w(at+4),w(at+6));
    if z>259 {continue}
    let material=t*32+(f&62)/2-1;
    let row=material*4096+u*64;
    let flip=f&1>0;
    let front=(((o+32)&64)!=0)==(e&1==0);
    let kind=if z>208 {0} else if z>104 {1} else if z>52 {2} else {3};
    // Estimate horizontal coverage in texture space. For ray R from
    // bake::ray, a 2 px offset moves the intersection by approximately
    // 2*z/(208*|R.normal|) map units. Half a texel is 2 map units.
    // Use fixed-point Q8 and the centre ray only. Diagnostic on PC.
    let r0=&rays[o][5*i+2];
    let normal=if e&1!=0 {r0.dx} else {r0.dy}.unsigned_abs() as usize;
    let narrow=z<=usize::from(view.threshold(i,e));
    if kind>0 {assert_eq!(narrow,z*256<=208*normal);}
    #[cfg(ir68_coverage)]
    if kind>0 {
        assert_eq!(projected.center(i,e as u16,z as u16),front||narrow);
    }
    let count=&mut sum[kind][front as usize];
    let border=[0,16,24,24][kind];
    let test=|j|cast(map,x as u16,y as u16,&rays[o][j]);
    assert_eq!(test(5*i+2), Hit{depth:z as u16,u:u as u16,edge:e as u16,face:f as u16});
    for j in [0,4] {
      let side=test(5*i+j);
      if side.edge as usize!=e || side.face as usize!=f {continue}
      // Logical atlas rows for each zoom, before vertical clipping and HUD.
      for v in border..64-border {
        let q=get(&m,2*((row+v)/4));
        if q>=1280 {continue}
        let tile=65536*b+q;
        let l=ink(&a,tile,2,4*(v%4));
        let r=ink(&a,tile,14,4*(v%4));
        let base=pixels[row+v];
        let exact=pixels[material*4096+side.u as usize*64+v];
        let edge=if (j==0)!=flip {l} else {r};
        let now=if kind==0&&(flip||front)&&l!=r {base}else{edge};
        let old=if (kind>=2&&q>=896)||(kind==0&&(flip||front)) {base}else{edge};
        let gated=if front {base} else {now};

        if kind>0 {
          let cell=&mut probes[p[0]][kind];
          let strategies=[gated,if kind>=2 {base}else{gated},
                         if narrow {base}else{edge},
                         if narrow {base}else{gated},
                         if kind>=2 || narrow {base}else{gated}];
          cell[0]+=1;
          for (c,&s) in strategies.iter().enumerate(){cell[c+1]+=u64::from(s!=exact);}
        }
        count[0]+=1;
        for (c,s) in [old,now,base,gated].iter().enumerate() {count[c+1]+=u64::from(*s!=exact);}
      }
    }
  }
 }
 if let Some(path)=args.next(){
    use std::io::Write;
    let mut out=File::create_new(path).unwrap();
    writeln!(out,"level;band;samples;errors31;center4;coverage;coverage_with_angle;coverage_with_angle_center4").unwrap();
    for (n,level) in probes.iter().enumerate().skip(1){
       for (band,row) in level.iter().enumerate().skip(1){
          writeln!(out,"{};{};{}",n,band,row.iter().map(|k|k.to_string()).collect::<Vec<_>>().join(";")).unwrap();
       }
    }
 }
 assert!(records>0); eprintln!("{} matched views",records);
 println!("band;front;samples;errors30;errors_unconditional;errors_center;errors_incidence");
 let total=|k:usize|sum.iter().flatten().map(|row|row[k]).sum::<u64>();
 assert!(total(4)<total(1) && total(4)<total(2));
 for (n,p) in sum.iter().enumerate(){for (i,v) in p.iter().enumerate(){println!("{};{};{}",n,i,v.iter().map(|k|k.to_string()).collect::<Vec<_>>().join(";"));}}
}
