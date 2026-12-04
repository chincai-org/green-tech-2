//! The Cryptid Director — 12 living cryptids + 11 charms, un-campable by
//! construction (`03` §3, `05` §2.1).
//!
//! Owns ALL cryptid state. The 7 anti-camp invariants:
//! 1. ≤ 3 concurrent cryptids map-wide.
//! 2. Never spawns within 20 tiles of any player.
//! 3. Spawn is condition-gated (state predicates), never timer-farmed.
//! 4. Dwell leash 15..150 s + a 90 s per-kind cooldown after despawn.
//! 5. Once-per-player-per-match guaranteed reward (12-bit claim set).
//! 6. Loud and law-bound: combat effects enter the chain ledger at depth 0
//!    for the beneficiary once; no cryptid effect procs another cryptid
//!    effect; nothing alters Fever bands directly.
//! 7. Zero new trust surfaces: captures resolved by server-side melee
//!    checks.
//!
//! The director no-ops when zero humans are connected (bot-only lobbies
//! stay timing-stable for `headless_bot_arena_3000_ticks`).

use green_tech_protocol::{CharmId, ClimateEvent, CryptidKind};

use crate::config::*;

/// One live cryptid in the world (an `EntityKind::Cryptid` body carries the
/// director's per-entity state here).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CryptidState {
    pub kind: CryptidKind,
    /// Lifecycle phase: 0 spawning, 1 active, 2 fading.
    pub phase: u8,
    /// Dwell leash expiry tick (despawn).
    pub dwell_until: u64,
}

/// The director's world state (fully hashed into `state_hash()`).
#[derive(Debug, Clone, Default)]
pub struct CryptidDirector {
    /// Live cryptids keyed by their entity id.
    pub live: std::collections::BTreeMap<u64, CryptidState>,
    /// Per-kind cooldown-until ticks (after despawn).
    pub kind_cooldown_until: [u64; 12],
    /// Humans connected (the no-op gate).
    pub humans_connected: bool,
}

impl CryptidDirector {
    fn kind_index(kind: CryptidKind) -> usize {
        kind as usize
    }

    /// Live count (invariant 1).
    pub fn live_count(&self) -> usize {
        self.live.len()
    }

    /// Spawn-gate predicate for each kind (invariant 3: state-gated, never
    /// timer-farmed). `local_fever_c` is the micro-climate overlay reading
    /// at the candidate spawn site.
    pub fn can_spawn(
        &self,
        kind: CryptidKind,
        event: ClimateEvent,
        local_fever_c: f32,
        tick: u64,
    ) -> bool {
        if self.live.len() >= CRYPTID_MAX_ACTIVE {
            return false; // invariant 1
        }
        if tick < self.kind_cooldown_until[Self::kind_index(kind)] {
            return false; // invariant 4: per-kind 90 s floor
        }
        // Per-kind player caps (03 §3.3 matrix).
        let already = self.live.values().any(|c| c.kind == kind);
        match kind {
            CryptidKind::ZharPtitsa => {
                !already && (event == ClimateEvent::SmogHaze || local_fever_c >= 23.5)
            }
            CryptidKind::BabaYagaHut => {
                !already && matches!(event, ClimateEvent::Cool | ClimateEvent::GaiaBloom)
            }
            CryptidKind::Rusalka => {
                self.live
                    .values()
                    .filter(|c| c.kind == CryptidKind::Rusalka)
                    .count()
                    < 2
                    && matches!(
                        event,
                        ClimateEvent::AcidRain | ClimateEvent::ClimateCatastrophe
                    )
            }
            CryptidKind::KoscheiDuck => !already,
            CryptidKind::Domovoi => {
                self.live
                    .values()
                    .filter(|c| c.kind == CryptidKind::Domovoi)
                    .count()
                    < 2
            }
            CryptidKind::AlbinoStag => !already && event == ClimateEvent::GaiaBloom,
            CryptidKind::BeetleSwarm => !already,
            CryptidKind::MeteorCrater => {
                !already
                    && (event == ClimateEvent::MegaLumberjackBoss
                        || event == ClimateEvent::ClimateCatastrophe)
            }
            CryptidKind::GhostSapling => true, // supply-driven (deaths)
            CryptidKind::LeshyShadow => !already,
            CryptidKind::Sirin => !already && event == ClimateEvent::SmogHaze,
            CryptidKind::Vodyanoy => {
                !already && event == ClimateEvent::AcidRain && local_fever_c >= 24.0
            }
        }
    }

    /// Registers a cryptid spawn (invariant 1 enforced again).
    pub fn on_spawn(
        &mut self,
        entity_id: u64,
        kind: CryptidKind,
        dwell_secs: f32,
        tick: u64,
    ) -> bool {
        if self.live.len() >= CRYPTID_MAX_ACTIVE {
            return false;
        }
        self.live.insert(
            entity_id,
            CryptidState {
                kind,
                phase: 1,
                dwell_until: tick + (dwell_secs * 30.0) as u64,
            },
        );
        true
    }

    /// Despawn resolution: frees the slot and arms the per-kind cooldown
    /// (invariant 4).
    pub fn on_despawn(&mut self, entity_id: u64, tick: u64) -> Option<CryptidKind> {
        let state = self.live.remove(&entity_id)?;
        self.kind_cooldown_until[Self::kind_index(state.kind)] = tick + CRYPTID_KIND_COOLDOWN_TICKS;
        Some(state.kind)
    }

    /// The 12-bit claim check (invariant 5): guaranteed rewards are
    /// once-per-player-per-match; secondary contacts yield XP only.
    pub fn reward_already_claimed(&self, claimed: u16, kind: CryptidKind) -> bool {
        claimed & (1 << Self::kind_index(kind)) != 0
    }

    /// Dwell ticks remaining (fading when ≤ 10 s / 300 ticks).
    pub fn dwell_remaining(&self, entity_id: u64, tick: u64) -> Option<u64> {
        self.live
            .get(&entity_id)
            .map(|c| c.dwell_until.saturating_sub(tick))
    }

    /// FNV-1a hash contribution (full director state, deterministic order).
    pub fn state_hash(&self, h: &mut crate::rng::Fnv1a) {
        h.write_bool(self.humans_connected);
        h.write_u64(self.live.len() as u64);
        for (&id, c) in &self.live {
            h.write_u64(id);
            h.write_u64(c.kind as u64);
            h.write_u64(c.phase as u64);
            h.write_u64(c.dwell_until);
        }
        for &cd in &self.kind_cooldown_until {
            h.write_u64(cd);
        }
    }
}

/// Dwell leash per kind (`03` §3.3 matrix; 15..150 s).
pub fn dwell_secs(kind: CryptidKind) -> f32 {
    match kind {
        CryptidKind::ZharPtitsa => 60.0,
        CryptidKind::BabaYagaHut => 150.0,
        CryptidKind::Rusalka => 90.0,
        CryptidKind::KoscheiDuck => 90.0,
        CryptidKind::Domovoi => 150.0, // tenant (∞ while the base stands)
        CryptidKind::AlbinoStag => 45.0,
        CryptidKind::BeetleSwarm => 75.0,
        CryptidKind::MeteorCrater => 90.0,
        CryptidKind::GhostSapling => 15.0,
        CryptidKind::LeshyShadow => 60.0,
        CryptidKind::Sirin => 90.0,
        CryptidKind::Vodyanoy => 90.0,
    }
}

/// The charm a cryptid's guaranteed reward grants (`03` §3.4).
pub fn reward_charm(kind: CryptidKind) -> Option<CharmId> {
    match kind {
        CryptidKind::ZharPtitsa => None, // Frenzy + feathers + the molt relic
        CryptidKind::BabaYagaHut => None, // the relic triad
        CryptidKind::Rusalka => Some(CharmId::WaterSilk),
        CryptidKind::KoscheiDuck => Some(CharmId::IronNeedle),
        CryptidKind::Domovoi => Some(CharmId::HearthCharm),
        CryptidKind::AlbinoStag => Some(CharmId::StagGrace),
        CryptidKind::BeetleSwarm => Some(CharmId::BeetleHusk),
        CryptidKind::MeteorCrater => Some(CharmId::MeteoriteSprout),
        CryptidKind::GhostSapling => Some(CharmId::GhostRoot),
        CryptidKind::LeshyShadow => Some(CharmId::LeshyWhistle),
        CryptidKind::Sirin => Some(CharmId::DarkFeather),
        CryptidKind::Vodyanoy => Some(CharmId::VodyanoyScale),
    }
}

/// Charm duration in ticks (match-long = None).
pub fn charm_duration(charm: CharmId) -> Option<u64> {
    match charm {
        CharmId::WaterSilk => Some(90 * 30),
        CharmId::Comb => Some(60 * 30),
        CharmId::IronNeedle => Some(120 * 30),
        CharmId::HearthCharm => Some(90 * 30),
        CharmId::StagGrace => Some(60 * 30),
        CharmId::BeetleHusk => None,      // match-long
        CharmId::LeshyWhistle => Some(1), // one use
        CharmId::DarkFeather => None,     // match-long
        CharmId::VodyanoyScale => Some(90 * 30),
        CharmId::GhostRoot => Some(60 * 30),
        CharmId::MeteoriteSprout => Some(1), // one use
    }
}

/// Lightweight deterministic biome gate (`03` §3.1 / `09` §1.1–1.2): a pure
/// function of the world seed and position. The legacy 200×200 biome map
/// is the Heartland, embedded at tile offset `(+56, +56)` inside the
/// 320×320 grid; the three "claw" bands around it are the frontier
/// regions (Thunder Ridge, Sunken Salt-Flats, Rail-Scar) and the 12-tile
/// outer ring is the Coastal Fringe (the Sea Ring).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Biome {
    CoastalFringe,
    DeepGrove,
    MarshHollows,
    AshenClearings,
    /// Perun's Thunder Ridge (NW/N claw, `09` §1.2 #5).
    ThunderRidge,
    /// The Sunken Salt-Flats (NE/E claw, `09` §1.2 #6).
    SunkenSaltFlats,
    /// Koschei's Rail-Scar (SW/S/SE claw, `09` §1.2 #7).
    RailScar,
}

/// `biome_at_v2` (`09` §1.1–1.2): the 320×320 seven-region map.
pub fn biome_at(seed: u64, tx: u16, ty: u16) -> Biome {
    // 1. The Sea Ring (outer 12-tile coastal fringe).
    if tx < 12 || ty < 12 || tx >= 308 || ty >= 308 {
        return Biome::CoastalFringe;
    }
    // 2. The Heartland: the legacy 200×200 biome map at offset (+56, +56)
    //    (local coordinates lx = tx - 56, ly = ty - 56 in 0..200).
    if (56..256).contains(&tx) && (56..256).contains(&ty) {
        let lx = tx - 56;
        let ly = ty - 56;
        let mx = lx >= 100;
        let my = ly >= 100;
        return match (mx, my) {
            (false, false) | (true, false) => Biome::DeepGrove,
            (true, true) => Biome::MarshHollows,
            (false, true) => {
                // South-west block: Ashen vs Marsh split by the seed's parity.
                if seed.is_multiple_of(2) {
                    Biome::AshenClearings
                } else {
                    Biome::MarshHollows
                }
            }
        };
    }
    // 5. Perun's Thunder Ridge (NW/N claw).
    if ((12..56).contains(&tx) && (12..160).contains(&ty))
        || ((12..56).contains(&ty) && (56..176).contains(&tx))
    {
        return Biome::ThunderRidge;
    }
    // 6. The Sunken Salt-Flats (NE/E claw).
    if ((256..308).contains(&tx) && (12..176).contains(&ty))
        || ((12..56).contains(&ty) && (176..256).contains(&tx))
    {
        return Biome::SunkenSaltFlats;
    }
    // 7. Koschei's Rail-Scar (SW/S/SE claw: everything else).
    Biome::RailScar
}

/// Snapshot label for a cryptid entity (rendered as `"???"` until first
/// sighting client-side; the name is the discovered label).
pub fn cryptid_label(kind: green_tech_protocol::CryptidKind) -> String {
    kind.name().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `cryptid_anti_camp_invariants` (03 §3.1, §8.7): ≤ 3 concurrent,
    /// kind cooldown floor, once-per-player lock, spawn gates.
    #[test]
    fn anti_camp_invariants() {
        let mut d = CryptidDirector::default();
        // Invariant 1: at most 3 concurrent.
        let kinds = [
            CryptidKind::ZharPtitsa,
            CryptidKind::BabaYagaHut,
            CryptidKind::AlbinoStag,
        ];
        for (i, k) in kinds.into_iter().enumerate() {
            assert!(d.on_spawn(i as u64, k, 60.0, 0));
        }
        assert!(
            !d.on_spawn(99, CryptidKind::KoscheiDuck, 90.0, 0),
            "max 3 concurrent"
        );
        // Invariant 4: despawn arms the 90 s per-kind cooldown.
        assert_eq!(d.on_despawn(0, 10), Some(CryptidKind::ZharPtitsa));
        assert!(d.live_count() == 2);
        // Zhar-Ptitsa is cooling down (gate refuses).
        assert!(!d.can_spawn(CryptidKind::ZharPtitsa, ClimateEvent::SmogHaze, 24.0, 10));
        // Past the cooldown the gate reopens (smog active).
        assert!(d.can_spawn(
            CryptidKind::ZharPtitsa,
            ClimateEvent::SmogHaze,
            24.0,
            10 + CRYPTID_KIND_COOLDOWN_TICKS + 1
        ));
        // Invariant 5: once-per-player reward lock via the claim bits.
        let mut claimed = 0u16;
        assert!(!d.reward_already_claimed(claimed, CryptidKind::AlbinoStag));
        claimed |= 1 << CryptidDirector::kind_index(CryptidKind::AlbinoStag);
        assert!(d.reward_already_claimed(claimed, CryptidKind::AlbinoStag));
        assert!(!d.reward_already_claimed(claimed, CryptidKind::Sirin));
    }

    /// Spawn predicates are state-gated (invariant 3): no amount of waiting
    /// produces a cryptid when the predicate is false.
    #[test]
    fn spawn_predicates_state_gated() {
        let d = CryptidDirector::default();
        // Stag needs Gaia Bloom.
        assert!(!d.can_spawn(
            CryptidKind::AlbinoStag,
            ClimateEvent::SmogHaze,
            20.0,
            u64::MAX / 2
        ));
        assert!(d.can_spawn(CryptidKind::AlbinoStag, ClimateEvent::GaiaBloom, 15.0, 0));
        // Vodyanoy needs deep Acid Rain fever.
        assert!(!d.can_spawn(CryptidKind::Vodyanoy, ClimateEvent::AcidRain, 23.0, 0));
        assert!(d.can_spawn(CryptidKind::Vodyanoy, ClimateEvent::AcidRain, 24.0, 0));
        // Sirin needs Smog Haze.
        assert!(!d.can_spawn(CryptidKind::Sirin, ClimateEvent::GaiaBloom, 15.0, 0));
        assert!(d.can_spawn(CryptidKind::Sirin, ClimateEvent::SmogHaze, 22.0, 0));
    }

    /// Dwell leashes sit in the 15..150 s band; the charm table is total.
    #[test]
    fn dwell_and_charm_tables() {
        for i in 0..12 {
            let kind = kind_from_index(i);
            let d = dwell_secs(kind);
            assert!((15.0..=150.0).contains(&d), "{kind:?} dwell {d}");
            let _ = reward_charm(kind);
        }
        assert_eq!(reward_charm(CryptidKind::Rusalka), Some(CharmId::WaterSilk));
        assert_eq!(reward_charm(CryptidKind::ZharPtitsa), None);
    }

    fn kind_from_index(i: usize) -> CryptidKind {
        use CryptidKind::*;
        const ALL: [CryptidKind; 12] = [
            ZharPtitsa,
            BabaYagaHut,
            Rusalka,
            KoscheiDuck,
            Domovoi,
            AlbinoStag,
            BeetleSwarm,
            MeteorCrater,
            GhostSapling,
            LeshyShadow,
            Sirin,
            Vodyanoy,
        ];
        ALL[i]
    }

    /// The biome gate is a pure function of (seed, position) and covers all
    /// seven 320×320 regions (`09` §1.1–1.2).
    #[test]
    fn biome_gate_is_pure() {
        // The Sea Ring.
        assert_eq!(biome_at(7, 0, 0), Biome::CoastalFringe);
        assert_eq!(biome_at(7, 310, 310), Biome::CoastalFringe);
        assert_eq!(biome_at(7, 160, 5), Biome::CoastalFringe);
        // Perun's Thunder Ridge (NW/N claw).
        assert_eq!(biome_at(7, 50, 50), Biome::ThunderRidge);
        assert_eq!(biome_at(7, 30, 100), Biome::ThunderRidge);
        assert_eq!(biome_at(7, 100, 30), Biome::ThunderRidge);
        // The Sunken Salt-Flats (NE/E claw).
        assert_eq!(biome_at(7, 300, 100), Biome::SunkenSaltFlats);
        assert_eq!(biome_at(7, 200, 30), Biome::SunkenSaltFlats);
        // Koschei's Rail-Scar (SW/S/SE claw).
        assert_eq!(biome_at(7, 30, 300), Biome::RailScar);
        assert_eq!(biome_at(7, 300, 300), Biome::RailScar);
        assert_eq!(biome_at(7, 30, 250), Biome::RailScar);
        // Heartland (legacy 200×200 at +56, +56).
        assert_eq!(biome_at(7, 100, 100), Biome::DeepGrove);
        assert_eq!(biome_at(7, 250, 100), Biome::DeepGrove);
        assert_eq!(biome_at(7, 200, 200), biome_at(8, 200, 200));
        assert_eq!(biome_at(8, 200, 200), Biome::MarshHollows);
        assert_eq!(biome_at(7, 200, 200), Biome::MarshHollows);
        // SW block flips on seed parity (same position).
        assert_eq!(biome_at(8, 100, 200), Biome::AshenClearings);
        assert_eq!(biome_at(7, 100, 200), Biome::MarshHollows);
        // Same seed ⇒ same biome everywhere (determinism).
        for tx in (0..320).step_by(17) {
            for ty in (0..320).step_by(23) {
                assert_eq!(biome_at(42, tx, ty), biome_at(42, tx, ty));
            }
        }
    }
}
