//! Patch 37.2's minions that act in combat (engine 0.27.0): what happens when
//! a minion is attacked, when a friendly minion loses its Divine Shield, when
//! an excess minion would be summoned, and the actions of Merciless Warden,
//! Underrot Infestor, Recurring Nightmare and Saronite Colossus. Drafted from
//! the card texts; none is proven on a real combat of build 258741 yet.

use super::{Combat, Source};
use crate::cards::Trigger;
use crate::model::{Keywords, Tribes};

impl Combat<'_> {
    /// Runs the "whenever this is attacked" actions of the attacked minion.
    pub(super) fn when_attacked(&mut self, foe: usize, target: u32) {
        let Some(unit) = self.unit(foe, target) else {
            return;
        };
        for t in self.triggers(unit) {
            if let Trigger::WhenAttacked(actions) = t {
                for a in *actions {
                    self.act(foe, Source::Unit(target), None, None, a);
                }
            }
        }
    }

    /// After a friendly minion of `side` loses its Divine Shield.
    pub(super) fn shield_lost(&mut self, side: usize) {
        for f in self.friends(side, Tribes::NONE, None) {
            let Some(unit) = self.unit(side, f) else {
                continue;
            };
            for t in self.triggers(unit) {
                if let Trigger::AfterShieldLost(actions) = t {
                    for a in *actions {
                        self.act(side, Source::Unit(f), None, None, a);
                    }
                }
            }
        }
    }

    /// `side` would summon a minion and has no room for it.
    pub(super) fn excess_summoned(&mut self, side: usize) {
        for f in self.friends(side, Tribes::NONE, None) {
            let Some(unit) = self.unit(side, f) else {
                continue;
            };
            for t in self.triggers(unit) {
                if let Trigger::AfterExcessSummon(actions) = t {
                    for a in *actions {
                        self.act(side, Source::Unit(f), None, None, a);
                    }
                }
            }
        }
    }

    /// The card's Attack, and who deals the damage.
    fn attack_of(&self, side: usize, src: Source) -> (i32, u32) {
        match src {
            Source::Unit(uid) => (self.unit(side, uid).map_or(0, |u| u.attack), uid),
            Source::Dead { uid, stats, .. } => (stats.0, uid),
        }
    }

    /// Damage equal to the card's Attack to the highest-Health enemy minion,
    /// `times` over (the highest is picked again each time).
    pub(super) fn damage_highest_enemy(&mut self, side: usize, src: Source, times: u8) {
        let (attack, by) = self.attack_of(side, src);
        let foe = 1 - side;
        for _ in 0..times {
            if let Some(t) = self.highest_health(foe) {
                self.damage(foe, t, attack, Keywords::NONE, by);
            }
        }
    }

    /// Summons `count` of `token` with the card's Attack and the token's own
    /// Health.
    pub(super) fn summon_with_own_attack(
        &mut self,
        side: usize,
        src: Source,
        token: &str,
        count: u8,
    ) {
        let (attack, _) = self.attack_of(side, src);
        let Some(&(_, card)) = self.p.tokens.iter().find(|(id, _)| *id == token) else {
            debug_assert!(false, "token {token} was not prepared");
            return;
        };
        let Some(base) = self.p.cards[card as usize].base else {
            return;
        };
        let at = self.summon_pos(side, src);
        for k in 0..usize::from(count) {
            let unit = self.fresh(card, attack, base.health, base.keywords);
            let uid = unit.uid;
            if !self.insert_summon(side, src, at + k, unit) {
                for _ in k..usize::from(count) {
                    self.excess_summoned(side);
                }
                break;
            }
            self.after_summon(side, uid);
        }
    }

    /// Gives one random other friendly minion of `tribe` the Deathrattle of
    /// the helper card `holder`.
    pub(super) fn grant_deathrattle(
        &mut self,
        side: usize,
        me: Option<u32>,
        holder: &str,
        tribe: Tribes,
    ) {
        let Some(&(_, card)) = self.p.tokens.iter().find(|(id, _)| *id == holder) else {
            debug_assert!(false, "token {holder} was not prepared");
            return;
        };
        let pool = self.friends(side, tribe, me);
        for uid in self.pick(pool, 1) {
            if let Some(u) = self.unit_mut(side, uid) {
                u.gained.push(card);
            }
        }
    }
}
