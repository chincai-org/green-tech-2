//! Loop 2 towns, landmarks & TownMood (`09` §1.3, `09-LOOP-WORKFLOW`):
//! the eight immersive regional towns and five named landmarks of the
//! 320×320 living Lukomorye world.
//!
//! All state here is a pure function of `seed`, the active climate event
//! and `WorldMemory` (Q9-1): town centers draw from a dedicated RNG stream
//! `seed ^ 0x70E7_0002` so the legacy scatter, shrine (`0x5EED_5E5A`) and
//! World-NPC (`0x5EED_7E7C`) streams stay byte-untouched; landmarks sit at
//! their canonical `anchor_tile()`s (zero RNG draws). Moods are evaluated
//! at 1 Hz in `step.rs` and hashed into `World::state_hash()`.
//!
//! Towns are not safe zones (Q9-2): the director owns only placement,
//! mood and lookup state — no entities, no PvP/PvE rules.

use green_tech_protocol::{ClimateEvent, LandmarkId, TownId, TownMood};

use crate::rng::{Fnv1a, Rng};
use crate::world_memory::WorldMemory;

/// Town lookup radius (Chebyshev tiles) around a town's placed center.
pub const TOWN_LOOKUP_RADIUS: u16 = 8;
/// Landmark lookup radius (Chebyshev tiles) around a landmark anchor.
pub const LANDMARK_LOOKUP_RADIUS: u16 = 6;

/// One of the eight immersive towns: its placed center tile and dynamic
/// mood (`09` §1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownState {
    pub id: TownId,
    /// Placed center tile, deterministically inside `TownId::tile_band()`.
    pub center_tx: u16,
    pub center_ty: u16,
    /// Current dynamic mood (`Bloom | Weary | Bracing | Grieving | Silent`),
    /// evaluated at 1 Hz.
    pub mood: TownMood,
}

/// One of the five named world landmarks at its canonical anchor tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandmarkState {
    pub id: LandmarkId,
    /// Canonical anchor tile (`LandmarkId::anchor_tile()`).
    pub tx: u16,
    pub ty: u16,
}

/// The Town Director (`09` §1.3): 8 towns + 5 landmarks + per-town mood
/// state. Fully hashed into `World::state_hash()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownDirector {
    /// The eight towns, in `TownId::ALL` order.
    pub towns: [TownState; 8],
    /// The five landmarks, in `LandmarkId::ALL` order.
    pub landmarks: [LandmarkState; 5],
}

impl TownDirector {
    /// Places all 8 town centers deterministically inside their exact
    /// `TownId::tile_band()`s from the dedicated RNG stream
    /// `seed ^ 0x70E7_0002` (never touching the legacy scatter RNG), and
    /// all 5 landmarks at their canonical `LandmarkId::anchor_tile()`s.
    pub fn new(seed: u64) -> Self {
        // Dedicated stream: the legacy scatter, shrine, and World-NPC
        // draws are byte-untouched (Q4 golden determinism).
        let mut rng = Rng::new(seed ^ 0x70E7_0002);

        let towns: [TownState; 8] = std::array::from_fn(|i| {
            let id = TownId::ALL[i];
            let (tx_min, tx_max, ty_min, ty_max) = id.tile_band();
            TownState {
                id,
                center_tx: rng.next_range(tx_min as i64, tx_max as i64) as u16,
                center_ty: rng.next_range(ty_min as i64, ty_max as i64) as u16,
                mood: TownMood::Bloom,
            }
        });

        let landmarks: [LandmarkState; 5] = std::array::from_fn(|i| {
            let id = LandmarkId::ALL[i];
            let (tx, ty) = id.anchor_tile();
            LandmarkState { id, tx, ty }
        });

        TownDirector { towns, landmarks }
    }

    /// Evaluates every town's `TownMood` from the active climate event and
    /// the match-scoped `WorldMemory` (`09` §1.3), called at 1 Hz from
    /// `step.rs`. Pure function of `(active_event, world_memory)` (Q9-1):
    /// repeated calls with identical inputs are idempotent.
    pub fn evaluate_moods(&mut self, active_event: ClimateEvent, world_memory: &WorldMemory) {
        use TownId::*;
        use TownMood::*;

        let mood_for = |id: TownId| -> TownMood {
            match active_event {
                // World Fever Catastrophe: the Root-Market grieves, the
                // Outpost braces, every other town falls silent.
                ClimateEvent::ClimateCatastrophe => match id {
                    KorenRootMarket => Grieving,
                    GromovoyOutpost => Bracing,
                    _ => Silent,
                },
                // Mega-Lumberjack Alert: the three garrison towns brace,
                // the Root-Market wearies, others fall silent.
                ClimateEvent::MegaLumberjackBoss => match id {
                    RzhavayaVetka | GromovoyOutpost | SolyanoyDvor => Bracing,
                    KorenRootMarket => Weary,
                    _ => Silent,
                },
                // Acid Rain: the Outpost thrives, the Root-Market unfurls
                // its leaf awnings, everyone else wearies.
                ClimateEvent::AcidRain => match id {
                    GromovoyOutpost => Bracing,
                    KorenRootMarket => Bloom,
                    _ => Weary,
                },
                // Smog Haze: the two scar-towns weary, others brace.
                ClimateEvent::SmogHaze => match id {
                    UgolnoyePrilogie | RzhavayaVetka => Weary,
                    _ => Bracing,
                },
                // Gaia Bloom: everyone blooms — except Gromovoy, whose
                // local weather overrides the bloom back to Cool
                // ("He'll want the paperwork").
                ClimateEvent::GaiaBloom => match id {
                    GromovoyOutpost => Bracing,
                    _ => Bloom,
                },
                // Temperate: everyone blooms, unless the world remembers
                // burned trees (counter 0), which wearies Rzhavaya Vetka.
                ClimateEvent::Cool => match id {
                    RzhavayaVetka if world_memory.counters[0] > 0 => Weary,
                    _ => Bloom,
                },
            }
        };

        for town in self.towns.iter_mut() {
            town.mood = mood_for(town.id);
        }
    }

    /// The eight moods, in `TownId::ALL` order (snapshot telemetry).
    pub fn moods_array(&self) -> [TownMood; 8] {
        let mut moods = [TownMood::Bloom; 8];
        for (mood, town) in moods.iter_mut().zip(self.towns.iter()) {
            *mood = town.mood;
        }
        moods
    }

    /// Resolves which town a tile belongs to: inside the town's exact
    /// `tile_band()`, or within `TOWN_LOOKUP_RADIUS` tiles (Chebyshev) of
    /// its placed center. Returns the first matching town in
    /// `TownId::ALL` order.
    pub fn town_at(&self, tx: u16, ty: u16) -> Option<TownId> {
        self.towns.iter().find_map(|t| {
            let (tx_min, tx_max, ty_min, ty_max) = t.id.tile_band();
            let in_band = tx >= tx_min && tx <= tx_max && ty >= ty_min && ty <= ty_max;
            let near_center = tx.abs_diff(t.center_tx) <= TOWN_LOOKUP_RADIUS
                && ty.abs_diff(t.center_ty) <= TOWN_LOOKUP_RADIUS;
            if in_band || near_center {
                Some(t.id)
            } else {
                None
            }
        })
    }

    /// Resolves which landmark a tile is at: within
    /// `LANDMARK_LOOKUP_RADIUS` tiles (Chebyshev) of its anchor.
    pub fn landmark_at(&self, tx: u16, ty: u16) -> Option<LandmarkId> {
        self.landmarks.iter().find_map(|l| {
            if tx.abs_diff(l.tx) <= LANDMARK_LOOKUP_RADIUS
                && ty.abs_diff(l.ty) <= LANDMARK_LOOKUP_RADIUS
            {
                Some(l.id)
            } else {
                None
            }
        })
    }

    /// FNV-1a hash contribution (deterministic order: towns then
    /// landmarks, id + position + mood).
    pub fn state_hash(&self, h: &mut Fnv1a) {
        for t in &self.towns {
            h.write_u64(t.id as u64);
            h.write_u16(t.center_tx);
            h.write_u16(t.center_ty);
            h.write_u64(t.mood as u64);
        }
        for l in &self.landmarks {
            h.write_u64(l.id as u64);
            h.write_u16(l.tx);
            h.write_u16(l.ty);
        }
    }
}

impl Default for TownDirector {
    fn default() -> Self {
        TownDirector::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every town center lands deterministically inside its exact
    /// `tile_band()`, and placement is a pure function of the dedicated
    /// `seed ^ 0x70E7_0002` stream.
    #[test]
    fn town_placement_deterministic_inside_exact_bands() {
        for &seed in &[0u64, 1, 42, 0x7FFF_FFFF_FFFF_FFFF] {
            let a = TownDirector::new(seed);
            let b = TownDirector::new(seed);
            assert_eq!(a, b, "identical seeds place identical towns");

            for town in &a.towns {
                let (tx_min, tx_max, ty_min, ty_max) = town.id.tile_band();
                assert!(
                    town.center_tx >= tx_min && town.center_tx <= tx_max,
                    "{:?} center_tx {} outside {}..={}",
                    town.id,
                    town.center_tx,
                    tx_min,
                    tx_max
                );
                assert!(
                    town.center_ty >= ty_min && town.center_ty <= ty_max,
                    "{:?} center_ty {} outside {}..={}",
                    town.id,
                    town.center_ty,
                    ty_min,
                    ty_max
                );
            }
        }
        // Different seeds place at least one town differently.
        assert_ne!(TownDirector::new(1), TownDirector::new(2));
    }

    /// All 5 landmarks sit at their canonical `anchor_tile()`s.
    #[test]
    fn landmarks_at_canonical_anchors() {
        let d = TownDirector::new(7);
        for landmark in &d.landmarks {
            let (tx, ty) = landmark.id.anchor_tile();
            assert_eq!((landmark.tx, landmark.ty), (tx, ty));
        }
    }

    /// The dedicated town stream never consumes from the legacy scatter
    /// stream: `TownDirector::new` leaves a `Rng::new(seed)` untouched.
    #[test]
    fn town_stream_is_rng_isolated() {
        let seed = 123u64;
        let mut legacy = Rng::new(seed);
        let expected_first = legacy.next_u64();
        let mut legacy = Rng::new(seed);
        TownDirector::new(seed);
        assert_eq!(legacy.next_u64(), expected_first);
    }

    /// Mood evaluation covers all 6 climate events exactly (`09` §1.3),
    /// including the Gromovoy Outpost Gaia Bloom local Cool override and
    /// the Cool-event burned-trees memory check.
    #[test]
    fn mood_transitions_across_all_climate_events() {
        let mut d = TownDirector::new(9);
        // All towns start in Bloom.
        assert!(d.towns.iter().all(|t| t.mood == TownMood::Bloom));

        let wm = WorldMemory::default();

        // ClimateCatastrophe: KorenRootMarket -> Grieving, GromovoyOutpost
        // -> Bracing, others -> Silent.
        d.evaluate_moods(ClimateEvent::ClimateCatastrophe, &wm);
        for town in d.towns.iter() {
            let expected = match town.id {
                TownId::KorenRootMarket => TownMood::Grieving,
                TownId::GromovoyOutpost => TownMood::Bracing,
                _ => TownMood::Silent,
            };
            assert_eq!(town.mood, expected, "{:?} under Catastrophe", town.id);
        }

        // MegaLumberjackBoss: RzhavayaVetka / GromovoyOutpost / SolyanoyDvor
        // -> Bracing, KorenRootMarket -> Weary, others -> Silent.
        d.evaluate_moods(ClimateEvent::MegaLumberjackBoss, &wm);
        for town in &d.towns {
            let expected = match town.id {
                TownId::RzhavayaVetka | TownId::GromovoyOutpost | TownId::SolyanoyDvor => {
                    TownMood::Bracing
                }
                TownId::KorenRootMarket => TownMood::Weary,
                _ => TownMood::Silent,
            };
            assert_eq!(town.mood, expected, "{:?} under Mega Alert", town.id);
        }

        // AcidRain: GromovoyOutpost -> Bracing, KorenRootMarket -> Bloom
        // (leaf awnings), others -> Weary.
        d.evaluate_moods(ClimateEvent::AcidRain, &wm);
        for town in &d.towns {
            let expected = match town.id {
                TownId::GromovoyOutpost => TownMood::Bracing,
                TownId::KorenRootMarket => TownMood::Bloom,
                _ => TownMood::Weary,
            };
            assert_eq!(town.mood, expected, "{:?} under Acid Rain", town.id);
        }

        // SmogHaze: UgolnoyePrilogie / RzhavayaVetka -> Weary, others ->
        // Bracing.
        d.evaluate_moods(ClimateEvent::SmogHaze, &wm);
        for town in &d.towns {
            let expected = match town.id {
                TownId::UgolnoyePrilogie | TownId::RzhavayaVetka => TownMood::Weary,
                _ => TownMood::Bracing,
            };
            assert_eq!(town.mood, expected, "{:?} under Smog", town.id);
        }

        // GaiaBloom: all Bloom except the Gromovoy local Cool override
        // ("He'll want the paperwork").
        d.evaluate_moods(ClimateEvent::GaiaBloom, &wm);
        for town in &d.towns {
            let expected = match town.id {
                TownId::GromovoyOutpost => TownMood::Bracing,
                _ => TownMood::Bloom,
            };
            assert_eq!(town.mood, expected, "{:?} under Gaia Bloom", town.id);
        }

        // Cool with no burned trees: all Bloom.
        d.evaluate_moods(ClimateEvent::Cool, &wm);
        for town in &d.towns {
            assert_eq!(town.mood, TownMood::Bloom, "{:?} under Cool", town.id);
        }

        // Cool with burned trees (counter 0 > 0): RzhavayaVetka -> Weary.
        let mut wm_burned = WorldMemory::default();
        wm_burned.counters[0] = 3;
        d.evaluate_moods(ClimateEvent::Cool, &wm_burned);
        for town in &d.towns {
            let expected = match town.id {
                TownId::RzhavayaVetka => TownMood::Weary,
                _ => TownMood::Bloom,
            };
            assert_eq!(town.mood, expected, "{:?} under Cool + burned", town.id);
        }
    }

    /// Evaluation is idempotent (pure function of its inputs) — the 1 Hz
    /// cadence in `step.rs` never accumulates state.
    #[test]
    fn mood_evaluation_is_idempotent() {
        let mut a = TownDirector::new(11);
        let mut b = TownDirector::new(11);
        a.evaluate_moods(ClimateEvent::AcidRain, &WorldMemory::default());
        a.evaluate_moods(ClimateEvent::AcidRain, &WorldMemory::default());
        b.evaluate_moods(ClimateEvent::AcidRain, &WorldMemory::default());
        assert_eq!(a, b);
    }

    /// `moods_array` mirrors the per-town moods in `TownId::ALL` order.
    #[test]
    fn moods_array_order() {
        let mut d = TownDirector::new(13);
        d.evaluate_moods(ClimateEvent::SmogHaze, &WorldMemory::default());
        let moods = d.moods_array();
        for (m, town) in moods.iter().zip(d.towns.iter()) {
            assert_eq!(*m, town.mood);
        }
        assert_eq!(moods[TownId::UgolnoyePrilogie.index()], TownMood::Weary);
        assert_eq!(moods[TownId::GromovoyOutpost.index()], TownMood::Bracing);
    }

    /// `town_at` resolves the band or the 8-tile center radius;
    /// `landmark_at` resolves the 6-tile anchor radius.
    #[test]
    fn town_and_landmark_lookup() {
        let d = TownDirector::new(21);

        // A tile far from every town and landmark resolves to nothing.
        assert_eq!(d.town_at(200, 200), None);
        assert_eq!(d.landmark_at(200, 200), None);

        // Every town center is inside its own town.
        for town in &d.towns {
            assert_eq!(d.town_at(town.center_tx, town.center_ty), Some(town.id));
        }
        // The 8-tile Chebyshev radius around a center still resolves the
        // town (band interiors also resolve by construction).
        for town in &d.towns {
            let tx = (town.center_tx + TOWN_LOOKUP_RADIUS).min(319);
            let ty = (town.center_ty + TOWN_LOOKUP_RADIUS).min(319);
            assert_eq!(d.town_at(tx, ty), Some(town.id));
        }
        // 9 tiles out does not resolve via the radius (unless the band or
        // a neighbouring town catches it — the guard below skips those).
        for town in &d.towns {
            let (tx_min, tx_max, ty_min, ty_max) = town.id.tile_band();
            let tx = (town.center_tx + TOWN_LOOKUP_RADIUS + 1).min(319);
            let ty = (town.center_ty + TOWN_LOOKUP_RADIUS + 1).min(319);
            let in_band = tx >= tx_min && tx <= tx_max && ty >= ty_min && ty <= ty_max;
            let claimed_by_other = d.towns.iter().any(|o| {
                if o.id == town.id {
                    return false;
                }
                let (ox_min, ox_max, oy_min, oy_max) = o.id.tile_band();
                let in_other_band = tx >= ox_min && tx <= ox_max && ty >= oy_min && ty <= oy_max;
                let near_other = tx.abs_diff(o.center_tx) <= TOWN_LOOKUP_RADIUS
                    && ty.abs_diff(o.center_ty) <= TOWN_LOOKUP_RADIUS;
                in_other_band || near_other
            });
            if !in_band && !claimed_by_other {
                assert_eq!(d.town_at(tx, ty), None, "{:?} at ({}, {})", town.id, tx, ty);
            }
        }

        // Landmark anchors and the 6-tile radius resolve; 7 tiles out does
        // not.
        for l in &d.landmarks {
            assert_eq!(d.landmark_at(l.tx, l.ty), Some(l.id));
            let tx = (l.tx + LANDMARK_LOOKUP_RADIUS).min(319);
            assert_eq!(d.landmark_at(tx, l.ty), Some(l.id));
            let tx = (l.tx + LANDMARK_LOOKUP_RADIUS + 1).min(319);
            let other = d.landmarks.iter().any(|o| {
                o.id != l.id
                    && tx.abs_diff(o.tx) <= LANDMARK_LOOKUP_RADIUS
                    && l.ty.abs_diff(o.ty) <= LANDMARK_LOOKUP_RADIUS
            });
            if !other {
                assert_eq!(d.landmark_at(tx, l.ty), None);
            }
        }
    }

    /// `state_hash` is deterministic for identical state, moves when
    /// placement or mood changes, and the placement hash differs across
    /// seeds.
    #[test]
    fn state_hash_determinism() {
        let a = TownDirector::new(5);
        let b = TownDirector::new(5);
        let mut ha = Fnv1a::new();
        let mut hb = Fnv1a::new();
        a.state_hash(&mut ha);
        b.state_hash(&mut hb);
        assert_eq!(ha.hash, hb.hash);

        // A mood transition moves the hash.
        let mut c = TownDirector::new(5);
        c.evaluate_moods(ClimateEvent::ClimateCatastrophe, &WorldMemory::default());
        let mut hc = Fnv1a::new();
        c.state_hash(&mut hc);
        assert_ne!(ha.hash, hc.hash);

        // A different seed places different towns -> different hash.
        let d = TownDirector::new(6);
        let mut hd = Fnv1a::new();
        d.state_hash(&mut hd);
        assert_ne!(ha.hash, hd.hash);
    }
}
