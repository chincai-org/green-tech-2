//! Almanac Blessings — the 60-bit `almanac_mask` entry→bit map and the
//! Blessing Band (`docs/design/08` §1.1 / §1.5 / §2).
//!
//! Every one of the 60 Almanac entries, once discovered, grants a small
//! permanent **Blessing**: a bounded mini-buff echoing the entry's
//! signature mechanic. Mini-buffs are **additive within a stat family**,
//! then hard-clamped at the family caps below the weakest Charm
//! (`SPEED_BONUS_CAP`-style boundedness, 08 §0 A3). Blessing math is a
//! pure function of the mask — zero RNG, zero I/O (A4). Bots always run
//! `almanac_mask = 0`, so golden determinism and the headless bot arena
//! stay byte-identical.

/// Bits 0..=59 — the book. Bits 60..63 are reserved zero (stripped on the
/// join-time load, 08 §0 A5). `entry_bit` is the sim-side mirror of the
/// server's `ALMANAC_ENTRY_BITS` table (same `entry_id` → bit contract).
pub fn entry_bit(entry_id: &str) -> Option<u8> {
    let (prefix, num) = entry_id.split_once('_')?;
    let n: u32 = num.parse().ok()?;
    let base: u8 = match prefix {
        "relic" if (1..=16).contains(&n) => 0,
        "strain" if (1..=10).contains(&n) => 16,
        "cryptid" if (1..=12).contains(&n) => 26,
        "fever" if (1..=6).contains(&n) => 38,
        "hybrid" if (1..=6).contains(&n) => 44,
        "combo" if (1..=10).contains(&n) => 50,
        _ => return None,
    };
    Some(base + (n as u8 - 1))
}

/// The Blessing Band aggregate caps (08 §1.5 — the hard law). Sums are
/// clamped once, per family, before any combat math sees them.
pub mod caps {
    /// Move speed (any condition).
    pub const MOVE: f32 = 0.08;
    /// Damage vs the Lumberjack faction (incl. boss variants).
    pub const LUMBERJACK_DMG: f32 = 0.10;
    /// Damage vs Wet enemies.
    pub const WET_DMG: f32 = 0.06;
    /// Status duration from your own sources (Wet/Poison/slow/root out).
    pub const STATUS_OUT: f32 = 0.12;
    /// Status duration on you (total reduction floor, a negative family).
    pub const STATUS_IN_REDUCTION: f32 = 0.20;
    /// XP gain.
    pub const XP: f32 = 0.06;
    /// Harvest yields (wood/biomass, any condition).
    pub const HARVEST: f32 = 0.08;
    /// Economy (credits, shrine rate, lucky rolls).
    pub const ECONOMY: f32 = 0.06;
    /// Ability/chop cooldowns (reduction — stored negative, clamped by
    /// magnitude).
    pub const COOLDOWN: f32 = 0.06;
    /// Structure max HP.
    pub const STRUCT_HP: f32 = 0.06;
    /// Structure regen (HP/s).
    pub const STRUCT_REGEN: f32 = 1.0;
    /// Energy regen.
    pub const ENERGY_REGEN: f32 = 0.10;
    /// Parry window extension in ticks (hard, non-percentage; max +1).
    pub const PARRY_EXTRA_TICKS: u32 = 1;
}

/// Per-family clamped Blessing totals for one `almanac_mask` (08 §1.5
/// implementation contract). All fields are *unconditional totals* or
/// *conditional flags* consumed at the existing sites; conditional bonus
/// magnitudes carry their own entry's number, gated by the mask bit.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AlmanacBonuses {
    // -- Move speed family (cap +8.0%) ----------------------------------
    /// cryptid_06: +4% walk speed while no enemy is within 12 tiles.
    pub cryptid06_lone_walk_speed: f32,
    /// hybrid_03: +3% sprint speed (unconditional within the family).
    pub hybrid03_sprint_speed: f32,
    /// fever_06: +6% move speed while the Catastrophe klaxon is live.
    pub fever06_catastrophe_speed: f32,
    /// combo_08: +4% move speed while carrying a Golden Egg.
    pub combo08_goose_run_speed: f32,
    /// Clamped worst-case co-active move-speed family total (cap +8.0%).
    /// Sites apply their active conditionals and clamp against
    /// [`caps::MOVE`] — the single clamp site (08 §0 A3).
    pub move_family_total: f32,

    // -- Damage vs Lumberjack faction (cap +10.0%) ----------------------
    /// hybrid_02: +3% melee vs the Lumberjack faction.
    pub hybrid02_lumberjack_melee: f32,
    /// cryptid_04: +5% damage vs boss-tier enemies.
    pub cryptid04_boss_dmg: f32,
    /// strain_09: +4% damage vs Pyro-Sawyers.
    pub strain09_pyro_dmg: f32,
    /// fever_05: +8% damage vs the Mega-Lumberjack while the Alert is live.
    pub fever05_mega_alert_dmg: f32,
    /// Clamped worst-case co-active Lumberjack-faction damage total
    /// (cap +10.0%).
    pub lumberjack_dmg_family: f32,
    /// relic_11: +5% damage vs Wet enemies (separate wet family, cap 6%).
    pub relic11_wet_dmg: f32,
    /// relic_08: +4% chop damage vs enemy structures (harvest-adjacent
    /// structure axis, not the faction axis; capped with harvest).
    pub relic08_structure_chop_dmg: f32,

    // -- Status duration from your sources (cap +12.0%) ------------------
    /// relic_07: Wet/Poison stack duration from your sources +5%.
    pub relic07_status_out: f32,
    /// strain_06: Poison stack duration from your sources +3%.
    pub strain06_poison_out: f32,
    /// combo_06: Wet stack duration from your sources +4%.
    pub combo06_wet_out: f32,
    /// Clamped total status-duration-out multiplier sum (0..=0.12).
    pub status_out_mult: f32,

    // -- Status duration on you (reductions, floor −20.0%) ---------------
    /// relic_15: snare/root duration on you −10%.
    pub relic15_root_reduction: f32,
    /// cryptid_11: Sorrow on you −15% duration.
    pub cryptid11_sorrow_reduction: f32,
    /// cryptid_12: Marsh tile slow on you −15%.
    pub cryptid12_marsh_reduction: f32,
    /// cryptid_03: Wet-stack gain 10% slower (reduction).
    pub cryptid03_wet_gain_reduction: f32,
    /// Clamped total status-on-you reduction (0..=0.20).
    pub status_in_reduction: f32,

    // -- XP (cap +6.0%) ---------------------------------------------------
    /// combo_09: +2% XP gain (unconditional).
    pub combo09_xp_mult: f32,
    /// strain_08: +3 XP per tree harvest (flat).
    pub strain08_flat_tree_xp: u32,

    // -- Harvest (cap +8.0%) ---------------------------------------------
    /// fever_01: +5% harvest yield during Gaia Bloom.
    pub fever01_gaia_harvest: f32,
    /// strain_02: +5% healing received during Gaia Bloom (harvest family
    /// health echo; tracked separately to keep the harvest cap exact).
    pub strain02_gaia_healing: f32,
    /// cryptid_07: OvergrowthPatch biomass harvest +4%.
    pub cryptid07_overgrowth_harvest: f32,
    /// Clamped worst-case co-active harvest family total (cap +8.0%:
    /// fever_01 +5, strain_02 +5, cryptid_07 +4 → clamped 8).
    pub harvest_family: f32,

    // -- Economy (cap +6.0%) ----------------------------------------------
    /// relic_05: credit gain +2%.
    pub relic05_credit_mult: f32,
    /// relic_03: Lucky Stump jackpot chance +2%.
    pub relic03_jackpot_chance: f32,
    /// strain_03: shrine credit rate +2%.
    pub relic03_economy: f32,
    /// relic_13: mortar sapling-sprout chance +3%.
    pub relic13_mortar_sprout_chance: f32,
    /// relic_16: Blessed Sapling chance +1%.
    pub relic16_blessed_sapling_chance: f32,
    /// Clamped economy multiplier sum (0..=0.06).
    pub economy_mult: f32,

    // -- Cooldowns (reduction cap 6.0%) -----------------------------------
    /// relic_04: ability cooldowns −2%.
    pub relic04_ability_cooldown_reduction: f32,
    /// relic_06: chop cooldown −3%.
    pub relic06_chop_cooldown_reduction: f32,
    /// Clamped cooldown-reduction sum (0..=0.06).
    pub cooldown_reduction: f32,

    // -- Structures --------------------------------------------------------
    /// strain_01: your structures +3% max HP.
    pub strain01_struct_hp_mult: f32,
    /// strain_04: your Poison Thorn Walls +4% HP.
    pub strain04_thorn_wall_hp_mult: f32,
    /// relic_14: your structures regen +0.2 HP/s (cap +1.0 HP/s).
    pub relic14_struct_regen_per_sec: f32,
    /// Clamped structure max-HP sum (0..=0.06).
    pub struct_hp_mult: f32,
    /// strain_10: fire damage to your structures −4%.
    pub strain10_fire_damage_reduction: f32,
    /// fever_04: your structures take −4% damage during Acid Rain.
    pub fever04_acid_rain_struct_reduction: f32,

    // -- Energy regen (cap +10.0%) ----------------------------------------
    /// fever_02: +6% energy regen during Temperate (<20.5°C).
    pub fever02_temperate_energy_mult: f32,
    /// hybrid_01: +4% energy regen inside your own Ley-Line arcs.
    pub hybrid01_ley_energy_mult: f32,
    /// combo_10: energy regen +8% while standing still ≥1.5 s.
    pub combo10_stillness_energy_mult: f32,
    /// Clamped unconditional energy-regen sum (0..=0.10) — only
    /// unconditional entries (none) plus the max of the conditionals is
    /// applied per-site; the total below is the co-active clamp bound.
    pub energy_regen_max_conditional: f32,

    // -- Parry window ------------------------------------------------------
    /// hybrid_05: parry window +1 tick (5→6 base; hard, non-percentage).
    pub hybrid05_parry_extra_ticks: u32,

    // -- Respawn / frenzy / misc faint echoes -----------------------------
    /// relic_01: respawn delay −15% (floor 2.0 s).
    pub relic01_respawn_mult: f32,
    /// relic_02: Frenzy drop chance +2%.
    pub relic02_frenzy_drop_chance: f32,
    /// cryptid_01: Frenzy duration +2 s (300 → 360 ticks).
    pub cryptid01_frenzy_extra_secs: f32,
    /// strain_07: slows you apply +4% strength.
    pub strain07_slow_strength: f32,
    /// combo_03: your Cryo-Net freeze/root duration +0.2 s.
    pub combo03_cryo_root_extra_secs: f32,
    /// combo_07: your Vine Snare root duration +0.15 s.
    pub combo07_snare_root_extra_secs: f32,
    /// combo_02: Gaia Surge flash-cool 0.3°C deeper (−6.0 → −6.3).
    pub combo02_gaia_surge_extra_cool: f32,
    /// combo_04: Domino fall damage +4%.
    pub combo04_domino_dmg_mult: f32,
    /// combo_01: Ley-Line fork damage +3%.
    pub combo01_ley_fork_dmg_mult: f32,
    /// combo_05: your noise −5% on the piper ledger.
    pub combo05_noise_mult: f32,
    /// relic_09: knockback impulses you emit +5% strength.
    pub relic09_knockback_mult: f32,
    /// relic_10: your mortar/thrown projectile range +5%.
    pub relic10_projectile_range_mult: f32,
    /// relic_12: projectile damage taken −3% while Wet.
    pub relic12_wet_projectile_reduction: f32,
    /// fever_03: ranged damage taken −4% during Smog Haze.
    pub fever03_smog_ranged_reduction: f32,
    /// strain_05: your turret projectile speed +3%.
    pub strain05_turret_projectile_speed_mult: f32,
    /// hybrid_06: your poison stacks decay 15% slower.
    pub hybrid06_poison_decay_mult: f32,
    /// hybrid_04: sapling placement range +0.5 tiles.
    pub hybrid04_sapling_range_tiles: f32,
}

/// Computes the Blessing Band totals for `mask` (pure; 08 §1.5). All
/// family sums are clamped at their exact caps so a 60/60 book never
/// exceeds the band.
pub fn compute_almanac_bonuses(mask: u64) -> AlmanacBonuses {
    let has = |bit: u8| mask & (1u64 << bit) != 0;

    // -- Move speed family (cap +8.0%) ------------------------------------
    let move_uncond: f32 = if has(46) { 0.03 } else { 0.0 }; // hybrid_03 sprint
    let cryptid06: f32 = if has(31) { 0.04 } else { 0.0 };
    let fever06: f32 = if has(43) { 0.06 } else { 0.0 };
    let combo08: f32 = if has(57) { 0.04 } else { 0.0 };
    // Co-active worst case (egg-carry + Catastrophe): clamp at the cap.
    let co_active_move = (cryptid06 + move_uncond + fever06 + combo08).min(caps::MOVE);

    // -- Damage vs Lumberjack faction (cap +10.0%) ------------------------
    let hybrid02: f32 = if has(45) { 0.03 } else { 0.0 };
    let cryptid04: f32 = if has(29) { 0.05 } else { 0.0 };
    let strain09: f32 = if has(24) { 0.04 } else { 0.0 };
    let fever05: f32 = if has(42) { 0.08 } else { 0.0 };
    let _lj_uncond = (hybrid02 + cryptid04 + strain09).min(caps::LUMBERJACK_DMG);

    let wet_dmg: f32 = if has(10) { 0.05 } else { 0.0 }; // relic_11 (cap 6%)
    let struct_chop: f32 = if has(7) { 0.04 } else { 0.0 }; // relic_08

    // -- Status out (cap +12.0%: 5+3+4 = 12, exactly at cap) ---------------
    let relic07: f32 = if has(6) { 0.05 } else { 0.0 };
    let strain06: f32 = if has(21) { 0.03 } else { 0.0 };
    let combo06: f32 = if has(55) { 0.04 } else { 0.0 };
    let status_out = (relic07 + strain06 + combo06).min(caps::STATUS_OUT);

    // -- Status on you (reductions; floor −20.0%) ---------------------------
    // relic_15 −10 + cryptid_11 −15 + cryptid_12 −15 (worst co-active
    // −40 → clamped −20). cryptid_03 (−10 wet gain) tracked separately.
    let relic15: f32 = if has(14) { 0.10 } else { 0.0 };
    let cryptid11: f32 = if has(36) { 0.15 } else { 0.0 };
    let cryptid12: f32 = if has(37) { 0.15 } else { 0.0 };
    let status_in = (relic15 + cryptid11 + cryptid12).min(caps::STATUS_IN_REDUCTION);

    // -- XP (cap +6.0%) ------------------------------------------------------
    let xp_mult: f32 = if has(58) { 0.02 } else { 0.0 }; // combo_09
    let flat_tree_xp = if has(23) { 3 } else { 0 }; // strain_08

    // -- Harvest (cap +8.0%) -------------------------------------------------
    let fever01: f32 = if has(38) { 0.05 } else { 0.0 };
    let cryptid07: f32 = if has(32) { 0.04 } else { 0.0 };
    let strain02: f32 = if has(17) { 0.05 } else { 0.0 };
    let harvest = (fever01 + strain02 + cryptid07).min(caps::HARVEST);

    // -- Economy (cap +6.0%) ---------------------------------------------------
    let relic05: f32 = if has(4) { 0.02 } else { 0.0 };
    let relic03: f32 = if has(2) { 0.02 } else { 0.0 };
    let strain03: f32 = if has(18) { 0.02 } else { 0.0 };
    let relic16: f32 = if has(15) { 0.01 } else { 0.0 };
    let relic13: f32 = if has(12) { 0.03 } else { 0.0 };
    let economy = (relic05 + relic03 + strain03 + relic16 + relic13).min(caps::ECONOMY);

    // -- Cooldowns (reduction cap 6.0%) -----------------------------------------
    let relic04: f32 = if has(3) { 0.02 } else { 0.0 };
    let relic06: f32 = if has(5) { 0.03 } else { 0.0 };
    let cooldown = (relic04 + relic06).min(caps::COOLDOWN);

    // -- Structures ---------------------------------------------------------------
    let strain01: f32 = if has(16) { 0.03 } else { 0.0 };
    let strain04: f32 = if has(19) { 0.04 } else { 0.0 };
    let struct_hp = (strain01 + strain04).min(caps::STRUCT_HP);
    let struct_regen: f32 = if has(13) { 0.2 } else { 0.0 }; // relic_14 (cap 1.0)

    // -- Energy regen (cap +10.0%) ---------------------------------------------
    let fever02: f32 = if has(39) { 0.06 } else { 0.0 };
    let hybrid01: f32 = if has(44) { 0.04 } else { 0.0 };
    let combo10: f32 = if has(59) { 0.08 } else { 0.0 };
    let energy_conditional = (fever02 + hybrid01 + combo10).min(caps::ENERGY_REGEN);

    AlmanacBonuses {
        cryptid06_lone_walk_speed: cryptid06,
        hybrid03_sprint_speed: move_uncond,
        fever06_catastrophe_speed: fever06,
        combo08_goose_run_speed: combo08,
        move_family_total: co_active_move,

        hybrid02_lumberjack_melee: hybrid02,
        cryptid04_boss_dmg: cryptid04,
        strain09_pyro_dmg: strain09,
        fever05_mega_alert_dmg: fever05.min(caps::LUMBERJACK_DMG),
        lumberjack_dmg_family: (hybrid02 + cryptid04 + strain09 + fever06.min(caps::LUMBERJACK_DMG))
            .min(caps::LUMBERJACK_DMG),
        relic11_wet_dmg: wet_dmg.min(caps::WET_DMG),
        relic08_structure_chop_dmg: struct_chop.min(caps::HARVEST),

        relic07_status_out: if has(6) { 0.05 } else { 0.0 },
        strain06_poison_out: if has(21) { 0.03 } else { 0.0 },
        combo06_wet_out: if has(55) { 0.04 } else { 0.0 },
        status_out_mult: status_out,

        relic15_root_reduction: if has(14) { 0.10 } else { 0.0 },
        cryptid11_sorrow_reduction: if has(36) { 0.15 } else { 0.0 },
        cryptid12_marsh_reduction: if has(37) { 0.15 } else { 0.0 },
        cryptid03_wet_gain_reduction: if has(28) { 0.10 } else { 0.0 },
        status_in_reduction: status_in,

        combo09_xp_mult: xp_mult.min(caps::XP),
        strain08_flat_tree_xp: flat_tree_xp,

        fever01_gaia_harvest: fever01,
        strain02_gaia_healing: strain02,
        cryptid07_overgrowth_harvest: cryptid07,
        harvest_family: harvest,

        relic05_credit_mult: relic05,
        relic03_jackpot_chance: if has(2) { 0.02 } else { 0.0 },
        relic03_economy: relic03,
        relic13_mortar_sprout_chance: if has(12) { 0.03 } else { 0.0 },
        relic16_blessed_sapling_chance: if has(15) { 0.01 } else { 0.0 },
        economy_mult: economy,

        relic04_ability_cooldown_reduction: if has(3) { 0.02 } else { 0.0 },
        relic06_chop_cooldown_reduction: if has(5) { 0.03 } else { 0.0 },
        cooldown_reduction: cooldown,

        strain01_struct_hp_mult: if has(16) { 0.03 } else { 0.0 },
        strain04_thorn_wall_hp_mult: if has(19) { 0.04 } else { 0.0 },
        relic14_struct_regen_per_sec: struct_regen,
        struct_hp_mult: struct_hp,
        strain10_fire_damage_reduction: if has(25) { 0.04 } else { 0.0 },
        fever04_acid_rain_struct_reduction: if has(41) { 0.04 } else { 0.0 },

        fever02_temperate_energy_mult: fever02,
        hybrid01_ley_energy_mult: hybrid01,
        combo10_stillness_energy_mult: combo10,
        energy_regen_max_conditional: energy_conditional,

        hybrid05_parry_extra_ticks: if has(48) { caps::PARRY_EXTRA_TICKS } else { 0 },

        relic01_respawn_mult: if has(0) { 0.15 } else { 0.0 },
        relic02_frenzy_drop_chance: if has(1) { 0.02 } else { 0.0 },
        cryptid01_frenzy_extra_secs: if has(26) { 2.0 } else { 0.0 },
        strain07_slow_strength: if has(22) { 0.04 } else { 0.0 },
        combo03_cryo_root_extra_secs: if has(52) { 0.2 } else { 0.0 },
        combo07_snare_root_extra_secs: if has(56) { 0.15 } else { 0.0 },
        combo02_gaia_surge_extra_cool: if has(51) { 0.3 } else { 0.0 },
        combo04_domino_dmg_mult: if has(53) { 0.04 } else { 0.0 },
        combo01_ley_fork_dmg_mult: if has(50) { 0.03 } else { 0.0 },
        combo05_noise_mult: if has(54) { 0.05 } else { 0.0 },
        relic09_knockback_mult: if has(8) { 0.05 } else { 0.0 },
        relic10_projectile_range_mult: if has(9) { 0.05 } else { 0.0 },
        relic12_wet_projectile_reduction: if has(11) { 0.03 } else { 0.0 },
        fever03_smog_ranged_reduction: if has(40) { 0.04 } else { 0.0 },
        strain05_turret_projectile_speed_mult: if has(20) { 0.03 } else { 0.0 },
        hybrid06_poison_decay_mult: if has(49) { 0.15 } else { 0.0 },
        hybrid04_sapling_range_tiles: if has(47) { 0.5 } else { 0.0 },
    }
}

/// Strips bits 60..63 (reserved zero, 08 §0 A5) and returns the clean mask.
pub fn clean_mask(mask: u64) -> u64 {
    mask & ((1u64 << 60) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `blessing_caps_clamp` (08 §4): all 60 bits set — every family total
    /// equals its cap, never the raw sum.
    #[test]
    fn blessing_caps_clamp() {
        let all = (1u64 << 60) - 1;
        let b = compute_almanac_bonuses(all);
        // Move family: raw co-active 4+3+6+4 = 17 → clamped 8.
        assert!((b.move_family_total - caps::MOVE).abs() < 1e-6);
        // Lumberjack damage: co-active 3+5+4 = 12 → clamped 10.
        assert!((b.lumberjack_dmg_family - caps::LUMBERJACK_DMG).abs() < 1e-6);
        // fever_05 sits at its own 8% ≤ 10% cap.
        assert!((b.fever05_mega_alert_dmg - 0.08).abs() < 1e-6);
        // Wet damage: exactly 5% (only relic_11; cap 6%).
        assert!((b.relic11_wet_dmg - 0.05).abs() < 1e-6);
        // Status out: 5+3+4 = 12 — exactly at cap.
        assert!((b.status_out_mult - caps::STATUS_OUT).abs() < 1e-6);
        assert!(
            (b.relic07_status_out + b.strain06_poison_out + b.combo06_wet_out - caps::STATUS_OUT)
                .abs()
                < 1e-6
        );
        // Status on you: 10+15+15 = 40 → clamped 20.
        assert!((b.status_in_reduction - caps::STATUS_IN_REDUCTION).abs() < 1e-6);
        // XP: only combo_09 (+2%) unconditional; flat strain_08 is +3 XP.
        assert!((b.combo09_xp_mult - 0.02).abs() < 1e-6);
        assert_eq!(b.strain08_flat_tree_xp, 3);
        // Harvest family: 5+5+4 = 14 → clamped 8.
        assert!((b.harvest_family - caps::HARVEST).abs() < 1e-6);
        // Economy: 2+2+2+1+3 = 10 → clamped 6.
        assert!((b.economy_mult - caps::ECONOMY).abs() < 1e-6);
        // Cooldown: 2+3 = 5% (below the 6% cap — no over-clamp).
        assert!((b.cooldown_reduction - 0.05).abs() < 1e-6);
        // Structure HP: 3+4 = 7 → clamped 6.
        assert!((b.struct_hp_mult - caps::STRUCT_HP).abs() < 1e-6);
        // Structure regen: 0.2 (cap 1.0).
        assert!((b.relic14_struct_regen_per_sec - 0.2).abs() < 1e-6);
        // Energy regen conditionals: 6+4+8 = 18 → clamped 10.
        assert!(
            (b.energy_regen_max_conditional - caps::ENERGY_REGEN).abs() < 1e-6,
            "energy {}",
            b.energy_regen_max_conditional
        );
        // Parry: hard +1 tick.
        assert_eq!(b.hybrid05_parry_extra_ticks, 1);
        // The empty book is all defaults.
        assert_eq!(compute_almanac_bonuses(0), AlmanacBonuses::default());
    }

    /// `entry_bit` — the exact 60-entry layout with contiguous bits, and
    /// bits 60..63 unreachable.
    #[test]
    fn entry_bits_layout() {
        assert_eq!(entry_bit("relic_01"), Some(0));
        assert_eq!(entry_bit("relic_16"), Some(15));
        assert_eq!(entry_bit("strain_01"), Some(16));
        assert_eq!(entry_bit("strain_10"), Some(25));
        assert_eq!(entry_bit("cryptid_01"), Some(26));
        assert_eq!(entry_bit("cryptid_12"), Some(37));
        assert_eq!(entry_bit("fever_01"), Some(38));
        assert_eq!(entry_bit("fever_06"), Some(43));
        assert_eq!(entry_bit("hybrid_01"), Some(44));
        assert_eq!(entry_bit("hybrid_06"), Some(49));
        assert_eq!(entry_bit("combo_01"), Some(50));
        assert_eq!(entry_bit("combo_10"), Some(59));
        // Out-of-range and malformed ids map to nothing.
        assert_eq!(entry_bit("relic_17"), None);
        assert_eq!(entry_bit("combo_11"), None);
        assert_eq!(entry_bit("fever_07"), None);
        assert_eq!(entry_bit("trophy_01"), None);
        assert_eq!(entry_bit("relic_00"), None);
        assert_eq!(entry_bit("nonsense"), None);
        assert_eq!(entry_bit(""), None);
        // Distinctness: every valid id maps to a unique bit.
        let mut bits = std::collections::BTreeSet::new();
        for (prefix, count) in [
            ("relic", 16),
            ("strain", 10),
            ("cryptid", 12),
            ("fever", 6),
            ("hybrid", 6),
            ("combo", 10),
        ] {
            for n in 1..=count {
                let id = format!("{prefix}_{n:02}");
                let bit = entry_bit(&id).expect("valid id");
                assert!(bits.insert(bit), "duplicate bit {bit} for {id}");
            }
        }
        assert_eq!(bits.len(), 60);
        // Bits 60..63 reserved: the highest entry is 59.
        assert!(*bits.iter().max().unwrap() == 59);
        // clean_mask strips the reserved band.
        assert_eq!(clean_mask(u64::MAX), (1u64 << 60) - 1);
        assert_eq!(clean_mask(0), 0);
    }

    /// `almanac_mask_determinism` (08 §0 A4): two worlds with the same
    /// seed, the same non-zero `set_player_almanac_mask` (a join-time
    /// initial condition, not a mid-match mutation) and the same input
    /// stream produce identical `state_hash()` after 300 ticks. Bot-only
    /// worlds with mask 0 stay byte-identical too (the A4 invariant that
    /// keeps the headless bot arena golden).
    #[test]
    fn almanac_mask_determinism() {
        use crate::World;

        // A non-zero veteran mask: a few relics, strains, cryptids, and
        // combo bits across the book.
        let mask = (1u64 << 3) | (1u64 << 17) | (1u64 << 31) | (1u64 << 55);
        let seed = 0xA1A1A1;

        // Masked pair: identical seed + identical mask + identical inputs.
        let mut a = World::new(seed);
        let mut b = World::new(seed);
        for w in [&mut a, &mut b] {
            let (pid, _) = w.add_human_player(
                "Veteran".into(),
                150,
                Default::default(),
                Default::default(),
                false,
            );
            w.set_player_almanac_mask(pid, mask);
        }
        let inputs = almanac_test_inputs(300);
        for cmds in &inputs {
            a.step(cmds);
            b.step(cmds);
        }
        assert_eq!(a.tick, 300);
        assert_eq!(a.state_hash(), b.state_hash());

        // Bot-only worlds with mask 0: identical seeds ⇒ identical hashes
        // (bots never carry a mask, A4).
        let mut c = World::new(seed);
        let mut d = World::new(seed);
        for cmds in &inputs {
            c.step(cmds);
            d.step(cmds);
        }
        assert_eq!(c.state_hash(), d.state_hash());
        // And the masked world genuinely diverged from the bot-only world
        // (the mask is hashed and the human's play differs).
        assert_ne!(a.state_hash(), c.state_hash());
    }

    /// `mid_match_bit_unlock` (08 §0 A5 + §1.2): `set_player_almanac_mask`
    /// strips the reserved bits 60..63, seeds the per-match discovery
    /// guards (`cryptid_seen` / `fever_seen` / `combo_seen`) from the mask,
    /// and `entry_bit` maps all 60 entry ids uniquely onto 0..60.
    #[test]
    fn mid_match_bit_unlock() {
        use crate::World;

        // Bits 60..63 stripped, bits 0..59 preserved.
        let dirty = (1u64 << 60) | (1u64 << 62) | (1u64 << 63) | 0x1234_5678;
        let mut w = World::new(7);
        let (pid, _) = w.add_human_player(
            "BitKeeper".into(),
            0,
            Default::default(),
            Default::default(),
            false,
        );
        w.set_player_almanac_mask(pid, dirty);
        let p = w.players.get(&pid).expect("player exists");
        let clean = dirty & ((1u64 << 60) - 1);
        assert_eq!(p.almanac_mask, clean, "bits 60..63 must be stripped");

        // Discovery guards seeded straight from the mask (returning
        // veterans never re-emit AlmanacDiscovery for known entries).\n        assert_eq!(p.cryptid_seen, (clean >> 26 & 0xFFF) as u16);
        assert_eq!(p.fever_seen, (clean >> 38 & 0x3F) as u8);
        assert_eq!(p.combo_seen, (clean >> 50 & 0x3FF) as u16);
        // All bits set: every guard is fully seeded.
        w.set_player_almanac_mask(pid, u64::MAX);
        let p = w.players.get(&pid).unwrap();
        assert_eq!(p.cryptid_seen, 0x0FFF);
        assert_eq!(p.fever_seen, 0x3F);
        assert_eq!(p.combo_seen, 0x3FF);
        // Unknown player: a no-op, never a panic.
        w.set_player_almanac_mask(9_999, u64::MAX);

        // entry_bit: all 60 entry ids map uniquely into 0..60, and no
        // valid id can reach the reserved band.
        let mut bits = std::collections::BTreeSet::new();
        for (prefix, count) in [
            ("relic", 16),
            ("strain", 10),
            ("cryptid", 12),
            ("fever", 6),
            ("hybrid", 6),
            ("combo", 10),
        ] {
            for n in 1..=count {
                let id = format!("{prefix}_{n:02}");
                let bit = entry_bit(&id).expect("valid entry id");
                assert!(bit < 60, "{id} leaked into the reserved band");
                assert!(bits.insert(bit), "duplicate bit {bit} for {id}");
            }
        }
        assert_eq!(bits.len(), 60, "exactly 60 unique bits 0..=59");
        assert_eq!(*bits.iter().max().unwrap(), 59);
        assert_eq!(*bits.iter().min().unwrap(), 0);
    }

    /// Deterministic 300-tick input stream for the determinism pair.
    fn almanac_test_inputs(ticks: usize) -> Vec<Vec<crate::PlayerInputCmd>> {
        let mut out = Vec::with_capacity(ticks);
        for (seq, i) in (0..ticks).enumerate() {
            out.push(vec![crate::PlayerInputCmd {
                player_id: 1,
                seq: (seq + 1) as u32,
                move_x: ((i % 5) as f32 - 2.0) / 2.0,
                move_y: ((i % 7) as f32 - 3.0) / 3.0,
                sprint: i % 45 == 0,
                aim_angle: (i as f32) * 0.02,
            }]);
        }
        out
    }
}
