//! D24, décalages et périodes de la table sound_list de Citadel.
//! Les dix blocs 8SVX ont un en-tête de 104 octets, les autres sont bruts.
const START: [usize; 26] = [
    0, 2680, 3430, 8700, 9602, 16018, 17812, 22776, 23264, 28106, 35134, 39298, 42104, 45440,
    54310, 57880, 64908, 68654, 73452, 76720, 82026, 87244, 87854, 89360, 97536, 102108,
];
const PERIOD: [usize; 25] = [
    512, 300, 576, 500, 272, 500, 352, 400, 832, 832, 576, 576, 512, 576, 832, 480, 832, 832, 832,
    832, 560, 528, 896, 384, 656,
];
/// L'index de tir es_SND des ennemis distingue le lance-flammes et le blaster.
const ENEMY: [usize; 6] = [7, 25, 24, 5, 6, 3];

pub fn render(data: &[u8]) {
    use std::fmt::Write;
    let mut cues = Vec::new();
    let mut routes = Vec::new();
    let mut csv = String::from("cue;sample;voice;level;offset;length;period;samples;format\n");
    let mut table = vec![0u8];
    let mut bank = audio68::samples::Samples::default();
    for cue in 1..=31 {
        let sample = if cue <= 25 { cue } else { ENEMY[cue - 26] };
        let period = PERIOD[sample - 1];
        let raw = &data[START[sample - 1]..START[sample]];
        let (skip, format) = if raw.starts_with(b"FORM") {
            assert_eq!(&raw[8..12], b"8SVX");
            assert_eq!(&raw[96..100], b"BODY");
            assert_eq!(
                u32::from_be_bytes(raw[100..104].try_into().unwrap()) as usize + 104,
                raw.len()
            );
            (104, "8SVX")
        } else {
            (0, "raw")
        };
        let src = &raw[skip..];
        let pcm = audio68::resample::paula(src, period as u16, 18519, 192);
        let (voice, level) = match cue {
            26..=31 => (5, 25),
            17..=20 => (4, 26),
            9 | 10 | 16 => (3, 28),
            2 | 12 | 15 | 21 | 22 | 23 => (2, 28),
            11 | 13 | 14 => (1, 29),
            _ => (0, 30),
        };
        let level = level - 2;
        let pages = bank.insert(audio68::score::adpcm(&pcm, audio68::score::Codec::A));
        assert!(pages.1 < 4096);
        table.push(voice);
        writeln!(
            csv,
            "{cue};{sample};{voice};{level};{};{};{period};{};{format}",
            START[sample - 1] + skip,
            src.len(),
            pcm.len()
        )
        .unwrap();
        routes.push((voice, level));
        cues.push(pcm);
    }
    assert_eq!(bank.count(), 25);
    // Une variante ne change que le niveau ADPCM-A. Mêmes pages V1.
    let mut variants=String::from("cue;base;band;voice;level\n");
    for (i,volume) in [45,32,22,13,7].into_iter().enumerate() {
        for base in [11usize,17,18,19,20,26,27,28,29,30,31] {
            let code=cues.len()+1;
            let (voice,full)=routes[base-1];
            let level=audio68::distance::level63(full,volume);
            table.push(voice);
            writeln!(variants,"{code};{base};{};{voice};{level}",i+1).unwrap();
            cues.push(cues[base-1].clone());
            routes.push((voice,level));
        }
    }
    assert_eq!(table.len(),87);
    std::fs::write("distance.csv",variants).unwrap();
    super::audio::pack_bank(&cues, &routes);
    assert_eq!(std::fs::read("v1.bin").unwrap(), bank.bytes());
    std::fs::write("voices.bin", table).unwrap();
    std::fs::write("effects.csv", csv).unwrap();
}
