//! Cache page par page. Utilisé uniquement pour une vue immobile. On compare
//! aussi les impacts, car une porte ou un script peut changer la géométrie.
use crate::Hit;
#[repr(C)]
pub struct History {
    pub hits: [Hit; 64],
    pub heights: [u16; 64],
}
impl History {
    /// L'appelant a vérifié la page, le premier emplacement, le thème,
    /// les seuils et la table de zoom. Aucun hachage avec collision.
    #[inline(always)]
    pub fn replay(&self, hits: &[Hit; 64], heights: &mut [u16; 64]) -> bool {
        self.changes(hits, heights, &mut []).is_some()
    }

    /// Liste bornée, en ordre vidéo. Si elle déborde, ne publier aucune
    /// hauteur et laisser le chemin complet traiter toute la page.
    #[inline(always)]
    pub fn changes(&self, hits: &[Hit; 64], heights: &mut [u16; 64],
                   changed: &mut [u8]) -> Option<usize> {
        let mut count = 0;
        for (i, (old, new)) in self.hits.iter().zip(hits).enumerate() {
            if old != new {
                *changed.get_mut(count)? = i as u8;
                count += 1;
            }
        }
        // Les références de tableaux interdisent tout chevauchement.
        // Une seule copie de 128 octets, sans appel à memmove sur 68000.
        unsafe { core::ptr::copy_nonoverlapping(self.heights.as_ptr(), heights.as_mut_ptr(), 64) };
        Some(count)
    }
    /// Met à jour les colonnes publiées. Aucune écriture si un indice est
    /// hors de la page ou si le nombre annoncé dépasse la liste fournie.
    #[inline(always)]
    pub fn commit_columns(&mut self, hits: &[Hit;64], heights: &[u16;64],
                          ids: &[u8], count: usize) -> bool {
        let Some(columns) = ids.get(..count) else { return false };
        if columns.iter().any(|&i| i >= 64) { return false }
        for &id in columns {
            let i = id as usize;
            // Indices validés ci-dessus pour les quatre tableaux de 64 entrées.
            unsafe {
                *self.hits.get_unchecked_mut(i) = *hits.get_unchecked(i);
                *self.heights.get_unchecked_mut(i) = *heights.get_unchecked(i);
            }
        }
        true
    }
}
#[cfg(test)]
#[test]
fn invalidation() {
    let hit = Hit {
        depth: 512,
        u: 32,
        face: 2,
        edge: 16,
    };
    let history = History {
        hits: [hit; 64],
        heights: [42; 64],
    };
    let mut dst = [0; 64];
    let mut hits = [hit; 64];
    assert!(history.replay(&hits, &mut dst));
    assert_eq!(dst, [42; 64]);
    for value in [
        Hit { depth: 511, ..hit },
        Hit { u: 31, ..hit },
        Hit { face: 3, ..hit },
        Hit { edge: 17, ..hit },
    ] {
        hits[63] = value;
        assert!(!history.replay(&hits, &mut dst));
    }
}

#[cfg(test)]
#[test]
fn sparse_and_dense() {
    let h = Hit { depth: 200, u: 0, edge: 0, face: 2 };
    let page = History { hits: [h;64], heights: [42;64] };
    let mut dst = [99;64];
    let mut ids = [0;2];
    let mut hits = page.hits;
    for i in [0,31,63] { hits[i].u = 1 }
    assert_eq!(page.changes(&hits,&mut dst,&mut ids),None);
    assert_eq!(dst,[99;64]);
    hits[31] = h;
    assert_eq!(page.changes(&hits,&mut dst,&mut ids),Some(2));
    assert_eq!(ids,[0,63]);
    assert_eq!(dst,page.heights);
}

#[cfg(test)]
#[test]
fn commit_is_bounded_and_atomic() {
    let a = Hit { depth: 44, u: 7, edge: 11, face: 20 };
    let b = Hit { depth: 55, ..a };
    let mut h = History { hits: [a;64], heights: [0;64] };
    assert!(!h.commit_columns(&[b;64], &[9;64], &[1,64], 2));
    assert!(!h.commit_columns(&[b;64], &[9;64], &[1], 2));
    assert_eq!(h.heights, [0;64]);
    assert_eq!(h.hits, [a;64]);
    assert!(h.commit_columns(&[b;64], &[9;64], &[0,63,255], 2));
    assert_eq!((h.hits[0],h.hits[63],h.heights[0],h.heights[63]),(b,b,9,9));
    assert_eq!(h.heights[1],0);
}

#[cfg(test)]
#[test]
fn cache_page_switches_with_sprites() {
    use crate::Pages;
    let mut pages=Pages::new();
    for frame in 0..128 {
        assert_eq!(Pages::cache_index(pages.back()),frame & 1);
        assert_ne!(Pages::cache_index(pages.active),Pages::cache_index(pages.back()));
        pages.commit(|_| {}, |_| {});
    }
    for slot in 0..=u16::MAX {
        assert!(Pages::cache_index(slot)<2);
    }
}
