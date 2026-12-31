//! Présentation de deux pages pour une simulation alternant 2 et 3 VBlank.
//! Les retours sont des mots signés utilisables par IR68 sans booléen ABI.
//! Cette politique ne consomme aucune commande et ne décide jamais de la
//! validité de la vue. Le moteur doit comparer les axes avant publication.
pub const WAIT: i32 = 0;
pub const NOW: i32 = 1;
pub const IRQ: i32 = 2;

/// Choix au premier VBlank quand la page principale est prête.
/// previous est la durée du pas précédent. presented vaut zéro quand la
/// bascule précédente a été annulée. line est la dernière ligne de calcul.
/// Le seuil est étalonné pour 264 lignes et un rendu de 64 rayons.
#[inline(never)]
pub fn schedule(previous: i32, presented: i32, line: i32) -> i32 {
    if presented == 0 { return NOW }
    if previous < 3 { return IRQ }
    if line >= 189 { return WAIT }
    NOW
}

/// Nombre de VBlank à attendre avant de libérer la page pour la VRAM.
#[inline(always)]
pub fn release_tick(previous: i32) -> i32 {
    if previous >= 3 { 1 } else { 2 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_frame_has_priority() {
        for p in [2,3] {
            for y in 0..264 { assert_eq!(schedule(p,0,y), NOW); }
        }
    }
    #[test]
    fn long_step_uses_irq() {
        for y in 0..264 { assert_eq!(schedule(2,1,y), IRQ); }
        assert_eq!(release_tick(2),2);
    }
    #[test]
    fn short_step_respects_budget() {
        for y in 0..264 {
            assert_eq!(schedule(3,1,y), if y < 189 { NOW } else { WAIT });
        }
        assert_eq!(release_tick(3),1);
    }
}

/// Une paire de vues doit durer au moins cinq retours vidéo.
/// Un premier calcul long peut donc libérer la dernière attente de la paire.
#[inline(always)]
pub fn pair_ready(tick: u16, elapsed: u16, previous: u16) -> bool {
    tick & 1 == 0 || elapsed >= 3 || (previous >= 3 && elapsed >= 2)
}

#[cfg(test)]
mod pairs {
    use super::*;

    #[test]
    fn only_spend_a_preceding_delay_once() {
        assert!(!pair_ready(1,2,0));
        assert!(!pair_ready(3,2,2));
        assert!(pair_ready(3,2,3));
        assert!(!pair_ready(3,1,4));
        assert!(pair_ready(u16::MAX,3,2));
        assert!(pair_ready(0,2,0));
    }

    #[test]
    fn at_least_five_refreshes_per_pair() {
        for first in 2..8 {
            for second in 2..8 {
                assert!(pair_ready(8,first,2));
                assert_eq!(pair_ready(9,second,first), first + second >= 5);
            }
        }
    }
}
