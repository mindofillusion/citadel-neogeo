use ir68_fps::*;
fn main() {
    let mut n = 0;
    let mut bad = 0;
    for f in std::env::args().skip(1) {
        let data = std::fs::read(&f).unwrap();
        let rear = f.ends_with("rear.bin");
        let rays = if rear { 32 } else { 64 };
        let start = 8 + 8 * rays;
        let mut chunks = data.chunks_exact(start + 32768);
        for b in &mut chunks {
            let w = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
            let m: &Map = unsafe { &*(b[start..].as_ptr() as *const Map) };
            let compact = rear && &b[8..16] == b"IR68REAR";
            let count = if compact { b[16] as usize } else { rays };
            if compact {
                assert!(count <= 11)
            }
            for i in 0..count {
                let ray = if compact {
                    let col = b[17 + i] as usize;
                    assert!(col < 64 && col % 2 == 0);
                    col
                } else if rear {
                    2 * i
                } else {
                    i
                };
                let r = bake::ray(w(4), ray, 64, 41.6);
                let expected = cast(m, w(0), w(2), &r);
                let off = (if compact { 28 } else { 8 }) + i * 8;
                let got = Hit {
                    depth: w(off),
                    u: w(off + 2),
                    edge: w(off + 4),
                    face: w(off + 6),
                };
                n += 1;
                if got != expected {
                    bad += 1;
                    if bad <= 6 {
                        println!(
                            "{} tick {} ray {} ({},{},{}) {:?} != {:?}",
                            f,
                            w(6),
                            i,
                            w(0),
                            w(2),
                            w(4),
                            got,
                            expected
                        );
                    }
                }
            }
        }
        assert!(chunks.remainder().is_empty());
    }
    println!("{} rays checked, {} mismatches", n, bad);
    assert!(n > 0 && bad == 0);
}
