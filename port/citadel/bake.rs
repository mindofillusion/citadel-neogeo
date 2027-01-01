//! Adaptation hors ligne des cinq plans Amiga. Préparation et contrôle des banques.
use ir68_3d::{
    palette::Transfer,
    tiles::{fix, sprite},
};
use std::fs;
#[path = "../audio68/src/priority_rom.rs"]
mod audio;
mod banks;
fn read(n: &str) -> Vec<u8> {
    fs::read(format!("assets/{n}")).unwrap()
}
fn word(b: &[u8], p: usize) -> u16 {
    u16::from_be_bytes([b[p], b[p + 1]])
}
type Ink = [u8; 3];
type Palette = [Ink; 32];
fn amiga(p: &[u8]) -> Palette {
    std::array::from_fn(|i| {
        let v = word(p, 2 * i);
        [8, 4, 0].map(|s| (((v >> s) & 15) * 17) as u8)
    })
}
fn palette(img: &[u8], p: &Palette, out: &mut [u16], light: u16, transparent: bool) -> [u8; 32] {
    let mut count = [0usize; 32];
    for &x in img {
        count[x as usize] += 1;
    }
    let mut ids: [usize; 32] = std::array::from_fn(|i| i);
    if transparent {
        count[0] = 0;
    }
    ids.sort_by_key(|&i| usize::MAX - count[i]);
    let t = Transfer(std::array::from_fn(|i| ((i % 32) * 255 / 31) as u8));
    for i in 0..15 {
        out[1 + i] = t.nearest(p[ids[i]].map(|v| ((v as u16 * light) / 256) as u8));
    }
    std::array::from_fn(|i| {
        if transparent && i == 0 {
            return 0;
        }
        1 + (0..15)
            .min_by_key(|&j| {
                let q = p[ids[j]];
                let r = p[i];
                (0..3)
                    .map(|k| (q[k] as i32 - r[k] as i32).pow(2))
                    .sum::<i32>()
            })
            .unwrap() as u8
    })
}
fn planes(data: &[u8], stride: usize, left: usize) -> Vec<u8> {
    let mut im = vec![0; 320 * 224];
    for y in 0..200 {
        for x in 0..320 {
            let k = x + left;
            for p in 0..5 {
                im[(y + 16) * 320 + x] |=
                    ((data[(y * 5 + p) * stride + k / 8] >> (7 - (k & 7))) & 1) << p;
            }
        }
    }
    im
}
fn page(s: &mut [u8], start: usize, im: &[u8], ink: &[u8; 32], frame: bool) {
    for x in 0..40 {
        for y in 0..28 {
            let mut pix = [0u8; 64];
            if !(frame && (8..32).contains(&x) && (4..20).contains(&y)) {
                for i in 0..64 {
                    pix[i] = ink[im[(8 * y + i / 8) * 320 + 8 * x + i % 8] as usize];
                }
            }
            let k = (start + x * 28 + y) * 32;
            s[k..k + 32].copy_from_slice(&fix(&pix).unwrap());
        }
    }
}
fn vir(data: &[u8], offset: usize, w: usize, h: usize) -> Vec<u8> {
    (0..h)
        .flat_map(|y| (0..w).map(move |x| data[offset + x * 65 + y].reverse_bits()))
        .collect()
}
fn tile(c: &mut [u8], k: usize, a: [u8; 256]) {
    c[k * 128..][..128].copy_from_slice(&sprite(&a).unwrap());
}
fn art() {
    let mut c = vec![0u8; 64 * 1024 * 1024];
    let mut wall_pixels=vec![0u8;8*32*64*64];
    let mut trim=[0u8;32];
    let mut used=0;
    let mut walking=vec![0u8;32*240*128];
    let mut enemies=vec![0u8;8*20*128*128];
    let mut s = include_bytes!("../ionrift8/font.bin").to_vec();
    s.resize(131072, 0);
    for x in &mut s[32 * 32..91 * 32] {
        *x = if *x & 15 == 1 { 1 } else { 2 } | if *x & 240 == 16 { 16 } else { 32 };
    }
    let mut pal = vec![0u16; 160 * 16 * 8];
    // D24 contient les effets puis les six états de DrawBomb, 48x31, 5 plans.
    let sounds = read("D24");
    let bomb = &sounds[102108..][..36 * 31 * 5];
    let mut phases = vec![0u8; 6 * 48 * 32];
    for stage in 0..6 {
        for y in 0..31 {
            for x in 0..48 {
                for bit in 0..5 {
                    let byte = bomb[(y * 5 + bit) * 36 + stage * 6 + x / 8];
                    phases[(stage * 32 + y) * 48 + x] |= ((byte >> (7 - x % 8)) & 1) << bit;
                }
            }
        }
    }
    let items = read("D21");
    let hud = planes(&items[28080..], 40, 0);
    let menu = read("D18");
    let mut title = planes(&menu, 40, 0);
    let bg = amiga(&menu[48000..]);
    // Extra Half-Brite. La moitié haute est indexée avec les 32 mêmes teintes à mi-intensité.
    let sel = [0, 4, 8, 13, 19, 28, 30, 31, 18, 2, 12, 22, 25, 29, 7];
    let tones: Palette = std::array::from_fn(|i| bg[sel[i % 15]]);
    for y in 0..200 {
        for x in 0..320 {
            let mut col = 0;
            for bit in 0..6 {
                col |= (((menu[y * 240 + bit * 40 + x / 8] >> (7 - x % 8)) & 1) as usize) << bit;
            }
            let c = bg[col & 31].map(|v| if col >= 32 { v / 2 } else { v });
            title[(16 + y) * 320 + x] = (0..15)
                .min_by_key(|&j| {
                    (0..3)
                        .map(|k| (tones[j][k] as i32 - c[k] as i32).pow(2))
                        .sum::<i32>()
                })
                .unwrap() as u8;
        }
    }
    let bg = tones;
    let mut raw=Vec::<u8>::new();
    for t in 0..8 {
        let p = amiga(&read(&format!("C{}A", t + 1)));
        let pr = &mut pal[t * 2560..][..2560];
        for (i, col) in [0x0fff, 0x0fd3, 0x05df, 0x0f32, 0x05e8, 0x0999]
            .into_iter()
            .enumerate()
        {
            pr[16 * (i + 1) + 1] = col;
            pr[16 * (i + 1) + 2] = 0;
            pr[16 * (i + 1) + 3] = 0x05df;
            pr[16 * (i + 1) + 5] = 0x0fff;
        }
        if t == 0 {
            let a = palette(&title, &bg, &mut pr[7 * 16..], 256, false);
            page(&mut s, 1376, &title, &a, false);
        } else {
            palette(&title, &bg, &mut pr[7 * 16..], 256, false);
        }
        // Un jeu de motifs partagé par les huit palettes de niveau.
        let ink = palette(&phases, &p, &mut pr[0..16], 256, false);
        if t == 0 {
            for stage in 0..6 {
                for x in 0..6 {
                    for y in 0..4 {
                        let pix = std::array::from_fn(|i| {
                            let j = phases[(stage * 32 + y * 8 + i / 8) * 48 + x * 8 + i % 8];
                            ink[j as usize]
                        });
                        let off = (3456 + stage * 24 + x * 4 + y) * 32;
                        s[off..off + 32].copy_from_slice(&fix(&pix).unwrap());
                    }
                }
            }
        }
        // D21, partie basse à partir de la ligne Amiga 160.
        // COMPASS part de (16,13) dans une fenêtre commençant en (144,161).
        let inks = [0usize, 1, 2, 3, 4, 5, 6, 7, 8, 11, 16, 17, 18, 19];
        let transfer = Transfer(std::array::from_fn(|i| ((i % 32) * 255 / 31) as u8));
        for (i, &j) in inks.iter().enumerate() {
            pr[8 * 16 + 1 + i] = transfer.nearest(p[j]);
        }
        if t == 0 {
            let draw = |s: &mut [u8], start: u16, img: &[u8], stride: usize| {
                for x in 0..stride / 8 {
                    for y in 0..4 {
                        let pix = std::array::from_fn(|i| {
                            let rgb = img[(y * 8 + i / 8) * stride + x * 8 + i % 8] as usize;
                            1 + inks
                                .iter()
                                .position(|k| *k == rgb)
                                .expect("teinte absente du cadran")
                                as u8
                        });
                        let k = (start as usize + x * 4 + y) * 32;
                        s[k..k + 32].copy_from_slice(&fix(&pix).unwrap());
                    }
                }
            };
            for i in 0..64 {
                let mut img: [u8; 1024] =
                    std::array::from_fn(|j| hud[(176 + j / 32) * 320 + 144 + j % 32]);
                let theta = i as f64 * std::f64::consts::TAU / 64.;
                let tip = (
                    (16. - 11. * theta.cos()).round() as u8,
                    (14. - 11. * theta.sin()).round() as u8,
                );
                assert!(ir68_fps::dial::needle(&mut img, 32, (16, 14), tip, 1));
                draw(&mut s, banks::COMPASS.tile(i * 4), &img, 32);
            }
            let border: [u8; 768] = std::array::from_fn(|j| {
                hud[(176 + j / 24) * 320 + [136, 176, 216][j % 24 / 8] + j % 8]
            });
            draw(&mut s, banks::COMPASS.end(), &border, 24);
        }
        // Sept icônes de l'inventaire sur le plan FIX, sans consommer de sprite.
        for n in 0..7 {
            let im = vir(&items, n / 2 * 32 * 65 + n % 2 * 32, 32, 32);
            let ink = palette(&im, &p, &mut pr[(9 + n) * 16..], 256, true);
            // ci_DecodeI1 lit les 22 lignes à partir de la ligne 10 de chaque
            // colonne du dessin de l'arme. Conserver le fond du tableau de bord.
            let dark = (1u8..16)
                .rev()
                .find(|&v| im.iter().all(|&src| ink[src as usize] != v))
                .unwrap();
            pr[(9 + n) * 16 + dark as usize] = 0;
            for x in 0..4 {
                for y in 0..4 {
                    let k = (2560 + t * 112 + n * 16 + x * 4 + y) * 32;
                    let pix = std::array::from_fn(|i| {
                        let (u, v) = (8 * x + i % 8, 8 * y + i / 8);
                        let fg = if (1..=22).contains(&v) {
                            im[(9 + v) * 32 + u]
                        } else {
                            0
                        };
                        if fg != 0 {
                            return ink[fg as usize];
                        }
                        let bg = hud[(176 + v) * 320 + 184 + u];
                        if bg == 0 {
                            return dark;
                        }
                        ink[bg as usize]
                    });
                    s[k..k + 32].copy_from_slice(&fix(&pix).unwrap());
                }
            }
            // Banque opaque de pause. 5 × 8 et 1 × 12 tuiles par thème.
            if n > 0 {
                let rows = if n == 6 { 3 } else { 2 };
                let start = 3616 + t * 52 + (n - 1) * 8;
                let dark = (1u8..16)
                    .rev()
                    .find(|&v| im.iter().all(|&source| ink[source as usize] != v))
                    .expect("couleur opaque libre");
                pr[(9 + n) * 16 + dark as usize] = 0;
                for x in 0..4 {
                    for y in 0..rows {
                        let offset = (start + x * rows + y) * 32;
                        let pix = std::array::from_fn(|i| {
                            let v =
                                ink[im[((4 - rows + y) * 8 + i / 8) * 32 + x * 8 + i % 8] as usize];
                            if v == 0 {
                                dark
                            } else {
                                v
                            }
                        });
                        s[offset..offset + 32].copy_from_slice(&fix(&pix).unwrap());
                    }
                }
            }
        }
        let mut walls = Vec::new();
        for prefix in ["W", "E"] {
            for suffix in ["A", "B"] {
                walls.extend(read(&format!("{prefix}{}{suffix}", t + 1)));
            }
        }
        // Six logements libres des banques de murs portent les intermédiaires.
        // On réutilise le cadre et les pixels du vantail issus du même thème.
        for m in 0..31 {
            let pair = match m {
                16 => Some((14, 1)),
                27 => Some((14, 2)),
                28 => Some((14, 3)),
                19 => Some((17, 1)),
                29 => Some((17, 2)),
                30 => Some((17, 3)),
                _ => None,
            };
            let w = if let Some((origin, phase)) = pair {
                let closed = vir(&walls, 4160 * origin, 64, 64);
                let mut out = vir(&walls, 4160 * (origin + 1), 64, 64);
                for y in 3..64u8 {
                    for x in 0..64u8 {
                        let src = if origin == 14 {
                            if !(13..51).contains(&x) {
                                continue;
                            }
                            ir68_fps::gate::lift_panel(y, 3, 63, phase * 15).map(|p| (x, p))
                        } else {
                            ir68_fps::gate::split_panel(x, 7, 57, phase * 6).map(|p| (p, y))
                        };
                        if let Some((a, b)) = src {
                            out[y as usize * 64 + x as usize] =
                                closed[b as usize * 64 + a as usize];
                        } else {
                            out[y as usize * 64 + x as usize] = 32;
                        }
                    }
                }
                out
            } else {
                vir(&walls, 4160 * m, 64, 64)
            };
            let ink: Vec<u8> = w.iter().copied().filter(|&v| v < 32).collect();
            let mut map = [0u8; 33];
            map[..32].copy_from_slice(&palette(&ink, &p, &mut pr[(16 + m) * 16..], 256, false));
            palette(&ink, &p, &mut pr[(48 + m) * 16..], 172, false);
            for x in 0usize..64 {
                let offset=(t*32+m)*4096+x*64;
                for y in 0..64 {
                    wall_pixels[offset+y]=map[w[y*64+x] as usize];
                }
            }
        }
        // Banque de plans XZ échantillonnés à hauteur d’œil. centres UV et pentes locales.
        let f = vir(&walls, 4160 * 12, 64, 64);
        let h = vir(&walls, 4160 * 13, 64, 64);
        let map = palette(
            &[&f[..], &h[..]].concat(),
            &p,
            &mut pr[150 * 16..],
            178,
            false,
        );
        for surface in [&h,&f] {
            raw.extend(surface.iter().map(|&v|map[v as usize]));
        }
        // Table Amiga sv_CollumnOffsets 49 à 54. D21 commence au bloc 65.
        for id in 0..6 {
            let x = [0, 32, 48][id / 2];
            let img = vir(&items, 5 * 4160 + x * 65 + (id & 1) * 16, 16, 16);
            let map = palette(&img, &p, &mut pr[(144 + id) * 16..], 256, true);
            let mut base = banks::SHOTS + id * 32;
            for &size in &ir68_fps::lookup::SIZES[..7] {
                let side = (size + 15) / 16;
                for u in 0..side {
                    for v in 0..side {
                        let pix = std::array::from_fn(|k| {
                            let a = u * 16 + k % 16;
                            let b = v * 16 + k / 16;
                            if a >= size || b >= size {
                                return 0;
                            }
                            map[img[(b * 16 / size) * 16 + a * 16 / size] as usize]
                        });
                        let key = base + u * side + v;
                        if t==0 {
                            tile(&mut c,key,pix);
                        } else {
                            assert_eq!(&c[key*128..][..128], &sprite(&pix).unwrap(),
                                       "projectile {id} du thème {t} non partageable");
                        }
                    }
                }
                base += side * side;
            }
            assert!(base <= banks::SHOTS + (id + 1) * 32);
        }
        for id in 0..64 {
            let (buf, off, w, h) = if id < 8 {
                (&walls, id * 32 * 65 + 27 * 4160, 32, 64)
            } else if id < 24 {
                let n = id - 8;
                (&walls, 31 * 4160 + n / 2 * 32 * 65 + n % 2 * 32, 32, 32)
            } else if id < 44 {
                let n = id - 24;
                (&items, n / 2 * 32 * 65 + n % 2 * 32, 32, 32)
            } else {
                let n = [1, 2, 20, 21, 22, 23, 15, 16, 17, 24][(id - 44) % 10]
                    + if id < 54 { 80 } else { 105 };
                (&walls, n * 32 * 65, 32, 64)
            };
            let img = vir(buf, off, w, h);
            let map = palette(&img, &p, &mut pr[(80 + id) * 16..], 256, true);
            if id>=44 {
                if matches!(id,44|45|54|55) {
                    // Exclusivement les marges transparentes après indexation.
                    if used<19 && img.chunks_exact(32).all(|row|
                        [0,1,31].iter().all(|&x|map[row[x] as usize]==0)) {
                        used+=1;
                        trim[banks::pose(t,id)]=used as u8;
                        for i in 0..80 {
                            let pix=std::array::from_fn(|k| {
                                let (x,y)=(i/16*16+k%16,i%16*16+k/16);
                                let u=2+(2*x+1)*29/160;
                                if y==255 {0} else {map[img[(y/4)*32+u] as usize]}
                            });
                            tile(&mut c,banks::trimmed(used)+i,pix);
                        }
                    }
                    for n in 4..=6 {
                        let base=banks::walking(t,id,n)-131072;
                        for strip in 0..n {
                            for row in 0..16 {
                                let pix=std::array::from_fn(|i| {
                                    let x=strip*16+i%16;
                                    let y=row*16+i/16;
                                    let u=(2*x+1)/n;
                                    if y==255 {0} else {map[img[(y/4)*32+u] as usize]}
                                });
                                tile(&mut walking,base+strip*16+row,pix);
                            }
                        }
                    }
                }
                // Taille native de la banque zoomée. Ligne 255 transparente
                // pour que le L0 ne prolonge pas les pieds au-delà du sprite.
                for strip in 0..8 {
                    for row in 0..16 {
                        let pix=std::array::from_fn(|i| {
                            let x=strip*16+i%16;
                            let y=row*16+i/16;
                            if y==255 {0} else {map[img[(y/4)*32+x/4] as usize]}
                        });
                        tile(&mut enemies,(t*20+id-44)*128+strip*16+row,pix);
                    }
                }
            }
            let shared = t > 0 && (24..44).contains(&id);
            for large in [false,true] {
                if large && id>=5 { continue }
                let base=if large { banks::large(t,id) } else { banks::object(t,id) };
                let sizes:&[usize]=if large {&banks::LARGE} else {&ir68_fps::lookup::SIZES};
                let mut next=0;
                for &size in sizes {
                    let frame=ir68_fps::billboard::Frame::new(next,size as u16);
                    for i in 0..frame.strips {
                        for j in 0..frame.rows {
                            let pix=std::array::from_fn(|k| {
                                let x=i as usize*16+k%16;
                                let y=j as usize*16+k/16;
                                frame.texel(x,y,h).map_or(0,|at|map[img[at] as usize])
                            });
                            let key=base+(next+i*frame.rows+j) as usize;
                            if shared {
                                assert_eq!(&c[key*128..][..128], &sprite(&pix).unwrap());
                            }else{tile(&mut c,key,pix);}
                        }
                    }
                    next=frame.end();
                }
                assert!(next<=if large {960} else {132});
            }
        }
    }
    // Plan local. Une tuile par masque de murs et par type de point d'intérêt.
    for mask in 0..64 {
        let pix = std::array::from_fn(|i| {
            let x = i % 8;
            let y = i / 8;
            if (mask & 1 != 0 && y == 0)
                || (mask & 2 != 0 && x == 7)
                || (mask & 4 != 0 && y == 7)
                || (mask & 8 != 0 && x == 0)
            {
                1
            } else if mask & 16 != 0 && (2..6).contains(&x) && (2..6).contains(&y) {
                1
            } else if mask & 32 != 0
                && ((x == 3 || x == 4) && (1..7).contains(&y)
                    || (y == 3 || y == 4) && (1..7).contains(&x))
            {
                1
            } else {
                2
            }
        });
        s[(2496 + mask) * 32..(2497 + mask) * 32].copy_from_slice(&fix(&pix).unwrap());
    }
    // 64 variantes du curseur, murs et symboles de la case conservés.
    // Deux accolades cyan encadrent la sélection au centre de la carte.
    for mask in 0..64 {
        let pix = std::array::from_fn(|i| {
            let (x, y) = (i % 8, i / 8);
            if (x == 1 || x == 6) && (1..=6).contains(&y)
                || (y == 1 || y == 6) && (x == 2 || x == 5)
            {
                3
            } else if mask & 1 != 0 && y == 0
                || mask & 2 != 0 && x == 7
                || mask & 4 != 0 && y == 7
                || mask & 8 != 0 && x == 0
                || mask & 16 != 0 && (2..6).contains(&x) && (2..6).contains(&y)
                || mask & 32 != 0 && (x == 3 || x == 4 || y == 3 || y == 4)
            {
                1
            } else {
                2
            }
        });
        let start = (1292 + mask) * 32;
        s[start..start + 32].copy_from_slice(&fix(&pix).unwrap());
    }
    for n in 0..8 {
        let pix = std::array::from_fn(|i| {
            let (mut x, mut y) = ((i % 8) as i16 * 2 - 7, 7 - (i / 8) as i16 * 2);
            for _ in 0..n / 2 {
                (x, y) = (y, -x);
            }
            if n & 1 == 1 {
                (x, y) = ((x + y) * 7 / 10, (y - x) * 7 / 10);
            }
            if x.abs() <= 5 && (x <= 0 && y.abs() <= 1 || x >= 0 && y.abs() <= 6 - x) {
                1
            } else {
                2
            }
        });
        let start = (1356 + n) * 32;
        s[start..start + 32].copy_from_slice(&fix(&pix).unwrap());
    }
    // Neuf motifs de bordure FIX. Centre opaque pour masquer la visée.
    for n in 0..9 {
        let pix = std::array::from_fn(|i| {
            let x = i % 8;
            let y = i / 8;
            let a = match n % 3 {
                0 => x,
                2 => 7 - x,
                _ => 8,
            };
            let b = match n / 3 {
                0 => y,
                2 => 7 - y,
                _ => 8,
            };
            match a.min(b) {
                1 => 1,
                0 if a.max(b) < 3 => 0,
                _ => 2,
            }
        });
        s[(3600 + n) * 32..(3601 + n) * 32].copy_from_slice(&fix(&pix).unwrap());
    }
    // Réticules centrés entre les quatre pixels du milieu. L'indice 0 est
    // transparent, le 2 apporte un liseré noir sur les fonds très clairs.
    let mut stamp = |tile: usize, image: &[u8; 1024], tx: usize, ty: usize| {
        let mut block = [0u8; 64];
        for i in 0..64 {
            let x = tx * 8 + i % 8;
            let y = ty * 8 + i / 8;
            let p = y * 32 + x;
            block[i] = if image[p] != 0 {
                image[p]
            } else if x > 0 && image[p - 1] != 0
                || x < 31 && image[p + 1] != 0
                || y > 0 && image[p - 32] != 0
                || y < 31 && image[p + 32] != 0
            {
                2
            } else {
                0
            };
        }
        let offset = tile * 32;
        assert!(s[offset..offset + 32].iter().all(|&b| b == 0));
        s[offset..offset + 32].copy_from_slice(&fix(&block).unwrap());
    };
    for state in 0..5 {
        let mut image = [0u8; 1024];
        for y in 8..24 {
            for x in 8..24 {
                let a = (x as i32 * 2 - 31).abs() / 2;
                let b = (y as i32 * 2 - 31).abs() / 2;
                let (lo, hi) = (a.min(b), a.max(b));
                let ink = match state {
                    0 => lo == 0 && (2..=4).contains(&hi),
                    1 => lo == 0 && (3..=6).contains(&hi),
                    2 => lo == hi && (2..=5).contains(&hi),
                    3 => lo >= 2 && hi <= 6 && (hi == lo || hi == 6 && lo >= 4),
                    _ => lo == 0 && (2..=3).contains(&hi) || a <= 4 && y == 22,
                };
                if ink {
                    image[32 * y + x] = 1
                }
            }
        }
        for x in 0..2 {
            for y in 0..2 {
                stamp(4032 + 4 * state + 2 * x + y, &image, x + 1, y + 1)
            }
        }
    }
    let mut ring = [0u8; 1024];
    for y in 0..32 {
        for x in 0..32 {
            let a = (x as i32 * 2 - 31).abs() / 2;
            let b = (y as i32 * 2 - 31).abs() / 2;
            let (lo, hi) = (a.min(b), a.max(b));
            if (10..=14).contains(&hi) && lo <= 14 - hi
                || (9..=13).contains(&lo) && hi <= 13 && hi + lo >= 22
            {
                ring[y * 32 + x] = if hi == 14 || lo == 13 { 5 } else { 1 };
            }
        }
    }
    for (i, &(x, y, _)) in ir68_fps::reticle::RING.iter().enumerate() {
        stamp(4052 + i, &ring, x as usize, y as usize)
    }
    assert_eq!(c.len(),64*1024*1024);
    fs::write("raw_planes.bin",raw).unwrap();
    fs::write("wall_pixels.bin",wall_pixels).unwrap();
    fs::write("trim.bin",trim).unwrap();
    fs::write("wall2.bin",walking).unwrap();
    fs::write("actor_zoom.bin",enemies).unwrap();
    fs::write("raw_c.bin",c).unwrap();
    fs::write("s1.bin", s).unwrap();
    fs::write(
        "raw_pal.bin",
        pal.into_iter()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

mod effects;
mod triggers;
fn main() {
    let mut p = Vec::new();
    let mut tables = String::new();
    let mut themes = Vec::new();
    let mut pieces = Vec::new();
    let mut manifest = String::from("index;source;size;x;y;angle;exit_x;exit_y;enemies\n");
    for name in "M1A M1B M2A M2B M2C M3A M3B M3C M4A M4B M4C M5A M5B M5C M6A M6B M6C M7A M7B M7C M8A M1T M3T M3K M5T M6T".split_whitespace(){
  let m=read(name);let n=themes.len();assert!(m.len()<=40000&&m.len()>=36904);
  let [x,y,a,u,v]=[16,18,20,22,24].map(|i|word(&m,32768+i));
  assert!(x<64&&y<64&&u<64&&v<64&&a<512);
  let count=m[..32768].chunks_exact(8).filter(|c|c[6]&31==20).count();
  assert!(count<=1 && (n<21 || count==0));
  pieces.push(count as u8);
  let enemies=m[..32768].chunks_exact(8).filter(|c|c[7]!=0).count();
  manifest+=&format!("{n};{name};{};{x};{y};{a};{u};{v};{enemies}\n",m.len());
  themes.push(name.as_bytes()[1]-49);p.extend(m);p.resize((n+1)*40000,255);
 }
    assert_eq!(pieces.iter().sum::<u8>(), 6);
    tables += &format!("static PIECES:[u8;26]={pieces:?};\n");
    triggers::compile(&p, &mut tables);
    p.resize(1048576, 0xff);
    fs::write("levels.bin", p).unwrap();
    fs::write("levels.csv", manifest).unwrap();
    tables += &format!("static THEMES:[u8;26]={themes:?};\n");
    let h: Vec<_> = (0..4097)
        .map(|i| {
            if i == 4096 {
                0
            } else {
                ((ir68_fps::world::FOCAL * 256) / i.max(1)).min(255)
            }
        })
        .collect();
    tables += &format!("static HEIGHT:[u8;4097]={h:?};\n");
    let mut zoom=h;
    for z in 0..=208 {
        let focal=if z>104 {208} else {104};
        let (word,scb3)=ir68_3d::zoom5::centered_wall(focal,z.max(1) as u16,128,0).unwrap();
        assert_eq!(scb3,0xc020);
        zoom[z]=((word&255)+1) as usize;
    }
    tables += &format!("static WALL_ZOOM:[u8;4097]={zoom:?};\n");
    let sin: Vec<_> = (0..320)
        .map(|i| ((i as f64 * std::f64::consts::TAU / 256.).sin() * 4096.).round() as i16)
        .collect();
    tables += &format!("static SIN:[i16;320]={sin:?};\n");
    let mut rays = vec![];
    for i in 0..256 {
        for x in 0..64 {
            let r = ir68_fps::bake::ray(i, x, 64, ir68_fps::world::FOCAL as f64 / 5.);
            for v in [r.dx, r.dy, r.sx, r.sy] {
                rays.extend(v.to_be_bytes());
            }
        }
    }
    let mut uv4=ir68_fps::world::bake::table();
    for (i,p) in uv4.chunks_exact_mut(4).enumerate() {
        let id=u16::from_be_bytes([p[2],p[3]]);
        let off=if i%7==0 {p[1]=p[1].wrapping_sub(8);(id&63)<<8} else {id>>1};
        p[2..].copy_from_slice(&off.to_be_bytes());
    }
    fs::write("plan_uv4.bin",&uv4).unwrap();
    for (i,p) in uv4.chunks_exact_mut(4).enumerate() {
        let [a,b]=ir68_fps::world::pack_uv5(i,u16::from_be_bytes([p[0],p[1]]),
            u16::from_be_bytes([p[2],p[3]])).expect("Invalid UV4 group");
        p[..2].copy_from_slice(&a.to_be_bytes());
        p[2..].copy_from_slice(&b.to_be_bytes());
    }
    fs::write("plan_uv5.bin",uv4).unwrap();
    fs::write("rays.bin", rays).unwrap();
    let limits = ir68_fps::coverage::bake(ir68_fps::world::FOCAL as u8);
    tables += &format!("static WALL_LIMITS:ir68_fps::coverage::Table={limits:?};\n");
    fs::write("tables.rs", tables).unwrap();
    let peak = ir68_portal::peak(224, &[(0, 224, 20), (0, 224, 64), (0, 224, 11)]);
    assert!(peak <= 96);
    println!("26 cartes, {peak} colonnes par ligne au plus");
    art();
    effects::render(&read("D24"));
}
