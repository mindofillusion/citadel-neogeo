//! Contrats du moteur sans données de jeu ni émulateur.
use ir68_fps::{
    attributes::Column, fix, history::History, intersections::RayCache, scene, sprites, view::Pose,
    Hit, Pages, Sight,
};
const H: Hit = Hit {
    depth: 300,
    edge: 1,
    face: 2,
    u: 1,
};
const KEY: Pose = Pose {
    x: 400,
    y: 800,
    angle: 34,
};
#[test]
fn cast_move_repeat_invalidate() {
    let mut pass = scene::RayPass::new();
    let mut cache = RayCache::<64, 4, 1, 0>::new(0);
    let mut sight = Sight::new();
    let mut hits = [H; 64];
    for (i, expected) in [2, 2, 0, 2, 0, 2].into_iter().enumerate() {
        if i == 3 {
            pass.invalidate();
        }
        let key = if i == 5 { Pose { x: 401, ..KEY } } else { KEY };
        let mut calls = 0;
        for second in [false, true] {
            pass.half(
                second,
                key,
                &mut cache,
                &mut hits,
                &mut sight,
                |start, dst, seen, packed| {
                    assert_eq!(packed, ((key.x as u32) << 16) | 800);
                    calls += 1;
                    dst.fill(Hit {
                        depth: 100 + start as u16,
                        ..H
                    });
                    seen.insert(7 + start);
                },
            );
        }
        assert_eq!(calls, expected);
        assert_eq!(sight.iter(), &[7, 39]);
        assert_eq!((hits[0].depth, hits[63].depth), (100, 132));
    }
}
#[test]
fn dirty_wall_columns_and_overflow() {
    let mut h = History {
        hits: [H; 64],
        heights: [9; 64],
    };
    let mut key = 7;
    let mut dst = [0; 64];
    let mut hits = [H; 64];
    hits[2].u = 4;
    hits[61].u = 7;
    scene::walls(
        &mut key,
        7,
        &mut h,
        &hits,
        &mut dst,
        |_| panic!(),
        |heights, cols| {
            assert_eq!(cols, [2, 61]);
            heights[61] = 12;
        },
    );
    assert_eq!((h.heights[61], dst[10]), (12, 9));
    scene::walls(
        &mut key,
        7,
        &mut h,
        &hits,
        &mut dst,
        |_| panic!(),
        |_, _| panic!(),
    );
    for cell in &mut hits[..9] {
        cell.depth = 100
    }
    scene::walls(
        &mut key,
        7,
        &mut h,
        &hits,
        &mut dst,
        |v| v.fill(1),
        |_, _| panic!(),
    );
    assert_eq!(h.heights, [1; 64]);
}
#[test]
fn ground_only_on_change() {
    let mut p = Pages::new();
    let mut last = u32::MAX;
    let mut attrs = Vec::new();
    for key in [0, 0, 1, 2, 0x1000000] {
        scene::planes(&mut last, key, &mut p.height, |a| attrs.push(a));
    }
    assert_eq!(attrs, [true, false, false, true]);
    assert_eq!(p.height[0], 0);
    assert_eq!(p.height[20] & 31, 14);
    assert_eq!(p.height[21], 0);
}
#[test]
fn windows_respect_budget() {
    let mut h = [H; 64];
    h[3].face = 44;
    h[40].face = 44;
    let w = scene::opening(&h, 7, |a| a.face == 44);
    assert_eq!(w.limit, 7);
    assert!(w.sample(7).is_none());
    assert_eq!(scene::opening(&h, 7, |_| false).limit, 0);
}
#[test]
fn separate_strip_pages_and_step() {
    let mut col = Column::new();
    let mut pages = Pages::new();
    assert_eq!(sprites::cache_index::<85>(95, 96), 21);
    for expected in [6, 3] {
        let mut data = Vec::new();
        let mut step = Vec::new();
        unsafe {
            sprites::column::<85>(
                &mut pages,
                &mut col,
                95,
                0x20011,
                8,
                7,
                -4,
                3,
                |_| {},
                |v| data.push(v),
                |s| step.push(s),
            );
        }
        assert_eq!(step.last(), Some(&1));
        assert_eq!(data[..2], [4095, 7 << 7]);
        let data = &data[2..];
        assert_eq!(data.len(), expected);
        if expected == 3 {
            assert_eq!(data, [17, 18, 19]);
        }
    }
}
#[test]
fn target_is_stricter_than_drawing() {
    let mut h = [H; 64];
    for x in -2..322 {
        assert_eq!(
            sprites::visible(&h, &sprites::BANDS, x, 299),
            (0..320).contains(&x)
        );
        assert!(!sprites::visible(&h, &sprites::BANDS, x, 300));
    }
    h[32].depth = 2;
    assert!(!sprites::visible(&h, &sprites::BANDS, 160, 20));
    assert!(!sprites::visible(&h, &[255; 320], 160, 20));
}
#[test]
fn near_plane_and_reservation() {
    let shape = sprites::Shape {
        tile: 90,
        rows: 4,
        width: 80,
        height: 64,
    };
    let policy = sprites::Lod {
        switch: 100,
        near: 80,
    };
    assert!(policy
        .select(100, 79, true, || panic!(), || shape)
        .is_none());
    assert!(policy
        .select(100, 80, true, || panic!(), || shape)
        .is_some());
    let mut columns = Vec::new();
    let slot = sprites::draw(
        shape,
        160,
        20,
        64,
        100,
        96,
        94,
        &[H; 64],
        |s, t, _, _, _| columns.push((s, t)),
    );
    assert_eq!(columns, [(95, 90), (94, 94)]);
    assert_eq!(slot, 94);
}
#[test]
fn fix_digits_all_values() {
    for n in 0..=u16::MAX {
        let mut digits = [0; 5];
        fix::decimal(10, 12, 4, n, 5, |x, y, d| {
            assert_eq!(y, 12);
            assert_eq!(d >> 12, 4);
            digits[(x - 10) as usize] = (d & 255) as u8;
        });
        assert_eq!(digits.as_slice(), format!("{n:05}").as_bytes());
    }
}
#[test]
fn fix_plane() {
    let mut addr = Vec::new();
    let mut words = Vec::new();
    fix::page(1, 2, |x| addr.push(x), |x| words.push(x));
    assert_eq!(addr.len(), 40);
    assert_eq!(addr[1] - addr[0], 32);
    assert_eq!(words.len(), 1120);
    assert_eq!(words[1119], 0x2000 + 1120);
}

#[test]
fn rear_window_slots_and_stream() {
    let win = scene::opening(&[H; 64], 2, |_| true);
    let far = [H, Hit { depth: 4096, ..H }];
    let mut zoom = [0; 4097];
    zoom[300] = 50;
    let mut indices = [0u16; 32768];
    indices[16] = 0x1234u16.to_be();
    let mut pages = Pages::new();
    pages.height.fill(17);
    let mut addr = vec![];
    let mut data = vec![];
    // Deux impacts et deux emplacements disponibles. Les deux profondeurs sont bornées.
    let used = unsafe {
        scene::rear(win, far.as_ptr(), &mut pages, 21, &zoom, indices.as_ptr(),
            |_, m| { assert_eq!(m, 0); 0x4000 },
            |a| addr.push(a), |d| data.push(d))
    };
    assert_eq!(used, 2);
    assert_eq!(addr, [0x8015, 0x8415, 21 << 6]);
    assert_eq!(data.len(), 34);
    assert_eq!(data[..4], [0xe31, 29 * 5 << 7, 0x1234, 0x4000]);
    assert_eq!(pages.height[20..24], [17, (409 << 7) | 16, 0, 17]);
    let mut old = [0xffff; 2];
    let mut offsets = vec![];
    let mut xs = vec![];
    for back in [0, 0, 96, 0] {
        scene::shift(&mut old, back, 21, used, |a| offsets.push(a), |v| xs.push(v));
    }
    assert_eq!(offsets, [0x8417, 0x8477]);
    assert_eq!(xs.len(), 128);
    assert_eq!(xs[63], (63 * 5) << 7);
}
