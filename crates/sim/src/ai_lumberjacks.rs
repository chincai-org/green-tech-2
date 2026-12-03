//! Escalating Lumberjack wave director (`DESIGN.md` §5.2): spawns Regular
//! Lumberjacks, Chainsaw Brutes, Bulldozer Mechs, the CEO Polluter Boss, and
//! the Mega-Lumberjack based on match time, carbon, and temperature.

use green_tech_protocol::{EntityKind, TILE_SIZE};

use crate::config::*;
use crate::rng::Rng;

/// Spawn criteria for each escalation tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveDirector {
    /// Match time (seconds).
    pub time_secs: f32,
    /// Counts of live lumberjack-faction entities by kind.
    pub counts: [u32; 5],
    /// Live Pyro-Sawyers (tracked separately; capped).
    pub active_pyros: usize,
    /// Live Shield Harvesters (tracked separately; capped).
    pub active_harvesters: usize,
    /// Seconds until the next periodic CEO spawn check.
    pub next_ceo_check: f32,
    /// Mega-Lumberjack wave in progress.
    pub mega_wave_active: bool,
}

pub const LJ_REGULAR: usize = 0;
pub const LJ_BRUTE: usize = 1;
pub const LJ_BULLDOZER: usize = 2;
pub const LJ_CEO: usize = 3;
pub const LJ_MEGA: usize = 4;

impl Default for WaveDirector {
    fn default() -> Self {
        Self::new()
    }
}

impl WaveDirector {
    pub fn new() -> Self {
        WaveDirector {
            time_secs: 0.0,
            counts: [0; 5],
            active_pyros: 0,
            active_harvesters: 0,
            next_ceo_check: 240.0, // "every 4 minutes" (DESIGN.md §5.2)
            mega_wave_active: false,
        }
    }

    pub fn count(&self, kind: EntityKind) -> u32 {
        match kind {
            EntityKind::PyroSawyer => self.active_pyros as u32,
            EntityKind::ShieldHarvester => self.active_harvesters as u32,
            EntityKind::RegularLumberjack => self.counts[LJ_REGULAR],
            EntityKind::ChainsawBrute => self.counts[LJ_BRUTE],
            EntityKind::BulldozerMech => self.counts[LJ_BULLDOZER],
            EntityKind::CeoPolluterBoss => self.counts[LJ_CEO],
            EntityKind::MegaLumberjack => self.counts[LJ_MEGA],
            _ => 0,
        }
    }

    /// Which escalation spawns are due right now, given climate state.
    /// Returns a deterministic (sorted) list of kinds to spawn this second.
    pub fn desired_spawns(&self, carbon: f32, temperature: f32, rng: &mut Rng) -> Vec<EntityKind> {
        let mut spawns = Vec::new();

        // Regular Lumberjacks: "always (2-16 active based on time & carbon)".
        let target_regular = regular_target(self.time_secs, carbon);
        if self.counts[LJ_REGULAR] < target_regular {
            let deficit = (target_regular - self.counts[LJ_REGULAR]).min(3);
            for i in 0..deficit {
                if i == 0 || rng.next_f32() < 0.75 {
                    spawns.push(EntityKind::RegularLumberjack);
                }
            }
        }

        // Chainsaw Brutes: match time > 2m OR carbon > 550.
        if (self.time_secs > 120.0 || carbon > 550.0) && self.counts[LJ_BRUTE] < brute_cap(carbon) {
            spawns.push(EntityKind::ChainsawBrute);
        }

        // Bulldozer Mechs: match time > 5m OR carbon > 700.
        if (self.time_secs > 300.0 || carbon > 700.0) && self.counts[LJ_BULLDOZER] < 3 {
            spawns.push(EntityKind::BulldozerMech);
        }

        // Pyro-Sawyers: match time > 90s OR carbon > 450, up to cap.
        if (self.time_secs > 90.0 || carbon > 450.0)
            && self.active_pyros < MAX_PYRO_SAWYERS
        {
            spawns.push(EntityKind::PyroSawyer);
        }

        // Shield Harvesters: match time > 180s OR carbon > 600, up to cap.
        if (self.time_secs > 180.0 || carbon > 600.0)
            && self.active_harvesters < MAX_SHIELD_HARVESTERS
        {
            spawns.push(EntityKind::ShieldHarvester);
        }

        // CEO Polluter Boss: Acid Rain (>= 23.5C) or every 4 minutes.
        let acid = temperature >= 23.5;
        let periodic = self.next_ceo_check <= 0.0;
        if (acid || periodic) && self.counts[LJ_CEO] == 0 {
            spawns.push(EntityKind::CeoPolluterBoss);
        }

        // Mega-Lumberjack: Mega Alert (>= 26.0C), one at a time.
        let mega_alert = temperature >= 26.0;
        if mega_alert && self.counts[LJ_MEGA] == 0 {
            spawns.push(EntityKind::MegaLumberjack);
            // Boss wave includes 6 brutes (DESIGN.md §2.5).
            for _ in 0..MEGA_BOSS_BRUTES {
                if self.counts[LJ_BRUTE] < brute_cap(carbon) + MEGA_BOSS_BRUTES as u32 {
                    spawns.push(EntityKind::ChainsawBrute);
                }
            }
        }

        spawns
    }

    /// Advances the director's internal timers (call once per simulated
    /// second).
    pub fn tick_second(&mut self, temperature: f32) {
        self.time_secs += 1.0;
        self.next_ceo_check -= 1.0;
        if self.next_ceo_check <= 0.0 {
            self.next_ceo_check = 240.0;
        }
        self.mega_wave_active = temperature >= 26.0;
    }

    pub fn observe_count(&mut self, kind: EntityKind, delta: i32) {
        match kind {
            EntityKind::PyroSawyer => {
                self.active_pyros = (self.active_pyros as i64 + delta as i64)
                    .clamp(0, i64::from(u32::MAX)) as usize;
            }
            EntityKind::ShieldHarvester => {
                self.active_harvesters = (self.active_harvesters as i64 + delta as i64)
                    .clamp(0, i64::from(u32::MAX)) as usize;
            }
            EntityKind::PowerCore(_) | EntityKind::Cryptid(_) => return,
            _ => {}
        }
        let slot = match kind {
            EntityKind::RegularLumberjack => LJ_REGULAR,
            EntityKind::ChainsawBrute => LJ_BRUTE,
            EntityKind::BulldozerMech => LJ_BULLDOZER,
            EntityKind::CeoPolluterBoss => LJ_CEO,
            EntityKind::MegaLumberjack => LJ_MEGA,
            _ => return,
        };
        let c = self.counts[slot] as i64 + delta as i64;
        self.counts[slot] = c.clamp(0, i64::from(u32::MAX)) as u32;
    }
}

/// Regular Lumberjack target count: 2 base, scaling with time & carbon up to
/// the 16 cap (`DESIGN.md` §5.2).
pub fn regular_target(time_secs: f32, carbon: f32) -> u32 {
    let time_component = (time_secs / 5.0) as u32;
    let carbon_component = ((carbon - 400.0).max(0.0) / 50.0) as u32;
    (MIN_REGULAR_LUMBERJACKS + time_component + carbon_component).min(MAX_REGULAR_LUMBERJACKS)
}

/// Brute cap scaling with carbon.
fn brute_cap(carbon: f32) -> u32 {
    (2 + ((carbon - 500.0).max(0.0) / 100.0) as u32).min(10)
}

/// Picks a spawn position: 65% across interior forest tiles (`20..180`,
/// so Lumberjacks are active near players immediately), 35% near borders
/// (deterministic).
pub fn spawn_position(rng: &mut Rng) -> (f32, f32) {
    let interior = rng.next_f32() < 0.65;
    if interior {
        // Interior forest tiles 20..180 on both axes.
        let x = rng.next_range(20, 180) as f32 * TILE_SIZE;
        let y = rng.next_range(20, 180) as f32 * TILE_SIZE;
        return (x, y);
    }
    let edge = rng.next_range(0, 3);
    let along = rng.next_range(
        (TILE_SIZE * 24.0) as i64,
        (WORLD_SIZE - TILE_SIZE * 24.0) as i64,
    ) as f32;
    let margin = TILE_SIZE * 36.0;
    match edge {
        0 => (along, margin),
        1 => (along, WORLD_SIZE - margin),
        2 => (margin, along),
        _ => (WORLD_SIZE - margin, along),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pyros_and_harvesters_spawn_at_thresholds() {
        let mut rng = Rng::new(19);
        let director = WaveDirector::new();
        // Early / low carbon: neither new tier spawns.
        let early = director.desired_spawns(400.0, 18.0, &mut rng);
        assert!(!early.contains(&EntityKind::PyroSawyer));
        assert!(!early.contains(&EntityKind::ShieldHarvester));

        // Carbon > 450 but < 600: PyroSawyer only.
        let mid = director.desired_spawns(500.0, 18.0, &mut rng);
        assert!(mid.contains(&EntityKind::PyroSawyer));
        assert!(!mid.contains(&EntityKind::ShieldHarvester));

        // Carbon > 600: both tiers.
        let late = director.desired_spawns(700.0, 18.0, &mut rng);
        assert!(late.contains(&EntityKind::PyroSawyer));
        assert!(late.contains(&EntityKind::ShieldHarvester));
    }

    #[test]
    fn pyro_and_harvester_counts_observe_and_cap() {
        let mut director = WaveDirector::new();
        assert_eq!(director.count(EntityKind::PyroSawyer), 0);
        assert_eq!(director.count(EntityKind::ShieldHarvester), 0);
        for _ in 0..(MAX_PYRO_SAWYERS + 1) {
            director.observe_count(EntityKind::PyroSawyer, 1);
        }
        for _ in 0..(MAX_SHIELD_HARVESTERS + 1) {
            director.observe_count(EntityKind::ShieldHarvester, 1);
        }
        let mut rng = Rng::new(23);
        // At/over cap: no further spawns even above thresholds.
        let spawns = director.desired_spawns(900.0, 27.0, &mut rng);
        assert!(!spawns.contains(&EntityKind::PyroSawyer));
        assert!(!spawns.contains(&EntityKind::ShieldHarvester));
        // Removals free the slots again.
        director.observe_count(EntityKind::PyroSawyer, -2);
        director.observe_count(EntityKind::ShieldHarvester, -2);
        let spawns = director.desired_spawns(900.0, 27.0, &mut rng);
        assert!(spawns.contains(&EntityKind::PyroSawyer));
        assert!(spawns.contains(&EntityKind::ShieldHarvester));
        // Counts never go below zero.
        director.observe_count(EntityKind::PyroSawyer, -99);
        director.observe_count(EntityKind::ShieldHarvester, -99);
        assert_eq!(director.count(EntityKind::PyroSawyer), 0);
        assert_eq!(director.count(EntityKind::ShieldHarvester), 0);
    }

    #[test]
    fn regular_target_escalates_and_caps() {
        // Early target = the raised standing floor; escalation is clamped by
        // the max cap.
        assert_eq!(regular_target(0.0, 400.0), MIN_REGULAR_LUMBERJACKS);
        assert_eq!(regular_target(100_000.0, 1000.0), MAX_REGULAR_LUMBERJACKS);
        const { assert!(MIN_REGULAR_LUMBERJACKS <= MAX_REGULAR_LUMBERJACKS) };
    }

    #[test]
    fn director_spawns_bosses_at_thresholds() {
        let mut rng = Rng::new(7);
        let director = WaveDirector::new();
        // Cold, early: only regulars.
        let spawns = director.desired_spawns(400.0, 18.0, &mut rng);
        assert!(spawns.iter().all(|&k| k == EntityKind::RegularLumberjack));

        // Mega alert temperature: Mega-Lumberjack + at least 6 boss-wave brutes.
        let spawns = director.desired_spawns(600.0, 26.5, &mut rng);
        assert!(spawns.contains(&EntityKind::MegaLumberjack));
        assert!(
            spawns
                .iter()
                .filter(|&&k| k == EntityKind::ChainsawBrute)
                .count()
                >= MEGA_BOSS_BRUTES as usize
        );
    }

    #[test]
    fn brute_spawn_needs_time_or_carbon() {
        let mut rng = Rng::new(11);
        let director = WaveDirector::new();
        let early = director.desired_spawns(400.0, 18.0, &mut rng);
        assert!(!early.contains(&EntityKind::ChainsawBrute));
        let late = director.desired_spawns(600.0, 22.0, &mut rng);
        assert!(late.contains(&EntityKind::ChainsawBrute));
    }

    #[test]
    fn ceo_spawns_periodically() {
        let mut rng = Rng::new(3);
        let mut director = WaveDirector::new();
        director.next_ceo_check = 0.0;
        let spawns = director.desired_spawns(500.0, 22.0, &mut rng);
        assert!(spawns.contains(&EntityKind::CeoPolluterBoss));
    }

    #[test]
    fn spawn_positions_stay_inside_world() {
        let mut rng = Rng::new(5);
        for _ in 0..100 {
            let (x, y) = spawn_position(&mut rng);
            assert!((0.0..=WORLD_SIZE).contains(&x));
            assert!((0.0..=WORLD_SIZE).contains(&y));
        }
    }
}
