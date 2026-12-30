//! Format Citadel. Une clé peut avoir deux listes séparées par $fffe.
//! En cas de doublon, la première liste de la carte originale gagne.
use ir68_fps::triggers::{find, Entry};
use std::collections::BTreeMap;
use std::fmt::Write;

fn reference(data: &[u16], key: u16, reverse: bool) -> u16 {
    for (i, pair) in data.windows(2).enumerate() {
        if pair != [65535, key] {
            continue;
        }
        let mut j = i + 2;
        if reverse {
            while j < data.len() && data[j] != 65534 {
                if data[j] == 65535 {
                    return 0;
                }
                j += 1;
            }
            j += 1;
        }
        if j >= data.len() || data[j] >= 65534 {
            return 0;
        }
        return 36904 + 2 * j as u16;
    }
    0
}

pub fn compile(levels: &[u8], out: &mut String) {
    let mut list = Vec::<Entry>::new();
    let mut starts = vec![0];
    let mut audit = String::from(
        "level;records;unique;duplicates;switches;cards;pads;returns;longest_scan;max_probes\n",
    );
    let mut effects = String::from("level;key;reverse;number;count;code;value;target\n");
    for (n, raw) in levels.chunks_exact(40000).enumerate() {
        let words: Vec<_> = raw[36904..]
            .chunks_exact(2)
            .map(|p| u16::from_be_bytes([p[0], p[1]]))
            .collect();
        let mut entries = BTreeMap::new();
        let mut records = 0;
        let mut longest = 0;
        let off = |j: usize| 36904 + 2 * j as u16;
        for (i, p) in words.windows(2).enumerate() {
            if p[0] != 65535 || p[1] >= 32768 {
                continue;
            }
            let key = p[1];
            assert!(key & 7 <= 5);
            records += 1;
            longest = longest.max(i + 1);
            let start = i + 2;
            let end = start
                + words[start..]
                    .iter()
                    .position(|&w| w == 65535)
                    .expect("fin du bloc");
            let cut = words[start..end]
                .iter()
                .position(|&w| w == 65534)
                .map(|d| start + d);
            let back = cut.map_or(0, |at| off(at + 1));
            let front = if cut == Some(start) { 0 } else { off(start) };
            // Le code Amiga termine aussi une séquence sur un octet bas
            // négatif. Un bloc retour a ce marqueur juste avant le $ffff.
            let mut limit = end;
            if let Some(mid) = cut {
                if key & 7 < 4 && (end - mid - 1) % 2 != 0 {
                    assert!(words[end - 1] & 128 != 0 && end > mid + 1);
                    eprintln!("fin signée {} {} {:04x}", n + 1, key, words[end - 1]);
                    limit -= 1;
                }
            }
            entries.entry(key).or_insert([key, front, back, off(limit)]);
        }
        let first = list.len();
        list.extend(entries.values().copied());
        let view = &list[first..];
        let count = |id: u16| view.iter().filter(|e| e[0] & 7 == id).count();
        let cards = count(5);
        let pads = count(4);
        let switches = view.len() - cards - pads;
        let rev = view.iter().filter(|e| e[2] != 0 && e[2] < e[3]).count();
        let probes = usize::BITS - view.len().leading_zeros();
        writeln!(
            audit,
            "{};{records};{};{};{switches};{cards};{pads};{rev};{longest};{probes}",
            n + 1,
            view.len(),
            records - view.len()
        )
        .unwrap();
        for key in 0..32768u16 {
            for reverse in [false, true] {
                assert_eq!(
                    find(view, key, reverse),
                    reference(&words, key, reverse),
                    "niveau {} clé {} retour {}",
                    n + 1,
                    key,
                    reverse
                );
            }
        }
        use ir68_fps::links::{Effect, Span};
        for e in view {
            let tag = e[0] & 7;
            if tag == 4 {
                continue;
            }
            for reverse in [false, true] {
                let prefix = if tag == 5 { 2 } else { 0 };
                let span = Span::from_entry(e, reverse, prefix, 40000);
                let mut pos = reference(&words, e[0], reverse);
                if pos == 0 {
                    assert!(span.is_empty());
                    continue;
                }
                pos += prefix;
                let mut ncmd = 0;
                loop {
                    let i = ((pos - 36904) >> 1) as usize;
                    if words[i] & 128 != 0 {
                        break;
                    }
                    assert_eq!(span.address(ncmd), pos);
                    let a =
                        Effect::decode(words[i], words[i + 1], 32768).expect("borne de commande");
                    assert!(a.code <= 6);
                    ncmd += 1;
                    writeln!(
                        effects,
                        "{};{};{};{};{};{};{};{}",
                        n + 1,
                        e[0],
                        reverse as u8,
                        ncmd,
                        span.len(),
                        a.code,
                        a.value,
                        a.target
                    )
                    .unwrap();
                    pos += 4;
                }
                assert_eq!(ncmd, span.len());
                assert!(ncmd <= 99);
            }
        }
        starts.push(list.len());
    }
    assert!(list.len() < 65536);
    writeln!(
        out,
        "static TRIGGER_START:[u16;{}]={starts:?};",
        starts.len()
    )
    .unwrap();
    writeln!(out, "static TRIGGERS:[[u16;4];{}]={list:?};", list.len()).unwrap();
    std::fs::write("links.csv", effects).unwrap();
    std::fs::write("triggers.csv", audit).unwrap();
}
