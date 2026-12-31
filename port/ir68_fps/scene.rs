//! Vue Neo Geo en deux demi-passes. Aucun état de jeu ou pointeur de RAM imposé.
use crate::{
    history::History, intersections::RayCache, opening::Window, view::Pose, Hit, Pages, Sight,
    WorldPoint, WorldView,
};

/// Caméra centrée. Pour un déport, employer Pose::camera et sa pose optique.
#[inline(always)]
pub fn centered(key: Pose, cos: i16, sin: i16) -> WorldView {
    let p = WorldPoint { x: key.x, y: key.y };
    WorldView {
        eye: p,
        player: p,
        cos,
        sin,
    }
}

/// État entre les deux appels. Conserver la même pose et la même carte
/// pendant une vue. Invalider dès qu'une cellule change.
#[repr(C)]
pub struct RayPass {
    dirty: u16,
    x: u16,
    y: u16,
    angle: u16,
    mode: u16,
}
impl RayPass {
    pub const fn new() -> Self {
        Self {
            dirty: 1,
            x: 0xffff,
            y: 0,
            angle: 0,
            mode: 0,
        }
    }
    #[inline(always)]
    pub fn invalidate(&mut self) {
        self.dirty = 1;
    }
    /// Le rappel reçoit 0 puis 32 sauf en cas de réutilisation exacte.
    #[inline(always)]
    pub fn half<const CELLS: usize>(
        &mut self,
        second: bool,
        key: Pose,
        cache: &mut RayCache<64, CELLS, 1, 0>,
        hits: &mut [Hit; 64],
        sight: &mut Sight,
        cast: impl FnOnce(usize, &mut [Hit; 32], &mut Sight, u32),
    ) {
        if !second {
            if self.dirty != 0 {
                cache.invalidate();
                self.dirty = 0;
            }
            let stable = self.x == key.x && self.y == key.y && self.angle == key.angle as u16;
            if stable {
                if let Some(saved) = cache.recall(0, key, sight) {
                    // Le cache et la sortie sont des emprunts distincts.
                    unsafe {
                        core::ptr::copy_nonoverlapping(saved.as_ptr(), hits.as_mut_ptr(), 64);
                    }
                    self.mode = 2;
                    return;
                }
            }
            self.x = key.x;
            self.y = key.y;
            self.angle = key.angle as u16;
            self.mode = stable as u16;
            sight.clear();
        } else if self.mode == 2 {
            return;
        }
        let first = if second { 32 } else { 0 };
        // Les deux intervalles [0,32[ et [32,64[ sont disjoints et bornés.
        let slice = unsafe { &mut *hits.as_mut_ptr().add(first).cast::<[Hit; 32]>() };
        cast(first, slice, sight, ((key.x as u32) << 16) | key.y as u32);
        if second && self.mode == 1 {
            cache.store(0, key, hits, sight);
        }
    }
}

/// Clé de plans par page. Appel unique pour les attributs lors d'un changement de thème.
#[inline(always)]
pub fn planes(last: &mut u32, key: u32, heights: &mut [u16; 96], emit: impl FnOnce(bool)) {
    if *last == key {
        return;
    }
    for slot in 1..=20 {
        heights[slot] = (496 << 7) | 14;
    }
    emit((*last >> 24) != (key >> 24));
    *last = key;
}

/// Bit 31 réservé au premier passage. La clé doit inclure tous les
/// paramètres modifiant la restitution des murs sur cette page.
#[inline(always)]
pub fn walls(
    last: &mut u32,
    key: u32,
    history: &mut History,
    hits: &[Hit; 64],
    heights: &mut [u16; 64],
    full: impl FnOnce(&mut [u16; 64]),
    partial: impl FnOnce(&mut [u16; 64], &[u8]),
) {
    if *last == key {
        let mut changed = [0u8; 8];
        if let Some(n) = history.changes(hits, heights, &mut changed) {
            if n == 0 {
                return;
            }
            // History::changes renvoie au plus changed.len() éléments.
            partial(heights, unsafe { changed.get_unchecked(..n) });
            if !history.commit_columns(hits, heights, &changed, n) {
                *last = u32::MAX;
            }
            return;
        }
    }
    full(heights);
    if *last & 0x7fff_ffff != key {
        *last = key | 0x8000_0000;
        return;
    }
    // Les emprunts exclusifs interdisent un recouvrement. Le 68000
    // du kit fournit memcpy, sans dépendance au runtime memmove.
    unsafe {
        core::ptr::copy_nonoverlapping(hits, &mut history.hits, 1);
        core::ptr::copy_nonoverlapping(heights, &mut history.heights, 1);
    }
    *last = key;
}

/// Délimite les ouvertures selon les matériaux fournis par le jeu.
#[inline(always)]
pub fn opening(hits: &[Hit; 64], limit: u16, mut transparent: impl FnMut(&Hit) -> bool) -> Window {
    let (mut lo, mut hi) = (64u16, 0u16);
    for (i, h) in hits.iter().enumerate() {
        if transparent(h) {
            lo = lo.min(i as u16);
            hi = i as u16 + 1;
        }
    }
    Window::clipped(lo, hi, limit.min(22))
}

/// Déplace les murs pour réserver des colonnes à l'arrière-plan.
#[inline(always)]
pub fn shift(
    previous: &mut [u16; 2],
    back: u16,
    first: u16,
    n: u16,
    mut address: impl FnMut(u16),
    mut data: impl FnMut(u16),
) {
    let last = &mut previous[Pages::cache_index(back)];
    if *last != n {
        *last = n;
        address(0x8400 + back + first + n);
        for i in 0..64 {
            data((i * 5) << 7);
        }
    }
}

/// Fond des ouvertures avec une texture de 64 colonnes de 16 tuiles par matériau.
/// Le jeu fournit ses numéros de banque et ses palettes par le rappel d'attribut.
/// # Safety
/// Fournir une fenêtre issue de opening, autant d'impacts valides que d'échantillons,
/// une plage de slots disponible et des profondeurs de 0 à 4096. Si la hauteur est
/// non nulle, la face doit sélectionner un matériau 1..31 et u être dans 0..64.
/// La table des indices contient 32768 mots grand-boutistes.
#[inline(always)]
pub unsafe fn rear(
    window: Window,
    behind: *const Hit,
    pages: &mut Pages,
    first: usize,
    zoom: &[u8; 4097],
    indices: *const u16,
    mut attribute: impl FnMut(&Hit, u16) -> u16,
    mut address: impl FnMut(u16),
    mut data: impl FnMut(u16),
) -> u16 {
    let mut j = 0usize;
    while let Some((lo, _)) = window.sample(j as u16) {
        let h = &*behind.add(j);
        let slot = first + j;
        let height = *zoom.get_unchecked(h.depth as usize) as u16;
        let out = pages.height.get_unchecked_mut(slot);
        *out = 0;
        if height != 0 {
            *out = ((384 + (height >> 1)) << 7) | 16;
            let material = ((h.face & 62) >> 1) - 1;
            let tile = ((material as usize) << 10) + ((h.u as usize) << 4);
            let attr = attribute(h, material);
            let v = slot as u16 + pages.back();
            address(0x8000 + v);
            data(0xe00 | (height - 1));
            address(0x8400 + v);
            data((lo * 5) << 7);
            address(v << 6);
            let mut k = 0;
            while k < 16 {
                data(u16::from_be(indices.add(tile + k).read()));
                data(attr);
                k += 1;
            }
        }
        j += 1;
    }
    j as u16
}
