//! Calcul hors console d'itinéraires de manette. Ne modifie aucune ROM.
//! Modèle logique sans combat. Réemploie les scripts du jeu compilé.
#![allow(dead_code)]
use ir68_3d::fixed::mul_shift;
use ir68_fps::{index, neighbour, open, slide, Map};
use pad68::Buttons;
use std::collections::VecDeque;
include!("state.rs");
mod rules;
mod objects {
    pub fn crowded(_: &super::Race, _: u16, _: u16) -> bool {
        false
    }
}
const MAP: usize = 0;
const LEVEL: usize = 32768;
static mut DATA: [u8; 40000] = [0; 40000];
unsafe fn byte(i: usize) -> u8 {
    DATA[i]
}
unsafe fn word(i: usize) -> u16 {
    u16::from_be_bytes([DATA[i], DATA[i + 1]])
}
unsafe fn put(i: usize, v: u8) {
    DATA[i] = v;
}
unsafe fn grid() -> &'static Map {
    &*(core::ptr::addr_of!(DATA) as *const Map)
}
fn sound(_: u8) {}
fn at_distance(_:u8,_:(u16,u16),_:(u16,u16)) {}
fn sine(_: u16) -> i16 {
    unreachable!()
}
fn reg(_: usize, _: u16) {
    unreachable!()
}
unsafe fn plan(_level: usize, data: &[u8]) -> (bool, usize, usize, String) {
    DATA = data.try_into().unwrap();
    let mut s: Race = core::mem::zeroed();
    let mut src = (word(32784) + 64 * word(32786)) as usize;
    let dst = (word(32790) + 64 * word(32792)) as usize;
    let mut used = std::collections::BTreeSet::new();
    let mut path = vec![];
    let mut best = 0;
    for _ in 0..180 {
        let mut q = VecDeque::from([src]);
        let mut prev = [usize::MAX; 4096];
        let mut dir = [0u16; 4096];
        let mut mid = [0; 4096];
        prev[src] = src;
        let mut action = None;
        while let Some(k) = q.pop_front() {
            if k == dst {
                action = Some((k, 0, 0));
                break;
            }
            if action.is_none() && (14..=16).contains(&(byte(k * 8 + 6) & 31)) {
                action = Some((k, 0, 2));
            }
            for f in 0..4 {
                let Some(a) = neighbour(k, f) else {
                    continue;
                };
                let edge = k * 8 + f as usize;
                let w = byte(edge) & 62;
                let lock = (byte(k * 8 + 4) >> ((3 - f) * 2)) & 3;
                if action.is_none() && !used.contains(&edge) {
                    if lock == 1 {
                        let command = rules::commands(k * 8 + 5, false);
                        if command != 0 {
                            let c = word(command) as usize;
                            if (1..=3).contains(&c) && s.keys[c] != 0 {
                                action = Some((k, f, 1));
                            }
                        }
                    } else if matches!(w, 44 | 46) && rules::commands(edge, w == 46) != 0 {
                        action = Some((k, f, 1));
                    }
                }
                if !open(w) && (!matches!(w, 30 | 36) || byte(k * 8 + 6) & 64 != 0) {
                    continue;
                }
                if matches!(byte(a * 8 + 5) & 31, 1 | 2 | 18) {
                    continue;
                }
                let mut j = a;
                if byte(a * 8 + 5) & 31 == 4 {
                    let t = rules::commands(a * 8 + 4, false);
                    if t != 0 && word(t) < 32768 && dst != a {
                        j = word(t) as usize / 8;
                    }
                }
                if prev[j] != usize::MAX {
                    continue;
                }
                prev[j] = k;
                dir[j] = f;
                mid[j] = a;
                q.push_back(j);
            }
        }
        best = best.max(prev.iter().filter(|&&a| a < 4096).count());
        let Some((goal, f, act)) = action else {
            break;
        };
        let mut steps = vec![];
        let mut j = goal;
        while j != src {
            steps.push((prev[j], dir[j], mid[j], j));
            j = prev[j];
        }
        for (a, f, b, j) in steps.into_iter().rev() {
            path.push((a, f, b, if j == b { 0 } else { 2 }, j));
            rules::collect(&mut s, j);
        }
        src = goal;
        if goal == dst {
            break;
        }
        if act == 1 {
            let edge = goal * 8 + f as usize;
            used.insert(edge);
            rules::use_wall(&mut s, edge);
            path.push((goal, f, goal, 1, goal));
        } else {
            rules::collect(&mut s, goal);
        }
    }
    let mut out = String::new();
    for &(a, f, b, act, j) in &path {
        out += &format!(
            "{} {} {} {} {} {} {} {}\n",
            a % 64,
            a / 64,
            f,
            b % 64,
            b / 64,
            act,
            j % 64,
            j / 64
        );
    }
    (src == dst, best, used.len(), out)
}
mod explore;
fn main() {
    let data = std::fs::read("levels.bin").unwrap();
    if matches!(
        std::env::args().nth(1).as_deref(),
        Some("aid" | "restock" | "pantry")
    ) {
        return explore::aid(&data);
    }
    if std::env::args().nth(1).as_deref() == Some("supply") {
        return explore::supply(&data);
    }
    if std::env::args().nth(1).as_deref() == Some("detours") {
        return explore::run(&data);
    }
    for n in 0..26 {
        let (solved, cells, uses, out) = unsafe { plan(n, &data[n * 40000..][..40000]) };
        println!("{n} {solved} {cells} {uses} {}", out.lines().count());
        std::fs::write(format!("route{n}.txt"), out).unwrap();
    }
}
