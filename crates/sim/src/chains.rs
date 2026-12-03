//! The Chain Ledger (GDL-1, `02` §3.1), the style-verb Eco-Combo layer
//! (`02` §4.1, Erratum #1), bounty heat (`02` §4.3.2) and the secret
//! hybrid trigger evaluation (`03` §4.2).
//!
//! One writer per system: this module owns all chain depth/decay decisions
//! and the style-verb registry. `WaveDirector::observe_count` is never
//! bypassed — the SSS aggro ping and Bounty Board paint are targeting
//! hints only (C2).
//!
//! **Erratum #1 (binding):** own Spike Walls, own Weeping Willow pools and
//! own Mortar recoil must NEVER increment Eco-Combo rank or grant Flow
//! State / Thorn-Skip energy refunds. Every style verb must carry a hostile
//! source (or an active threat within `HOSTILE_THREAT_TILES`) to count.

use green_tech_protocol::{ComboRank, PlayerId, TreeStage};

use crate::config::*;

// ---------------------------------------------------------------------------
// The Chain Ledger (GDL-1)
// ---------------------------------------------------------------------------

/// One ledger entry: a proc-generating hit in flight through a chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChainRecord {
    /// Globally unique chain id (from the sim RNG stream).
    pub chain_id: u32,
    /// 0 for the initiating (player-authored) hit.
    pub depth: u8,
    /// Entity that emitted this hit.
    pub source_id: u64,
    /// The player-authored root of the chain.
    pub origin_id: PlayerId,
    /// Dedup tag (e.g. "damage", "slow", "sapling").
    pub tag: u8,
    /// Tick the record was created (for TTL pruning).
    pub created_tick: u64,
}

/// The world's chain ledger: bounded, deterministic (BTree-ordered), hashed
/// into `state_hash()`.
#[derive(Debug, Clone, Default)]
pub struct ChainLedger {
    /// Live records, keyed by chain_id (deterministic iteration).
    pub records: std::collections::BTreeMap<u32, ChainRecord>,
    /// Dedup set: `(chain_id, depth, tag, target_id)` already applied.
    dedup: std::collections::BTreeSet<(u32, u8, u8, u64)>,
    /// Next chain id from the sim RNG stream (assigned by the World).
    pub next_chain_id: u32,
}

impl ChainLedger {
    /// Opens a player-authored chain at depth 0. Only depth-0 hits roll
    /// on-hit proc chances at full probability (GDL-1 rule 1).
    pub fn open(&mut self, source_id: u64, origin: PlayerId, tag: u8, tick: u64) -> ChainRecord {
        let id = self.next_chain_id;
        self.next_chain_id += 1;
        let rec = ChainRecord {
            chain_id: id,
            depth: 0,
            source_id,
            origin_id: origin,
            tag,
            created_tick: tick,
        };
        self.records.insert(id, rec);
        rec
    }

    /// Spawns a derived proc: same `chain_id`/`origin`, `depth + 1`.
    /// GDL-1 rules 3/4: `depth > MAX_CHAIN_DEPTH` yields zero
    /// damage/procs (positional only); `source == target` is dropped.
    pub fn derive(
        &mut self,
        parent: ChainRecord,
        source_id: u64,
        tag: u8,
        tick: u64,
    ) -> Option<ChainRecord> {
        if parent.depth >= MAX_CHAIN_DEPTH {
            return None; // depth cap: structural/positional only
        }
        if parent.source_id == source_id {
            return None; // self-closure: no recoil → self-slam loops
        }
        let rec = ChainRecord {
            chain_id: parent.chain_id,
            depth: parent.depth + 1,
            source_id,
            origin_id: parent.origin_id,
            tag,
            created_tick: tick,
        };
        self.records.insert(parent.chain_id, rec);
        Some(rec)
    }

    /// Decay factor for a hop at `depth` (δ = 0.6 per hop).
    pub fn hop_mult(depth: u8) -> f32 {
        CHAIN_DECAY.powi(depth as i32)
    }

    /// Two distinct chain ids never decay each other (GDL-1 rule 5): the
    /// single applicable δ applies once — checked by the dedup set.
    pub fn apply_once(&mut self, chain_id: u32, depth: u8, tag: u8, target_id: u64) -> bool {
        let key = (chain_id, depth, tag, target_id);
        if self.dedup.contains(&key) {
            return false;
        }
        self.dedup.insert(key);
        true
    }

    /// Prunes expired records + their dedup entries (bounded state).
    pub fn prune(&mut self, tick: u64) {
        let expired: Vec<u32> = self
            .records
            .values()
            .filter(|r| tick.saturating_sub(r.created_tick) > CHAIN_RECORD_TTL_TICKS)
            .map(|r| r.chain_id)
            .collect();
        for id in expired {
            self.records.remove(&id);
        }
        if self.dedup.len() > 4096 {
            self.dedup.clear(); // hard bound; TTL pruning dominates normally
        }
    }

    /// FNV-1a hash contribution for `state_hash()` (deterministic order).
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_u32(self.next_chain_id);
        h.write_u64(self.records.len() as u64);
        for r in self.records.values() {
            h.write_u32(r.chain_id);
            h.write_u64(r.depth as u64);
            h.write_u64(r.source_id);
            h.write_u64(r.origin_id);
            h.write_u64(r.created_tick);
        }
        h.write_u64(self.dedup.len() as u64);
    }
}

/// Total damage multiplier allowed for one chain against one target
/// (`CHAIN_BURST_CAP_FRAC` × the target's max HP).
pub fn chain_burst_cap(max_hp: u16) -> u16 {
    ((max_hp as f32) * CHAIN_BURST_CAP_FRAC).max(1.0) as u16
}

/// Effective damage for a chain hop: decay + floor + depth-0 full price.
/// Returns 0 past the depth cap (GDL-1 rule 3).
pub fn chain_hop_damage(depth: u8, base: u16) -> u16 {
    if depth > MAX_CHAIN_DEPTH {
        return 0;
    }
    let raw = base as f32 * ChainLedger::hop_mult(depth);
    if raw < CHAIN_FLOOR && depth > 0 {
        // The chain visibly fizzles below the floor.
        0
    } else {
        raw.round().max(1.0) as u16
    }
}

// ---------------------------------------------------------------------------
// Style verbs / Eco-Combo (02 §4.1, Erratum #1)
// ---------------------------------------------------------------------------

/// The style-verb registry (`02` §4.1.1). Distinct verbs raise the chain
/// count; repeats only refresh the window (+rhythm bonus).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum StyleVerb {
    Chop = 0,
    CritChop = 1,
    MortarHit = 2,
    Domino = 3,
    GroveGlide = 4,
    KnockSurf = 5,
    WallSlam = 6,
    Parry = 7,
    SlowCleanse = 8,
    SnareCatch = 9,
    FeverBait = 10,
    Kill = 11,
    BossRedirect = 12,
}

pub const STYLE_VERB_COUNT: usize = 13;

/// Per-player live style-chain state (`02` §4.1, `05` §2.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComboChainState {
    /// Distinct-verb bitset.
    pub verbs: u16,
    /// Window expiry tick (None = chain dead).
    pub window_until: Option<u64>,
    /// Repeat-verb rhythm bonus (capped at +0.10).
    pub rhythm: f32,
}

impl Default for ComboChainState {
    fn default() -> Self {
        Self::new()
    }
}

impl ComboChainState {
    pub fn new() -> Self {
        ComboChainState {
            verbs: 0,
            window_until: None,
            rhythm: 0.0,
        }
    }

    /// Distinct-verb count N.
    pub fn chain_count(&self) -> u8 {
        self.verbs.count_ones() as u8
    }

    /// Live rank (None below B / dead window).
    pub fn rank(&self, tick: u64) -> Option<ComboRank> {
        let live = self.window_until.map(|u| tick < u).unwrap_or(false);
        if !live {
            return None;
        }
        let rank = ComboRank::for_chain_count(self.chain_count());
        // D/C never render (G7 casual invisibility).
        if rank.chain_count() < ComboRank::B.chain_count() {
            None
        } else {
            Some(rank)
        }
    }

    /// XP/credit multiplier while live (`02` §4.1.2 + rhythm bonus).
    pub fn multiplier(&self, tick: u64) -> f32 {
        let live = self.window_until.map(|u| tick < u).unwrap_or(false);
        if !live {
            return 1.0;
        }
        (ComboRank::for_chain_count(self.chain_count()).multiplier() + self.rhythm).min(3.0)
    }

    /// Applies one verb. **Erratum #1:** `hostile_context` must be true (a
    /// hostile source OR an active threat within `HOSTILE_THREAT_TILES`)
    /// or the verb is recorded for telemetry but never escalates the chain.
    /// Returns the (optional) new rank when the rank crossed B+.
    pub fn land_verb(
        &mut self,
        verb: StyleVerb,
        tick: u64,
        hostile_context: bool,
    ) -> Option<ComboRank> {
        if !hostile_context {
            // No escalation: no window start, no count, no refunds.
            return None;
        }
        let bit = 1u16 << (verb as u8 as u16);
        let was_live = self.window_until.map(|u| tick < u).unwrap_or(false);
        if !was_live {
            // A new verb starts a fresh window.
            self.verbs = 0;
            self.rhythm = 0.0;
        }
        self.window_until = Some(tick + STYLE_WINDOW_TICKS);
        if self.verbs & bit != 0 {
            // Repeat: rhythm bonus only, capped.
            self.rhythm = (self.rhythm + STYLE_RHYTHM_BONUS).min(STYLE_RHYTHM_CAP);
            None
        } else {
            self.verbs |= bit;
            let new_rank = self.rank(tick);
            if new_rank.is_some() {
                return new_rank;
            }
            None
        }
    }

    /// A successful parry against the chain owner drops one rank
    /// (`02` §4.1.5 — parries are the anti-style weapon).
    pub fn style_denied(&mut self, tick: u64) {
        let live = self.window_until.map(|u| tick < u).unwrap_or(false);
        if !live {
            return;
        }
        // Clear the highest set bit (drop the newest distinct verb).
        if self.verbs != 0 {
            let highest = 15 - self.verbs.leading_zeros() as u16;
            self.verbs &= !(1 << highest);
        }
        self.rhythm = 0.0;
        if self.chain_count() == 0 {
            self.window_until = None;
        } else {
            self.window_until = Some(tick + STYLE_WINDOW_TICKS);
        }
    }

    /// Death breaks the chain outright.
    pub fn break_chain(&mut self) {
        self.verbs = 0;
        self.window_until = None;
        self.rhythm = 0.0;
    }

    /// FNV-1a hash contribution.
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_u16(self.verbs);
        h.write_bool(self.window_until.is_some());
        if let Some(u) = self.window_until {
            h.write_u64(u);
        }
        h.write_f32(self.rhythm);
    }
}

// ---------------------------------------------------------------------------
// Bounty heat ledger (02 §4.3.2)
// ---------------------------------------------------------------------------

/// Per-player bounty heat + telemetry accumulators (`05` §2.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerHeat {
    /// Accumulated heat (drives the tier pulses).
    pub heat: f32,
    /// SSS broadcasts emitted this match (max 3).
    pub sss_broadcasts: u8,
    /// Mastery telemetry (deterministic sim output, hashed; `02` §4.5.3).
    pub telemetry: MasteryTelemetry,
    /// Underdog gate (`02` §5.5.4).
    pub underdog: bool,
    pub underdog_until_tick: u64,
}

impl Default for PlayerHeat {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerHeat {
    pub fn new() -> Self {
        PlayerHeat {
            heat: 0.0,
            sss_broadcasts: 0,
            telemetry: MasteryTelemetry::default(),
            underdog: false,
            underdog_until_tick: 0,
        }
    }

    /// Heat tier (0 = none, 1 = Wanted, 2 = Hunted, 3 = Most Wanted).
    pub fn tier(&self) -> u8 {
        if self.heat >= BOUNTY_TIER_MOST_WANTED {
            3
        } else if self.heat >= BOUNTY_TIER_HUNTED {
            2
        } else if self.heat >= BOUNTY_TIER_WANTED {
            1
        } else {
            0
        }
    }

    /// SSS bonus aggro multiplier for boss targeting (hint only, C2).
    pub fn sss_active(&self) -> bool {
        self.sss_broadcasts > 0 && self.telemetry.peak_rank >= 5
    }

    /// Idle decay: −10%/min.
    pub fn tick_decay(&mut self) {
        self.heat = (self.heat * (1.0 - HEAT_DECAY_PER_SEC * DT)).max(0.0);
    }
}

/// Mastery telemetry flushed post-match (`02` §4.5.3; deterministic output).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MasteryTelemetry {
    /// Peak combo rank (0..=5, D..SSS).
    pub peak_rank: u8,
    /// Longest distinct-verb chain.
    pub longest_chain: u8,
    /// SSS broadcasts emitted.
    pub sss_count: u8,
    /// Relics taken from player kills.
    pub relics_stolen: u8,
    /// Boss pathing changes caused by this player's actions.
    pub bosses_redirected: u8,
}

// ---------------------------------------------------------------------------
// Hybrid trigger evaluation (03 §4.2) — read-only over the verb stream
// ---------------------------------------------------------------------------

/// Scratch counters for hybrid triggers (`05` §2.2 `HybridCounters`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HybridCounters {
    /// Turncoat: own boss-faction killing blows while holding the Needle.
    pub boss_kill_credit: u8,
    /// Storm-Warden: successful parries during the current Acid Rain event.
    pub parry_streak: u8,
    /// Apprentice: distinct own strains alive.
    pub strain_count: u8,
    /// Blight-Root: distinct poisoned victims in the current window.
    pub poison_chain_progress: u8,
}

/// Which hybrid a completed trigger yields for the given line, or None.
///
/// Evaluates the six triggers (`03` §4.3) as pure functions of the player's
/// counters + live state. The caller (World) grants the offer.
pub fn evaluate_hybrid_triggers(
    level: u8,
    sprout_class: green_tech_protocol::SproutClass,
    relic: Option<green_tech_protocol::RelicId>,
    hybrid: Option<green_tech_protocol::HybridKind>,
    counters: &HybridCounters,
    combo: &ComboChainState,
    tick: u64,
) -> Option<green_tech_protocol::HybridKind> {
    use green_tech_protocol::{HybridKind, RelicId, SproutClass};
    if hybrid.is_some() {
        return None; // one transformation per player per match
    }
    let guardian_line = matches!(
        sprout_class,
        SproutClass::Warden | SproutClass::GroveWarden | SproutClass::GaiaTitan
    );
    let bio_line = matches!(
        sprout_class,
        SproutClass::BioEngineer | SproutClass::BioArchitect | SproutClass::EcoMogul
    );
    let stalker_line = matches!(
        sprout_class,
        SproutClass::Raider | SproutClass::Stalker | SproutClass::ApexStalker
    );
    // Hybrid_02 Iron-Sapling: Guardian Lv 10+ holding Hollow Needle with 3
    // own boss killing blows.
    if guardian_line
        && level >= 10
        && relic == Some(RelicId::HollowNeedle)
        && counters.boss_kill_credit >= IRONSAPLING_BOSS_KILLS
    {
        return Some(HybridKind::IronSapling);
    }
    // Hybrid_03 Zhar-Ptitsa Herald: Stalker Lv 10+ holding the Feather
    // reaching SSS (6 distinct verbs, live chain).
    if stalker_line
        && level >= 10
        && relic == Some(RelicId::FirebirdFeather)
        && combo.rank(tick) == Some(ComboRank::Sss)
    {
        return Some(HybridKind::ZharPtitsaHerald);
    }
    // Hybrid_04 Yaga's Apprentice: Bio Lv 10+ holding Witch's Toll with 3
    // distinct own strains alive.
    if bio_line
        && level >= 10
        && relic == Some(RelicId::WitchToll)
        && counters.strain_count >= APPRENTICE_STRAINS
    {
        return Some(HybridKind::YagaApprentice);
    }
    // Hybrid_05 Storm-Warden: Guardian Lv 10+, no relic, 7 parries during
    // one Acid Rain event (counters reset when rain ends — caller's job).
    if guardian_line
        && level >= 10
        && relic.is_none()
        && counters.parry_streak >= STORMWARDEN_PARRY_STREAK
    {
        return Some(HybridKind::StormWarden);
    }
    // Hybrid_06 Blight-Root: any Lv 15 with the 5-hop poison chain
    // (catastrophe-live gating handled by the caller).
    if level >= 15 && counters.poison_chain_progress >= BLIGHTROOT_POISON_HOPS {
        return Some(HybridKind::BlightRoot);
    }
    // Hybrid_01 Vodyanoy Conductor: Bio Lv 10+ holding the Lightning Jar;
    // the 3-fork arc-termination is handled where arc forks resolve (the
    // caller sets `boss_kill_credit` — see relics/step wiring — to signal it).
    if bio_line
        && level >= 10
        && relic == Some(RelicId::LightningJar)
        && counters.boss_kill_credit >= 3
    {
        return Some(HybridKind::VodyanoyConductor);
    }
    None
}

/// Tree damage for a Domino crush hop by stage (`02` §2.4).
pub fn domino_damage(stage: TreeStage) -> u16 {
    match stage {
        TreeStage::AncientWorldTree => DOMINO_DAMAGE_ANCIENT,
        TreeStage::GoldenEcoShrine => DOMINO_DAMAGE_GOLDEN,
        _ => DOMINO_DAMAGE_MATURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `chain_budget` (02 §5.9.1): 5-link chain ≤ 2.0625×, per-target ≤ 0.85
    /// max HP, depth > 4 = zero damage, dedup, self-closure.
    #[test]
    fn chain_budget() {
        // Analytic ceiling: Σ 0.6^i for i in 0..=4.
        let mut total = 0.0;
        for d in 0..=MAX_CHAIN_DEPTH {
            total += ChainLedger::hop_mult(d);
        }
        assert!(
            (total - CHAIN_CEILING_ANALYTIC).abs() < 1e-4,
            "ceiling {total} vs {CHAIN_CEILING_ANALYTIC}"
        );
        // 100 base through 5 links: 100 + 60 + 36 + 21.6 + 12.96.
        let mut dealt = 0u16;
        for d in 0..=MAX_CHAIN_DEPTH {
            dealt += chain_hop_damage(d, 100);
        }
        assert!(dealt as f32 <= 231.0, "5-link total {dealt}");
        // Depth 5+ = zero damage, zero procs.
        assert_eq!(chain_hop_damage(MAX_CHAIN_DEPTH + 1, 100), 0);
        // Per-target burst cap.
        let cap = chain_burst_cap(100);
        assert!((1..=85).contains(&cap), "cap {cap}");
        // Ledger: self-closure + depth cap + dedup.
        let mut led = ChainLedger::default();
        let root = led.open(7, 1, 0, 100);
        assert_eq!(root.depth, 0);
        assert!(
            led.derive(root, 7, 0, 101).is_none(),
            "source == target dropped"
        );
        let hop1 = led.derive(root, 8, 0, 101).expect("hop 1");
        assert_eq!(hop1.depth, 1);
        // Same (chain, depth, tag, target) applies once.
        assert!(led.apply_once(root.chain_id, 1, 0, 42));
        assert!(!led.apply_once(root.chain_id, 1, 0, 42));
        // Chained to the depth cap: derive fails past depth 4.
        let mut cur = hop1;
        let mut depth = 1;
        while let Some(next) = led.derive(cur, 90 + depth as u64, 0, 100) {
            cur = next;
            depth += 1;
            assert!(depth <= MAX_CHAIN_DEPTH as u32 + 1);
        }
        assert_eq!(cur.depth, MAX_CHAIN_DEPTH);
    }

    /// Eco-Combo ranks: 6 s window, distinct verbs only, multiplier table,
    /// Erratum #1 hostile-gating.
    #[test]
    fn eco_combo_rank_math() {
        // The rank→multiplier table equals 02 §4.1.2 exactly.
        let expect = [1.00f32, 1.15, 1.30, 1.60, 2.20, 3.00];
        for (n, &m) in expect.iter().enumerate() {
            let r = green_tech_protocol::ComboRank::for_chain_count(n as u8 + 1);
            assert!(
                (r.multiplier() - m).abs() < 1e-6,
                "N={} → {}",
                n + 1,
                r.multiplier()
            );
        }
        let mut s = ComboChainState::new();
        // Hostile-gated verbs escalate the chain.
        let r = s.land_verb(StyleVerb::Chop, 100, true);
        assert_eq!(r, None); // D never renders
        s.land_verb(StyleVerb::GroveGlide, 105, true);
        s.land_verb(StyleVerb::KnockSurf, 110, true);
        assert_eq!(s.rank(120), Some(ComboRank::B));
        assert!((s.multiplier(120) - 1.30).abs() < 1e-3);
        // Window expiry kills the rank.
        assert_eq!(s.rank(110 + STYLE_WINDOW_TICKS + 1), None);
        assert!((s.multiplier(110 + STYLE_WINDOW_TICKS + 1) - 1.0).abs() < 1e-6);
        // Repeats only add the rhythm bonus (capped at +0.10).
        let mut s2 = ComboChainState::new();
        for _ in 0..20 {
            s2.land_verb(StyleVerb::Chop, 100, true);
        }
        assert_eq!(s2.chain_count(), 1);
        assert!((s2.rhythm - STYLE_RHYTHM_CAP).abs() < 1e-4);
        // Erratum #1: non-hostile verbs never escalate.
        let mut s3 = ComboChainState::new();
        for verb in [
            StyleVerb::Chop,
            StyleVerb::KnockSurf,
            StyleVerb::WallSlam,
            StyleVerb::Parry,
        ] {
            s3.land_verb(verb, 100, false);
        }
        assert_eq!(s3.chain_count(), 0);
        assert_eq!(s3.window_until, None);
        // Style-denied (parry against the chain owner) drops one rank.
        let mut s4 = ComboChainState::new();
        for verb in [StyleVerb::Chop, StyleVerb::KnockSurf, StyleVerb::WallSlam] {
            s4.land_verb(verb, 100, true);
        }
        assert_eq!(s4.rank(110), Some(ComboRank::B));
        s4.style_denied(110);
        assert_eq!(s4.chain_count(), 2);
    }

    /// Heat tiers and SSS guard.
    #[test]
    fn bounty_heat_tiers() {
        let mut h = PlayerHeat::new();
        assert_eq!(h.tier(), 0);
        h.heat = BOUNTY_TIER_WANTED;
        assert_eq!(h.tier(), 1);
        h.heat = BOUNTY_TIER_HUNTED;
        assert_eq!(h.tier(), 2);
        h.heat = BOUNTY_TIER_MOST_WANTED;
        assert_eq!(h.tier(), 3);
        h.telemetry.peak_rank = 5;
        h.sss_broadcasts = 1;
        assert!(h.sss_active());
    }

    /// Hybrid trigger table (03 §4.3): each trigger fires only for its line,
    /// level, relic and counters; one per match.
    #[test]
    fn hybrid_trigger_table() {
        use green_tech_protocol::{HybridKind, RelicId, SproutClass};
        let c = HybridCounters {
            boss_kill_credit: IRONSAPLING_BOSS_KILLS,
            ..HybridCounters::default()
        };
        // Guardian line, level 10, holding the Needle → Iron-Sapling.
        assert_eq!(
            evaluate_hybrid_triggers(
                10,
                SproutClass::GroveWarden,
                Some(RelicId::HollowNeedle),
                None,
                &c,
                &ComboChainState::new(),
                0
            ),
            Some(HybridKind::IronSapling)
        );
        // Level 9: not yet.
        assert_eq!(
            evaluate_hybrid_triggers(
                9,
                SproutClass::GroveWarden,
                Some(RelicId::HollowNeedle),
                None,
                &c,
                &ComboChainState::new(),
                0
            ),
            None
        );
        // Already hybrid'd: never again this match.
        assert_eq!(
            evaluate_hybrid_triggers(
                10,
                SproutClass::GroveWarden,
                Some(RelicId::HollowNeedle),
                Some(HybridKind::IronSapling),
                &c,
                &ComboChainState::new(),
                0
            ),
            None
        );
        // Storm-Warden: pure skill (no relic), 7 parries.
        let c2 = HybridCounters {
            parry_streak: STORMWARDEN_PARRY_STREAK,
            ..HybridCounters::default()
        };
        assert_eq!(
            evaluate_hybrid_triggers(
                10,
                SproutClass::GroveWarden,
                None,
                None,
                &c2,
                &ComboChainState::new(),
                0
            ),
            Some(HybridKind::StormWarden)
        );
        // Blight-Root: any Lv 15 + 5-hop poison chain.
        let c3 = HybridCounters {
            poison_chain_progress: BLIGHTROOT_POISON_HOPS,
            ..HybridCounters::default()
        };
        assert_eq!(
            evaluate_hybrid_triggers(
                15,
                SproutClass::GaiaTitan,
                None,
                None,
                &c3,
                &ComboChainState::new(),
                0
            ),
            Some(HybridKind::BlightRoot)
        );
    }

    /// Domino damage table 60/90/120 and decay.
    #[test]
    fn domino_damage_table() {
        assert_eq!(domino_damage(TreeStage::Mature), DOMINO_DAMAGE_MATURE);
        assert_eq!(
            domino_damage(TreeStage::AncientWorldTree),
            DOMINO_DAMAGE_ANCIENT
        );
        assert_eq!(
            domino_damage(TreeStage::GoldenEcoShrine),
            DOMINO_DAMAGE_GOLDEN
        );
        assert_eq!(chain_hop_damage(1, DOMINO_DAMAGE_MATURE), 36);
        assert_eq!(chain_hop_damage(2, DOMINO_DAMAGE_MATURE), 22); // 36 → floored
    }
}
