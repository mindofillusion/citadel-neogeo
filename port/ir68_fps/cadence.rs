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
    schedule_with_limit(previous, presented, line, 189)
}

/// Même politique avec première ligne trop tardive propre au moteur appelant.
#[inline(always)]
pub fn schedule_with_limit(previous: i32, presented: i32, line: i32, limit: i32) -> i32 {
    if presented == 0 { return NOW }
    if previous < 3 { return IRQ }
    if line >= limit { return WAIT }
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

/// Cadence de deux vues pour cinq retours. Partir de zéro au chargement.
/// Chaque crédit autorise une vue courte (deux retours). Attendre que le
/// calcul et les transferts soient terminés avant de consulter cette fonction.
#[inline(always)]
pub fn ready_5_2(elapsed: u16, credit: u16) -> bool {
    elapsed >= 3 || (elapsed == 2 && credit != 0)
}

/// Appeler une seule fois après acceptation de la vue. Deux vues longues
/// consécutives peuvent être compensées, sans accumuler de dette pendant
/// une pause ou un chargement. Zéro après une réinitialisation de la scène.
#[inline(always)]
pub fn after_5_2(elapsed: u16, credit: u16) -> u16 {
    if elapsed < 3 {
        if credit == 0 { 0 } else { credit - 1 }
    } else if credit == 0 { 1 } else { 2 }
}

#[cfg(test)]
mod pacing_5_2 {
    use super::*;
    #[test]
    fn short_frames_require_a_credit() {
        for c in 0..=2 {
            assert!(!ready_5_2(0,c));
            assert!(!ready_5_2(1,c));
            assert_eq!(ready_5_2(2,c), c!=0);
            assert!(ready_5_2(3,c));
        }
    }

    #[test]
    fn stalls_cannot_trigger_unbounded_catchup() {
        let mut c = 0;
        for dt in [3, 3, 3, u16::MAX, 2, 2] {
            assert!(ready_5_2(dt,c));
            c=after_5_2(dt,c);
            assert!(c<=2);
        }
        assert!(!ready_5_2(2,c));
    }

    #[test]
    fn all_short_and_long_sequences_stay_on_budget() {
        for pattern in 0..4096 {
            let (mut c,mut total)=(0,0);
            for j in 0..12 {
                let dt=if pattern & (1<<j)!=0 && ready_5_2(2,c) {2} else {3};
                c=after_5_2(dt,c);
                total+=dt;
                assert!(total*2 >= 5*(j+1)+c);
                assert!(c<=2);
            }
        }
    }
}
