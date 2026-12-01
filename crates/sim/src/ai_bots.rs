//! Rival Sprout AI bots: `Farmer` (40%), `Raider` (35%), `EcoGuardian` (25%)
//! personalities running a ~10 Hz utility state machine (`DESIGN.md` §5.1).
//!
//! All functions operate on `World` state through the crate root; this module
//! holds the pure decision logic (target selection, action choices) and the
//! bot personality name pool.

use green_tech_protocol::{
    BotPersonality, HotbarSlot, SproutClass, TechBranch,
};

use crate::config::*;
use crate::rng::Rng;

/// Realistic `.io` bot name pool (deterministically indexed).
pub const BOT_NAMES: [&str; 47] = [
    "BotWillow",
    "EcoElla",
    "SapSam",
    "GreenGwen",
    "TreeTucker",
    "MossMia",
    "FernFelix",
    "LeafLuna",
    "RootRex",
    "PetalPia",
    "BarkBoris",
    "CloverCal",
    "IvyInes",
    "PinePete",
    "AspenAsh",
    "CedarCleo",
    "BirchBo",
    "MapleMax",
    "OakOtto",
    "PalmPia",
    "ReedRio",
    "SageSuki",
    "ThymeTom",
    "VeraVale",
    "WeedWanda",
    "JungleJo",
    "GroveGus",
    "BloomBea",
    "SproutSid",
    "SeedSara",
    "ChloroChad",
    "FloraFlo",
    "GaiaGus",
    "EcoEnzo",
    "RadishRae",
    "KelpKai",
    "AlgaeAli",
    "FungusFinn",
    "LichenLee",
    "CactusCam",
    "AloeAri",
    "BasilBas",
    "DillDot",
    "MintMo",
    "ParsleyPal",
    "RosmaryRoz",
    "TarragonTess",
];

/// Personality mix roll: Farmer 40% / Raider 35% / EcoGuardian 25%.
pub fn roll_personality(rng: &mut Rng) -> BotPersonality {
    let roll = rng.next_f32();
    if roll < BotPersonality::Farmer.spawn_weight() {
        BotPersonality::Farmer
    } else if roll < BotPersonality::Farmer.spawn_weight() + BotPersonality::Raider.spawn_weight() {
        BotPersonality::Raider
    } else {
        BotPersonality::EcoGuardian
    }
}

/// A bot's chosen action for this decision window.
#[derive(Debug, Clone, PartialEq)]
pub enum BotAction {
    Idle,
    MoveTo((f32, f32)),
    PlantSapling {
        tile_x: u16,
        tile_y: u16,
    },
    BuildStructure {
        slot: HotbarSlot,
        tile_x: u16,
        tile_y: u16,
    },
    ChopTree {
        target_entity: u64,
    },
    AttackMelee {
        target_entity: u64,
    },
    BuyPip(TechBranch),
    Evolve(SproutClass),
    Retreat,
}

/// Selects which hotbar structure a bot wants to place next given its
/// personality, resources, and existing structures.
pub fn choose_structure(
    personality: BotPersonality,
    wood: u16,
    biomass: u16,
    stations: u8,
    turrets: u8,
    solar: u8,
    walls: u8,
) -> Option<HotbarSlot> {
    let station_cost = (POLICE_STATION_HP, 50u16);
    let _ = station_cost;
    match personality {
        BotPersonality::Farmer => {
            // 2 police stations, a solar ring, walls, then turrets.
            if stations < 2 && wood >= 50 {
                Some(HotbarSlot::Slot2PoliceStation)
            } else if solar < 1 && wood >= 25 && biomass >= 10 {
                Some(HotbarSlot::Slot3SolarPanel)
            } else if walls < 8 && wood >= 12 && biomass >= 4 {
                Some(HotbarSlot::Slot4Wall)
            } else if turrets < 2 && wood >= 70 && biomass >= 30 {
                Some(HotbarSlot::Slot5Turret)
            } else if solar < 2 && wood >= 25 && biomass >= 10 {
                Some(HotbarSlot::Slot3SolarPanel)
            } else {
                None
            }
        }
        BotPersonality::Raider => {
            if turrets < 2 && wood >= 70 && biomass >= 30 {
                Some(HotbarSlot::Slot5Turret)
            } else if stations < 1 && wood >= 50 {
                Some(HotbarSlot::Slot2PoliceStation)
            } else if solar < 1 && wood >= 25 && biomass >= 10 {
                Some(HotbarSlot::Slot3SolarPanel)
            } else {
                None
            }
        }
        BotPersonality::EcoGuardian => {
            if stations < 3 && wood >= 50 {
                Some(HotbarSlot::Slot2PoliceStation)
            } else if solar < 2 && wood >= 25 && biomass >= 10 {
                Some(HotbarSlot::Slot3SolarPanel)
            } else if turrets < 2 && wood >= 70 && biomass >= 30 {
                Some(HotbarSlot::Slot5Turret)
            } else if walls < 6 && wood >= 12 && biomass >= 4 {
                Some(HotbarSlot::Slot4Wall)
            } else {
                None
            }
        }
    }
}

/// Evolution choice per personality (lineage-appropriate).
pub fn choose_evolution(personality: BotPersonality, level: u8) -> Option<SproutClass> {
    match personality {
        BotPersonality::Farmer => match level {
            5 => Some(SproutClass::Warden),
            10 => Some(SproutClass::GroveWarden),
            15 => Some(SproutClass::GaiaTitan),
            _ => None,
        },
        BotPersonality::Raider => match level {
            5 => Some(SproutClass::Raider),
            10 => Some(SproutClass::Stalker),
            15 => Some(SproutClass::ApexStalker),
            _ => None,
        },
        BotPersonality::EcoGuardian => match level {
            5 => Some(SproutClass::BioEngineer),
            10 => Some(SproutClass::BioArchitect),
            15 => Some(SproutClass::EcoMogul),
            _ => None,
        },
    }
}

/// Whether a bot should retreat (Raider `<30%` HP, everyone `<15%`).
pub fn should_retreat(hp: u16, max_hp: u16, personality: BotPersonality) -> bool {
    if max_hp == 0 {
        return false;
    }
    let fraction = hp as f32 / max_hp as f32;
    let threshold = match personality {
        BotPersonality::Raider => BOT_RETREAT_HP_FRACTION,
        _ => 0.15,
    };
    fraction < threshold
}

/// Preferred pip branch index for this tick (rotates through preferences).
pub fn preferred_branch(
    preferences: &[TechBranch; 3],
    unlocked: [u8; 3],
    index: usize,
) -> Option<TechBranch> {
    for i in 0..3 {
        let branch = preferences[(index + i) % 3];
        let unlocked_count = match branch {
            TechBranch::Grove => unlocked[0],
            TechBranch::Law => unlocked[1],
            TechBranch::Tech => unlocked[2],
        };
        if unlocked_count < 3 {
            return Some(branch);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personality_mix_is_deterministic() {
        let mut rng = Rng::new(42);
        // A large sample should include all three personalities.
        let mut counts = [0usize; 3];
        for _ in 0..1_000 {
            match roll_personality(&mut rng) {
                BotPersonality::Farmer => counts[0] += 1,
                BotPersonality::Raider => counts[1] += 1,
                BotPersonality::EcoGuardian => counts[2] += 1,
            }
        }
        assert!(counts[0] > 300, "{counts:?}");
        assert!(counts[1] > 250, "{counts:?}");
        assert!(counts[2] > 150, "{counts:?}");
    }

    #[test]
    fn evolution_choices_follow_lineage() {
        assert_eq!(
            choose_evolution(BotPersonality::Raider, 5),
            Some(SproutClass::Raider)
        );
        assert_eq!(choose_evolution(BotPersonality::Farmer, 12), None);
        assert_eq!(
            choose_evolution(BotPersonality::EcoGuardian, 10),
            Some(SproutClass::BioArchitect)
        );
    }

    #[test]
    fn retreat_thresholds() {
        assert!(should_retreat(25, 125, BotPersonality::Raider));
        assert!(!should_retreat(50, 125, BotPersonality::Raider));
        assert!(should_retreat(10, 100, BotPersonality::Farmer));
        assert!(!should_retreat(20, 100, BotPersonality::Farmer));
    }

    #[test]
    fn structure_choices_respect_resources() {
        // Farmer with no wood can't build.
        assert_eq!(
            choose_structure(BotPersonality::Farmer, 5, 0, 0, 0, 0, 0),
            None
        );
        // Farmer with 50 wood builds the first station.
        assert_eq!(
            choose_structure(BotPersonality::Farmer, 50, 50, 0, 0, 0, 0),
            Some(HotbarSlot::Slot2PoliceStation)
        );
        // EcoGuardian wants stations first too.
        assert_eq!(
            choose_structure(BotPersonality::EcoGuardian, 50, 50, 0, 0, 0, 0),
            Some(HotbarSlot::Slot2PoliceStation)
        );
    }

    #[test]
    fn preferred_branch_skips_maxed() {
        let prefs = [TechBranch::Grove, TechBranch::Law, TechBranch::Tech];
        // Grove maxed -> Law is preferred.
        assert_eq!(
            preferred_branch(&prefs, [3, 1, 2], 0),
            Some(TechBranch::Law)
        );
        // All maxed -> None.
        assert_eq!(preferred_branch(&prefs, [3, 3, 3], 0), None);
    }
}
