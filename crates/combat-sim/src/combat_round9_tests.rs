//! Patch 37.2's new minions on small boards whose outcome is certain. The
//! rules are drafted from the card texts, not read from real combats.

use super::{Combat, Prepared};
use crate::model::{Keywords, Minion, Tribes, Warband};
use crate::rng::Rng;

fn band(minions: Vec<Minion>) -> Warband {
    Warband {
        kit: None,
        minions,
        tavern_tier: Some(1),
        values: Default::default(),
    }
}

fn plain(attack: i32, health: i32) -> Minion {
    Minion::new("TEST_PLAIN", attack, health).tier(1)
}

fn with<R>(player: Vec<Minion>, opponent: Vec<Minion>, f: impl FnOnce(&mut Combat) -> R) -> R {
    let p = Prepared::new(&band(player), &band(opponent), false);
    let mut rng = Rng::new(5);
    let mut c = Combat::new(&p, &mut rng);
    f(&mut c)
}

fn stats(c: &Combat, side: usize) -> Vec<(i32, i32)> {
    c.sides[side]
        .units
        .iter()
        .map(|u| (u.attack, u.health))
        .collect()
}

fn infestor() -> Minion {
    Minion::new("BG37_051", 6, 4)
        .tier(4)
        .tribe(Tribes::ABERRATION)
}

fn kill(c: &mut Combat, side: usize, ix: usize) {
    c.sides[side].units[ix].health = 0;
    c.process_deaths(side);
}

#[test]
fn resilient_takes_half_the_damage_rounded_up_when_attacked() {
    for (attack, left) in [(5, 1), (4, 2), (1, 3)] {
        let felhound = Minion::new("BG37_005", 1, 4).tier(2).tribe(Tribes::DEMON);
        with(vec![plain(attack, 50)], vec![felhound], |c| {
            let a = c.sides[0].units[0].uid;
            c.swing(0, a);
            assert_eq!(c.sides[1].units[0].health, left, "attack {attack}");
        });
    }
}

#[test]
fn resilient_only_halves_what_it_takes_when_attacked() {
    let felhound = Minion::new("BG37_005", 6, 40).tier(2).tribe(Tribes::DEMON);
    with(vec![felhound], vec![plain(10, 50)], |c| {
        let a = c.sides[0].units[0].uid;
        c.swing(0, a);
        // Its own hit lands in full; the answer it takes is not halved.
        assert_eq!(c.sides[0].units[0].health, 30);
        assert_eq!(c.sides[1].units[0].health, 44);
    });
}

#[test]
fn resilient_comes_from_the_card_when_the_board_does_not_show_it() {
    let imp = Minion::new("BG37_008", 4, 6)
        .tier(3)
        .tribe(Tribes::DEMON)
        .with(Keywords::TAUNT);
    with(vec![plain(7, 50)], vec![imp], |c| {
        assert!(c.sides[1].units[0].kw.contains(Keywords::RESILIENT));
        let a = c.sides[0].units[0].uid;
        c.swing(0, a);
        assert_eq!(c.sides[1].units[0].health, 2, "7 is 4 when halved");
    });
}

#[test]
fn defense_mechanism_gives_a_different_minion_a_divine_shield_when_attacked() {
    let defense = Minion::new("BG37_182", 3, 10)
        .tier(5)
        .tribe(Tribes::MECH)
        .with(Keywords::TAUNT);
    with(vec![plain(1, 9)], vec![defense, plain(1, 5)], |c| {
        let a = c.sides[0].units[0].uid;
        c.swing(0, a);
        let kws: Vec<bool> = c.sides[1]
            .units
            .iter()
            .map(|u| u.kw.contains(Keywords::DIVINE_SHIELD))
            .collect();
        assert_eq!(kws, [false, true]);
    });
}

#[test]
fn hammer_hero_buffs_all_when_a_friendly_minion_loses_its_shield() {
    let hero = Minion::new("BG37_019", 4, 4).tier(4).tribe(Tribes::MECH);
    let shielded = plain(2, 2).with(Keywords::DIVINE_SHIELD);
    with(vec![hero, shielded], vec![plain(1, 50)], |c| {
        let s = c.sides[0].units[1].uid;
        c.damage(0, s, 1, Keywords::NONE, 0);
        assert_eq!(stats(c, 0), [(5, 5), (3, 3)]);
        // No shield, no trigger.
        c.damage(0, s, 1, Keywords::NONE, 0);
        assert_eq!(c.sides[0].units[1].attack, 3);
    });
}

#[test]
fn merciless_warden_hits_the_highest_health_enemy_after_four_deaths() {
    let warden = Minion::new("BG37_510", 5, 11)
        .tier(6)
        .tribe(Tribes::ABERRATION);
    let board = vec![plain(1, 1), plain(1, 1), plain(1, 1), plain(1, 1), warden];
    with(board, vec![plain(1, 10), plain(1, 3)], |c| {
        for ix in (0..4).rev() {
            c.sides[0].units[ix].health = 0;
        }
        c.process_deaths(0);
        assert_eq!(stats(c, 1), [(1, 5), (1, 3)]);
    });
}

#[test]
fn underrot_infestor_summons_tentacles_with_its_attack() {
    with(vec![infestor()], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        assert_eq!(stats(c, 0), [(6, 1), (6, 1)]);
    });
    let golden = Minion::new("BG37_051_G", 12, 8)
        .tier(4)
        .tribe(Tribes::ABERRATION);
    with(vec![golden], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        assert_eq!(stats(c, 0), [(12, 1); 4]);
    });
}

#[test]
fn erupting_eyestalk_and_tainted_tormentor_follow_aberration_summons() {
    let eyestalk = Minion::new("BG37_050", 1, 6)
        .tier(3)
        .tribe(Tribes::ABERRATION);
    with(vec![infestor(), eyestalk], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        // Two Tentacles: +2/+1 each.
        assert_eq!(stats(c, 0), [(6, 1), (6, 1), (5, 8)]);
    });
    let tormentor = Minion::new("BG37_049", 4, 9)
        .tier(5)
        .tribe(Tribes::ABERRATION);
    with(vec![infestor(), tormentor], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        assert_eq!(stats(c, 0), [(9, 1), (9, 1), (4, 9)]);
    });
}

#[test]
fn ucha_summons_a_monkey_and_land_upheaver_buffs_the_elementals() {
    let ucha = Minion::new("BG37_330", 4, 4).tier(4).tribe(Tribes::BEAST);
    with(vec![ucha], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        assert_eq!(stats(c, 0), [(2, 2)]);
    });
    let upheaver = Minion::new("BG37_014", 8, 3)
        .tier(6)
        .tribe(Tribes::ELEMENTAL);
    let friend = Minion::new("TEST_ELEMENTAL", 1, 1)
        .tier(1)
        .tribe(Tribes::ELEMENTAL);
    with(
        vec![upheaver, friend, plain(1, 1)],
        vec![plain(1, 50)],
        |c| {
            kill(c, 0, 0);
            assert_eq!(stats(c, 0), [(3, 3), (1, 1)]);
        },
    );
}

#[test]
fn shackled_shade_gives_the_undead_attack_when_a_deathrattle_minion_dies() {
    let shade = Minion::new("BG37_876", 4, 8).tier(5).tribe(Tribes::UNDEAD);
    let undead = Minion::new("TEST_UNDEAD", 1, 1)
        .tier(1)
        .tribe(Tribes::UNDEAD);
    with(vec![infestor(), shade, undead], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        // The Tentacles come first, then the Undead have +2 Attack.
        let undead_attack: Vec<i32> = c.sides[0].units.iter().map(|u| u.attack).collect();
        assert_eq!(undead_attack, [6, 6, 6, 3]);
    });
}

#[test]
fn saronite_colossus_buffs_the_highest_health_minion_for_an_excess_summon() {
    let colossus = Minion::new("BG37_039", 4, 6).tier(4).tribe(Tribes::UNDEAD);
    let mut board = vec![infestor(), colossus, plain(1, 20)];
    board.extend((0..4).map(|_| plain(1, 1)));
    with(board, vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        // Six minions are left: one Tentacle fits, the other is in excess.
        assert_eq!(c.sides[0].units.len(), 7);
        assert!(
            c.sides[0]
                .units
                .iter()
                .any(|u| (u.attack, u.health) == (11, 30)),
            "{:?}",
            stats(c, 0)
        );
    });
}

#[test]
fn recurring_nightmare_gives_another_undead_a_deathrattle_that_summons_it() {
    let nightmare = Minion::new("BG26_055", 8, 5).tier(7).tribe(Tribes::UNDEAD);
    let undead = Minion::new("TEST_UNDEAD", 1, 1)
        .tier(1)
        .tribe(Tribes::UNDEAD);
    with(vec![nightmare, undead], vec![plain(1, 50)], |c| {
        kill(c, 0, 0);
        assert_eq!(stats(c, 0), [(1, 1)]);
        assert_eq!(c.sides[0].units[0].gained.len(), 1);
        kill(c, 0, 0);
        assert_eq!(stats(c, 0), [(8, 5)]);
    });
}

#[test]
fn the_new_minions_are_played_as_approximate() {
    for id in ["BG37_005", "BG37_182_G", "BG37_510", "BG26_055", "BG37_018"] {
        assert_eq!(crate::cards::status(id), Some("approximate"), "{id}");
    }
}
