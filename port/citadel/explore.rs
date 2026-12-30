//! Itinéraires alternatifs hors console. Les menus et les combats sont exercés séparément par la manette.
use super::*;
use ir68_fps::navigation::Routes;
use std::collections::BTreeSet;
use std::fmt::Write;

unsafe fn tour(data: &[u8], seed: u32, supplies: &[u8]) -> (bool, u32, String) {
    DATA = data.try_into().unwrap();
    let mut s: Race = core::mem::zeroed();
    let mut src = word(32784) as usize + 64 * word(32786) as usize;
    let dst = word(32790) as usize + 64 * word(32792) as usize;
    let mut out = String::new();
    let mut score = 0u32;
    let mut used = BTreeSet::new();
    let repeat = seed >= 48;
    let mut rng = seed;
    let penalty = [40u16, 12, 60, 8, 90, 120, 0, 180][seed as usize & 7];
    let mut request = supplies.iter();
    let part = data[..32768].chunks_exact(8).position(|c| c[6] & 31 == 20);
    for _ in 0..160 {
        let need = part.is_some() && s.parts == 0;
        let r = Routes::explore(src, |k, f, a| {
            if need && a == dst {
                return None;
            }
            let w = byte(k * 8 + f as usize) & 62;
            if !open(w) && (!matches!(w, 30 | 36) || byte(k * 8 + 6) & 64 != 0) {
                return None;
            }
            let col = byte(a * 8 + 5) & 31;
            let mut j = a;
            if col == 4 && a != dst {
                let t = rules::commands(a * 8 + 4, false);
                if t != 0 && word(t) < 32768 {
                    j = word(t) as usize / 8;
                }
            }
            let mut weight = 10;
            if matches!(col, 1 | 2 | 18) {
                if penalty == 0 {
                    return None;
                }
                weight += penalty;
            }
            if byte(j * 8 + 7) != 0 {
                weight += ((seed >> 3) & 3) as u16 * 7;
            }
            Some((j, weight))
        });
        let mut candidates = Vec::new();
        // Une demande porte sur un objet accessible du monde réel, jamais sur
        // une affectation externe à l'inventaire de la cartouche.
        if let Some(&item) = request.next() {
            for &k in &r.reached {
                if k != dst && byte(k * 8 + 6) & 31 == item {
                    candidates.push((r.cost(k).unwrap() + 1, k, 0, 2));
                }
            }
        } else if need && r.cost(part.unwrap()).is_some() {
            candidates.push((0, part.unwrap(), 0, 2));
        } else if r.cost(dst).is_some() {
            candidates.push((0, dst, 0, 0));
        } else {
            for &k in &r.reached {
                let weight = r.cost(k).unwrap() + 1;
                if (14..=16).contains(&(byte(k * 8 + 6) & 31)) {
                    candidates.push((weight, k, 0, 2));
                }
                for f in 0..4u16 {
                    let edge = k * 8 + f as usize;
                    let w = byte(edge) & 62;
                    if used.contains(&(edge, if repeat { w } else { 0 })) {
                        continue;
                    }
                    let lock = (byte(k * 8 + 4) >> ((3 - f) * 2)) & 3;
                    if lock == 1 {
                        let cmd = rules::commands(k * 8 + 5, false);
                        if cmd == 0 {
                            continue;
                        }
                        let c = word(cmd) as usize;
                        if !(1..=3).contains(&c) || s.keys[c] == 0 {
                            continue;
                        }
                    } else {
                        if !matches!(w, 44 | 46) {
                            continue;
                        }
                        let cmd = rules::commands(edge, w == 46);
                        if cmd == 0 || cmd >= MAP + 39992 {
                            continue;
                        }
                        if repeat && w == 46 && word(cmd) & 255 == 1 {
                            continue;
                        }
                    }
                    candidates.push((weight, k, f, 1));
                }
            }
        }
        if candidates.is_empty() {
            break;
        }
        candidates.sort_unstable_by_key(|x| x.0);
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let pick = if seed < 8 {
            0
        } else {
            (rng as usize >> 16) % candidates.len().min(1 + (seed as usize >> 3))
        };
        let (_, goal, f, act) = candidates[pick];
        for step in r.path(goal).unwrap() {
            let (a, b, j) = (step.from, step.through, step.to);
            let col = byte(b * 8 + 5) & 31;
            let op = if j != b {
                2
            } else if matches!(col, 1 | 2 | 18) {
                3
            } else {
                0
            };
            score += 10 + if op == 3 { 28 } else { 0 } + if byte(j * 8 + 7) != 0 { 10 } else { 0 };
            writeln!(
                out,
                "{} {} {} {} {} {} {} {}",
                a % 64,
                a / 64,
                step.side,
                b % 64,
                b / 64,
                op,
                j % 64,
                j / 64
            )
            .unwrap();
            rules::collect(&mut s, j);
        }
        src = goal;
        if src == dst {
            break;
        }
        if act == 1 {
            let edge = goal * 8 + f as usize;
            used.insert((edge, if repeat { byte(edge) & 62 } else { 0 }));
            rules::use_wall(&mut s, edge);
            writeln!(
                out,
                "{} {} {} {} {} 1 {} {}",
                goal % 64,
                goal / 64,
                f,
                goal % 64,
                goal / 64,
                goal % 64,
                goal / 64
            )
            .unwrap();
            score += 14;
        } else {
            rules::collect(&mut s, goal);
        }
    }
    (src == dst, score, out)
}
// Rejouer depuis une copie vierge, sans les coûts ni les prédécesseurs de Dijkstra.
// Ce test porte sur les arêtes et les commandes, pas sur les collisions subcellulaires.
unsafe fn replay(data: &[u8], path: &str) {
    DATA = data.try_into().unwrap();
    let mut s: Race = core::mem::zeroed();
    let mut pos = word(32784) as usize + 64 * word(32786) as usize;
    let exit = word(32790) as usize + 64 * word(32792) as usize;
    rules::collect(&mut s, pos);
    for line in path.lines() {
        let v: Vec<usize> = line
            .split_whitespace()
            .map(|t| t.parse().unwrap())
            .collect();
        let [x, y, f, bx, by, op, tx, ty]: [usize; 8] = v.try_into().unwrap();
        assert_eq!(pos, x + 64 * y);
        assert!(f < 4 && tx < 64 && ty < 64 && bx < 64 && by < 64 && op < 4);
        let edge = pos * 8 + f;
        let next = bx + by * 64;
        if op == 1 {
            assert_eq!(next, pos);
            assert_eq!(pos, tx + 64 * ty);
            let before = s.used;
            rules::use_wall(&mut s, edge);
            assert_eq!(s.used, before + 1);
            continue;
        }
        let wall = byte(edge) & 62;
        assert_eq!(neighbour(pos, f as u16), Some(next));
        assert!(open(wall) || (matches!(wall, 30 | 36) && byte(pos * 8 + 6) & 64 == 0));
        pos = next;
        let col = byte(pos * 8 + 5) & 31;
        assert_eq!(matches!(col, 1 | 2 | 18), op == 3);
        if col == 4 && pos != exit {
            let addr = rules::commands(pos * 8 + 4, false);
            if addr != 0 && word(addr) < 32768 {
                pos = word(addr) as usize / 8;
            }
        }
        assert_eq!(pos, tx + ty * 64);
        rules::collect(&mut s, pos);
    }
    assert_eq!(pos, exit);
    assert_eq!(
        s.parts as usize,
        data[..32768]
            .chunks_exact(8)
            .filter(|c| c[6] & 31 == 20)
            .count()
    );
}
pub fn run(data: &[u8]) {
    for n in 0..26 {
        let mut best = None;
        for seed in 0..112 {
            if seed == 48 && best.is_some() {
                break;
            }
            let (done, cost, path) = unsafe { tour(&data[n * 40000..][..40000], seed, &[]) };
            if done && best.as_ref().map_or(true, |(v, _)| cost < *v) {
                best = Some((cost, path));
            }
        }
        let name = format!("detour{n}.txt");
        if let Some((cost, out)) = best {
            unsafe {
                replay(&data[n * 40000..][..40000], &out);
            }
            let sidesteps = out
                .lines()
                .filter(|l| l.split_whitespace().nth(5) == Some("3"))
                .count();
            println!("{n};true;{cost};{};{sidesteps}", out.lines().count());
            std::fs::write(name, out).unwrap();
        } else {
            println!("{n};false;0;0;0");
            std::fs::write(name, "").unwrap();
        }
    }
}

pub fn supply(data: &[u8]) {
    let mut args = std::env::args().skip(2);
    let n: usize = args.next().unwrap().parse().unwrap();
    let items: Vec<u8> = args.map(|v| v.parse().unwrap()).collect();
    assert!(items.iter().all(|v| (2..=20).contains(v)));
    let map = &data[n * 40000..][..40000];
    let (score, path) = (0..48)
        .filter_map(|seed| {
            let (ok, cost, path) = unsafe { tour(map, seed, &items) };
            ok.then_some((cost, path))
        })
        .min_by_key(|v| v.0)
        .expect("aucun itinéraire avec ces objets");
    unsafe {
        replay(map, &path);
    }
    println!("carte {n}, coût {score}, {} étapes", path.lines().count());
    std::fs::write(format!("supply{n}.txt"), path).unwrap();
}

/// Insérer des excursions pour chercher des soins sans traverser de porte,
/// d'interrupteur ni de téléporteur. Revalider ensuite toutes les commandes.
pub fn aid(data: &[u8]) {
    use ir68_fps::navigation::best_round_trip;
    let mode = std::env::args().nth(1).unwrap();
    let doors = mode == "pantry";
    let restock = mode == "restock" || doors;
    let budget: usize = std::env::args()
        .nth(3)
        .unwrap_or_else(|| if restock { "24" } else { "10" }.into())
        .parse()
        .unwrap();
    let radius = std::env::args()
        .nth(2)
        .unwrap_or("3".into())
        .parse()
        .unwrap();
    for n in 0..26 {
        let map = &data[n * 40000..][..40000];
        let path = std::fs::read_to_string(format!("detour{n}.txt")).unwrap();
        let mut out = String::new();
        let mut taken = [false; 4096];
        let mut count = 0;
        let exit = u16::from_be_bytes([map[32790], map[32791]]) as usize
            + 64 * u16::from_be_bytes([map[32792], map[32793]]) as usize;
        for line in path.lines() {
            let w: Vec<usize> = line
                .split_whitespace()
                .map(|t| t.parse().unwrap())
                .collect();
            taken[w[6] + 64 * w[7]] = true;
        }
        let mut state: Race = unsafe { core::mem::zeroed() };
        unsafe {
            DATA = map.try_into().unwrap();
        }
        let live = |off: usize| unsafe { byte(off) };
        let clear = |k: usize| {
            !matches!(live(8 * k + 5) & 31, 1 | 2 | 4 | 18)
                && k != exit
                && (matches!(live(8 * k + 6) & 31, 0 | 17)
                    || restock && matches!(live(8 * k + 6) & 31, 2..=13))
        };
        for line in path.lines() {
            let w: Vec<usize> = line
                .split_whitespace()
                .map(|t| t.parse().unwrap())
                .collect();
            let k = w[0] + 64 * w[1];
            unsafe {
                rules::collect(&mut state, k);
            }
            if clear(k) && count < budget {
                if let Some(trip) = best_round_trip(
                    k,
                    radius,
                    |from, side, to| {
                        let w = live(from * 8 + side as usize) & 62;
                        clear(to)
                            && (w == 0
                                || restock && open(w)
                                || doors && matches!(w, 30 | 36) && live(8 * from + 6) & 64 == 0)
                    },
                    |dst, steps| {
                        if taken[dst] {
                            return 0;
                        }
                        let item = live(dst * 8 + 6) & 31;
                        if !restock {
                            return if item == 17 { u16::MAX } else { 0 };
                        }
                        let gain: u16 = match item {
                            17 => 36,
                            9 | 10 => 16,
                            8 | 11..=13 => 9,
                            _ => 0,
                        };
                        gain.saturating_sub(steps.saturating_mul(2))
                    },
                ) {
                    for step in trip {
                        let a = step.from;
                        let b = step.to;
                        let pickup = if restock {
                            matches!(live(b * 8 + 6) & 31, 8..=13 | 17)
                        } else {
                            map[b * 8 + 6] & 31 == 17
                        };
                        if pickup && !taken[b] {
                            count += 1;
                        }
                        taken[b] = true;
                        if restock {
                            unsafe {
                                rules::collect(&mut state, b);
                            }
                        }
                        writeln!(
                            out,
                            "{} {} {} {} {} 0 {} {}",
                            a % 64,
                            a / 64,
                            step.side,
                            b % 64,
                            b / 64,
                            b % 64,
                            b / 64
                        )
                        .unwrap();
                    }
                }
            }
            if w[5] == 1 {
                unsafe {
                    rules::use_wall(&mut state, k * 8 + w[2]);
                }
            }
            writeln!(out, "{line}").unwrap();
        }
        unsafe {
            replay(map, &out);
        }
        println!("{n};{count};{}", out.lines().count());
        std::fs::write(format!("{mode}{n}.txt"), out).unwrap();
    }
}
