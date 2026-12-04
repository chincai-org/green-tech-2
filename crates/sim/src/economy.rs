//! Economy: resource accounting, the XP/level curve, 3×3 tech pips, and
//! hotbar structure cost/placement rules (`DESIGN.md` §2 & §3).

use green_tech_protocol::{EntityKind, HotbarSlot, SproutClass, TechBranch, TreeStage};

use crate::config::*;
use crate::entities::Player;

/// Result of a cost check: `Ok(cost)` or `Err(missing resource message)`.
pub type CostCheck = Result<(u16, u16), &'static str>;

/// Validates hotbar placement cost for a player (Bio line gets `-20%`).
pub fn check_build_cost(player: &Player, slot: HotbarSlot) -> CostCheck {
    let (wood, biomass) = build_cost(slot, player.sprout_class);
    if player.wood < wood {
        return Err("insufficient_wood");
    }
    if player.biomass < biomass {
        return Err("insufficient_biomass");
    }
    Ok((wood, biomass))
}

/// Deducts resources after a successful validation.
pub fn spend(player: &mut Player, wood: u16, biomass: u16) {
    player.wood = player.wood.saturating_sub(wood).min(WOOD_CAP);
    player.biomass = player.biomass.saturating_sub(biomass).min(BIOMASS_CAP);
}

/// Grants wood/biomass (with caps) — no-op when `None`.
pub fn grant(player: &mut Player, wood: u16, biomass: u16) {
    player.wood = (player.wood + wood).min(WOOD_CAP);
    player.biomass = (player.biomass + biomass).min(BIOMASS_CAP);
}

/// Grants XP, resolving level-ups. Returns the list of newly-crossed levels
/// (in order) so the caller can raise evolution gates.
pub fn grant_xp(player: &mut Player, amount: u32) -> Vec<u8> {
    use green_tech_protocol::{level_for_xp, EVOLUTION_LEVELS};

    let mut new_levels = Vec::new();
    let old_level = player.level;
    player.xp = player.xp.saturating_add(amount);
    let new_level = level_for_xp(player.xp);
    for level in (old_level + 1)..=new_level {
        player.level = level;
        new_levels.push(level);
        if EVOLUTION_LEVELS.contains(&level) && !new_levels.is_empty() {
            // Evolution gate opens; prompt recorded by the caller.
        }
    }
    new_levels
}

/// Carbon Credit cost of the next pip in a branch (`DESIGN.md` §3.2:
/// 40 / 80 / 140); `None` when the branch is maxed.
pub fn next_pip_cost(player: &Player, branch: TechBranch) -> Option<u32> {
    let unlocked = match branch {
        TechBranch::Grove => player.unlocked_pips.grove,
        TechBranch::Law => player.unlocked_pips.law,
        TechBranch::Tech => player.unlocked_pips.tech,
    };
    if unlocked >= 3 {
        None
    } else {
        TechBranch::pip_cost(unlocked + 1)
    }
}

/// Attempts to buy the next pip in `branch` with the player's credits.
/// Returns `Some(pip_number)` on success.
pub fn buy_pip(player: &mut Player, branch: TechBranch) -> Option<u8> {
    let cost = next_pip_cost(player, branch)?;
    if player.credits < cost as f32 {
        return None;
    }
    player.credits -= cost as f32;
    let unlocked = match branch {
        TechBranch::Grove => &mut player.unlocked_pips.grove,
        TechBranch::Law => &mut player.unlocked_pips.law,
        TechBranch::Tech => &mut player.unlocked_pips.tech,
    };
    *unlocked += 1;
    Some(*unlocked)
}

/// Harvest yield for chopping a tree, including class harvest bonuses and
/// Gaia Bloom `+50%` (`DESIGN.md` §2.3 / §2.5).
pub fn harvest_yield(player: &Player, stage: TreeStage, gaia_bloom: bool) -> (u16, u16) {
    let (wood, biomass) = stage.chop_yield();
    let mut factor = 1.0;
    if matches!(
        player.sprout_class,
        SproutClass::Warden | SproutClass::GroveWarden | SproutClass::GaiaTitan
    ) {
        // Guardian lineage harvest bonus (`DESIGN.md` §4: Warden `+20%`).
        factor += WARDEN_HARVEST_BONUS;
    }
    if player.unlocked_pips.grove >= 1 {
        // GROVE pip 1 chop yield `+25%` (`DESIGN.md` §3.2).
        factor += 0.25;
    }
    if gaia_bloom {
        factor += GAIA_HARVEST_BONUS;
    }
    (
        (wood as f32 * factor).round() as u16,
        (biomass as f32 * factor).round() as u16,
    )
}

/// Structure kind produced by placing `slot` given the owner's pips/class
/// (`DESIGN.md` §3.1 / §3.2 upgrade tiers).
pub fn structure_kind_for(player: &Player, slot: HotbarSlot) -> EntityKind {
    match slot {
        HotbarSlot::Slot2PoliceStation => {
            if player.unlocked_pips.law >= 3 {
                EntityKind::EcoRangerOutpost
            } else if player.unlocked_pips.law >= 2 {
                EntityKind::SwatBarracks
            } else {
                EntityKind::PoliceStation
            }
        }
        HotbarSlot::Slot4Wall => {
            if player.unlocked_pips.tech >= 2 {
                EntityKind::PoisonThornWall
            } else {
                EntityKind::VineWall
            }
        }
        HotbarSlot::Slot5Turret => {
            if player.unlocked_pips.tech >= 3 {
                EntityKind::SeedMortar
            } else {
                EntityKind::EcoTurret
            }
        }
        HotbarSlot::Slot3SolarPanel => EntityKind::SolarPanel,
        HotbarSlot::Slot1Sapling => EntityKind::Tree,
    }
}

/// Structure HP for a placed building.
pub fn structure_hp(kind: EntityKind, _player: &Player) -> u16 {
    match kind {
        EntityKind::PoliceStation => POLICE_STATION_HP,
        EntityKind::SwatBarracks => SWAT_BARRACKS_HP,
        EntityKind::EcoRangerOutpost => ECO_RANGER_OUTPOST_HP,
        EntityKind::SolarPanel => SOLAR_PANEL_HP,
        EntityKind::VineWall => VINE_WALL_HP,
        EntityKind::PoisonThornWall => POISON_WALL_HP,
        EntityKind::EcoTurret => ECO_TURRET_HP,
        // Mortars share the Eco-Turret chassis HP.
        EntityKind::SeedMortar => ECO_TURRET_HP,
        _ => 100,
    }
}

/// Resolves the Tree stage a Mature Tree upgrades into via Slot 1 given the
/// owner's GROVE pips: pip 2+ -> Ancient World Tree, pip 3 -> Golden Eco-Shrine.
/// Returns `None` when no upgrade is available.
pub fn tree_upgrade_target(player: &Player, current: TreeStage) -> Option<TreeStage> {
    if current != TreeStage::Mature {
        return None;
    }
    if player.unlocked_pips.grove >= 3 {
        Some(TreeStage::GoldenEcoShrine)
    } else if player.unlocked_pips.grove >= 2 {
        Some(TreeStage::AncientWorldTree)
    } else {
        None
    }
}

/// Validates an evolution request: right tier, right level, valid lineage
/// (`green_tech_protocol::SproutClass::is_valid_evolution`).
pub fn validate_evolution(player: &Player, target: SproutClass) -> Result<(), &'static str> {
    if !green_tech_protocol::SproutClass::is_valid_evolution(player.sprout_class, target) {
        return Err("invalid_evolution_lineage");
    }
    if player.level < target.min_level() {
        return Err("level_too_low");
    }
    Ok(())
}

/// Eco score for the leaderboard: XP + credits + kills + trees planted.
pub fn eco_score(player: &Player) -> u32 {
    player.xp + player.credits as u32 + player.kills * 100 + player.eco_score
}

#[cfg(test)]
mod tests {
    use super::*;
    use green_tech_protocol::UnlockedPipsDto;

    fn player() -> Player {
        Player {
            player_id: 1,
            display_name: "Test".into(),
            entity_id: Some(1),
            wood: 100,
            biomass: 50,
            credits: 0.0,
            energy: 100.0,
            xp: 0,
            level: 1,
            sprout_class: SproutClass::Sproutling,
            unlocked_pips: UnlockedPipsDto::default(),
            cosmetics: Default::default(),
            supporter_badge: false,
            is_bot: false,
            personality: None,
            kills: 0,
            deaths: 0,
            kill_streak: 0,
            eco_score: 0,
            peak_xp: 0,
            peak_eco_score: 0,
            pending_evolution: None,
            last_input: crate::entities::PlayerInputCmd {
                player_id: 1,
                seq: 0,
                move_x: 0.0,
                move_y: 0.0,
                sprint: false,
                aim_angle: 0.0,
            },
            input_seq: 0,
            viewport: (1920.0, 1080.0),
            combo: crate::chains::ComboChainState::new(),
            heat: crate::chains::PlayerHeat::new(),
            needle: crate::relics::NeedleState::default(),
            blessings: 0,
            echo_ready: 0,
            discovered_shrines: 0,
            resonance_announced: false,
            pilgrim_boon_until: None,
            current_biome: 0,
            cryptid_seen: 0,
            combo_seen: 0,
            fever_seen: 0,
            biomes_visited: 0,
            silent_grove_ticks: 0,
            earned_talismans: 0,
            almanac_mask: 0,
            idle_secs: 0.0,
            rite_records: Vec::new(),
            tier2_bowls_claimed: 0,
            capstone_claimed: 0,
        }
    }

    #[test]
    fn pip_costs_are_40_80_140() {
        let mut p = player();
        assert_eq!(next_pip_cost(&p, TechBranch::Grove), Some(40));
        p.unlocked_pips.grove = 1;
        assert_eq!(next_pip_cost(&p, TechBranch::Grove), Some(80));
        p.unlocked_pips.grove = 2;
        assert_eq!(next_pip_cost(&p, TechBranch::Grove), Some(140));
        p.unlocked_pips.grove = 3;
        assert_eq!(next_pip_cost(&p, TechBranch::Grove), None);
    }

    #[test]
    fn buy_pip_charges_credits() {
        let mut p = player();
        p.credits = 80.0;
        assert_eq!(buy_pip(&mut p, TechBranch::Law), Some(1));
        assert_eq!(p.unlocked_pips.law, 1);
        assert!((p.credits - 40.0).abs() < 1e-6, "leftover: {}", p.credits);
        // 40 left, pip 2 costs 80: refused.
        assert_eq!(buy_pip(&mut p, TechBranch::Law), None);
        assert_eq!(p.unlocked_pips.law, 1);
    }

    #[test]
    fn xp_curve_reaches_level_gates() {
        let mut p = player();
        let levels = grant_xp(&mut p, green_tech_protocol::xp_for_level(5).unwrap());
        assert_eq!(p.level, 5);
        assert_eq!(levels, vec![2, 3, 4, 5]);
    }

    #[test]
    fn bio_engineer_gets_discount() {
        let mut p = player();
        p.sprout_class = SproutClass::BioEngineer;
        // Turret 70 wood / 30 biomass -> 56 / 24.
        let (w, b) = build_cost(HotbarSlot::Slot5Turret, p.sprout_class);
        assert_eq!((w, b), (56, 24));
    }

    #[test]
    fn structure_kinds_follow_pips() {
        let mut p = player();
        assert_eq!(
            structure_kind_for(&p, HotbarSlot::Slot2PoliceStation),
            EntityKind::PoliceStation
        );
        p.unlocked_pips.law = 2;
        assert_eq!(
            structure_kind_for(&p, HotbarSlot::Slot2PoliceStation),
            EntityKind::SwatBarracks
        );
        p.unlocked_pips.law = 3;
        assert_eq!(
            structure_kind_for(&p, HotbarSlot::Slot2PoliceStation),
            EntityKind::EcoRangerOutpost
        );
        p.unlocked_pips.tech = 2;
        assert_eq!(
            structure_kind_for(&p, HotbarSlot::Slot4Wall),
            EntityKind::PoisonThornWall
        );
        p.unlocked_pips.tech = 3;
        assert_eq!(
            structure_kind_for(&p, HotbarSlot::Slot5Turret),
            EntityKind::SeedMortar
        );
    }

    #[test]
    fn tree_upgrade_requires_grove_pips() {
        let mut p = player();
        assert_eq!(tree_upgrade_target(&p, TreeStage::Mature), None);
        p.unlocked_pips.grove = 2;
        assert_eq!(
            tree_upgrade_target(&p, TreeStage::Mature),
            Some(TreeStage::AncientWorldTree)
        );
        p.unlocked_pips.grove = 3;
        assert_eq!(
            tree_upgrade_target(&p, TreeStage::Mature),
            Some(TreeStage::GoldenEcoShrine)
        );
        // Only Mature trees upgrade.
        p.unlocked_pips.grove = 3;
        assert_eq!(tree_upgrade_target(&p, TreeStage::Young), None);
    }

    #[test]
    fn validate_evolution_lineage() {
        let mut p = player();
        p.level = 5;
        assert!(validate_evolution(&p, SproutClass::Raider).is_ok());
        assert!(validate_evolution(&p, SproutClass::GaiaTitan).is_err());
        p.sprout_class = SproutClass::Raider;
        p.level = 10;
        assert!(validate_evolution(&p, SproutClass::Stalker).is_ok());
        assert!(validate_evolution(&p, SproutClass::GroveWarden).is_err());
    }
}
