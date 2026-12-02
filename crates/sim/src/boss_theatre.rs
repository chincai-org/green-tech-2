//! Multi-Phase Boss Theatre (`04` Part 2), the B-series bark table
//! (`04` §3.2), Local Micro-Fever Pockets (Erratum #3), and Anti-Polluter
//! Catastrophe Justice (Erratum #3).
//!
//! Purely additive state on existing boss entities: `phase`,
//! `phase_channel` (2.0 s invulnerable/rooted/loud), `staggered_ticks`
//! (parry punish). The golden baseline (HP/speed/damage/emission numbers)
//! is untouched; `WaveDirector::observe_count` bookkeeping is untouched
//! (C2 — the SSS/aggro pings are targeting hints only).

use green_tech_protocol::{EntityKind, TreeStage};

use crate::config::*;

/// Per-boss phase machine state (additive fields on the boss entity).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossPhase {
    /// 0 = phase 1, 1 = phase 2 (terminal for both bosses).
    pub phase: u8,
    /// Channel seconds remaining (invulnerable + rooted while > 0).
    pub channel: f32,
    /// Parry-stagger ticks remaining (2.5 s, damage-amped).
    pub staggered_ticks: u32,
    /// Successful parries landed this fight (3 → the axe haft shatters).
    pub parries_landed: u8,
    /// Axe-shattered flag (B6; cleave lost for 10 s).
    pub axe_shattered_until: Option<u64>,
}

impl Default for BossPhase {
    fn default() -> Self {
        Self::new()
    }
}

impl BossPhase {
    pub fn new() -> Self {
        BossPhase {
            phase: 0,
            channel: 0.0,
            staggered_ticks: 0,
            parries_landed: 0,
            axe_shattered_until: None,
        }
    }

    /// The Three-Tell phase check: transitions *channel* for 2.0 s when HP
    /// crosses the phase-2 fraction. Returns the new phase when the
    /// transition fires this tick.
    pub fn check_transition(&mut self, kind: EntityKind, hp: u16, max_hp: u16) -> Option<u8> {
        if self.phase != 0 || self.channel > 0.0 {
            return None;
        }
        let frac = hp as f32 / max_hp.max(1) as f32;
        let threshold = match kind {
            EntityKind::CeoPolluterBoss => CEO_P2_HP_FRAC,
            EntityKind::MegaLumberjack => MEGA_P2_HP_FRAC,
            _ => return None,
        };
        if frac <= threshold {
            self.phase = 1;
            self.channel = PHASE_CHANNEL_SECS;
            Some(1)
        } else {
            None
        }
    }

    /// Ticks the channel + stagger clocks. Returns the remaining channel.
    pub fn tick(&mut self) -> f32 {
        if self.channel > 0.0 {
            self.channel = (self.channel - DT).max(0.0);
        }
        if self.staggered_ticks > 0 {
            self.staggered_ticks -= 1;
        }
        self.channel
    }

    /// Invulnerable while channeling (the theatrical beat).
    pub fn invulnerable(&self) -> bool {
        self.channel > 0.0
    }

    /// A successful parry on the Mega's glowing axe head: 2.5 s stagger,
    /// damage amp, and the 3-parry haft shatter.
    pub fn on_parried(&mut self, tick: u64) -> bool {
        self.staggered_ticks = (BOSS_STAGGER_SECS * 30.0) as u32;
        self.parries_landed += 1;
        if self.parries_landed >= 3 && self.axe_shattered_until.is_none() {
            self.axe_shattered_until = Some(tick + 300); // 10 s
            return true; // B6 fires
        }
        false
    }

    /// Damage amplifier while staggered (2.5×, `04` §2.2).
    pub fn damage_amp(&self) -> f32 {
        if self.staggered_ticks > 0 {
            BOSS_STAGGER_AMP
        } else {
            1.0
        }
    }
}

/// The B-series bark table (`04` §3.2): deterministic ids, rate-capped to
/// 1 line / 1.5 s at the call site.
pub const BARKS: [&str; 10] = [
    "\u{1f3a9} \"Quarterly targets won't hit themselves.\"", // B1 CEO spawns
    "\u{1f3a9} \"Fine. We do this the hostile way.\"",       // B2 CEO → P2
    "\u{1f3a9} \"Audit\u{2026} this\u{2026} later\u{2014}\" \u{1f4a5}", // B3 CEO dies
    "\u{1f525} \"THE GROVE BURNS WELL TONIGHT.\"",           // B4 Mega spawns
    "\u{1f525} \"FURNACE. OVERDRIVE. MORE HEAT.\"",          // B5 Mega → P2
    "\u{1f525} \"MY AXE! WHO TAUGHT YOU THAT?!\"",           // B6 haft shatter
    "\u{1f525} \"\u{2026}the oak\u{2026} remembers\u{2026}\" \u{1f333}\u{1f4a5}", // B7 Mega dies
    "\u{26a1} \"WORLD FEVER CRITICAL. 30 SECONDS.\"",        // B8 Catastrophe begins
    "\u{1f332} \"The Grove breathes. You bought it time.\"", // B9 Catastrophe averted
    "\u{1f332} \"The fire came. Begin again, little ones.\"", // B10 Era Reset
];

/// Bark ids (`04` §3.2 B-series).
pub const BARK_CEO_SPAWN: u8 = 0;
pub const BARK_CEO_P2: u8 = 1;
pub const BARK_CEO_DIES: u8 = 2;
pub const BARK_MEGA_SPAWN: u8 = 3;
pub const BARK_MEGA_P2: u8 = 4;
pub const BARK_MEGA_AXE: u8 = 5;
pub const BARK_MEGA_DIES: u8 = 6;
pub const BARK_CATASTROPHE: u8 = 7;
pub const BARK_AVERTED: u8 = 8;
pub const BARK_ERA_RESET: u8 = 9;

// ---------------------------------------------------------------------------
// Local Micro-Fever Pockets (Erratum #3) — 18-tile radius, ±4°C, overlay
// only; global carbon/temperature formulas are untouched.
// ---------------------------------------------------------------------------

/// One local fever pocket around a heavy source (Mega furnace, Mortar
/// spam, Charcoal Bonsai cluster).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeverPocket {
    pub x: f32,
    pub y: f32,
    /// Signed per-second local delta (°C/s).
    pub delta_per_sec: f32,
}

/// Clamps a pocket's local delta to the ±4°C overlay band.
pub fn clamp_pocket_delta(delta: f32) -> f32 {
    delta.clamp(-MICRO_FEVER_MAX_DELTA, MICRO_FEVER_MAX_DELTA)
}

/// Local fever reading at a position given the pocket set (additive
/// overlay; never applied to the global meter).
pub fn local_fever_at(base_c: f32, pockets: &[FeverPocket], x: f32, y: f32) -> f32 {
    let mut local = base_c;
    for p in pockets {
        let d = ((p.x - x) * (p.x - x) + (p.y - y) * (p.y - y)).sqrt();
        if d <= MICRO_FEVER_RADIUS_TILES * crate::config::TILE_SIZE {
            // Linear falloff to the pocket edge.
            let falloff = 1.0 - d / (MICRO_FEVER_RADIUS_TILES * crate::config::TILE_SIZE);
            local += clamp_pocket_delta(p.delta_per_sec) * falloff;
        }
    }
    // The overlay band is ±4°C around the global reading.
    local.clamp(
        base_c - MICRO_FEVER_MAX_DELTA,
        base_c + MICRO_FEVER_MAX_DELTA,
    )
}

// ---------------------------------------------------------------------------
// Anti-Polluter Catastrophe Justice (Erratum #3): firestorm damage
// prioritizes the highest-carbon-emitting bases first.
// ---------------------------------------------------------------------------

/// Per-player structure firestorm row, built at catastrophe time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JusticeRow {
    pub player: green_tech_protocol::PlayerId,
    /// Summed emission share of this player's standing structures
    /// (Mortars, Bonsai trees) in the pre-firestorm window.
    pub emission_share: f32,
}

/// Splits players into the punished (top-half emitters, full firestorm
/// DPS) and spared (bottom half, half DPS). Returns the sorted-by-share
/// desc list with their multiplier.
pub fn justice_multipliers(rows: &[JusticeRow]) -> Vec<(green_tech_protocol::PlayerId, f32)> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|a, b| {
        b.emission_share
            .partial_cmp(&a.emission_share)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top = (sorted.len() as f64 * JUSTICE_FULL_DAMAGE_SHARE).ceil() as usize;
    sorted
        .into_iter()
        .enumerate()
        .map(|(i, r)| (r.player, if i < top { 1.0 } else { 0.5 }))
        .collect()
}

/// Damage a falling/dominoed trunk deals by stage (shared with the Domino
/// cascade; the boss-slam variant applies the full impulse + 6-tick
/// stagger to the CEO regardless of armor).
pub fn domino_stage_damage(stage: TreeStage) -> u16 {
    match stage {
        TreeStage::AncientWorldTree => DOMINO_DAMAGE_ANCIENT,
        TreeStage::GoldenEcoShrine => DOMINO_DAMAGE_GOLDEN,
        _ => DOMINO_DAMAGE_MATURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `boss_theatre_three_tell` (04 §2, 05 §2.5 test 16): phase transition
    /// at the exact HP threshold, 2.0 s invulnerable channel, parry stagger
    /// 2.5 s + 2.5× amp, 3-parry haft shatter.
    #[test]
    fn phase_machine_and_parry() {
        // CEO: phase 2 at exactly 50% HP.
        let mut p = BossPhase::new();
        assert_eq!(
            p.check_transition(EntityKind::CeoPolluterBoss, 1401, 2800),
            None
        );
        assert_eq!(
            p.check_transition(EntityKind::CeoPolluterBoss, 1400, 2800),
            Some(1)
        );
        assert_eq!(p.phase, 1);
        // Invulnerable while the channel runs (2.0 s).
        assert!(p.invulnerable());
        let mut secs = 0.0;
        while p.tick() > 0.0 {
            secs += DT;
            assert!(secs < 2.5);
        }
        assert!((secs - PHASE_CHANNEL_SECS).abs() < 1e-4);
        assert!(!p.invulnerable());
        // No re-transition once in phase 2.
        assert_eq!(
            p.check_transition(EntityKind::CeoPolluterBoss, 1, 2800),
            None
        );

        // Mega: phase 2 at 40%.
        let mut m = BossPhase::new();
        assert_eq!(
            m.check_transition(EntityKind::MegaLumberjack, 1921, 4800),
            None
        );
        assert_eq!(
            m.check_transition(EntityKind::MegaLumberjack, 1920, 4800),
            Some(1)
        );

        // Parry: 2.5 s stagger + 2.5× amp; 3 parries shatter the haft.
        assert!((m.damage_amp() - 1.0).abs() < 1e-6);
        assert!(!m.on_parried(0));
        assert!((m.damage_amp() - 2.5).abs() < 1e-6);
        assert!(!m.on_parried(0));
        assert!(m.on_parried(0), "the third parry shatters the haft");
        assert_eq!(m.parries_landed, 3);
        let stagger_secs = m.staggered_ticks as f32 * DT;
        assert!((stagger_secs - 2.5).abs() < 0.05, "stagger {stagger_secs}");
    }

    /// Barks: the table is exactly the B1..B10 set.
    #[test]
    fn bark_table_complete() {
        assert_eq!(BARKS.len(), 10);
        assert!(BARKS[BARK_CEO_SPAWN as usize].contains("Quarterly"));
        assert!(BARKS[BARK_MEGA_AXE as usize].contains("MY AXE"));
        assert!(BARKS[BARK_ERA_RESET as usize].contains("little ones"));
    }

    /// Local Micro-Fever Pockets: ±4°C band, 18-tile radius, falloff.
    #[test]
    fn fever_pocket_band_and_radius() {
        assert_eq!(clamp_pocket_delta(10.0), 4.0);
        assert_eq!(clamp_pocket_delta(-10.0), -4.0);
        let tile = crate::config::TILE_SIZE;
        let pockets = [FeverPocket {
            x: 0.0,
            y: 0.0,
            delta_per_sec: 4.0,
        }];
        // At the center: full +4.
        let hot = local_fever_at(20.0, &pockets, 0.0, 0.0);
        assert!((hot - 24.0).abs() < 1e-3);
        // Outside the 18-tile radius: no overlay.
        let far = local_fever_at(20.0, &pockets, 19.0 * tile, 0.0);
        assert!((far - 20.0).abs() < 1e-3);
        // Halfway: linear falloff.
        let mid = local_fever_at(20.0, &pockets, 9.0 * tile, 0.0);
        assert!(mid > 20.0 && mid < 24.0, "mid {mid}");
        // Cooling pocket (Frost-Pine / shrine): clamps below base.
        let cool = [FeverPocket {
            x: 0.0,
            y: 0.0,
            delta_per_sec: -4.0,
        }];
        let cold = local_fever_at(20.0, &cool, 0.0, 0.0);
        assert!((cold - 16.0).abs() < 1e-3);
    }

    /// Anti-Polluter Catastrophe Justice: highest emitters take full DPS.
    #[test]
    fn catastrophe_justice_targets_polluters() {
        let rows = [
            JusticeRow {
                player: 1,
                emission_share: 50.0,
            },
            JusticeRow {
                player: 2,
                emission_share: 100.0,
            },
            JusticeRow {
                player: 3,
                emission_share: 10.0,
            },
            JusticeRow {
                player: 4,
                emission_share: 5.0,
            },
        ];
        let m = justice_multipliers(&rows);
        // The two top emitters (2 and 1) take full damage.
        assert_eq!(m.iter().find(|(p, _)| *p == 2).map(|(_, x)| *x), Some(1.0));
        assert_eq!(m.iter().find(|(p, _)| *p == 1).map(|(_, x)| *x), Some(1.0));
        // The low emitters are spared at half DPS.
        assert_eq!(m.iter().find(|(p, _)| *p == 3).map(|(_, x)| *x), Some(0.5));
        assert_eq!(m.iter().find(|(p, _)| *p == 4).map(|(_, x)| *x), Some(0.5));
        // Sorted descending by share.
        assert_eq!(m[0].0, 2);
    }
}
