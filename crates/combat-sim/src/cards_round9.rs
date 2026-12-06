//! Card coverage, round 9 (engine 0.27.0): the minions patch 37.2 (Season 15,
//! build 258741) added that act in combat, written from their card texts in
//! HearthstoneJSON and the official patch notes. None of them has been
//! checked against a real combat of that build, so every one is
//! approximate, with a reason that says so. The ones that only act in the
//! shop are listed elsewhere ([`crate::cards::NO_COMBAT_EFFECT`]).

use crate::cards::{approx, gold, tok, Action, CardRules, Token, Trigger};
use crate::model::{Keywords, Tribes};

const DRAFTED: &str = "drafted from the card text; not checked on a combat of build 258741 yet";
const MAGNETIZE: &str = "it improves after you Magnetize; the printed bonus is used; drafted from the card text, not checked on a combat of build 258741 yet";
const DISCARDS: &str = "its bonus improves with the cards discarded this game; the printed one is used; drafted from the card text, not checked on a combat of build 258741 yet";
const ELEMENTALS: &str = "its bonus improves with the Elementals played this game; the printed one is used; drafted from the card text, not checked on a combat of build 258741 yet";
const MONKEY: &str = "the Monkey grows with the Tavern spells cast this game; the printed one is used; drafted from the card text, not checked on a combat of build 258741 yet";
const NOT_PLAYED: &str = "it summons once there is space each combat; that is not played; drafted from the card text, not checked on a combat of build 258741 yet";
const EXCESS: &str = "only the excess minions of Summon effects count, not those of Reborn; drafted from the card text, not checked on a combat of build 258741 yet";
const DEITY_DRAFTED: &str = "buffs the Deity, whose stats this board does not show; drafted from the card text, not checked on a combat of build 258741 yet";

const SHIELD_ONE: &[Action] = &[Action::GiveKeyword {
    keyword: Keywords::DIVINE_SHIELD,
    tribe: Tribes::NONE,
    count: 1,
}];
const SHIELD_TWO: &[Action] = &[Action::GiveKeyword {
    keyword: Keywords::DIVINE_SHIELD,
    tribe: Tribes::NONE,
    count: 2,
}];

/// The tokens and helper cards of round 9. The `_DR` cards are not in the
/// game: they hold the Deathrattle Recurring Nightmare gives.
pub(crate) const TOKENS_9: &[Token] = &[
    tok("BG26_055", 8, 5, Tribes::UNDEAD, 7),
    gold(tok("BG26_055_G", 16, 10, Tribes::UNDEAD, 7)),
    tok("BG26_055_DR", 0, 0, Tribes::UNDEAD, 1),
    gold(tok("BG26_055_G_DR", 0, 0, Tribes::UNDEAD, 1)),
    tok("BG37_330t", 2, 2, Tribes::BEAST, 1),
    gold(tok("BG37_330t_G", 4, 4, Tribes::BEAST, 1)),
];

pub const EFFECTS_9: &[(&str, CardRules)] = &[
    // Resilient minions: half damage when attacked. The log's tags do not
    // show the keyword, so the card gives it.
    (
        "BG37_005",
        approx(DRAFTED, &[Trigger::Intrinsic(Keywords::RESILIENT)]),
    ),
    (
        "BG37_005_G",
        approx(DRAFTED, &[Trigger::Intrinsic(Keywords::RESILIENT)]),
    ),
    (
        "BG37_008",
        approx(DRAFTED, &[Trigger::Intrinsic(Keywords::RESILIENT)]),
    ),
    (
        "BG37_008_G",
        approx(DRAFTED, &[Trigger::Intrinsic(Keywords::RESILIENT)]),
    ),
    (
        "BG37_006",
        approx(DRAFTED, &[Trigger::Intrinsic(Keywords::RESILIENT)]),
    ),
    (
        "BG37_006_G",
        approx(DRAFTED, &[Trigger::Intrinsic(Keywords::RESILIENT)]),
    ),
    // Defense Mechanism: whenever attacked, give other minions Divine Shield.
    (
        "BG37_182",
        approx(DRAFTED, &[Trigger::WhenAttacked(SHIELD_ONE)]),
    ),
    (
        "BG37_182_G",
        approx(DRAFTED, &[Trigger::WhenAttacked(SHIELD_TWO)]),
    ),
    // Hammer Hero: after a friendly minion loses Divine Shield, +1/+1 to all.
    (
        "BG37_019",
        approx(
            MAGNETIZE,
            &[Trigger::AfterShieldLost(&[Action::BuffAll {
                attack: 1,
                health: 1,
                tribe: Tribes::NONE,
                others: false,
            }])],
        ),
    ),
    (
        "BG37_019_G",
        approx(
            MAGNETIZE,
            &[Trigger::AfterShieldLost(&[Action::BuffAll {
                attack: 2,
                health: 2,
                tribe: Tribes::NONE,
                others: false,
            }])],
        ),
    ),
    // Merciless Warden: Avenge (4): its Attack in damage to the highest-Health
    // enemy minion (golden: twice).
    (
        "BG37_510",
        approx(
            DRAFTED,
            &[Trigger::Avenge(
                4,
                &[Action::DamageHighestEnemyByAttack { times: 1 }],
            )],
        ),
    ),
    (
        "BG37_510_G",
        approx(
            DRAFTED,
            &[Trigger::Avenge(
                4,
                &[Action::DamageHighestEnemyByAttack { times: 2 }],
            )],
        ),
    ),
    // Vindictive Preacher: Avenge (3): the Deity gains +7/+7 (golden +14/+14).
    (
        "BG37_054",
        approx(
            DEITY_DRAFTED,
            &[Trigger::Avenge(
                3,
                &[Action::BuffDeity {
                    attack: 7,
                    health: 7,
                }],
            )],
        ),
    ),
    (
        "BG37_054_G",
        approx(
            DEITY_DRAFTED,
            &[Trigger::Avenge(
                3,
                &[Action::BuffDeity {
                    attack: 14,
                    health: 14,
                }],
            )],
        ),
    ),
    // Underrot Infestor: Deathrattle: two (golden four) Tentacles with its
    // Attack.
    (
        "BG37_051",
        approx(
            DRAFTED,
            &[Trigger::Deathrattle(&[Action::SummonWithOwnAttack {
                token: "BGFYM_002t",
                count: 2,
            }])],
        ),
    ),
    (
        "BG37_051_G",
        approx(
            DRAFTED,
            &[Trigger::Deathrattle(&[Action::SummonWithOwnAttack {
                token: "BGFYM_002t",
                count: 4,
            }])],
        ),
    ),
    // Erupting Eyestalk: whenever you summon an Aberration, +2/+1 for it and
    // the Deity (golden +4/+2).
    (
        "BG37_050",
        approx(
            DEITY_DRAFTED,
            &[Trigger::AfterFriendlySummon {
                tribe: Tribes::ABERRATION,
                actions: &[
                    Action::GainStats {
                        attack: 2,
                        health: 1,
                    },
                    Action::BuffDeity {
                        attack: 2,
                        health: 1,
                    },
                ],
            }],
        ),
    ),
    (
        "BG37_050_G",
        approx(
            DEITY_DRAFTED,
            &[Trigger::AfterFriendlySummon {
                tribe: Tribes::ABERRATION,
                actions: &[
                    Action::GainStats {
                        attack: 4,
                        health: 2,
                    },
                    Action::BuffDeity {
                        attack: 4,
                        health: 2,
                    },
                ],
            }],
        ),
    ),
    // Tainted Tormentor: whenever you summon an Aberration, it gains +3
    // Attack (golden +6).
    (
        "BG37_049",
        approx(
            DISCARDS,
            &[Trigger::AfterFriendlySummon {
                tribe: Tribes::ABERRATION,
                actions: &[Action::BuffAttacker {
                    attack: 3,
                    health: 0,
                }],
            }],
        ),
    ),
    (
        "BG37_049_G",
        approx(
            DISCARDS,
            &[Trigger::AfterFriendlySummon {
                tribe: Tribes::ABERRATION,
                actions: &[Action::BuffAttacker {
                    attack: 6,
                    health: 0,
                }],
            }],
        ),
    ),
    // U'cha the Mighty: Deathrattle: a 2/2 Monkey (golden 4/4).
    (
        "BG37_330",
        approx(
            MONKEY,
            &[Trigger::Deathrattle(&[Action::Summon {
                token: "BG37_330t",
                count: 1,
            }])],
        ),
    ),
    (
        "BG37_330_G",
        approx(
            MONKEY,
            &[Trigger::Deathrattle(&[Action::Summon {
                token: "BG37_330t_G",
                count: 1,
            }])],
        ),
    ),
    // Prototype Builder: summons an Ancestral Automaton once there is space;
    // not played.
    ("BG37_018", approx(NOT_PLAYED, &[])),
    ("BG37_018_G", approx(NOT_PLAYED, &[])),
    // Land Upheaver: Deathrattle: your Elementals +2/+2 (golden twice).
    (
        "BG37_014",
        approx(
            ELEMENTALS,
            &[Trigger::Deathrattle(&[Action::BuffAll {
                attack: 2,
                health: 2,
                tribe: Tribes::ELEMENTAL,
                others: false,
            }])],
        ),
    ),
    (
        "BG37_014_G",
        approx(
            ELEMENTALS,
            &[Trigger::Deathrattle(&[Action::BuffAll {
                attack: 4,
                health: 4,
                tribe: Tribes::ELEMENTAL,
                others: false,
            }])],
        ),
    ),
    // Shackled Shade: whenever a friendly Deathrattle minion dies, your
    // Undead have +2 Attack this game (golden +4).
    (
        "BG37_876",
        approx(
            DRAFTED,
            &[Trigger::FriendlyDeathrattle(&[
                Action::UndeadAttackThisGame(2),
            ])],
        ),
    ),
    (
        "BG37_876_G",
        approx(
            DRAFTED,
            &[Trigger::FriendlyDeathrattle(&[
                Action::UndeadAttackThisGame(4),
            ])],
        ),
    ),
    // Saronite Colossus: whenever you would summon an excess minion, your
    // highest-Health minion gains +10/+10 (golden +20/+20).
    (
        "BG37_039",
        approx(
            EXCESS,
            &[Trigger::AfterExcessSummon(&[Action::BuffHighestHealth {
                attack: 10,
                health: 10,
            }])],
        ),
    ),
    (
        "BG37_039_G",
        approx(
            EXCESS,
            &[Trigger::AfterExcessSummon(&[Action::BuffHighestHealth {
                attack: 20,
                health: 20,
            }])],
        ),
    ),
    // Recurring Nightmare: Deathrattle: another Undead gets "Deathrattle:
    // summon a Recurring Nightmare" (golden: a Golden one).
    (
        "BG26_055",
        approx(
            DRAFTED,
            &[Trigger::Deathrattle(&[Action::GrantDeathrattle {
                holder: "BG26_055_DR",
                tribe: Tribes::UNDEAD,
            }])],
        ),
    ),
    (
        "BG26_055_G",
        approx(
            DRAFTED,
            &[Trigger::Deathrattle(&[Action::GrantDeathrattle {
                holder: "BG26_055_G_DR",
                tribe: Tribes::UNDEAD,
            }])],
        ),
    ),
    (
        "BG26_055_DR",
        approx(
            DRAFTED,
            &[Trigger::Deathrattle(&[Action::Summon {
                token: "BG26_055",
                count: 1,
            }])],
        ),
    ),
    (
        "BG26_055_G_DR",
        approx(
            DRAFTED,
            &[Trigger::Deathrattle(&[Action::Summon {
                token: "BG26_055_G",
                count: 1,
            }])],
        ),
    ),
];
