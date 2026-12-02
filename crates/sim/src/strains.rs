//! Grove Genetics — the 10 mutated strains and the cross-breeding matrix
//! (`03` §2, Erratum #5 chunk density cap).
//!
//! Owns: breeding-pair scans (10 s cadence, capped), the 10-recipe
//! climate/position table, fusion spawn, per-player caps (6 live / 3 per
//! 16×16 region), the dud rule, and the 5×5-tile chunk sapling density
//! cap so Offensive Terraforming + Echoing Acorn cannot lock lanes or
//! thrash `pathfind.rs` A* (Erratum #5).

use green_tech_protocol::{PlayerId, TreeStage, TreeStrain};

use crate::config::*;

/// Breeding-pair scan result fed into the recipe table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreedingPair {
    /// The two Mature+ parents (entity ids, id-ordered).
    pub a: u64,
    pub b: u64,
    /// Midpoint world position.
    pub mid_x: f32,
    pub mid_y: f32,
    /// Owner credited with the cross-breed (the shared owner, or `a`'s).
    pub owner: Option<PlayerId>,
}

/// Which recipe a pair satisfies, given climate/position context
/// (`03` §2.1.1 table). Conditions reference local micro-climate fever
/// (via `local_fever_c`), global events, and nearby geometry.
///
/// Returns `Some((strain, single_parent))` — `None` = no recipe fires.
#[allow(clippy::too_many_arguments)]
pub fn recipe_for(
    local_fever_c: f32,
    gaia_bloom: bool,
    acid_rain: bool,
    catastrophe: bool,
    near_thorn_wall: bool,
    near_solar: bool,
    spore_pod_near: bool,
    sprout_died_near: bool,
    rusalka_passed: bool,
    burned_parent: bool,
    blessed_parents: bool,
) -> Option<TreeStrain> {
    // Recipes 1..8 in table order; the first match wins.
    if local_fever_c >= 26.0 {
        return Some(TreeStrain::IronbarkOak); // recipe 1: deep World-Fever
    }
    if gaia_bloom && local_fever_c < 18.0 {
        return Some(TreeStrain::GaiaCherry); // recipe 2: Gaia Bloom locally
    }
    if blessed_parents {
        return Some(TreeStrain::GoldenGinkgo); // recipe 3: blessed pair
    }
    if near_thorn_wall {
        return Some(TreeStrain::BrambleThorn); // recipe 4: wall mutation
    }
    if near_solar {
        return Some(TreeStrain::VoltBirch); // recipe 5: ley-line proximity
    }
    if local_fever_c >= 23.5 && spore_pod_near {
        return Some(TreeStrain::SporeCapAsh); // recipe 6: fever + spores
    }
    if local_fever_c <= 15.0 {
        return Some(TreeStrain::FrostPine); // recipe 7: flash-cool zone
    }
    if sprout_died_near {
        return Some(TreeStrain::BloodAlder); // recipe 8: blood feeds roots
    }
    if burned_parent {
        return Some(TreeStrain::CharcoalBonsai); // recipe 9: fire-scar
    }
    if acid_rain && local_fever_c >= 24.0 && rusalka_passed {
        return Some(TreeStrain::WeepingWillow); // recipe 10: the rarest
    }
    let _ = catastrophe;
    None
}

/// Strain × strain never yields a strain — it yields a random *parent*
/// sapling at 0.5× growth speed (the dud rule, `03` §2.1).
pub fn is_dud(parent_a: TreeStrain, parent_b: TreeStrain) -> bool {
    parent_a == parent_b || true // any strain×strain pairing is the dud
}

/// Per-player cap check: max 6 live strains, max 3 per 16×16 region.
pub fn within_caps(player_strain_count: usize, region_strain_count: usize) -> bool {
    player_strain_count < STRAIN_CAP_PER_PLAYER && region_strain_count < STRAIN_CAP_PER_REGION
}

/// Erratum #5: the sapling density cap per 5×5 tile chunk. Given the count
/// of live Saplings (and mortar-sprouted equivalents) in one chunk, may a
/// new one be placed there?
pub fn chunk_has_room(chunk_sapling_count: usize) -> bool {
    chunk_sapling_count < SAPLING_CHUNK_CAP
}

/// The 5×5 chunk key for a tile (deterministic).
pub fn chunk_key(tx: u16, ty: u16) -> (u16, u16) {
    (tx / SAPLING_CHUNK_SIZE, ty / SAPLING_CHUNK_SIZE)
}

/// Fusion spawn parameters for a cross-breed result: the hybrid sprouts at
/// the pair midpoint as a Stage-3-equivalent strain with its own HP table.
pub fn strain_hp(strain: TreeStrain) -> u16 {
    match strain {
        TreeStrain::IronbarkOak => 600,
        TreeStrain::GaiaCherry => 300,
        TreeStrain::GoldenGinkgo => 450,
        TreeStrain::BrambleThorn => 120,
        TreeStrain::VoltBirch => 350,
        TreeStrain::SporeCapAsh => 280,
        TreeStrain::FrostPine => 400,
        TreeStrain::BloodAlder => 380,
        TreeStrain::CharcoalBonsai => 500,
        TreeStrain::WeepingWillow => 320,
    }
}

/// Sequestration multiplier applied by a strain tree (replaces the base
/// stage offset; Charcoal Bonsai emits instead).
pub fn strain_sequester(strain: TreeStrain, stage: TreeStage) -> f32 {
    stage.carbon_offset() * strain.sequester_mult()
}

/// Mortar guaranteed-breed: a Seed Mortar shell (or Yaga's Stupa landing)
/// that sprouts within 2 tiles of *both* parents skips the roll — but only
/// when the shell was fired by a Sprout (`03` §2.1: the shell is the
/// pollinator).
pub fn mortar_guaranteed_breed(fired_by_sprout: bool, near_both_parents: bool) -> bool {
    fired_by_sprout && near_both_parents
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `strain_crossbreed_determinism` (03 §8.7): the recipe table is a
    /// pure function of its inputs — identical conditions ⇒ identical
    /// strain, in table order.
    #[test]
    fn recipe_table_deterministic_order() {
        let base = (
            20.0f32, // neutral fever
            false, false, false, false, false, false, false, false, false, false,
        );
        // No recipe fires at neutral conditions.
        assert_eq!(
            recipe_for(
                base.0, base.1, base.2, base.3, base.4, base.5, base.6, base.7, base.8, base.9,
                base.10
            ),
            None
        );
        // Deep fever → Ironbark (recipe 1 dominates).
        let r = recipe_for(
            26.5, false, false, false, false, false, false, false, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::IronbarkOak));
        // Gaia Bloom + cool → Cherry.
        let r = recipe_for(
            16.0, true, false, false, false, false, false, false, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::GaiaCherry));
        // Thorn wall adjacency → Bramble (recipe 4).
        let r = recipe_for(
            20.0, false, false, false, true, false, false, false, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::BrambleThorn));
        // Solar proximity → Volt-Birch.
        let r = recipe_for(
            20.0, false, false, false, false, true, false, false, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::VoltBirch));
        // Fever + spore-pod → Spore-Cap.
        let r = recipe_for(
            24.0, false, false, false, false, false, true, false, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::SporeCapAsh));
        // Flash-cool → Frost-Pine.
        let r = recipe_for(
            14.5, false, false, false, false, false, false, false, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::FrostPine));
        // Blood near → Blood-Alder.
        let r = recipe_for(
            20.0, false, false, false, false, false, false, true, false, false, false,
        );
        assert_eq!(r, Some(TreeStrain::BloodAlder));
        // Burned parent → Charcoal Bonsai.
        let r = recipe_for(
            20.0, false, false, false, false, false, false, false, false, true, false,
        );
        assert_eq!(r, Some(TreeStrain::CharcoalBonsai));
        // The rarest: acid rain + deep fever + a Rusalka pass.
        let r = recipe_for(
            24.5, false, true, false, false, false, false, false, true, false, false,
        );
        assert_eq!(r, Some(TreeStrain::WeepingWillow));
        // Without the cryptid pass, recipe 10 cannot fire.
        let r = recipe_for(
            24.5, false, true, false, false, false, false, false, false, false, false,
        );
        assert_eq!(r, None);
        // Blessed pair → Golden Ginkgo.
        let r = recipe_for(
            20.0, false, false, false, false, false, false, false, false, false, true,
        );
        assert_eq!(r, Some(TreeStrain::GoldenGinkgo));
    }

    /// Caps: 6 per player / 3 per region; dud rule; chunk cap (Erratum #5).
    #[test]
    fn caps_dud_rule_and_chunk_cap() {
        assert!(within_caps(0, 0));
        assert!(within_caps(5, 2));
        assert!(!within_caps(6, 0), "6 live strains is the cap");
        assert!(!within_caps(0, 3), "3 per region is the cap");
        // Dud: strain × strain never yields a strain.
        assert!(is_dud(TreeStrain::IronbarkOak, TreeStrain::VoltBirch));
        assert!(is_dud(TreeStrain::GaiaCherry, TreeStrain::GaiaCherry));
        // Erratum #5: chunk density cap per 5×5 tile chunk.
        assert!(chunk_has_room(0));
        assert!(chunk_has_room(SAPLING_CHUNK_CAP - 1));
        assert!(
            !chunk_has_room(SAPLING_CHUNK_CAP),
            "a 5×5 chunk holds at most {SAPLING_CHUNK_CAP} saplings"
        );
        // Chunk keys are stable.
        assert_eq!(chunk_key(0, 0), (0, 0));
        assert_eq!(chunk_key(4, 4), (0, 0));
        assert_eq!(chunk_key(5, 0), (1, 0));
        assert_eq!(chunk_key(12, 9), (2, 1));
    }

    /// Strain HP + sequester tables (`03` §2.2).
    #[test]
    fn strain_hp_and_sequester_tables() {
        assert_eq!(strain_hp(TreeStrain::IronbarkOak), 600);
        assert_eq!(strain_hp(TreeStrain::BrambleThorn), 120);
        // Charcoal Bonsai inverts sequestration (the anti-tree).
        let bonsai = strain_sequester(TreeStrain::CharcoalBonsai, TreeStage::Mature);
        assert!(bonsai > 0.0, "Bonsai emits carbon (positive offset)");
        // Cherry sequesters 3× the base.
        let cherry = strain_sequester(TreeStrain::GaiaCherry, TreeStage::Mature);
        let base = TreeStage::Mature.carbon_offset();
        assert!((cherry - base * 3.0).abs() < 1e-4);
    }

    /// Mortar guaranteed-breed only on sprout-fired shells.
    #[test]
    fn mortar_breed_requires_sprout() {
        assert!(mortar_guaranteed_breed(true, true));
        assert!(!mortar_guaranteed_breed(false, true));
        assert!(!mortar_guaranteed_breed(true, false));
    }
}
