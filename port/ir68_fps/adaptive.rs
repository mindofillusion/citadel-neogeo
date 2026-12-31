//! Murs centrés en trois plages de distance. Atlas detail à deux banques. Importer une fois dans la cartouche, comme strip.rs.
//! Les 64 hauteurs sont publiées par Pages::commit après le dernier transfert.
use ir68_fps::Hit;

#[inline(always)]
unsafe fn write_port(address: usize, value: u16) {
    core::ptr::write_volatile(address as *mut u16, value);
}

/// Marque la normale dominante pour les deux familles de faces.
/// Un tour vaut 256. Le bit 1 vise les plans Y, le bit 2 les plans X.
#[inline(always)]
pub fn incidence(angle: u16) -> u16 {
    if (angle.wrapping_add(32) & 64) != 0 {
        2
    } else {
        4
    }
}

/// # Safety
/// Fournir la table de 32768 mots du thème et sa banque combinée à incidence(angle) dans le mot haut de page.
/// Utiliser le zoom du mur entier au loin, puis celui de la moitié et du
/// quart à partir de la focale et de sa moitié. Le mot haut de thresholds
/// contient la focale. centers contient un mot de quatre indices 4 bits pour chaque tuile référencée.
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn ir68_fps_wall64(
    hits: &[Hit; 64],
    heights: &mut [u16; 64],
    sizes: &[u8; 4097],
    page: u32,
    thresholds: u32,
    indices: *const u16,
    centers: *const u16,
) {
    emit(
        hits,
        heights,
        sizes,
        page,
        thresholds,
        indices,
        centers,
        0..64,
    )
}

/// # Safety
/// Même contrat que ir68_fps_wall64. Les indices viennent de History::changes,
/// tous strictement inférieurs à 64. Aucun transfert des colonnes conservées.
#[inline(always)]
pub unsafe fn emit(
    hits: &[Hit; 64],
    heights: &mut [u16; 64],
    sizes: &[u8; 4097],
    page: u32,
    thresholds: u32,
    indices: *const u16,
    centers: *const u16,
    columns: impl Iterator<Item = usize>,
) {
    let first = page as u16;
    let flags = (page >> 16) as u16;
    let bank = flags & !6;
    for i in columns {
        let h = hits.get_unchecked(i);
        let height = *sizes.get_unchecked(h.depth as usize) as u16;
        let dst = heights.get_unchecked_mut(i);
        if height == 0 {
            *dst = 0;
            continue;
        }
        let slot = first.wrapping_add(i as u16);
        let m = ((h.face & 62) >> 1).wrapping_sub(1);
        let tile = ((m as u32) << 10) | ((h.u as u32) << 4);
        let palette = if h.depth >= thresholds as u16 || h.edge & 1 != 0 {
            48
        } else {
            16
        };
        let near = (thresholds >> 16) as u16;
        let close = h.depth <= near;
        let tight = h.depth <= (near >> 1);
        // Les cinq pixels couvrent environ 1,5 texel de face à 1,2 focale.
        // Le retournement sélectionne la vue centrale. Les faces inversées
        // gardent le centre pour ne jamais échanger les deux voisins.
        let frontal = flags & (2 << (h.edge & 1)) != 0;
        let flip = if close {
            (0x8000u16.wrapping_add(near >> 1).wrapping_sub(h.depth)) >> 15
        } else {
            (h.face & 1) | ((frontal && h.depth < near + (near >> 2)) as u16)
        };
        let attr = ((palette + m) << 8) | bank | flip;
        write_port(0x3c0000, 0x8000 + slot);
        write_port(0x3c0002, 0x400 | (height - 1));
        *dst = if close {
            0xc020
        } else {
            ((384 + (height >> 1)) << 7) | 16
        };
        write_port(0x3c0000, slot << 6);
        if close {
            // Les 16 premières tuiles partent de l'horizon vers le bas.
            // Le L0 lit les 16 suivantes en remontant depuis la fin.
            let step = if tight { 4usize } else { 2 };
            let count = 16 / step;
            for side in 0..2 {
                let start = if side == 0 { 8 } else { 8 - count };
                for j in start..start + count {
                    let k = u16::from_be(indices.add(tile as usize + j).read());
                    let word = u16::from_be(centers.add(k as usize).read());
                    for sub in 0..step {
                        let id = if tight {
                            (word >> (12 - 4 * sub)) & 15
                        } else {
                            (word >> (8 - 8 * sub)) & 255
                        };
                        write_port(0x3c0002, id);
                        write_port(0x3c0002, attr);
                    }
                }
            }
            continue;
        }
        macro_rules! row {
            ($n:expr) => {{
                write_port(
                    0x3c0002,
                    u16::from_be(indices.add(tile as usize + $n).read()),
                );
                write_port(0x3c0002, attr);
            }};
        }
        row!(0);
        row!(1);
        row!(2);
        row!(3);
        row!(4);
        row!(5);
        row!(6);
        row!(7);
        row!(8);
        row!(9);
        row!(10);
        row!(11);
        row!(12);
        row!(13);
        row!(14);
        row!(15);
    }
}
