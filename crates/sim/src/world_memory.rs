//! Loop 1 world-memory primitives (`09` §1.4, `09-LOOP-WORKFLOW` Loop 1):
//! `WorldMemory`, `QuestEcho`, `TimeOfDay`, `MoonPhase`, and `RiteRecord`.
//!
//! All state here is a pure function of `(seed, tick, ordered input stream)`
//! (Q9-1), written only at event sites (zero per-tick cost), hashed into
//! `World::state_hash()`, and bot-inert: bots never raise echoes or progress
//! rites (Q9-7), so `headless_bot_arena_3000_ticks` stays timing-stable.

use crate::rng::Fnv1a;

/// Match-scoped coarse event bits & counts (boss deaths, shrine stages,
/// parry counts, Firebird flight, trees burned). Zero tick cost; written at
/// event sites, hashed in `state_hash()` (`09` §1.4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorldMemory {
    /// Coarse one-shot / tiered event bits.
    pub flags: u64,
    /// Coarse event counters (boss deaths, parries, trees burned, ...).
    pub counters: [u16; 8],
}

impl WorldMemory {
    /// FNV-1a hash contribution (deterministic order).
    pub fn state_hash(&self, h: &mut Fnv1a) {
        h.write_u64(self.flags);
        for &c in &self.counters {
            h.write_u16(c);
        }
    }
}

/// 90 s anti-farm cooldown per resonance thread (2,700 ticks at 30 TPS).
pub const ECHO_COOLDOWN_TICKS: u64 = 2_700;

/// Idle decay period: 1 resonance bit / 3,600 ticks (2 min) when a thread
/// has not been raised (`09` §1.4 QuestEcho).
pub const ECHO_DECAY_TICKS: u64 = 3_600;

/// Per-thread match-wide resonance meter (`09` §1.4 `QuestEcho`): raised by
/// any player's qualifying deed (90 s anti-farm cooldown per thread),
/// decaying 1 bit / 2 min if idle. At `>= 3` NPC murmurs deepen and torn
/// signposts restore words; at `>= 6` the thread's capstone signpost arms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestEcho {
    /// Resonance level per thread (`0..=6+`).
    pub resonance: [u8; 6],
    /// Last tick each thread was raised (cooldown + idle bookkeeping).
    pub last_raised_tick: [u64; 6],
    /// Last tick any decay pass ran.
    pub last_decay_tick: u64,
}

impl Default for QuestEcho {
    fn default() -> Self {
        QuestEcho {
            resonance: [0; 6],
            last_raised_tick: [0; 6],
            last_decay_tick: 0,
        }
    }
}

impl QuestEcho {
    /// Attempts to raise `thread_idx` resonance by 1 at `tick`. Returns the
    /// new level, or `None` when the thread is on its 90 s anti-farm
    /// cooldown. Threads never exceed the capstone level (6).
    pub fn raise(&mut self, thread_idx: usize, tick: u64) -> Option<u8> {
        let last = self.last_raised_tick[thread_idx];
        if last != 0 && tick < last + ECHO_COOLDOWN_TICKS {
            return None; // anti-farm cooldown
        }
        let r = &mut self.resonance[thread_idx];
        if *r < 6 {
            *r += 1;
        }
        self.last_raised_tick[thread_idx] = tick;
        Some(self.resonance[thread_idx])
    }

    /// Decays every thread 1 bit per 3,600 ticks (2 min) of idleness. Pure
    /// function of `tick`; call once per second at most (1 Hz evaluation).
    pub fn tick_decay(&mut self, tick: u64) {
        if tick < self.last_decay_tick + ECHO_DECAY_TICKS {
            return;
        }
        self.last_decay_tick = tick;
        for (i, &raised) in self.last_raised_tick.iter().enumerate() {
            // Threads raised within the last decay window stay warm; only
            // idle threads decay. A never-raised thread (last == 0) has
            // nothing to lose.
            if raised != 0 && tick >= raised + ECHO_DECAY_TICKS {
                self.resonance[i] = self.resonance[i].saturating_sub(1);
            }
        }
    }

    /// FNV-1a hash contribution (deterministic order).
    pub fn state_hash(&self, h: &mut Fnv1a) {
        for &r in &self.resonance {
            h.write_u8(r);
        }
        for &t in &self.last_raised_tick {
            h.write_u64(t);
        }
        h.write_u64(self.last_decay_tick);
    }
}

/// The 20-min day cycle: 36,000 ticks at 30 TPS (`09` §1.4 TimeOfDay).
pub const DAY_CYCLE_TICKS: u64 = 36_000;

/// Time of day, derived deterministically from `world.tick`
/// (`09` §1.4): a 36,000-tick (20-min) cycle split into four phases
/// (Dawn 0..9_000, Day 9_000..18_000, Dusk 18_000..27_000, Night
/// 27_000..36_000).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl TimeOfDay {
    /// Pure function of `tick` (Q9-1).
    pub fn from_tick(tick: u64) -> TimeOfDay {
        match tick % DAY_CYCLE_TICKS {
            0..=8_999 => TimeOfDay::Dawn,
            9_000..=17_999 => TimeOfDay::Day,
            18_000..=26_999 => TimeOfDay::Dusk,
            _ => TimeOfDay::Night,
        }
    }
}

/// The 8-phase moon (`09` §1.4 MoonPhase): one full lunar cycle spans
/// 8 day-cycles (288,000 ticks = 2 h 40 min of match time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoonPhase(pub u8);

/// One full moon cycle, in ticks (8 day cycles × 36,000).
pub const MOON_CYCLE_TICKS: u64 = 8 * DAY_CYCLE_TICKS;

impl MoonPhase {
    /// Pure function of `tick` (Q9-1): phase `0..=7`.
    pub fn from_tick(tick: u64) -> MoonPhase {
        // Each phase lasts one day-cycle; the phase advances at day rollover
        // so a full day shares one moon.
        MoonPhase(((tick / DAY_CYCLE_TICKS) % 8) as u8)
    }
}

/// Per-player rite tracking (`09` §1.4 `RiteRecord`, ≤ 8 bytes): the
/// deterministic strain/hybrid/relic rite stage machine state. Default
/// empty on every player (humans and bots alike); bots never advance a
/// rite (Q9-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiteRecord {
    pub rite_id: u8,
    pub stage: u8,
    /// Rite-local echo/step timer in ticks (wraps at u16).
    pub echo_timer: u16,
    /// Anchor tile the rite is bound to (shrine, bowl, stump, ...).
    pub anchor: Option<(u16, u16)>,
}

impl RiteRecord {
    /// FNV-1a hash contribution.
    pub fn state_hash(&self, h: &mut Fnv1a) {
        h.write_u8(self.rite_id);
        h.write_u8(self.stage);
        h.write_u16(self.echo_timer);
        h.write_bool(self.anchor.is_some());
        if let Some((tx, ty)) = self.anchor {
            h.write_u16(tx);
            h.write_u16(ty);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `QuestEcho::raise` enforces the 90 s (2,700-tick) anti-farm cooldown
    /// per thread and caps at 6 (`09` §1.4).
    #[test]
    fn quest_echo_cooldown() {
        let mut q = QuestEcho::default();
        // First raise always lands.
        assert_eq!(q.raise(0, 100), Some(1));
        // Within 2,700 ticks: refused.
        assert_eq!(q.raise(0, 2_799), None);
        assert_eq!(q.resonance[0], 1);
        // At cooldown expiry: lands.
        assert_eq!(q.raise(0, 100 + ECHO_COOLDOWN_TICKS), Some(2));
        // Threads cool down independently.
        assert_eq!(q.raise(1, 101), Some(1));
        assert_eq!(q.raise(2, 102), Some(1));
        assert_eq!(q.resonance, [2, 1, 1, 0, 0, 0]);
        // The capstone level (6) saturates.
        for k in 0..10u64 {
            q.raise(3, 1_000 + k * (ECHO_COOLDOWN_TICKS + 1));
        }
        assert_eq!(q.resonance[3], 6);
        // Past the cooldown the raise succeeds but the level stays capped.
        assert_eq!(q.raise(3, u64::MAX), Some(6));
        assert_eq!(q.resonance[3], 6);
    }

    /// `QuestEcho::tick_decay` removes 1 resonance bit per 3,600 ticks
    /// (2 min) of idleness, and only for idle threads.
    #[test]
    fn quest_echo_decay() {
        let mut q = QuestEcho::default();
        q.raise(0, 10);
        q.raise(1, 10);
        q.raise(1, 10 + ECHO_COOLDOWN_TICKS + 1); // thread 1 at 2 (tick 2_711)
        q.raise(2, 10);
        // Decay passes before the window do nothing.
        q.tick_decay(3_599);
        assert_eq!(q.resonance, [1, 2, 1, 0, 0, 0]);
        // One full window in: threads idle ≥ 3,600 ticks decay; thread 1
        // was re-raised at 2_711 and stays warm.
        q.tick_decay(3_610);
        assert_eq!(q.resonance, [0, 2, 0, 0, 0, 0]);
        // A freshly raised thread stays warm through the next pass…
        q.raise(4, 3_615);
        q.tick_decay(3_610 + 3_599);
        assert_eq!(q.resonance, [0, 2, 0, 0, 1, 0]);
        // …and decays only after its own 2 min of idleness (thread 1 also
        // ages past its window in the meantime).
        q.tick_decay(7_210);
        assert_eq!(q.resonance, [0, 1, 0, 0, 1, 0]);
        q.tick_decay(7_210 + ECHO_DECAY_TICKS);
        assert_eq!(q.resonance, [0, 0, 0, 0, 0, 0]);
        // Resonance never goes below zero.
        q.tick_decay(u64::MAX);
        assert!(q.resonance.iter().all(|&r| r == 0));
    }

    /// `TimeOfDay` is a pure 36,000-tick (20-min) function of `tick`.
    #[test]
    fn time_of_day_determinism() {
        assert_eq!(TimeOfDay::from_tick(0), TimeOfDay::Dawn);
        assert_eq!(TimeOfDay::from_tick(8_999), TimeOfDay::Dawn);
        assert_eq!(TimeOfDay::from_tick(9_000), TimeOfDay::Day);
        assert_eq!(TimeOfDay::from_tick(17_999), TimeOfDay::Day);
        assert_eq!(TimeOfDay::from_tick(18_000), TimeOfDay::Dusk);
        assert_eq!(TimeOfDay::from_tick(26_999), TimeOfDay::Dusk);
        assert_eq!(TimeOfDay::from_tick(27_000), TimeOfDay::Night);
        assert_eq!(TimeOfDay::from_tick(35_999), TimeOfDay::Night);
        // The cycle repeats exactly.
        assert_eq!(TimeOfDay::from_tick(36_000), TimeOfDay::Dawn);
        assert_eq!(TimeOfDay::from_tick(36_000 + 12_000), TimeOfDay::Day);
        assert_eq!(
            TimeOfDay::from_tick(7 * DAY_CYCLE_TICKS + 30_000),
            TimeOfDay::Night
        );
        // Pure function of tick: identical inputs, identical outputs.
        for t in (0..80_000u64).step_by(977) {
            assert_eq!(TimeOfDay::from_tick(t), TimeOfDay::from_tick(t));
        }
    }

    /// `MoonPhase` is a pure 8-phase function of `tick`, one phase per day
    /// cycle.
    #[test]
    fn moon_phase_determinism() {
        assert_eq!(MoonPhase::from_tick(0), MoonPhase(0));
        assert_eq!(MoonPhase::from_tick(DAY_CYCLE_TICKS - 1), MoonPhase(0));
        assert_eq!(MoonPhase::from_tick(DAY_CYCLE_TICKS), MoonPhase(1));
        assert_eq!(MoonPhase::from_tick(7 * DAY_CYCLE_TICKS), MoonPhase(7));
        assert_eq!(MoonPhase::from_tick(MOON_CYCLE_TICKS), MoonPhase(0));
        assert_eq!(MoonPhase::from_tick(MOON_CYCLE_TICKS + 1), MoonPhase(0));
        // Every phase lands in 0..=7 for a full lunar cycle.
        for t in 0..MOON_CYCLE_TICKS {
            let MoonPhase(p) = MoonPhase::from_tick(t);
            assert!(p < 8);
            assert_eq!(p as u64, (t / DAY_CYCLE_TICKS) % 8);
        }
    }

    /// `WorldMemory` and `RiteRecord` hash every field they expose.
    #[test]
    fn world_memory_and_rite_record_hashes() {
        let mut h = crate::rng::Fnv1a::new();
        WorldMemory::default().state_hash(&mut h);
        let empty = h.hash;

        let mut h2 = crate::rng::Fnv1a::new();
        let mut wm = WorldMemory::default();
        wm.flags = 0xDEAD_BEEF;
        wm.counters[7] = 12;
        wm.state_hash(&mut h2);
        assert_ne!(empty, h2.hash, "field changes move the hash");

        let mut h3 = crate::rng::Fnv1a::new();
        let mut h4 = crate::rng::Fnv1a::new();
        RiteRecord {
            rite_id: 3,
            stage: 2,
            echo_timer: 900,
            anchor: Some((120, 240)),
        }
        .state_hash(&mut h3);
        RiteRecord {
            rite_id: 3,
            stage: 2,
            echo_timer: 900,
            anchor: Some((121, 240)),
        }
        .state_hash(&mut h4);
        assert_ne!(h3.hash, h4.hash, "anchor moves the hash");
    }
}
