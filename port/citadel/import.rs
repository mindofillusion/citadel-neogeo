//! Extracteur de la disquette E. OFS, puis PowerPacker PP20.
use std::{env, fs, path::Path};
fn be(a: &[u8], p: usize) -> usize {
    u32::from_be_bytes(a[p..p + 4].try_into().unwrap()) as usize
}
fn ofs(d: &[u8], i: usize) -> Vec<u8> {
    let mut data = Vec::new();
    let block = |n: usize| &d[n * 512..][..512];
    let h = block(i);
    let mut p = be(h, 16);
    while p != 0 {
        let b = block(p);
        assert_eq!(be(b, 0), 8);
        assert_eq!(be(b, 4), i);
        assert_eq!(
            b.chunks_exact(4)
                .fold(0u32, |s, v| s.wrapping_add(be(v, 0) as u32)),
            0
        );
        let len = be(b, 12);
        assert!(len <= 488);
        data.extend_from_slice(&b[24..24 + len]);
        p = be(b, 16);
        assert!(data.len() <= be(h, 324));
    }
    assert_eq!(data.len(), be(h, 324));
    data
}
fn unpack(b: &[u8]) -> Vec<u8> {
    let end = b.len() - 4;
    let n = be(b, end) >> 8;
    assert!(n > 0 && n <= 0x100000);
    let mut at = b[end + 3] as usize;
    let mut bits = |count: u8| {
        let mut x = 0usize;
        for _ in 0..count {
            assert!(at < (end - 8) * 8);
            x = (x << 1) | ((b[end - 1 - at / 8] >> (at % 8)) & 1) as usize;
            at += 1;
        }
        x
    };
    let mut a = vec![0; n];
    let mut k = n;
    while k != 0 {
        if bits(1) == 0 {
            let mut l = 1;
            loop {
                let r = bits(2);
                l += r;
                if r < 3 {
                    break;
                }
            }
            for _ in 0..l {
                k -= 1;
                a[k] = bits(8) as u8;
            }
            if k == 0 {
                break;
            }
        }
        let code = bits(2);
        let width = if code == 3 && bits(1) == 0 {
            7
        } else {
            b[4 + code]
        };
        let off = bits(width);
        let mut l = code + 2;
        if code == 3 {
            loop {
                let r = bits(3);
                l += r;
                if r < 7 {
                    break;
                }
            }
        }
        for _ in 0..l {
            let v = a[k + off];
            k -= 1;
            a[k] = v;
        }
    }
    a
}
fn main() {
    let p = env::args().nth(1).unwrap();
    let b = fs::read(&p).unwrap();
    assert_eq!(&b[..4], b"CYT5");
    assert_eq!(b.len(), 901120);
    fs::create_dir_all("assets").unwrap();
    for (name, tracks) in [("D", &[1, 12, 18, 21, 24, 34][..]), ("C", &[72, 76][..])] {
        let disk = fs::read(p.replace("E.adf", &format!("{name}.adf"))).unwrap();
        for &tr in tracks {
            let a = &disk[tr * 11264..];
            let data = unpack(&a[..be(a, 0)]);
            fs::write(format!("assets/{name}{tr}"), data).unwrap();
        }
    }
    for i in 2..1760 {
        let h = &b[i * 512..][..512];
        if be(h, 0) != 2 || be(h, 508) != 0xfffffffd {
            continue;
        }
        let name = std::str::from_utf8(&h[433..433 + h[432] as usize]).unwrap();
        if name.len() != 3
            || !name
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            || name == "MOD"
        {
            continue;
        }
        let raw = ofs(&b, i);
        let data = if raw.starts_with(b"PP20") || raw.get(4..8) == Some(&[9, 10, 12, 13]) {
            unpack(&raw)
        } else {
            raw
        };
        println!("{} {} {} {}", name, i, be(h, 324), data.len());
        fs::write(Path::new("assets").join(name), data).unwrap();
    }
}
