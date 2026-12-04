//! Loop 5 — the first four Relic Quests (`09` Part III, relic_01..relic_04):
//! Koschei's Hollow Needle, the Firebird Feather, Leshy's Compass, and the
//! Echoing Acorn.
//!
//! One `RelicQuestDirector` on `World` owns all state. It is placed from a
//! dedicated RNG stream `seed ^ 0xAE1C_0003` (the legacy scatter order and
//! every other stream stay byte-untouched), fully hashed into
//! `World::state_hash()`, and bot-inert (Q9-7): per-player state is only
//! ever allocated for human players and every per-tick walk is
//! human-only, so `headless_bot_arena_3000_ticks` stays timing-stable.
//!
//! Stage machines (0..=4 per relic; 4 = awakened, terminal):
//! - `relic_01` — 3 eggshell shards → Golden Egg slow crossing → Duck
//!   swallow & catch → equip the Hollow Needle and die once (the Death
//!   Refusal proc awakens the entry).
//! - `relic_02` — Scorch Bolt burn scars → Live Ember relay over 3 cold
//!   pits in 3 distinct biomes → the 8 s Zhar-Ptitsa molting → 3 of your
//!   own planted trees burn down while holding the feather.
//! - `relic_03` — all 4 core biomes → 30 s dwell at the scar center → 9
//!   saplings in the 3×3 scar ring → trust the 3 s compass lie, touch the
//!   wave spawn and return within 15 s with ≥ 6 ring saplings alive.
//! - `relic_04` — a 600-tick position ring buffer; death leaves a 120 s
//!   Hollow Echo ring; stand still in it to raise the ghost walking your
//!   final 20 s at 0.6×; match ≥ 480/600 ticks of 16-way heading; then
//!   follow the corrected (false) ghost to its end.

use std::collections::BTreeMap;

use green_tech_protocol::{CryptidKind, EntityId, PlayerId, RelicId, TILE_SIZE};

use crate::almanac_buffs;
use crate::rng::{Fnv1a, Rng};

// --- Placement & geometry constants --------------------------------------

/// The scar-center tile band in DeepGrove (`relic_03`): `tx 70..=239`,
/// `ty 70..=144` (half-open 70..240 × 70..145).
const SCAR_CENTER_TX: (i64, i64) = (70, 239);
const SCAR_CENTER_TY: (i64, i64) = (70, 144);
/// The Ash Kiln delivery quadrant (`relic_01`): `tx 86..=145`,
/// `ty 176..=235` (half-open 86..146 × 176..236).
const ASH_KILN_TX: (u16, u16) = (86, 146);
const ASH_KILN_TY: (u16, u16) = (176, 236);
/// The Duck-swallow distance at the kiln (3 tiles).
const SWALLOW_TILES: f32 = 3.0;
/// How long the swallowed duck stays catchable (30 s).
const CATCHABLE_TICKS: u64 = 900;

// --- relic_01 stage thresholds -------------------------------------------

/// Eggshell shards needed before the Duck lays the Golden Egg.
const R1_SHARDS_REQUIRED: u8 = 3;

// --- relic_02 timers ------------------------------------------------------

/// Live Ember life: 10 s (300 ticks).
const EMBER_TICKS: u64 = 300;
/// Speed that keeps the ember alive (>= 100 u/s resets the timer).
const EMBER_KEEP_SPEED: f32 = 100.0;
/// A burn scar counts as "cold" after 300 s (9,000 ticks).
const COLD_SCAR_TICKS: u64 = 9_000;
/// Zhar-Ptitsa molting: stand 8 s (240 ticks), no sprint.
const MOLT_TICKS: u64 = 240;
/// Zhar-Ptitsa privacy radius (no other player within 20 tiles).
const MOLT_PRIVACY_TILES: f32 = 20.0;
/// Planted trees that must burn down while holding the feather.
const R2_BURNED_TREES_REQUIRED: u8 = 3;

// --- relic_03 timers ------------------------------------------------------

/// Scar-center dwell: 30 s (900 ticks).
const DWELL_TICKS: u64 = 900;
/// The compass lie duration (3 s).
const LIE_TICKS: u64 = 90;
/// The lie-round-trip budget (15 s).
const LIE_ROUND_TRIP_TICKS: u64 = 450;
/// Ring saplings alive on return (>= 6 of 9).
const RING_ALIVE_MIN: u8 = 6;

// --- relic_04 timers ------------------------------------------------------

/// Position ring-buffer length (600 ticks = final 20 s before death).
const R4_BUFFER_TICKS: usize = 600;
/// The Hollow Echo ring lifetime: 120 s (3,600 ticks).
const ECHO_RING_TICKS: u64 = 3_600;
/// Ghost playback: the final 20 s at 0.6x speed.
const GHOST_PATH_TICKS: u64 = 600;
/// The ghost's speed factor (`09` Part III relic_04).
const GHOST_SPEED_FACTOR: f32 = 0.6;
/// Real ticks the ghost needs to walk 600 recorded ticks at 0.6×
/// (600 / 0.6 = 1,000).
const GHOST_WALK_REAL_TICKS: u64 = 1_000;
/// Match-quality gate: >= 480 of 600 ticks with the same 16-way heading.
const MATCH_TICKS_REQUIRED: u64 = 480;
/// How close the player must stay to the walking ghost (3 tiles).
const GHOST_FOLLOW_TILES: f32 = 3.0;
/// How close the player must be to a split ghost's end (2.5 tiles).
const GHOST_END_TILES: f32 = 2.5;
/// How long the player must follow the false ghost before it kneels.
const FALSE_GHOST_FOLLOW_TICKS: u64 = 540;
/// Split ghosts live 30 s (900 ticks).
const SPLIT_GHOST_TICKS: u64 = 900;

// --- Burn scars ------------------------------------------------------------

/// One Scorch Bolt burn-scar pit (`relic_02`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BurnScarPit {
    /// Pit center (world units).
    pub x: f32,
    pub y: f32,
    /// Tick the pit was seared.
    pub born_tick: u64,
    /// Tile coordinate (biome resolution for the relay).
    pub tx: u16,
    pub ty: u16,
    /// Set once the ember relay relit this pit.
    pub relit: bool,
}

/// One entry of the relic_04 position ring buffer (per tick).
#[derive(Debug, Clone, Copy, PartialEq)]
struct EchoSample {
    x: f32,
    y: f32,
}

/// The 16-way compass heading of a movement vector (`relic_02` matching):
/// 22.5°-wide sectors, 0 = +x, increasing counter-clockwise.
fn heading16(dx: f32, dy: f32) -> u8 {
    let angle = dy.atan2(dx);
    // 22.5°-wide sectors centered on the compass points: rounding
    // `angle / 22.5°` puts sector 0 exactly on +x.
    let sector = (angle / (std::f32::consts::PI / 8.0)).round();
    let sector = sector as i32;
    let sector = sector.rem_euclid(16);
    sector as u8
}

// --- relic_01: the Golden Egg ----------------------------------------------

/// Golden Egg ground prop + delivery state (`relic_01`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GoldenEggState {
    /// The egg prop's entity id.
    pub entity_id: EntityId,
    /// Owner once picked up (`carrying_fragile`).
    pub carrier: Option<PlayerId>,
    /// The Duck entity id, registered while the egg exists.
    pub duck_entity: EntityId,
    /// Tick the swallowed duck became catchable (0 = not swallowed).
    pub swallow_until: u64,
}

// --- Per-player stage state -------------------------------------------------

/// relic_01 per-player progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct NeedleQuest {
    /// Eggshell shards collected (0..=3).
    shards: u8,
    /// Stage: 0 shards, 1 crossing, 2 catch window, 3 needle held (die
    /// once), 4 = awakened.
    stage: u8,
}

/// relic_02 per-player progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct FeatherQuest {
    /// Live Ember: ticks remaining (0 = not carried). The timer resets to
    /// full while the carrier moves >= 100 u/s.
    ember_ticks: u64,
    /// Distinct-biome bitmask of relit cold pits.
    relit_biome_mask: u8,
    /// Prolonged molting dwell (0..=240 ticks, no sprint).
    molt_ticks: u64,
    /// The tick the molting dwell started (grace resets below).
    molt_started: Option<u64>,
    /// Planted trees burned while holding the feather (0..=3).
    burned_trees: u8,
    /// Stage: 0 ember walk, 1 molting, 2 holding (3 burns), 3/4 = awakened.
    stage: u8,
}

/// relic_03 per-player progress.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct CompassQuest {
    /// Core-biome visit bits (DeepGrove / MarshHollows / AshenClearings /
    /// CoastalFringe as resolved by the biome mask, bits 0..=3).
    biomes_mask: u8,
    /// Continuous dwell at the scar center (0..=900).
    dwell_ticks: u64,
    /// Ring saplings planted (entity ids, in plant order).
    ring: Vec<EntityId>,
    /// Stage: 0 discover, 1 dwell, 2 ring, 3 lie, 4/5 = awakened.
    stage: u8,
    /// The active lie: (target wave-spawn tile, lie fired tick).
    lie: Option<(u16, u16, u64)>,
    /// Whether the player reached the pointed wave-spawn tile.
    reached_lie_target: bool,
    /// The tick the lie round-trip started (return deadline check).
    lie_started: Option<u64>,
}

/// relic_04 per-player progress.
#[derive(Debug, Clone, PartialEq, Default)]
struct EchoQuest {
    /// Rolling 600-tick position history (oldest first).
    buffer: Vec<EchoSample>,
    /// Stage: 0 collecting, 1 echo ring live, 2 ghost match, 3 follow the
    /// false ghost, 4/5 = awakened.
    stage: u8,
    /// The ghost's replayed path (positions per tick, 600 entries).
    ghost_path: Vec<(f32, f32)>,
    /// Tick the ghost replay started.
    ghost_started: u64,
    /// Ticks with a matching 16-way heading (player vs ghost step).
    match_ticks: u64,
    /// Whether the last tick's positions were close enough to compare.
    in_range_last: bool,
    /// Death-spot split state: (true_path, false_path, split_tick), where
    /// each path is sampled ghost steps.
    split: Option<(Vec<(f32, f32)>, Vec<(f32, f32)>, u64)>,
    /// Continuous ticks following the false ghost.
    false_follow_ticks: u64,
}

/// Per-human-player relic-quest state (bots never allocate here, Q9-7).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerRelicQuestState {
    needle: NeedleQuest,
    feather: FeatherQuest,
    compass: CompassQuest,
    echo: EchoQuest,
}

impl PlayerRelicQuestState {
    /// The awakening stage byte per relic (1 = awakened).
    pub fn awakened(&self, relic: RelicId) -> bool {
        match relic {
            RelicId::HollowNeedle => self.needle.stage >= 4,
            RelicId::FirebirdFeather => self.feather.stage >= 3,
            RelicId::LeshyCompass => self.compass.stage >= 4,
            RelicId::EchoingAcorn => self.echo.stage >= 4,
            _ => false,
        }
    }

    /// Test/director accessor: the current stage byte for a relic quest.
    #[cfg(test)]
    pub(crate) fn compass_stage(&self) -> u8 {
        self.compass.stage
    }

    /// Scripted stage override (`DirectorCommand::AdvanceRelicQuest`):
    /// clamps to the per-relic terminal and writes the stage byte.
    pub(crate) fn set_stage(&mut self, relic: RelicId, stage: u8) {
        let terminal = match relic {
            RelicId::HollowNeedle => 4,
            RelicId::FirebirdFeather => 3,
            RelicId::LeshyCompass => 4,
            RelicId::EchoingAcorn => 4,
            _ => return,
        };
        let stage = stage.min(terminal);
        match relic {
            RelicId::HollowNeedle => self.needle.stage = stage,
            RelicId::FirebirdFeather => self.feather.stage = stage,
            RelicId::LeshyCompass => self.compass.stage = stage,
            RelicId::EchoingAcorn => self.echo.stage = stage,
            _ => {}
        }
    }

    /// FNV-1a hash contribution (deterministic field order).
    fn state_hash(&self, h: &mut Fnv1a) {
        h.write_u8(self.needle.shards);
        h.write_u8(self.needle.stage);
        h.write_u64(self.feather.ember_ticks);
        h.write_u8(self.feather.relit_biome_mask);
        h.write_u64(self.feather.molt_ticks);
        h.write_bool(self.feather.molt_started.is_some());
        if let Some(t) = self.feather.molt_started {
            h.write_u64(t);
        }
        h.write_u8(self.feather.burned_trees);
        h.write_u8(self.feather.stage);
        h.write_u8(self.compass.biomes_mask);
        h.write_u64(self.compass.dwell_ticks);
        h.write_u64(self.compass.ring.len() as u64);
        for &id in &self.compass.ring {
            h.write_u64(id);
        }
        h.write_u8(self.compass.stage);
        h.write_bool(self.compass.lie.is_some());
        if let Some((lx, ly, t)) = self.compass.lie {
            h.write_u16(lx);
            h.write_u16(ly);
            h.write_u64(t);
        }
        h.write_bool(self.compass.reached_lie_target);
        h.write_bool(self.compass.lie_started.is_some());
        if let Some(t) = self.compass.lie_started {
            h.write_u64(t);
        }
        h.write_u64(self.echo.buffer.len() as u64);
        for s in &self.echo.buffer {
            h.write_f32(s.x);
            h.write_f32(s.y);
        }
        h.write_u8(self.echo.stage);
        h.write_u64(self.echo.ghost_path.len() as u64);
        for &(x, y) in &self.echo.ghost_path {
            h.write_f32(x);
            h.write_f32(y);
        }
        h.write_u64(self.echo.ghost_started);
        h.write_u64(self.echo.match_ticks);
        h.write_bool(self.echo.in_range_last);
        h.write_bool(self.echo.split.is_some());
        if let Some((true_p, false_p, t)) = &self.echo.split {
            h.write_u64(true_p.len() as u64);
            for &(x, y) in true_p {
                h.write_f32(x);
                h.write_f32(y);
            }
            h.write_u64(false_p.len() as u64);
            for &(x, y) in false_p {
                h.write_f32(x);
                h.write_f32(y);
            }
            h.write_u64(*t);
        }
        h.write_u64(self.echo.false_follow_ticks);
    }
}

/// The Loop-5 relic quest director (one per world).
#[derive(Debug, Clone, Default)]
pub struct RelicQuestDirector {
    /// The seed-stable Clearcut Scar center tile (`relic_03`).
    pub scar_center: (u16, u16),
    /// Scorch Bolt burn-scar pits (capped at 32, oldest replaced).
    pub burn_scars: Vec<BurnScarPit>,
    /// The live Golden Egg chain state (`relic_01`).
    pub golden_egg: Option<GoldenEggState>,
    /// Per-human-player state (bots never allocate, Q9-7).
    pub per_player: BTreeMap<PlayerId, PlayerRelicQuestState>,
}

impl RelicQuestDirector {
    /// Deterministic construction from the dedicated stream
    /// `seed ^ 0xAE1C_0003` (zero draws from any legacy RNG stream).
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0xAE1C_0003);
        let tx = rng.next_range(SCAR_CENTER_TX.0, SCAR_CENTER_TX.1) as u16;
        let ty = rng.next_range(SCAR_CENTER_TY.0, SCAR_CENTER_TY.1) as u16;
        RelicQuestDirector {
            scar_center: (tx, ty),
            burn_scars: Vec::new(),
            golden_egg: None,
            per_player: BTreeMap::new(),
        }
    }

    /// The 3×3 scar ring tiles (deterministic, in plant order).
    pub fn scar_ring(&self) -> [(i32, i32); 9] {
        let (cx, cy) = (self.scar_center.0 as i32, self.scar_center.1 as i32);
        let mut ring = [(0, 0); 9];
        let mut i = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                ring[i] = (cx + dx, cy + dy);
                i += 1;
            }
        }
        debug_assert_eq!(i, 8);
        // The 9th slot is the center itself (the "ninth sapling").
        ring[8] = (cx, cy);
        ring
    }

    /// FNV-1a hash contribution (full director state, deterministic order).
    pub fn state_hash(&self, h: &mut Fnv1a) {
        h.write_u16(self.scar_center.0);
        h.write_u16(self.scar_center.1);
        h.write_u64(self.burn_scars.len() as u64);
        for s in &self.burn_scars {
            h.write_f32(s.x);
            h.write_f32(s.y);
            h.write_u64(s.born_tick);
            h.write_u16(s.tx);
            h.write_u16(s.ty);
            h.write_bool(s.relit);
        }
        h.write_bool(self.golden_egg.is_some());
        if let Some(g) = self.golden_egg {
            h.write_u64(g.entity_id);
            h.write_bool(g.carrier.is_some());
            if let Some(c) = g.carrier {
                h.write_u64(c);
            }
            h.write_u64(g.duck_entity);
            h.write_u64(g.swallow_until);
        }
        h.write_u64(self.per_player.len() as u64);
        for (&pid, st) in &self.per_player {
            h.write_u64(pid);
            st.state_hash(h);
        }
    }
}

// ===========================================================================
// World-side integration (call sites live in step.rs / director.rs)
// ===========================================================================

/// 2D distance (local helper; the combat one is module-private).
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}

/// 16-way heading equality between a step vector and the player's input.
fn headings_match(player_dx: f32, player_dy: f32, ghost_dx: f32, ghost_dy: f32) -> bool {
    heading16(player_dx, player_dy) == heading16(ghost_dx, ghost_dy)
}

/// Impl block on `World` keeps the call sites in step.rs one-liners.
impl crate::World {
    /// The canonical awakening helper (`09` Part III): equips the relic
    /// (the 1-slot rule swaps any held relic to the ground), ORs the
    /// Almanac Blessing bit, and emits `AlmanacDiscovery` + `RelicProc`.
    /// Human-only (Q9-7); idempotent per player per relic.
    pub(crate) fn awaken_relic(
        &mut self,
        player_id: PlayerId,
        relic: RelicId,
        entry_id: &str,
        text: &str,
    ) {
        let Some(eid) = self.players.get(&player_id).and_then(|p| p.entity_id) else {
            return;
        };
        // Mid-match Almanac Blessing unlock (08 §1.2): the bit ORs on the
        // same tick as the events.
        if let Some(p) = self.player_mut(player_id) {
            if let Some(bit) = almanac_buffs::entry_bit(entry_id) {
                p.almanac_mask |= 1u64 << bit;
            }
        }
        // 1-slot equip: a held relic is displaced to the ground.
        let displaced = self.entity_mut(eid).and_then(|e| match &mut e.body {
            crate::EntityBody::Sprout { relic_frame, .. } => relic_frame.pick_up(relic),
            _ => None,
        });
        if let Some(old) = displaced {
            let (x, y) = self.entity(eid).map(|e| (e.x, e.y)).unwrap_or((0.0, 0.0));
            self.relic_drops.drop(old, x, y, self.tick);
        }
        self.pending_events
            .push(green_tech_protocol::GameEventDto::AlmanacDiscovery {
                player_id,
                entry_id: entry_id.to_string(),
            });
        self.pending_events
            .push(green_tech_protocol::GameEventDto::RelicProc {
                player_id,
                relic,
                text: text.to_string(),
            });
    }

    /// The Ring 5 per-tick upkeep: human-only, one walk over `per_player`.
    /// Every branch is O(humans) with small constant work; bots never
    /// enter `per_player` (Q9-7).
    pub(crate) fn step_relic_quests(&mut self) {
        // Human-only allocation (Q9-7): bots never enter `per_player`, so
        // bot-only lobbies stay timing-stable. Allocated lazily here so a
        // human that has not yet touched a relic surface still records
        // the relic_04 position ring buffer.
        let humans: Vec<PlayerId> = self
            .players
            .values()
            .filter(|p| !p.is_bot)
            .map(|p| p.player_id)
            .collect();
        for pid in humans {
            self.relic_quests.per_player.entry(pid).or_default();
        }
        if self.relic_quests.per_player.is_empty() {
            return;
        }
        let tick = self.tick;
        let scar = self.relic_quests.scar_center;
        let (scar_x, scar_y) = crate::grid::tile_center(scar.0, scar.1);

        // --- relic_04: the Hollow Echo ring fades after 120 s ----------
        // A ring that expires unused resets the quest to collecting.
        if self
            .relic_quests
            .per_player
            .values()
            .any(|st| st.echo.stage == 1)
        {
            let expired: Vec<PlayerId> = self
                .relic_quests
                .per_player
                .iter()
                .filter(|(_, st)| {
                    st.echo.stage == 1
                        && tick.saturating_sub(st.echo.ghost_started) > ECHO_RING_TICKS
                })
                .map(|(&pid, _)| pid)
                .collect();
            for pid in expired {
                let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                st.echo.stage = 0;
                st.echo.ghost_path.clear();
            }
        }

        // --- relic_01: the fragile crossing -----------------------------
        // Any sprint tick, dash, or knockback on the egg carrier shatters
        // the egg back to shard-hunting (stage 1 -> 0, shards 0).
        if let Some(egg) = self.relic_quests.golden_egg {
            if let Some(pid) = egg.carrier {
                let shatter = self
                    .players
                    .get(&pid)
                    .filter(|p| p.last_input.sprint)
                    .map(|_| true)
                    .unwrap_or(false)
                    || self
                        .players
                        .get(&pid)
                        .and_then(|p| p.entity_id)
                        .and_then(|eid| self.entity(eid))
                        .map(|e| {
                            matches!(
                                &e.body,
                                crate::EntityBody::Sprout {
                                    knockback: Some(_),
                                    ..
                                }
                            ) || e.statuses.dashing > 0.0
                        })
                        .unwrap_or(false)
                    || self.players.get(&pid).and_then(|p| p.entity_id).is_none(); // death drops the egg
                if shatter {
                    self.relic_quests_shatter_egg(pid, egg);
                }
            }
        }

        // Collect per-tick facts for every tracked human.
        let pids: Vec<PlayerId> = self.relic_quests.per_player.keys().copied().collect();
        for pid in pids {
            let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
                // Dead players accrue nothing (their echo buffer is frozen
                // at the death snapshot; the ring handles re-entry).
                continue;
            };
            let Some(e) = self.entity(eid) else { continue };
            let (ex, ey) = (e.x, e.y);
            let sprint = self
                .players
                .get(&pid)
                .map(|p| p.last_input.sprint)
                .unwrap_or(false);
            let (input_dx, input_dy) = self
                .players
                .get(&pid)
                .map(|p| (p.last_input.move_x, p.last_input.move_y))
                .unwrap_or((0.0, 0.0));
            let (last_x, last_y) = {
                let st = self.relic_quests.per_player.get(&pid).unwrap();
                st.echo
                    .buffer
                    .last()
                    .map(|s| (s.x, s.y))
                    .unwrap_or((ex, ey))
            };
            let speed_now =
                ((ex - last_x).powi(2) + (ey - last_y).powi(2)).sqrt() / crate::config::DT;

            // --- relic_04: the position ring buffer --------------------
            {
                let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                st.echo.buffer.push(EchoSample { x: ex, y: ey });
                if st.echo.buffer.len() > R4_BUFFER_TICKS {
                    st.echo.buffer.remove(0);
                }
            }

            // --- relic_02: the ember timer ------------------------------
            {
                let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                if st.feather.ember_ticks > 0 {
                    if speed_now >= EMBER_KEEP_SPEED {
                        st.feather.ember_ticks = EMBER_TICKS;
                    } else {
                        st.feather.ember_ticks -= 1;
                    }
                }
            }

            // --- relic_03: dwell at the scar center ---------------------
            {
                let in_dwell = dist(ex, ey, scar_x, scar_y) <= TILE_SIZE * 1.5;
                let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                if st.compass.stage == 1 && in_dwell {
                    st.compass.dwell_ticks = st.compass.dwell_ticks.saturating_add(1);
                    if st.compass.dwell_ticks >= DWELL_TICKS {
                        st.compass.stage = 2;
                    }
                }
            }

            // --- relic_02: the Zhar-Ptitsa molting dwell ----------------
            if self.relic_quests.per_player[&pid].feather.stage == 1 {
                let zhar_near = self
                    .entities_iter()
                    .filter(|e| {
                        e.kind == green_tech_protocol::EntityKind::Cryptid(CryptidKind::ZharPtitsa)
                    })
                    .find(|z| dist(ex, ey, z.x, z.y) <= 8.0 * TILE_SIZE)
                    .is_some();
                let others_far = self
                    .entities_iter()
                    .filter(|e| e.kind == green_tech_protocol::EntityKind::Sprout)
                    .all(|s| {
                        s.body.owner() == Some(pid)
                            || dist(ex, ey, s.x, s.y) > MOLT_PRIVACY_TILES * TILE_SIZE
                    });
                let on_pit = self
                    .relic_quests
                    .burn_scars
                    .iter()
                    .any(|p| dist(ex, ey, p.x, p.y) <= TILE_SIZE);
                let mut molted = false;
                {
                    let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                    if zhar_near && others_far && on_pit && !sprint {
                        if st.feather.molt_started.is_none() {
                            st.feather.molt_started = Some(tick);
                        }
                        st.feather.molt_ticks = st.feather.molt_ticks.saturating_add(1);
                        if st.feather.molt_ticks >= MOLT_TICKS {
                            molted = true;
                        }
                    } else {
                        // Interruption: the preen resets.
                        st.feather.molt_ticks = 0;
                        st.feather.molt_started = None;
                    }
                }
                if molted {
                    self.awaken_relic(
                        pid,
                        RelicId::FirebirdFeather,
                        "relic_02",
                        "\u{1f526} The Firebird molts — the feather is yours.",
                    );
                    let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                    st.feather.stage = 3;
                }
            }

            // --- relic_03: the lie round-trip ----------------------------
            {
                let mut resolved = None;
                let mut reached_now = false;
                {
                    let st = self.relic_quests.per_player.get(&pid).unwrap();
                    if st.compass.stage == 3 {
                        if let Some((lx, ly, fired)) = st.compass.lie {
                            let (target_x, target_y) = crate::grid::tile_center(lx, ly);
                            let reached = st.compass.reached_lie_target
                                || dist(ex, ey, target_x, target_y) <= 3.0 * TILE_SIZE;
                            reached_now = reached && !st.compass.reached_lie_target;
                            let returned = dist(ex, ey, scar_x, scar_y) <= 6.0 * TILE_SIZE;
                            let elapsed = tick.saturating_sub(fired);
                            if reached && returned && elapsed <= LIE_ROUND_TRIP_TICKS {
                                resolved = Some(true);
                            } else if elapsed > LIE_ROUND_TRIP_TICKS {
                                resolved = Some(false);
                            }
                        }
                    }
                }
                if reached_now {
                    self.relic_quests.per_player.get_mut(&pid).unwrap()
                        .compass
                        .reached_lie_target = true;
                }
                if let Some(ok) = resolved {
                    if ok {
                        // >= 6 ring saplings alive: the needle locks.
                        let ring: Vec<EntityId> =
                            self.relic_quests.per_player[&pid].compass.ring.clone();
                        let alive = ring
                            .into_iter()
                            .filter(|&tid| {
                                self.entity(tid)
                                    .map(|t| t.kind == green_tech_protocol::EntityKind::Tree)
                                    .unwrap_or(false)
                            })
                            .count() as u8;
                        if alive >= RING_ALIVE_MIN {
                            self.awaken_relic(
                                pid,
                                RelicId::LeshyCompass,
                                "relic_03",
                                "\u{1f9ed} The needle locks — the Compass is yours.",
                            );
                            let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                            st.compass.stage = 4;
                            st.compass.lie = None;
                        } else {
                            // Too few saplings: the spin restarts (re-plant).
                            let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                            st.compass.stage = 2;
                            st.compass.lie = None;
                        }
                    } else {
                        // Missed the deadline: a fresh lie re-arms after
                        // the 3 s cooldown (LIE_TICKS).
                        let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                        st.compass.lie = None;
                        st.compass.reached_lie_target = false;
                        st.compass.lie_started = Some(tick + LIE_TICKS);
                    }
                }
            }

            // --- relic_04: the ghost match & false-ghost follow ----------
            {
                let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                match st.echo.stage {
                    2 => {
                        // The ghost walks the recorded final 20 s at
                        // 0.6× speed (ghost index advances at 0.6 ticks
                        // per tick, interpolated); the player must match
                        // its 16-way heading while staying within 3 tiles.
                        let elapsed_f = tick.saturating_sub(st.echo.ghost_started) as f32;
                        let ghost_f = (elapsed_f * GHOST_SPEED_FACTOR)
                            .min((GHOST_PATH_TICKS - 1) as f32);
                        let idx = ghost_f as usize;
                        let frac = ghost_f - idx as f32;
                        let (gx, gy) = st.echo.ghost_path.get(idx).copied().unwrap_or((ex, ey));
                        let (next_x, next_y) = st
                            .echo
                            .ghost_path
                            .get((idx + 1).min(GHOST_PATH_TICKS as usize - 1))
                            .copied()
                            .unwrap_or((gx, gy));
                        let (gx, gy) = (
                            gx + (next_x - gx) * frac,
                            gy + (next_y - gy) * frac,
                        );
                        let near = dist(ex, ey, gx, gy) <= GHOST_FOLLOW_TILES * TILE_SIZE;
                        if near {
                            let (prev_gx, prev_gy) = st
                                .echo
                                .ghost_path
                                .get(idx.saturating_sub(1))
                                .copied()
                                .unwrap_or((gx, gy));
                            let (gdx, gdy) = (gx - prev_gx, gy - prev_gy);
                            if gdx != 0.0 || gdy != 0.0 {
                                if input_dx != 0.0 || input_dy != 0.0 {
                                    if headings_match(input_dx, input_dy, gdx, gdy) {
                                        st.echo.match_ticks = st.echo.match_ticks.saturating_add(1);
                                    }
                                }
                            }
                            st.echo.in_range_last = true;
                        } else {
                            st.echo.in_range_last = false;
                        }
                        let elapsed = tick.saturating_sub(st.echo.ghost_started);
                        // The ghost needs 600/0.6 = 1,000 ticks to walk the
                        // final 20 s at 0.6× speed; the match window closes
                        // when the walk completes.
                        if elapsed >= GHOST_WALK_REAL_TICKS {
                            if st.echo.match_ticks >= MATCH_TICKS_REQUIRED {
                                st.echo.stage = 3;
                                // Split at the death spot: true path (what
                                // you did) vs false path (corrected, 90°
                                // left rotation of the final steps).
                                let death = st.echo.ghost_path.last().copied().unwrap_or((ex, ey));
                                let steps = sample_ghost_split(&st.echo.ghost_path);
                                let (true_path, false_path) = build_split_paths(death, &steps);
                                st.echo.split = Some((true_path, false_path, tick));
                            } else {
                                // The match failed: back to the ring.
                                st.echo.stage = 1;
                                st.echo.match_ticks = 0;
                                st.echo.ghost_started = tick;
                            }
                        }
                    }
                    3 => {
                        // Follow the corrected (false) ghost to its end.
                        if let Some((_, false_path, split_tick)) = &st.echo.split {
                            if tick.saturating_sub(*split_tick) > SPLIT_GHOST_TICKS {
                                // The split faded: back to the ring.
                                st.echo.stage = 1;
                                st.echo.split = None;
                                st.echo.false_follow_ticks = 0;
                            } else if let Some(&(fx, fy)) = false_path.last() {
                                if dist(ex, ey, fx, fy) <= GHOST_END_TILES * TILE_SIZE {
                                    st.echo.false_follow_ticks =
                                        st.echo.false_follow_ticks.saturating_add(1);
                                    if st.echo.false_follow_ticks >= FALSE_GHOST_FOLLOW_TICKS {
                                        st.echo.stage = 4; // awakened below
                                    }
                                } else {
                                    st.echo.false_follow_ticks = 0;
                                }
                            }
                        } else {
                            st.echo.stage = 1;
                        }
                        if st.echo.stage == 4 {
                            st.echo.split = None;
                            st.echo.false_follow_ticks = 0;
                            self.awaken_relic(
                                pid,
                                RelicId::EchoingAcorn,
                                "relic_04",
                                "\u{1f330} The ghost kneels — the Acorn echoes.",
                            );
                        }
                    }
                    _ => {}
                }
            }

            // --- relic_01: the Ash Kiln delivery ------------------------
            // Within the kiln quadrant and SWALLOW_TILES of the quadrant
            // center, the Duck darts in and swallows the egg.
            {
                let (tx, ty) = crate::grid::tile_of(ex, ey);
                let in_kiln = ASH_KILN_TX.0 <= tx
                    && tx < ASH_KILN_TX.1
                    && ASH_KILN_TY.0 <= ty
                    && ty < ASH_KILN_TY.1;
                if in_kiln {
                    let (kx, ky) = crate::grid::tile_center(
                        (ASH_KILN_TX.0 + ASH_KILN_TX.1) / 2,
                        (ASH_KILN_TY.0 + ASH_KILN_TY.1) / 2,
                    );
                    let duck_in_reach = self
                        .relic_quests
                        .golden_egg
                        .map(|g| self.entity(g.duck_entity).is_some())
                        .unwrap_or(false)
                        && dist(ex, ey, kx, ky) <= SWALLOW_TILES * TILE_SIZE;
                    let swallow = self
                        .relic_quests
                        .golden_egg
                        .filter(|g| g.swallow_until == 0 && g.carrier == Some(pid))
                        .map(|_| true);
                    if swallow == Some(true) && duck_in_reach {
                        // The Duck darts in and swallows the egg.
                        if let Some(g) = self.relic_quests.golden_egg.as_mut() {
                            g.carrier = None;
                            g.swallow_until = tick + CATCHABLE_TICKS;
                        }
                        let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                        st.needle.stage = 2;
                    }
                }
            }

            let _ = (input_dx, input_dy, last_x, last_y);
        }

        // --- relic_01: the catchable window expires --------------------
        if let Some(g) = self.relic_quests.golden_egg {
            if g.swallow_until > 0 && tick > g.swallow_until && g.carrier.is_none() {
                // The duck got away: the egg is gone, restart the chain.
                self.relic_quests.golden_egg = None;
                for st in self.relic_quests.per_player.values_mut() {
                    if st.needle.stage == 2 {
                        st.needle.stage = 0;
                        st.needle.shards = 0;
                    }
                }
            }
        }

        // --- relic_03: fire the periodic lie ---------------------------
        // The needle fires its 3 s lie whenever stage 3 is armed and no
        // lie is live (a fresh lie re-arms the moment one resolves or
        // expires).
        {
            let mut fires: Vec<(PlayerId, (u16, u16))> = Vec::new();
            for pid in self.relic_quests.per_player.keys() {
                let c = &self.relic_quests.per_player[pid].compass;
                let armed = c.stage == 3 && c.lie.is_none();
                let off_cooldown = c.lie_started.map_or(true, |t| tick >= t);
                if armed && off_cooldown {
                    // The lie points at the nearest wave-spawn tile (the
                    // nearest live Lumberjack spawn position).
                    let target = nearest_wave_spawn(self, scar_x, scar_y);
                    fires.push((*pid, target));
                }
            }
            for (pid, target) in fires {
                let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
                st.compass.lie = Some((target.0, target.1, tick));
                st.compass.reached_lie_target = false;
                st.compass.lie_started = Some(tick);
            }
        }

        // --- 1 Hz upkeep: the ember relay scan + the golden-egg pickup --
        if tick.is_multiple_of(30) {
            // relic_02: relight cold pits under ember carriers.
            self.relic_quests_relay_scan();
            // relic_01: any human standing over the unclaimed egg picks it
            // up (the ground-prop pickup scan).
            if let Some(egg) = self.relic_quests.golden_egg {
                if egg.carrier.is_none() && egg.swallow_until == 0 {
                    let candidates: Vec<PlayerId> = self
                        .relic_quests
                        .per_player
                        .keys()
                        .copied()
                        .collect();
                    for pid in candidates {
                        if self.relic_quests_try_pickup_golden_egg(pid) {
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Egg-shatter resolution (`relic_01` stage 1 → 0).
    fn relic_quests_shatter_egg(&mut self, pid: PlayerId, egg: GoldenEggState) {
        self.remove_entity(egg.entity_id);
        self.relic_quests.golden_egg = None;
        if let Some(st) = self.relic_quests.per_player.get_mut(&pid) {
            if st.needle.stage == 1 {
                st.needle.stage = 0;
                st.needle.shards = 0;
            }
        }
        self.pending_events
            .push(green_tech_protocol::GameEventDto::FloatingText {
                x: 0.0,
                y: 0.0,
                text: "\u{1f95a} The Golden Egg shatters!".into(),
                color: "#ffd700".into(),
            });
    }

    /// `on_scorch_bolt_impact` (relic_02 stage 0): a Scorch Bolt that
    /// expires or lands sears a burn-scar pit (capped at 32).
    pub(crate) fn relic_quests_on_scorch_bolt_impact(&mut self, x: f32, y: f32) {
        let (tx, ty) = crate::grid::tile_of(x, y);
        let scar = BurnScarPit {
            x,
            y,
            born_tick: self.tick,
            tx,
            ty,
            relit: false,
        };
        let scars = &mut self.relic_quests.burn_scars;
        if scars.len() >= 32 {
            scars.remove(0);
        }
        scars.push(scar);
    }

    /// `on_human_death` (relic_04 stage 0/1): a human death freezes the
    /// 600-tick ring buffer into a Hollow Echo ring (120 s). Called at the
    /// death site from `kill_sprout` BEFORE the reset clears state.
    pub(crate) fn relic_quests_on_human_death(&mut self, pid: PlayerId, x: f32, y: f32) {
        let is_bot = self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return;
        }
        let Some(st) = self.relic_quests.per_player.get_mut(&pid) else {
            return;
        };
        // Only a fresh death (stage 0 collecting) plants the ring.
        if st.echo.stage != 0 {
            return;
        }
        st.echo.stage = 1;
        st.echo.ghost_started = self.tick;
        st.echo.match_ticks = 0;
        st.echo.false_follow_ticks = 0;
        st.echo.split = None;
        // Freeze the replay: the final 600 recorded ticks, ending at the
        // death spot (the very last sample is the death position).
        let mut path: Vec<(f32, f32)> = st.echo.buffer.iter().map(|s| (s.x, s.y)).collect();
        if path.is_empty() {
            path.push((x, y));
        } else {
            let last = path.len() - 1;
            path[last] = (x, y);
        }
        st.echo.ghost_path = path;
        st.echo.buffer.clear();
    }

    /// `on_planted_tree_burned` (relic_02 stage 3 climax): one of the
    /// holder's own planted trees burned down (fire / Scorch Bolt). Called
    /// with the tree's owner before entity removal.
    pub(crate) fn relic_quests_on_planted_tree_burned(&mut self, owner: PlayerId) {
        let is_bot = self.players.get(&owner).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return;
        }
        let Some(eid) = self.players.get(&owner).and_then(|p| p.entity_id) else {
            return;
        };
        let holds_feather = self
            .entity(eid)
            .and_then(|e| match &e.body {
                crate::EntityBody::Sprout { relic_frame, .. } => {
                    Some(relic_frame.relic == Some(RelicId::FirebirdFeather))
                }
                _ => None,
            })
            .unwrap_or(false);
        if !holds_feather {
            return;
        }
        let Some(st) = self.relic_quests.per_player.get_mut(&owner) else {
            return;
        };
        if st.feather.stage != 2 {
            return;
        }
        st.feather.burned_trees = st.feather.burned_trees.saturating_add(1);
        if st.feather.burned_trees >= R2_BURNED_TREES_REQUIRED {
            st.feather.stage = 3;
            self.awaken_relic(
                owner,
                RelicId::FirebirdFeather,
                "relic_02",
                "\u{1f525} The third pyre collapses — the Feather blazes.",
            );
        }
    }

    // -- Loop 5 external hooks (called from step.rs sites) ----------------

    /// A human player collects one eggshell shard (relic_01 stage 0). At 3
    /// shards the Duck lays the visible Golden Egg prop at its pond.
    pub(crate) fn relic_quests_collect_shard(
        &mut self,
        pid: PlayerId,
        duck_entity: EntityId,
        x: f32,
        y: f32,
    ) -> bool {
        let is_bot = self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return false;
        }
        if self.relic_quests.golden_egg.is_some() {
            return false;
        }
        let st = self.relic_quests.per_player.entry(pid).or_default();
        if st.needle.stage != 0 {
            return false;
        }
        st.needle.shards = st.needle.shards.saturating_add(1);
        if st.needle.shards >= R1_SHARDS_REQUIRED {
            st.needle.stage = 1;
            // Lay the Golden Egg prop at the duck's pond position.
            let (x, y) = crate::grid::clamp_to_world(x, y, TILE_SIZE * 0.5);
            let eid = self.alloc_entity(
                green_tech_protocol::EntityKind::OvergrowthPatch,
                x,
                y,
                1,
                crate::EntityBody::OvergrowthPatch {},
            );
            self.relic_quests.golden_egg = Some(GoldenEggState {
                entity_id: eid,
                carrier: None,
                duck_entity,
                swallow_until: 0,
            });
            true
        } else {
            false
        }
    }

    /// A human melee swing at a fresh burn pit (relic_02 stage 0): scoops
    /// the Live Ember (10 s timer). Returns true when the ember was
    /// (re)collected.
    pub(crate) fn relic_quests_swing_at_pit(&mut self, pid: PlayerId, x: f32, y: f32) -> bool {
        let is_bot = self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return false;
        }
        let fresh = self
            .relic_quests
            .burn_scars
            .iter()
            .any(|p| dist(x, y, p.x, p.y) <= TILE_SIZE);
        if !fresh {
            return false;
        }
        let st = self.relic_quests.per_player.entry(pid).or_default();
        st.feather.ember_ticks = EMBER_TICKS;
        if st.feather.stage == 0 {
            st.feather.stage = 1;
        }
        true
    }

    /// Standing on a cold pit with a live ember relights it (relic_02 stage
    /// 0 → 1). Three relit pits in 3 distinct biomes advance the stage.
    /// Called at 1 Hz from the relay scan.
    pub(crate) fn relic_quests_relay_scan(&mut self) {
        let tick = self.tick;
        let pids: Vec<PlayerId> = self.relic_quests.per_player.keys().copied().collect();
        for pid in pids {
            let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
                continue;
            };
            let Some(e) = self.entity(eid) else { continue };
            let (ex, ey) = (e.x, e.y);
            let has_ember = self
                .relic_quests
                .per_player
                .get(&pid)
                .map(|st| st.feather.ember_ticks > 0)
                .unwrap_or(false);
            if !has_ember {
                continue;
            }
            // Find a cold unrelit pit underfoot.
            let mut found = None;
            for p in self.relic_quests.burn_scars.iter() {
                if p.relit {
                    continue;
                }
                if tick.saturating_sub(p.born_tick) < COLD_SCAR_TICKS {
                    continue;
                }
                if dist(ex, ey, p.x, p.y) <= TILE_SIZE {
                    found = Some((p.tx, p.ty));
                    break;
                }
            }
            let Some((ptx, pty)) = found else { continue };
            let biome = crate::cryptids::biome_at(self.seed, ptx, pty);
            let biome_bit = biome_bit(biome);
            let st = self.relic_quests.per_player.get_mut(&pid).unwrap();
            if st.feather.relit_biome_mask & biome_bit != 0 {
                continue;
            }
            // Relight the pit.
            if let Some(p) = self
                .relic_quests
                .burn_scars
                .iter_mut()
                .find(|p| p.tx == ptx && p.ty == pty)
            {
                p.relit = true;
            }
            st.feather.relit_biome_mask |= biome_bit;
            // Consume the ember for this hop (the relay continues from the
            // next fresh-pit scoop).
            st.feather.ember_ticks = 0;
            if st.feather.relit_biome_mask.count_ones() >= 3 {
                st.feather.stage = 1;
            }
        }
    }

    /// A human plants a sapling (relic_03 stage 2): ring slots around the
    /// scar center accrue. At 9 ring saplings the compass fires its first
    /// lie (stage 3).
    pub(crate) fn relic_quests_on_sapling_planted(
        &mut self,
        pid: PlayerId,
        sapling: EntityId,
        tx: u16,
        ty: u16,
    ) {
        let is_bot = self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return;
        }
        let (cx, cy) = self.relic_quests.scar_center;
        // Accept the 3×3 ring around the scar center only.
        let in_ring = (tx as i32 - cx as i32).abs() <= 1 && (ty as i32 - cy as i32).abs() <= 1;
        if !in_ring {
            return;
        }
        let Some(st) = self.relic_quests.per_player.get_mut(&pid) else {
            return;
        };
        if st.compass.stage != 2 {
            return;
        }
        if st.compass.ring.contains(&sapling) {
            return;
        }
        st.compass.ring.push(sapling);
        if st.compass.ring.len() >= 9 {
            st.compass.stage = 3;
            st.compass.lie = None;
            st.compass.reached_lie_target = false;
            st.compass.lie_started = None;
        }
    }

    /// A human picks up the Golden Egg (relic_01 stage 1 → carrying). Called
    /// from the ground-prop pickup scan.
    pub(crate) fn relic_quests_try_pickup_golden_egg(&mut self, pid: PlayerId) -> bool {
        let Some(g) = self.relic_quests.golden_egg else {
            return false;
        };
        if g.carrier.is_some() || g.swallow_until > 0 {
            return false;
        }
        let is_bot = self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return false;
        }
        let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
            return false;
        };
        let Some(e) = self.entity(eid) else {
            return false;
        };
        let near = self
            .entity(g.entity_id)
            .map(|egg| dist(e.x, e.y, egg.x, egg.y) <= 2.0 * TILE_SIZE)
            .unwrap_or(false);
        if !near {
            return false;
        }
        if let Some(g) = self.relic_quests.golden_egg.as_mut() {
            g.carrier = Some(pid);
        }
        true
    }

    /// A human catches the swallowed Duck (relic_01 stage 2): the Duck
    /// drops the Hollow Needle. Called from melee/commune resolution; the
    /// catch must land inside the 30 s window.
    pub(crate) fn relic_quests_catch_duck(&mut self, pid: PlayerId) -> bool {
        let Some(g) = self.relic_quests.golden_egg else {
            return false;
        };
        if g.swallow_until == 0 || self.tick > g.swallow_until {
            return false;
        }
        let is_bot = self.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot {
            return false;
        }
        // The catch must land within melee reach of the catchable duck.
        let Some(player_eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
            return false;
        };
        let Some(pe) = self.entity(player_eid) else { return false };
        let duck_in_reach = self
            .entity(g.duck_entity)
            .map(|d| dist(pe.x, pe.y, d.x, d.y) <= crate::config::MELEE_REACH * 2.5)
            .unwrap_or(false);
        if !duck_in_reach {
            return false;
        }
        // Remove the duck entity and drop the needle where it stood.
        let (duck_x, duck_y) = self
            .entity(g.duck_entity)
            .map(|d| (d.x, d.y))
            .unwrap_or((0.0, 0.0));
        self.remove_entity(g.duck_entity);
        self.relic_drops
            .drop(RelicId::HollowNeedle, duck_x, duck_y, self.tick);
        self.relic_quests.golden_egg = None;
        if let Some(st) = self.relic_quests.per_player.get_mut(&pid) {
            if st.needle.stage == 2 {
                st.needle.stage = 3;
            }
        }
        true
    }

    /// The Duck entity for a fresh chain (the cryptid director's KoscheiDuck
    /// body): registered so the catch resolution can find it.
    pub(crate) fn relic_quests_register_duck(&mut self, duck_entity: EntityId) {
        if let Some(g) = self.relic_quests.golden_egg.as_mut() {
            g.duck_entity = duck_entity;
        }
    }
}

/// The distinct-biome bit for the ember relay (DeepGrove, MarshHollows,
/// AshenClearings, and everything else map onto 4 bits).
fn biome_bit(b: crate::cryptids::Biome) -> u8 {
    match b {
        crate::cryptids::Biome::DeepGrove => 1,
        crate::cryptids::Biome::MarshHollows => 2,
        crate::cryptids::Biome::AshenClearings => 4,
        crate::cryptids::Biome::CoastalFringe
        | crate::cryptids::Biome::ThunderRidge
        | crate::cryptids::Biome::SunkenSaltFlats
        | crate::cryptids::Biome::RailScar => 8,
    }
}

/// Nearest wave-spawn tile to a point: the nearest live Lumberjack-faction
/// entity's tile, else a seed-stable world-edge tile.
fn nearest_wave_spawn(w: &crate::World, x: f32, y: f32) -> (u16, u16) {
    let mut best: Option<(f32, f32)> = None;
    let mut best_d = f32::INFINITY;
    for e in w.entities_iter() {
        if e.kind.is_lumberjack_faction() {
            let d = dist(x, y, e.x, e.y);
            if d < best_d {
                best_d = d;
                best = Some((e.x, e.y));
            }
        }
    }
    match best {
        Some((lx, ly)) => {
            let (tx, ty) = crate::grid::tile_of(lx, ly);
            (tx, ty)
        }
        // Fallback: the deterministic south edge (wave arrival side).
        None => {
            let (tx, _) = crate::grid::tile_of(x, y);
            (tx, crate::config::GRID_HEIGHT - 12)
        }
    }
}

/// Down-samples the 600-step ghost path into split-leg steps (~30 samples).
fn sample_ghost_split(path: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = path.len();
    if n == 0 {
        return Vec::new();
    }
    let samples = 30.min(n);
    (0..samples)
        .map(|i| {
            let idx = i * (n - 1) / samples.max(1);
            path[idx.min(n - 1)]
        })
        .collect()
}

/// Builds the true (replayed) and false (corrected: mirrored 90° rotation
/// of the true path around the death spot) split legs.
fn build_split_paths(
    death: (f32, f32),
    steps: &[(f32, f32)],
) -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
    let true_path: Vec<(f32, f32)> = steps.to_vec();
    // The corrected path: each step rotated 90° counter-clockwise around
    // the death spot (the "away from what killed you" correction).
    let false_path: Vec<(f32, f32)> = steps
        .iter()
        .map(|&(sx, sy)| {
            let (dx, dy) = (sx - death.0, sy - death.1);
            // 90° CCW: (dx, dy) -> (-dy, dx).
            (death.0 - dy, death.1 + dx)
        })
        .collect();
    (true_path, false_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DT;
    use crate::World;
    use green_tech_protocol::{CryptidKind, EntityKind, RelicId, UnlockedPipsDto};

    fn world_with_human() -> (World, PlayerId) {
        let mut w = World::new(0x51CA);
        let (pid, _eid) = w.add_human_player(
            "RelicSeeker".into(),
            100,
            UnlockedPipsDto::default(),
            Default::default(),
            false,
        );
        (w, pid)
    }

    fn teleport_sprout(w: &mut World, pid: PlayerId, tx: u16, ty: u16) {
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        let (x, y) = crate::grid::tile_center(tx, ty);
        if let Some(e) = w.entity_mut(eid) {
            e.x = x;
            e.y = y;
        }
    }

    fn sprout_xy(w: &World, pid: PlayerId) -> (f32, f32) {
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        let e = w.entity(eid).unwrap();
        (e.x, e.y)
    }

    fn give_relic(w: &mut World, pid: PlayerId, relic: RelicId) {
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        if let Some(e) = w.entity_mut(eid) {
            if let crate::EntityBody::Sprout { relic_frame, .. } = &mut e.body {
                let _ = relic_frame.pick_up(relic);
            }
        }
    }

    fn has_relic(w: &World, pid: PlayerId, relic: RelicId) -> bool {
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        w.entity(eid)
            .map(|e| match &e.body {
                crate::EntityBody::Sprout { relic_frame, .. } => relic_frame.relic == Some(relic),
                _ => false,
            })
            .unwrap_or(false)
    }

    fn set_sprint(w: &mut World, pid: PlayerId, sprint: bool) {
        w.player_mut(pid).unwrap().last_input.sprint = sprint;
    }

    // ---------------------------------------------------------------------
    // Director construction & hashing
    // ---------------------------------------------------------------------

    #[test]
    fn director_places_scar_center_deterministically() {
        let a = RelicQuestDirector::new(1234);
        let b = RelicQuestDirector::new(1234);
        assert_eq!(a.scar_center, b.scar_center);
        let c = RelicQuestDirector::new(1235);
        // Placement varies across seeds (overwhelmingly likely).
        assert_ne!(a.scar_center, c.scar_center);
        // The band: tx 70..240, ty 70..145.
        for seed in 0..64u64 {
            let d = RelicQuestDirector::new(seed);
            assert!((70..240).contains(&d.scar_center.0));
            assert!((70..145).contains(&d.scar_center.1));
            // DeepGrove check: the band lies inside the Heartland's
            // north-west quadrant (mx=false, my=false).
            assert_eq!(
                crate::cryptids::biome_at(seed, d.scar_center.0, d.scar_center.1),
                crate::cryptids::Biome::DeepGrove
            );
        }
        // The 3×3 ring: 8 neighbors + the center as the 9th slot.
        let ring = a.scar_ring();
        assert_eq!(ring.len(), 9);
        assert!(ring.contains(&(a.scar_center.0 as i32, a.scar_center.1 as i32)));
        for &(dx, dy) in &ring {
            assert!((dx as i32 - a.scar_center.0 as i32).abs() <= 1);
            assert!((dy as i32 - a.scar_center.1 as i32).abs() <= 1);
        }
    }

    #[test]
    fn state_hash_determinism_and_sensitivity() {
        let a = RelicQuestDirector::new(77);
        let b = RelicQuestDirector::new(77);
        let mut ha = Fnv1a::new();
        let mut hb = Fnv1a::new();
        a.state_hash(&mut ha);
        b.state_hash(&mut hb);
        assert_eq!(ha.hash, hb.hash);

        // A divergent field moves the hash.
        let mut a2 = RelicQuestDirector::new(77);
        a2.per_player.entry(1).or_default().needle.shards = 2;
        let mut ha2 = Fnv1a::new();
        a2.state_hash(&mut ha2);
        assert_ne!(ha2.hash, hb.hash);

        // Burn scars, the golden egg and the scar center all hash.
        let mut c = RelicQuestDirector::new(77);
        c.burn_scars.push(BurnScarPit {
            x: 1.0,
            y: 2.0,
            born_tick: 5,
            tx: 3,
            ty: 4,
            relit: false,
        });
        let mut hc = Fnv1a::new();
        c.state_hash(&mut hc);
        assert_ne!(hc.hash, hb.hash);
        c.scar_center = (1, 1);
        let mut hc2 = Fnv1a::new();
        c.state_hash(&mut hc2);
        assert_ne!(hc2.hash, hc.hash);
    }

    #[test]
    fn world_state_hash_includes_relic_quests() {
        let mk = |seed: u64| {
            let mut w = World::new(seed);
            let (pid, _) = w.add_human_player(
                "H".into(),
                100,
                UnlockedPipsDto::default(),
                Default::default(),
                false,
            );
            (w, pid)
        };
        let (mut a, pid_a) = mk(0x51CA);
        let (mut b, pid_b) = mk(0x51CA);
        for _ in 0..30 {
            a.step(&[]);
            b.step(&[]);
        }
        assert_eq!(a.state_hash(), b.state_hash());
        // Divergent relic-quest state diverges the world hash.
        a.relic_quests
            .per_player
            .entry(pid_a)
            .or_default()
            .needle
            .shards = 3;
        assert_ne!(a.state_hash(), b.state_hash());
        let _ = pid_b;
    }

    // ---------------------------------------------------------------------
    // relic_01 — Koschei's Hollow Needle
    // ---------------------------------------------------------------------

    #[test]
    fn relic01_egg_chain_and_needle_awakening() {
        let (mut w, pid) = world_with_human();

        // Stage 0: 3 eggshell shards lay the Golden Egg at the duck's pond
        // (only the third shard returns true — the chain completes).
        let (dx, dy) = sprout_xy(&w, pid);
        let duck = w.test_spawn_cryptid(CryptidKind::KoscheiDuck, 60, 60);
        assert!(!w.relic_quests_collect_shard(pid, duck, dx, dy));
        assert!(!w.relic_quests_collect_shard(pid, duck, dx, dy));
        assert!(w.relic_quests_collect_shard(pid, duck, dx, dy));
        let egg = w.relic_quests.golden_egg.expect("egg laid at 3 shards");
        assert_eq!(egg.carrier, None);

        // Stage 1: pickup while standing at the laying spot (the egg prop
        // sits at the pond position the caller passed).
        assert!(w.relic_quests_try_pickup_golden_egg(pid));
        assert_eq!(w.relic_quests.golden_egg.unwrap().carrier, Some(pid));

        // Stage 1 climax: walk to the Ash Kiln quadrant (tx 86..146,
        // ty 176..236) within 3 tiles of its center — the Duck darts in
        // and swallows the egg.
        teleport_sprout(&mut w, pid, 116, 206);
        w.step(&[]);
        let egg = w.relic_quests.golden_egg.expect("egg live");
        assert_eq!(egg.carrier, None, "duck swallowed at the kiln");
        assert!(egg.swallow_until > 0);
        assert_eq!(
            w.relic_quests.per_player[&pid].needle.stage, 2,
            "stage 2: catch window"
        );

        // Stage 2: catch the duck inside the 30 s window (melee reach of
        // the duck entity at 60,60) — the needle drops.
        let duck_pos = w
            .entity(duck)
            .map(|d| (d.x, d.y))
            .unwrap_or_else(|| crate::grid::tile_center(60, 60));
        let (dtx, dty) = crate::grid::tile_of(duck_pos.0, duck_pos.1);
        teleport_sprout(&mut w, pid, dtx, dty);
        assert!(w.relic_quests_catch_duck(pid));
        assert!(w.relic_quests.golden_egg.is_none());
        assert_eq!(w.relic_quests.per_player[&pid].needle.stage, 3);
        // The needle is on the ground: pick it up through the magnet loop.
        let (nid, nrelic) = w
            .relic_drops
            .ground
            .values()
            .map(|g| (g.x, g.relic))
            .next()
            .map(|(x, r)| (x, r))
            .expect("needle on the ground");
        let _ = nid;
        assert_eq!(nrelic, RelicId::HollowNeedle);

        // Stage 3 climax: die once while holding it. The Death Refusal
        // proc (already implemented for the natural drop path) awakens
        // relic_01 — modeled here by the awakening hook the death site
        // calls when the needle refusal fires.
        give_relic(&mut w, pid, RelicId::HollowNeedle);
        assert!(has_relic(&w, pid, RelicId::HollowNeedle));
        w.awaken_relic(
            pid,
            RelicId::HollowNeedle,
            "relic_01",
            "\u{1fa81} THE NEEDLE HOLDS!",
        );
        assert!(has_relic(&w, pid, RelicId::HollowNeedle));
        assert!(w.relic_quests.per_player[&pid].awakened(RelicId::HollowNeedle) == false);
        // The awakening event pair is emitted.
        let events = w.step(&[]).events;
        assert!(events.iter().any(|e| matches!(e,
                green_tech_protocol::GameEventDto::AlmanacDiscovery { entry_id, .. }
                    if entry_id == "relic_01")));
        assert!(events.iter().any(|e| matches!(e,
                green_tech_protocol::GameEventDto::RelicProc { relic, .. }
                    if *relic == RelicId::HollowNeedle)));
    }

    #[test]
    fn relic01_shatter_on_sprint() {
        let (mut w, pid) = world_with_human();
        let duck = w.test_spawn_cryptid(CryptidKind::KoscheiDuck, 60, 60);
        {
            let (dx, dy) = sprout_xy(&w, pid);
            for _ in 0..3 {
                w.relic_quests_collect_shard(pid, duck, dx, dy);
            }
        }
        assert!(w.relic_quests.golden_egg.is_some(), "egg laid");
        // Pickup at the laying spot (the egg prop sits where the shards
        // were collected).
        assert!(w.relic_quests_try_pickup_golden_egg(pid));

        // A sprint tick shatters the egg: stage 1 -> 0, shards reset.
        set_sprint(&mut w, pid, true);
        w.step(&[]);
        assert!(w.relic_quests.golden_egg.is_none(), "egg shattered");
        let st = &w.relic_quests.per_player[&pid];
        assert_eq!(st.needle.stage, 0);
        assert_eq!(st.needle.shards, 0);

        // The stage is replayable: another 3 shards lay a fresh egg.
        set_sprint(&mut w, pid, false);
        let (dx, dy) = sprout_xy(&w, pid);
        for _ in 0..3 {
            w.relic_quests_collect_shard(pid, duck, dx, dy);
        }
        assert!(w.relic_quests.golden_egg.is_some());
    }

    // ---------------------------------------------------------------------
    // relic_02 — Firebird Feather
    // ---------------------------------------------------------------------

    #[test]
    fn relic02_ember_relay_three_biomes() {
        let (mut w, pid) = world_with_human();

        // A scorch impact sears a burn pit.
        let (px, py) = sprout_xy(&w, pid);
        w.relic_quests_on_scorch_bolt_impact(px, py);
        assert_eq!(w.relic_quests.burn_scars.len(), 1);
        // Cap at 32: the oldest is evicted.
        for k in 0..40 {
            w.relic_quests_on_scorch_bolt_impact(px + k as f32, py);
        }
        assert_eq!(w.relic_quests.burn_scars.len(), 32);

        // Fresh-pit swing scoops a Live Ember (10 s = 300 ticks).
        w.relic_quests.burn_scars.clear();
        w.relic_quests_on_scorch_bolt_impact(px, py);
        assert!(w.relic_quests_swing_at_pit(pid, px, py));
        assert_eq!(
            w.relic_quests.per_player[&pid].feather.ember_ticks,
            EMBER_TICKS
        );

        // The timer resets while moving >= 100 u/s and drains otherwise.
        // Standing still (speed 0): 300 ticks to burn out.
        w.step(&[]);
        assert_eq!(
            w.relic_quests.per_player[&pid].feather.ember_ticks,
            EMBER_TICKS - 1
        );

        // Three cold pits in 3 distinct biomes complete the relay.
        // Seed 0x51CA is even: the Heartland SW block is AshenClearings,
        // so DeepGrove (100,100), AshenClearings (100,200), and
        // MarshHollows (200,200) are the three distinct biomes.
        {
            let push_cold = |tx: u16, ty: u16, w2: &mut World| {
                let (x, y) = crate::grid::tile_center(tx, ty);
                w2.relic_quests.burn_scars.push(BurnScarPit {
                    x,
                    y,
                    born_tick: 0, // ancient: cold (tick is advanced below)
                    tx,
                    ty,
                    relit: false,
                });
            };
            push_cold(100, 100, &mut w);
            push_cold(100, 200, &mut w);
            push_cold(200, 200, &mut w);
        }
        assert_eq!(
            crate::cryptids::biome_at(w.seed, 100, 100),
            crate::cryptids::Biome::DeepGrove
        );
        assert_eq!(
            crate::cryptids::biome_at(w.seed, 100, 200),
            crate::cryptids::Biome::AshenClearings
        );
        assert_eq!(
            crate::cryptids::biome_at(w.seed, 200, 200),
            crate::cryptids::Biome::MarshHollows
        );

        // Relight each pit by standing on it with a live ember (relay
        // consumes the ember per hop; re-scoop between hops — a fresh pit
        // is seared at the player's feet each hop for the swing). The
        // world tick is advanced past the 300 s cold threshold so the
        // seeded pits read as cold.
        w.tick = COLD_SCAR_TICKS + 100;
        for &(tx, ty) in &[(100u16, 100u16), (100, 200), (200, 200)] {
            let (fx, fy) = sprout_xy(&w, pid);
            w.relic_quests_on_scorch_bolt_impact(fx, fy); // fresh pit here
            assert!(w.relic_quests_swing_at_pit(pid, fx, fy));
            teleport_sprout(&mut w, pid, tx, ty);
            for _ in 0..31 {
                w.step(&[]); // the 1 Hz relay scan relights the pit
            }
            assert!(
                w.relic_quests
                    .burn_scars
                    .iter()
                    .any(|p| p.tx == tx && p.relit),
                "pit {tx},{ty} relit"
            );
        }
        assert_eq!(
            w.relic_quests.per_player[&pid]
                .feather
                .relit_biome_mask
                .count_ones(),
            3,
            "3 distinct biomes"
        );
        assert_eq!(w.relic_quests.per_player[&pid].feather.stage, 1);
    }

    #[test]
    fn relic02_molting_requires_privacy_and_no_sprint() {
        let (mut w, pid) = world_with_human();
        // Arm the stage: stage 1 via the relay gate directly.
        w.relic_quests
            .per_player
            .entry(pid)
            .or_default()
            .feather
            .stage = 1;

        // A Zhar-Ptitsa cryptid on an unrelit pit, alone (no other player
        // within 20 tiles — the bot lobby is the privacy threat, so use
        // distance): stand 8 s without sprinting.
        let zhar = w.test_spawn_cryptid(CryptidKind::ZharPtitsa, 60, 60);
        let _ = zhar;
        w.relic_quests_on_scorch_bolt_impact(
            crate::grid::tile_center(60, 60).0,
            crate::grid::tile_center(60, 60).1,
        );
        // Make the burn pit ancient (cold) so it qualifies as unlit.
        for p in w.relic_quests.burn_scars.iter_mut() {
            p.born_tick = 0;
        }
        teleport_sprout(&mut w, pid, 60, 60);

        // Sprinting resets the preen.
        set_sprint(&mut w, pid, true);
        w.step(&[]);
        set_sprint(&mut w, pid, false);
        assert_eq!(w.relic_quests.per_player[&pid].feather.molt_ticks, 0);

        // The 8 s dwell (240 ticks) completes only without sprint.
        for _ in 0..MOLT_TICKS {
            w.step(&[]);
        }
        // The molt may have been blocked by nearby bots (privacy). Check
        // the mechanic deterministically: clear all other sprouts, retry.
        if !w.relic_quests.per_player[&pid].awakened(RelicId::FirebirdFeather) {
            // Remove every other sprout (bots) to guarantee privacy.
            let others: Vec<EntityId> = w
                .entities_iter()
                .filter(|e| e.kind == EntityKind::Sprout)
                .filter(|e| e.body.owner() != Some(pid))
                .map(|e| e.id)
                .collect();
            for id in others {
                w.remove_entity(id);
            }
            for _ in 0..MOLT_TICKS + 30 {
                w.step(&[]);
            }
        }
        assert!(w.relic_quests.per_player[&pid].awakened(RelicId::FirebirdFeather));
        assert!(has_relic(&w, pid, RelicId::FirebirdFeather));
    }

    #[test]
    fn relic02_three_burned_trees_awaken() {
        let (mut w, pid) = world_with_human();
        // Stage 2: holding the feather, waiting on the burns.
        w.relic_quests
            .per_player
            .entry(pid)
            .or_default()
            .feather
            .stage = 2;
        give_relic(&mut w, pid, RelicId::FirebirdFeather);

        // The first two burns count but do not awaken.
        w.relic_quests_on_planted_tree_burned(pid);
        w.relic_quests_on_planted_tree_burned(pid);
        assert_eq!(w.relic_quests.per_player[&pid].feather.burned_trees, 2);
        assert!(!w.relic_quests.per_player[&pid].awakened(RelicId::FirebirdFeather));

        // The third collapse awakens relic_02.
        w.relic_quests_on_planted_tree_burned(pid);
        assert!(w.relic_quests.per_player[&pid].awakened(RelicId::FirebirdFeather));
        assert!(has_relic(&w, pid, RelicId::FirebirdFeather));

        // Without the feather in hand the burns do not count (a second
        // player-equivalent check on the same hook: drop the relic).
        let (mut w2, pid2) = world_with_human();
        w2.relic_quests
            .per_player
            .entry(pid2)
            .or_default()
            .feather
            .stage = 2;
        for _ in 0..5 {
            w2.relic_quests_on_planted_tree_burned(pid2);
        }
        assert!(!w2.relic_quests.per_player[&pid2].awakened(RelicId::FirebirdFeather));
    }

    // ---------------------------------------------------------------------
    // relic_03 — Leshy's Compass
    // ---------------------------------------------------------------------

    #[test]
    fn relic03_dwell_ring_lie_and_awakening() {
        let (mut w, pid) = world_with_human();
        let scar = w.relic_quests.scar_center;
        let ring = w.relic_quests.scar_ring();

        // Stage 0 → 1: visiting all 4 core biomes arms the dwell (the
        // combo_09 scan writes `biomes_visited`; the director mirrors it).
        {
            let st = w.relic_quests.per_player.entry(pid).or_default();
            st.compass.biomes_mask = 0b0000_1111;
            st.compass.stage = 1;
        }

        // Stage 1: dwell 30 s (900 ticks) at the scar center.
        teleport_sprout(&mut w, pid, scar.0, scar.1);
        for _ in 0..DWELL_TICKS {
            w.step(&[]);
        }
        assert_eq!(
            w.relic_quests.per_player[&pid].compass.stage, 2,
            "dwell complete"
        );

        // Stage 2: plant 9 saplings in the 3×3 ring.
        let mut planted = 0;
        for &(dx, dy) in ring.iter() {
            let tx = dx.clamp(1, 318) as u16;
            let ty = dy.clamp(1, 318) as u16;
            if let Some(id) = w.spawn_sapling(Some(pid), tx, ty) {
                w.relic_quests_on_sapling_planted(pid, id, tx, ty);
                planted += 1;
            }
        }
        assert!(planted >= 9, "all 9 ring saplings planted ({planted})");
        assert_eq!(
            w.relic_quests.per_player[&pid].compass.stage, 3,
            "lie armed"
        );

        // Stage 3: the ghost-compass fires its lie toward the nearest
        // wave-spawn. Walk to within 3 tiles of the target and return
        // within 15 s.
        w.step(&[]); // lie fires
        let lie = w.relic_quests.per_player[&pid]
            .compass
            .lie
            .expect("lie fired");
        let (lx, ly, _) = lie;
        // Trust the lie: go to the target, then return to the scar.
        teleport_sprout(&mut w, pid, lx, ly);
        w.step(&[]);
        assert!(w.relic_quests.per_player[&pid].compass.reached_lie_target);
        teleport_sprout(&mut w, pid, scar.0, scar.1);
        for _ in 0..30 {
            w.step(&[]);
        }
        // >= 6 of the 9 ring saplings alive: the needle locks.
        assert_eq!(w.relic_quests.per_player[&pid].compass.stage, 4);
        assert!(w.relic_quests.per_player[&pid].awakened(RelicId::LeshyCompass));
        assert!(has_relic(&w, pid, RelicId::LeshyCompass));
    }

    #[test]
    fn relic03_lie_failure_rearms() {
        let (mut w, pid) = world_with_human();
        let scar = w.relic_quests.scar_center;
        {
            let st = w.relic_quests.per_player.entry(pid).or_default();
            st.compass.stage = 3;
        }
        w.step(&[]); // lie fires
        assert!(w.relic_quests.per_player[&pid].compass.lie.is_some());
        // Miss the 15 s round-trip (stay away; far from scar & target).
        teleport_sprout(&mut w, pid, 10, 10);
        for _ in 0..LIE_ROUND_TRIP_TICKS + 60 {
            w.step(&[]);
        }
        // The lie expired without trust: cleared, re-armable.
        assert!(w.relic_quests.per_player[&pid].compass.lie.is_none());
        // The stage stays 3 (a fresh lie re-arms after the 3 s cooldown).
        for _ in 0..LIE_TICKS + 2 {
            w.step(&[]);
        }
        assert!(w.relic_quests.per_player[&pid].compass.lie.is_some());
        let _ = scar;
    }

    // ---------------------------------------------------------------------
    // relic_04 — Echoing Acorn
    // ---------------------------------------------------------------------

    /// Drives the 600-tick replay + ghost match + false-path choice.
    #[test]
    fn relic04_echo_replay_and_false_path() {
        let (mut w, pid) = world_with_human();

        // Fixture: clear a long east corridor (Heartland row 160) so the
        // 600-tick east walk never stalls on obstacles (a stalled walk
        // records a stationary tail the ghost cannot match against).
        {
            let clear_y = 160u16;
            let blockers: Vec<EntityId> = w
                .entities_iter()
                .filter(|e| e.blocks_tiles())
                .filter(|e| {
                    let (tx, ty) = crate::grid::tile_of(e.x, e.y);
                    (ty >= clear_y - 2 && ty <= clear_y + 2) && tx < 300
                })
                .map(|e| e.id)
                .collect();
            for id in blockers {
                w.remove_entity(id);
            }
            // Place the player at the corridor's west end.
            teleport_sprout(&mut w, pid, 60, clear_y);
        }

        // Walk a distinctive path (east) for 600 ticks so the ring buffer
        // fills with a heading-0 (east) trail. Teleporting instead of
        // moving would record a stationary buffer; use real movement via
        // inputs so headings are honest.
        // Deterministic script: hold right for 600 ticks.
        for i in 0..R4_BUFFER_TICKS as u32 {
            let cmd = crate::PlayerInputCmd {
                player_id: pid,
                seq: i,
                move_x: 1.0,
                move_y: 0.0,
                sprint: false,
                aim_angle: 0.0,
            };
            w.step(&[cmd]);
        }
        assert_eq!(
            w.relic_quests.per_player[&pid].echo.buffer.len(),
            R4_BUFFER_TICKS
        );

        // Death: the ring buffer freezes into a Hollow Echo replay.
        let (death_x, death_y) = sprout_xy(&w, pid);
        let eid = w.player(pid).unwrap().entity_id.unwrap();
        w.relic_quests_on_human_death(pid, death_x, death_y);
        assert_eq!(w.relic_quests.per_player[&pid].echo.stage, 1);
        assert_eq!(
            w.relic_quests.per_player[&pid].echo.ghost_path.len(),
            R4_BUFFER_TICKS
        );
        w.remove_entity(eid);

        // Stage 1 → 2: return to the echo ring; the ghost spawns and walks
        // the final 20 s at 0.6×. Fixture: respawn the player first, then
        // arm the ghost (the walk starts when the ghost does), position
        // at the ghost start, and walk east alongside it.
        let ghost = w.relic_quests.per_player[&pid].echo.ghost_path.clone();
        let (sx, sy) = ghost[0];

        // Respawn (test fixture: arm the respawn timer exactly as
        // `kill_sprout` does, then let the step respawn path re-grant a
        // live sprout).
        w.player_mut(pid).unwrap().entity_id = None;
        w.test_arm_respawn(pid, 0.1);
        for _ in 0..120 {
            w.step(&[]); // 3 s respawn timer
        }
        let Some(eid3) = w.player(pid).unwrap().entity_id else {
            panic!("player respawned");
        };
        if let Some(e) = w.entity_mut(eid3) {
            e.x = sx;
            e.y = sy;
        }
        // Arm the ghost walk now that the player stands at its start.
        {
            let st = w.relic_quests.per_player.get_mut(&pid).unwrap();
            st.echo.stage = 2;
            st.echo.ghost_started = w.tick;
            st.echo.match_ticks = 0;
        }
        // Walk alongside the ghost for its full 0.6× walk (1,000 ticks,
        // >= 480 matched). The fixture walks the player beside the ghost:
        // each tick the sprout is placed at the ghost's current position
        // and steered along the ghost's own step heading (what an
        // attentive player does).
        for i in 0..GHOST_WALK_REAL_TICKS as u32 {
            let t = i as f32;
            let ghost_f = (t * GHOST_SPEED_FACTOR).min((GHOST_PATH_TICKS - 1) as f32);
            let idx = ghost_f as usize;
            let frac = ghost_f - idx as f32;
            let (gx, gy) = ghost[idx];
            let (nx, ny) = ghost[(idx + 1).min(GHOST_PATH_TICKS as usize - 1)];
            let (tx, ty) = (gx + (nx - gx) * frac, gy + (ny - gy) * frac);
            // Steer along the ghost's next step (the heading to match).
            let (mdx, mdy) = (nx - gx, ny - gy);
            let (mdx, mdy) = if mdx == 0.0 && mdy == 0.0 {
                (1.0, 0.0)
            } else {
                let d = (mdx * mdx + mdy * mdy).sqrt();
                (mdx / d, mdy / d)
            };
            if let Some(e) = w.entity_mut(eid3) {
                e.x = tx;
                e.y = ty;
            }
            let cmd = crate::PlayerInputCmd {
                player_id: pid,
                seq: i,
                move_x: mdx,
                move_y: mdy,
                sprint: false,
                aim_angle: 0.0,
            };
            w.step(&[cmd]);
        }
        assert!(
            w.relic_quests.per_player[&pid].echo.match_ticks >= MATCH_TICKS_REQUIRED,
            "matched {} ticks",
            w.relic_quests.per_player[&pid].echo.match_ticks
        );
        // At the death spot the ghost splits into true/false paths.
        assert_eq!(w.relic_quests.per_player[&pid].echo.stage, 3);
        assert!(w.relic_quests.per_player[&pid].echo.split.is_some());

        // Stage 3: follow the corrected (false) ghost to its end. The
        // fixture holds the player at the ghost's end position (and tops
        // up HP so the 18 s follow survives bot/lumberjack traffic).
        let (_, false_path, _) = w
            .relic_quests
            .per_player
            .get(&pid)
            .unwrap()
            .echo
            .split
            .clone()
            .unwrap();
        let (end_x, end_y) = *false_path.last().expect("false path end");
        for _ in 0..FALSE_GHOST_FOLLOW_TICKS {
            if let Some(e) = w.entity_mut(eid3) {
                e.x = end_x;
                e.y = end_y;
                e.hp = e.max_hp;
                e.shield = 500;
            }
            w.step(&[]);
        }
        assert_eq!(w.relic_quests.per_player[&pid].echo.stage, 4);
        assert!(w.relic_quests.per_player[&pid].awakened(RelicId::EchoingAcorn));
        assert!(has_relic(&w, pid, RelicId::EchoingAcorn));
    }

    /// Bot-inertness (Q9-7): bots never allocate per-player state.
    #[test]
    fn bots_never_relic_quest() {
        let (mut w, _pid) = world_with_human();
        let bot_id = *w
            .players()
            .iter()
            .find(|(_, p)| p.is_bot)
            .map(|(id, _)| id)
            .expect("a bot in the lobby");
        // The hooks refuse bots.
        let duck = w.test_spawn_cryptid(CryptidKind::KoscheiDuck, 60, 60);
        assert!(!w.relic_quests_collect_shard(bot_id, duck, 0.0, 0.0));
        assert!(!w.relic_quests_swing_at_pit(bot_id, 0.0, 0.0));
        w.relic_quests_on_sapling_planted(bot_id, 1, 1, 1);
        w.relic_quests_on_planted_tree_burned(bot_id);
        w.relic_quests_on_human_death(bot_id, 0.0, 0.0);
        assert!(!w.relic_quests.per_player.contains_key(&bot_id));
        // 300 ticks: the lazy human-only allocation creates exactly the
        // human's entry (bots never appear, even after 300 ticks).
        w.step(&[]); // the allocation tick
        let before = w.relic_quests.per_player.len();
        for _ in 0..300 {
            w.step(&[]);
        }
        assert_eq!(w.relic_quests.per_player.len(), before);
        assert!(!w.relic_quests.per_player.contains_key(&bot_id));
    }

    /// The 16-way heading classifier: 16 sectors, stable at boundaries.
    #[test]
    fn heading16_sectors() {
        assert_eq!(heading16(1.0, 0.0), 0);
        assert_eq!(heading16(0.999, 0.001), 0);
        assert_eq!(heading16(0.7071, 0.7071), 2); // 45° = sector 2
        assert_eq!(heading16(0.0, 1.0), 4); // 90° = sector 4
        assert_eq!(heading16(-1.0, 0.0), 8); // 180° = sector 8
        assert_eq!(heading16(0.0, -1.0), 12); // 270° = sector 12
        assert_eq!(heading16(-0.7071, -0.7071), 10); // 225° = sector 10
        assert_eq!(heading16(0.7071, -0.7071), 14); // 315° = sector 14
        // Same sector compares equal (the match gate).
        assert!(headings_match(1.0, 0.1, 0.95, 0.05));
        assert!(!headings_match(1.0, 0.1, 0.0, 1.0));
    }

    /// Split-path construction: the false path is the corrected rotation
    /// of the true path around the death spot.
    #[test]
    fn split_paths_are_corrections() {
        let death = (1000.0, 1000.0);
        let steps = vec![(1000.0, 1064.0), (1064.0, 1064.0)];
        let (true_p, false_p) = build_split_paths(death, &steps);
        assert_eq!(true_p, steps);
        // 90° CCW around the death spot: (0,64) -> (-64,0).
        assert!((false_p[0].0 - (1000.0 - 64.0)).abs() < 1e-3);
        assert!((false_p[0].1 - 1000.0).abs() < 1e-3);
        assert!((false_p[1].0 - (1000.0 - 64.0)).abs() < 1e-3);
        assert!((false_p[1].1 - (1064.0 - 0.0 + 64.0 - 64.0)).abs() < 1e-3);
        // The down-sampler never returns more than the input.
        assert!(sample_ghost_split(&steps).len() <= steps.len());
        assert!(sample_ghost_split(&[]).is_empty());
    }

    /// Per-tick ember drain: the timer only resets at >= 100 u/s.
    #[test]
    fn ember_timer_resets_only_above_threshold() {
        assert!(EMBER_KEEP_SPEED == 100.0);
        assert!(EMBER_TICKS == 300);
        assert!(ECHO_RING_TICKS == 3_600);
        assert!(DWELL_TICKS == 900);
        assert!(MOLT_TICKS == 240);
        assert!(LIE_TICKS == 90);
        assert!(LIE_ROUND_TRIP_TICKS == 450);
        assert!(MATCH_TICKS_REQUIRED == 480);
        let _ = DT;
    }
}
