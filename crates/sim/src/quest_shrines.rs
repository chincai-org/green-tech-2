//! The Secret Quest Shrine director (`06` §1, §4.1).
//!
//! Five fixed shrines whose positions are pure functions of the world seed
//! (a dedicated RNG stream `seed ^ 0x5EED_5E5A`, so the legacy scatter
//! draw order is unperturbed), a per-player-per-match 3-stage riddle
//! dialogue resolved server-authoritatively on `ClientMsg::Commune`,
//! match-scoped Quest Blessings, and the cross-match Talisman Echo
//! (50% strength).
//!
//! Invariants (Q1–Q10, `06` §0): shrines are neutral, non-blocking,
//! non-targetable (`blocks_tiles() == false`, never in a target list);
//! all state is per-player-per-match, integer-tick windowed and fully
//! hashed into `World::state_hash()`; bots never commune; stage
//! transitions are monotonic 0→3; commune is rate-limited (30-tick
//! cooldown) so a duplicated frame can never double-grant a reward.

use std::collections::BTreeMap;

use green_tech_protocol::{EntityId, EntityKind, GameEventDto, PlayerId, QuestShrineKind, TILE_SIZE};

use crate::entities::EntityBody;
use crate::grid;
use crate::rng::{Fnv1a, Rng};
use crate::World;

/// Commune rate limit: one commune per player per second (`06` §1.3).
pub const COMMUNE_COOLDOWN_TICKS: u64 = 30;
/// Maximum commune distance from the shrine center (`06` §1.3: 2.5 tiles).
pub const COMMUNE_RANGE: f32 = TILE_SIZE * 2.5;

/// The Q-1 Power Core proximity (3.0 tiles from the Drowned Bell).
const Q1_POWER_CORE_TILES: f32 = 3.0;
/// The Q-2 plant annulus (2..4 tiles around the Antler Gate).
const Q2_RING_MIN_TILES: f32 = 2.0;
const Q2_RING_MAX_TILES: f32 = 4.0;
/// The Q-2 required owned trees in the annulus (stage II).
const Q2_TREES_REQUIRED: u32 = 6;
/// The Q-3 PyroSawyer kill radius (12 tiles from the Ash Kiln).
const Q3_PYROSAWYER_TILES: f32 = 12.0;
/// The Q-3 tree chop radius (10 tiles from the Ash Kiln).
const Q3_CHOP_TILES: f32 = 10.0;
/// The Q-3 required tree chops at stage III.
const Q3_CHOPS_REQUIRED: u32 = 3;
/// The Q-4 parry radius (6 tiles from the Storm Stone).
const Q4_PARRY_TILES: f32 = 6.0;
/// The Q-4 required parries at stage II.
const Q4_PARRIES_REQUIRED: u32 = 5;
/// The Q-4 attunement radius (5 tiles) and duration (900 ticks = 30 s).
const Q4_ATTUNE_TILES: f32 = 5.0;
const Q4_ATTUNE_TICKS: u64 = 900;
/// The Q-4 leaving grace: > 45 ticks (1.5 s) out of radius resets the timer.
const Q4_LEAVE_GRACE_TICKS: u64 = 45;
/// The Q-5 overgrowth harvest radius (8 tiles from the Weeping Font).
const Q5_OVERGROWTH_TILES: f32 = 8.0;
/// The Q-5 required overgrowth harvests at stage II.
const Q5_HARVESTS_REQUIRED: u32 = 5;
/// The Q-3 guardian PyroSawyer spawn offset (8 tiles at a deterministic angle).
const Q3_GUARDIAN_OFFSET_TILES: f32 = 8.0;
/// Echo blessing bits live at bit `i + 5` so a full blessing upgrades them.
const ECHO_BIT_SHIFT: u16 = 5;

/// One placed shrine (`06` §4.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShrineState {
    pub kind: QuestShrineKind,
    pub entity_id: EntityId,
    pub x: f32,
    pub y: f32,
}

/// The quest director: 5 shrines + all per-player-per-match quest state
/// (`06` §4.1). Fully hashed into `World::state_hash()`.
#[derive(Debug, Clone, Default)]
pub struct QuestDirector {
    /// Exactly 5, placed at `World::new` (seed-stable roster order Q-1..Q-5).
    pub shrines: Vec<ShrineState>,
    /// Per-player per-shrine stage, 0..=3 (monotonic, survives death).
    pub stage: BTreeMap<PlayerId, [u8; 5]>,
    /// Last commune tick per player (rate limit).
    pub commune_cd: BTreeMap<PlayerId, u64>,
    /// Q-3 stage-III chop counter (within 10 tiles of the kiln).
    pub q3_chops: BTreeMap<PlayerId, u32>,
    /// Q-4 stage-II parry counter (within 6 tiles of the stone, cap 5).
    pub q4_parries: BTreeMap<PlayerId, u32>,
    /// Q-4 stage-III attunement: continuous ticks within 5 tiles.
    pub q4_attune: BTreeMap<PlayerId, u64>,
    /// Q-4 stage-III attunement: the tick the player left the radius.
    pub q4_left_at: BTreeMap<PlayerId, Option<u64>>,
    /// Q-5 stage-II overgrowth-harvest counter (within 8 tiles of the font).
    pub q5_harvests: BTreeMap<PlayerId, u32>,
    /// Per-shrine one-shot Echo attunement bitmask (bit i = echo used).
    pub echoes_used: BTreeMap<PlayerId, u8>,
}

/// Stage-advance result for one commune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CommuneOutcome {
    /// Rejected (dead, not a shrine, too far, rate-limited).
    Rejected,
    /// Valid commune; the stage after it (no advance: condition unmet).
    Dialogue { stage: u8 },
    /// Stage advanced to `stage` (1..=3).
    Advanced { stage: u8 },
}

impl QuestDirector {
    /// Places the 5 shrines from the dedicated shrine RNG stream
    /// (`seed ^ 0x5EED_5E5A`, `06` §1.1 region bands). Called at the end of
    /// `World::new` so the legacy scatter draw order is untouched.
    pub fn place_shrines(&mut self, world: &mut World) {
        let mut rng = Rng::new(world.seed ^ 0x5EED_5E5A);
        for kind in QuestShrineKind::ALL {
            let (lo_x, hi_x, lo_y, hi_y) = shrine_band(kind);
            let tx = rng.next_range(lo_x, hi_x) as u16;
            let ty = rng.next_range(lo_y, hi_y) as u16;
            // Any tile works (shrines are non-blocking); the free-tile
            // search just avoids visually stacking on a rock.
            let (tx, ty) = world
                .find_free_tile_near(tx, ty, 6)
                .unwrap_or((tx.clamp(1, 198), ty.clamp(1, 198)));
            let (x, y) = grid::tile_center(tx, ty);
            let entity_id = world.alloc_entity(
                EntityKind::QuestShrine(kind),
                x,
                y,
                1,
                EntityBody::QuestShrine { kind },
            );
            self.shrines.push(ShrineState {
                kind,
                entity_id,
                x,
                y,
            });
        }
    }

    /// The shrine with the given entity id, if live.
    pub fn shrine_by_entity(&self, id: EntityId) -> Option<&ShrineState> {
        self.shrines.iter().find(|s| s.entity_id == id)
    }

    /// The roster index of `kind`.
    fn index(kind: QuestShrineKind) -> usize {
        QuestShrineKind::ALL
            .iter()
            .position(|k| *k == kind)
            .unwrap_or(0)
    }

    /// Player's stage for `kind` (0 if unseen).
    pub fn stage_of(&self, pid: PlayerId, kind: QuestShrineKind) -> u8 {
        self.stage
            .get(&pid)
            .map(|s| s[Self::index(kind)])
            .unwrap_or(0)
    }

    /// FNV-1a contribution (full director state, deterministic order).
    pub fn state_hash(&self, h: &mut Fnv1a) {
        h.write_u64(self.shrines.len() as u64);
        for s in &self.shrines {
            h.write_u64(s.entity_id);
            h.write_u64(s.kind as u64);
            h.write_f32(s.x);
            h.write_f32(s.y);
        }
        h.write_u64(self.stage.len() as u64);
        for (&pid, stages) in &self.stage {
            h.write_u64(pid);
            for s in stages {
                h.write_u8(*s);
            }
        }
        h.write_u64(self.commune_cd.len() as u64);
        for (&pid, &cd) in &self.commune_cd {
            h.write_u64(pid);
            h.write_u64(cd);
        }
        h.write_u64(self.q3_chops.len() as u64);
        for (&pid, &n) in &self.q3_chops {
            h.write_u64(pid);
            h.write_u32(n);
        }
        h.write_u64(self.q4_parries.len() as u64);
        for (&pid, &n) in &self.q4_parries {
            h.write_u64(pid);
            h.write_u32(n);
        }
        h.write_u64(self.q4_attune.len() as u64);
        for (&pid, &t) in &self.q4_attune {
            h.write_u64(pid);
            h.write_u64(t);
        }
        h.write_u64(self.q4_left_at.len() as u64);
        for (&pid, &l) in &self.q4_left_at {
            h.write_u64(pid);
            h.write_bool(l.is_some());
            if let Some(t) = l {
                h.write_u64(t);
            }
        }
        h.write_u64(self.q5_harvests.len() as u64);
        for (&pid, &n) in &self.q5_harvests {
            h.write_u64(pid);
            h.write_u32(n);
        }
        h.write_u64(self.echoes_used.len() as u64);
        for (&pid, &mask) in &self.echoes_used {
            h.write_u64(pid);
            h.write_u8(mask);
        }
    }

    /// Handles one `ClientMsg::Commune` (called from `apply_client_msg`).
    /// Validates (alive, live shrine, distance, cooldown), runs the
    /// per-quest stage logic (`06` §1.3), grants rewards/blessing bits and
    /// pushes the quest events. Idempotent under replay (rate limit +
    /// monotonic stages, Q10).
    pub fn commune(
        &mut self,
        world: &mut World,
        player_id: PlayerId,
        shrine_id: EntityId,
    ) -> CommuneOutcome {
        // Validation: alive player, live quest shrine, in range, cooldown.
        let eid = match world.players.get(&player_id).and_then(|p| p.entity_id) {
            Some(e) => e,
            None => return CommuneOutcome::Rejected,
        };
        let Some(shrine) = self
            .shrines
            .iter()
            .find(|s| s.entity_id == shrine_id)
            .copied()
        else {
            return CommuneOutcome::Rejected;
        };
        let (px, py) = match world.entity(eid) {
            Some(e) => (e.x, e.y),
            None => return CommuneOutcome::Rejected,
        };
        if dist(px, py, shrine.x, shrine.y) > COMMUNE_RANGE {
            return CommuneOutcome::Rejected;
        }
        let tick = world.tick;
        // Rate limit (`06` §1.3): one commune per player per second. The
        // entry is only consulted once a first commune was recorded (a
        // fresh tick-0 commune is never blocked).
        if let Some(&last) = self.commune_cd.get(&player_id) {
            if tick.saturating_sub(last) < COMMUNE_COOLDOWN_TICKS {
                return CommuneOutcome::Rejected;
            }
        }
        self.commune_cd.insert(player_id, tick);

        // Belt-and-braces shrine discovery (`07` §3): any non-rejected
        // commune sets the bit (commune range 2.5 tiles ⊂ discovery range
        // 6 tiles — a fast mover between 1 Hz scans still gets the pin).
        crate::world_npcs::WorldNpcDirector::discover_shrines_at(world, player_id, px, py);

        let kind = shrine.kind;
        let idx = Self::index(kind);
        let stage = self.stage.entry(player_id).or_insert([0; 5])[idx];

        // Talisman Echo (`06` §2.3): a free first commune at a shrine whose
        // talisman was already earned in a past match grants the 50%
        // blessing for this match (the player chooses by walking to a
        // shrine). Bots carry no talismans (guests pass 0).
        if stage == 0 {
            let earned = world
                .players
                .get(&player_id)
                .map(|p| p.earned_talismans)
                .unwrap_or(0);
            let echo_bit = idx as u8;
            if earned & (1 << echo_bit) != 0 {
                let used = self.echoes_used.entry(player_id).or_insert(0);
                if *used & (1 << echo_bit) == 0 {
                    *used |= 1 << echo_bit;
                    Self::grant_blessing(world, player_id, kind, true);
                    self.stage.entry(player_id).or_insert([0; 5])[idx] = 1;
                    world.pending_events.push(GameEventDto::QuestStageCleared {
                        player_id,
                        quest: kind,
                        stage: 1,
                    });
                    world.pending_events.push(GameEventDto::QuestDialogue {
                        player_id,
                        quest: kind,
                        stage: 1,
                    });
                    return CommuneOutcome::Advanced { stage: 1 };
                }
            }
        }

        if stage >= 3 {
            // Fully completed: the riddle replays, no further advance.
            world.pending_events.push(GameEventDto::QuestDialogue {
                player_id,
                quest: kind,
                stage,
            });
            return CommuneOutcome::Dialogue { stage };
        }

        // The next stage's condition (`06` §1.3 table).
        if !Self::stage_condition(self, world, player_id, kind, stage + 1, shrine) {
            world.pending_events.push(GameEventDto::QuestDialogue {
                player_id,
                quest: kind,
                stage,
            });
            return CommuneOutcome::Dialogue { stage };
        }

        // Conditions that consume world state (Q-1 core, Q-5 relic).
        Self::consume_condition(world, player_id, kind, stage + 1, shrine);

        let new_stage = stage + 1;
        self.stage.entry(player_id).or_insert([0; 5])[idx] = new_stage;
        world.pending_events.push(GameEventDto::QuestStageCleared {
            player_id,
            quest: kind,
            stage: new_stage,
        });
        if new_stage == 3 {
            Self::complete(world, player_id, kind, shrine);
        } else {
            // Q-3 stage-II entry spawns the guardian PyroSawyer 8 tiles out
            // (deterministic angle, human-only per `06` §4.2), registered
            // with `spawn_lumberjack`'s `director.observe_count` (C2).
            if kind == QuestShrineKind::AshKiln && new_stage == 2 {
                Self::spawn_guardian(world, shrine);
            }
            world.pending_events.push(GameEventDto::QuestDialogue {
                player_id,
                quest: kind,
                stage: new_stage,
            });
        }
        CommuneOutcome::Advanced { stage: new_stage }
    }

    /// Evaluates the condition for advancing TO `target` stage (`06` §1.3).
    fn stage_condition(
        director: &Self,
        world: &World,
        player_id: PlayerId,
        kind: QuestShrineKind,
        target: u8,
        shrine: ShrineState,
    ) -> bool {
        use green_tech_protocol::ClimateEvent;
        match kind {
            QuestShrineKind::DrownedBell => match target {
                1 => true,
                2 => {
                    // A live PowerCore within 3 tiles of the bell.
                    world.entities_iter().any(|e| {
                        matches!(e.kind, EntityKind::PowerCore(_))
                            && dist(e.x, e.y, shrine.x, shrine.y) <= Q1_POWER_CORE_TILES * TILE_SIZE
                    })
                }
                _ => {
                    // AcidRain (or Catastrophe) + player within 2.5 tiles.
                    let rainy = matches!(
                        world.climate.active_event,
                        ClimateEvent::AcidRain | ClimateEvent::ClimateCatastrophe
                    );
                    rainy
                        && world
                            .players
                            .get(&player_id)
                            .and_then(|p| p.entity_id)
                            .and_then(|eid| world.entity(eid))
                            .map(|e| dist(e.x, e.y, shrine.x, shrine.y) <= COMMUNE_RANGE)
                            .unwrap_or(false)
                }
            },
            QuestShrineKind::AntlerGate => match target {
                1 => true,
                // >= 6 owned saplings/trees in the 2..4-tile annulus.
                2 => Self::owned_in_ring(world, player_id, shrine) >= Q2_TREES_REQUIRED,
                // >= 1 owned Mature+ tree in the annulus AND GaiaBloom.
                _ => {
                    world.climate.is_gaia_bloom()
                        && Self::owned_mature_in_ring(world, player_id, shrine) >= 1
                }
            },
            QuestShrineKind::AshKiln => match target {
                1 => true,
                // Stage II is entered by communing (the guardian PyroSawyer
                // is spawned on entry to guarantee the kill condition).
                2 => true,
                // Chop 3 trees within 10 tiles, then commune.
                _ => director.q3_chops.get(&player_id).copied().unwrap_or(0) >= Q3_CHOPS_REQUIRED,
            },
            QuestShrineKind::StormStone => match target {
                1 => true,
                2 => {
                    director.q4_parries.get(&player_id).copied().unwrap_or(0) >= Q4_PARRIES_REQUIRED
                }
                // 30 s continuous attunement during AcidRain, then commune.
                _ => {
                    world.climate.is_acid_rain()
                        && director.q4_attune.get(&player_id).copied().unwrap_or(0)
                            >= Q4_ATTUNE_TICKS
                }
            },
            QuestShrineKind::WeepingFont => match target {
                1 => true,
                // Stage II counter accrues in `harvest_overgrowth`.
                2 => {
                    director.q5_harvests.get(&player_id).copied().unwrap_or(0)
                        >= Q5_HARVESTS_REQUIRED
                }
                // Holding a non-cursed relic.
                _ => world
                    .players
                    .get(&player_id)
                    .and_then(|p| p.entity_id)
                    .and_then(|eid| world.entity(eid))
                    .and_then(|e| match &e.body {
                        EntityBody::Sprout { relic_frame, .. } => {
                            Some(relic_frame.relic.is_some() && !relic_frame.cursed())
                        }
                        _ => None,
                    })
                    .unwrap_or(false),
            },
        }
    }

    /// Consumes the stage condition where the table demands it (Q-1 core,
    /// Q-5 relic).
    fn consume_condition(
        world: &mut World,
        player_id: PlayerId,
        kind: QuestShrineKind,
        target: u8,
        shrine: ShrineState,
    ) {
        match (kind, target) {
            // Q-1 stage II: the sky's coin (Power Core) is consumed.
            (QuestShrineKind::DrownedBell, 2) => {
                let core = world
                    .entities_iter()
                    .filter(|e| matches!(e.kind, EntityKind::PowerCore(_)))
                    .find(|e| dist(e.x, e.y, shrine.x, shrine.y) <= Q1_POWER_CORE_TILES * TILE_SIZE)
                    .map(|e| e.id);
                if let Some(id) = core {
                    world.remove_entity(id);
                    if world.power_cores_live > 0 {
                        world.power_cores_live -= 1;
                    }
                }
            }
            // Q-5 stage III: the forest's keepsake (non-cursed relic) is
            // offered — the slot is cleared.
            (QuestShrineKind::WeepingFont, 3) => {
                if let Some(eid) = world.players.get(&player_id).and_then(|p| p.entity_id) {
                    if let Some(e) = world.entity_mut(eid) {
                        if let EntityBody::Sprout { relic_frame, .. } = &mut e.body {
                            if relic_frame.relic.is_some() && !relic_frame.cursed() {
                                *relic_frame = crate::relics::RelicFrame {
                                    relic: None,
                                    charm: relic_frame.charm,
                                    charges: 0,
                                    cryptid_rewards_claimed: relic_frame.cryptid_rewards_claimed,
                                };
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Owned saplings/trees in the 2..4-tile annulus around the shrine.
    fn owned_in_ring(world: &World, pid: PlayerId, shrine: ShrineState) -> u32 {
        world
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .filter(|e| e.body.owner() == Some(pid))
            .filter(|e| {
                let d = dist(e.x, e.y, shrine.x, shrine.y);
                d >= Q2_RING_MIN_TILES * TILE_SIZE && d <= Q2_RING_MAX_TILES * TILE_SIZE
            })
            .count() as u32
    }

    /// Owned Mature+ trees in the annulus.
    fn owned_mature_in_ring(world: &World, pid: PlayerId, shrine: ShrineState) -> u32 {
        use green_tech_protocol::TreeStage;
        world
            .entities_iter()
            .filter(|e| e.kind == EntityKind::Tree)
            .filter(|e| e.body.owner() == Some(pid))
            .filter(|e| {
                matches!(
                    &e.body,
                    EntityBody::Tree {
                        stage: TreeStage::Mature
                            | TreeStage::AncientWorldTree
                            | TreeStage::GoldenEcoShrine,
                        ..
                    }
                )
            })
            .filter(|e| {
                let d = dist(e.x, e.y, shrine.x, shrine.y);
                d >= Q2_RING_MIN_TILES * TILE_SIZE && d <= Q2_RING_MAX_TILES * TILE_SIZE
            })
            .count() as u32
    }

    /// Q-3 guardian PyroSawyer spawn: 8 tiles from the kiln at a
    /// deterministic angle (the shrine stream, `06` §4.4 — no RNG after
    /// placement otherwise).
    fn spawn_guardian(world: &mut World, shrine: ShrineState) {
        let mut rng = Rng::new(world.seed ^ 0x5EED_5E5A ^ world.tick);
        let angle = rng.next_f32() * std::f32::consts::TAU;
        let (dx, dy) = angle.sin_cos();
        let x = shrine.x + dx * Q3_GUARDIAN_OFFSET_TILES * TILE_SIZE;
        let y = shrine.y + dy * Q3_GUARDIAN_OFFSET_TILES * TILE_SIZE;
        let (x, y) = grid::clamp_to_world(x, y, TILE_SIZE * 0.5);
        // `spawn_lumberjack` registers `director.observe_count(PyroSawyer,
        // 1)` and raises the BossAlert path — bookkeeping stays honest (C2).
        world.spawn_lumberjack(EntityKind::PyroSawyer, x, y);
    }

    /// Stage-III resolution: rewards + blessing + completion event
    /// (`06` §1.4). A full completion replaces any Echo of the same quest
    /// (blessing bits are `max`, never toggled off).
    fn complete(
        world: &mut World,
        player_id: PlayerId,
        kind: QuestShrineKind,
        shrine: ShrineState,
    ) {
        // +600 XP (≈1 level mid-curve), +80 Carbon Credits.
        world.grant_xp_to(player_id, 600);
        if let Some(p) = world.players.get_mut(&player_id) {
            p.credits += 80.0;
        }
        Self::grant_blessing(world, player_id, kind, false);
        let accent = kind.accent();
        world.pending_events.push(GameEventDto::ParticleBurst {
            x: shrine.x,
            y: shrine.y,
            particle: "pollen".into(),
            count: 20,
            color: accent.into(),
        });
        world.pending_events.push(GameEventDto::SoundCue {
            cue: "upgrade".into(),
            x: Some(shrine.x),
            y: Some(shrine.y),
        });
        world.pending_events.push(GameEventDto::FloatingText {
            x: shrine.x,
            y: shrine.y - 24.0,
            text: format!("\u{2726} {} — BLESSED!", kind.name()),
            color: accent.into(),
        });
        world.pending_events.push(GameEventDto::QuestCompleted {
            player_id,
            quest: kind,
        });
        world.pending_events.push(GameEventDto::QuestDialogue {
            player_id,
            quest: kind,
            stage: 3,
        });
    }

    /// Grants (or upgrades an Echo to) the quest blessing bits on `Player`.
    /// The Echo bits live at `bit << 5`; a full blessing clears them.
    fn grant_blessing(world: &mut World, player_id: PlayerId, kind: QuestShrineKind, echo: bool) {
        let bit = kind.blessing_bit();
        if let Some(p) = world.players.get_mut(&player_id) {
            if echo {
                p.blessings |= bit | (bit << ECHO_BIT_SHIFT);
            } else {
                p.blessings = (p.blessings & !(bit << ECHO_BIT_SHIFT)) | bit;
            }
        }
    }

    // -- Hook call sites (`06` §4.2) ---------------------------------------

    /// Q-3 stage-III resolution by PyroSawyer death near the kiln: the kill
    /// itself advances the killer's stage II (hooked from
    /// `kill_lumberjack`). Human-only (Q5).
    pub fn on_lumberjack_death(
        &mut self,
        world: &mut World,
        kind: EntityKind,
        x: f32,
        y: f32,
        killer: Option<PlayerId>,
    ) {
        if kind != EntityKind::PyroSawyer {
            return;
        }
        let Some(pid) = killer else { return };
        let Some(shrine) = self
            .shrines
            .iter()
            .find(|s| s.kind == QuestShrineKind::AshKiln)
            .copied()
        else {
            return;
        };
        if dist(x, y, shrine.x, shrine.y) > Q3_PYROSAWYER_TILES * TILE_SIZE {
            return;
        }
        // Only a human at stage II advances (bots never commune, Q5).
        let is_bot = world.players.get(&pid).map(|p| p.is_bot).unwrap_or(true);
        if is_bot || self.stage_of(pid, QuestShrineKind::AshKiln) != 2 {
            return;
        }
        let idx = Self::index(QuestShrineKind::AshKiln);
        self.stage.entry(pid).or_insert([0; 5])[idx] = 3;
        world.pending_events.push(GameEventDto::QuestStageCleared {
            player_id: pid,
            quest: QuestShrineKind::AshKiln,
            stage: 3,
        });
        Self::complete(world, pid, QuestShrineKind::AshKiln, shrine);
    }

    /// Q-3 tree chop within 10 tiles of the kiln (killing blow only,
    /// hooked from `chop_tree`): counts toward the stage-III requirement.
    pub fn on_tree_chopped(&mut self, world: &World, chopper: PlayerId, x: f32, y: f32) {
        let Some(shrine) = self
            .shrines
            .iter()
            .find(|s| s.kind == QuestShrineKind::AshKiln)
            .copied()
        else {
            return;
        };
        if dist(x, y, shrine.x, shrine.y) > Q3_CHOP_TILES * TILE_SIZE {
            return;
        }
        if world
            .players
            .get(&chopper)
            .map(|p| p.is_bot)
            .unwrap_or(true)
        {
            return;
        }
        if self.stage_of(chopper, QuestShrineKind::AshKiln) != 2 {
            return;
        }
        let n = self.q3_chops.entry(chopper).or_insert(0);
        *n = (*n + 1).min(Q3_CHOPS_REQUIRED);
    }

    /// Q-4 parry landed within 6 tiles of the Storm Stone (hooked at the
    /// `ParryLanded` resolution site): counts toward stage II (cap 5).
    pub fn on_parry_landed(&mut self, world: &World, pid: PlayerId, x: f32, y: f32) {
        let Some(shrine) = self
            .shrines
            .iter()
            .find(|s| s.kind == QuestShrineKind::StormStone)
            .copied()
        else {
            return;
        };
        if dist(x, y, shrine.x, shrine.y) > Q4_PARRY_TILES * TILE_SIZE {
            return;
        }
        if world.players.get(&pid).map(|p| p.is_bot).unwrap_or(true) {
            return;
        }
        if self.stage_of(pid, QuestShrineKind::StormStone) != 2 {
            return;
        }
        let n = self.q4_parries.entry(pid).or_insert(0);
        *n = (*n + 1).min(Q4_PARRIES_REQUIRED);
    }

    /// Q-5 overgrowth harvested within 8 tiles of the font (hooked from
    /// `harvest_overgrowth`): counts toward stage II (cap 5).
    pub fn on_overgrowth_harvested(&mut self, world: &World, pid: PlayerId, x: f32, y: f32) {
        let Some(shrine) = self
            .shrines
            .iter()
            .find(|s| s.kind == QuestShrineKind::WeepingFont)
            .copied()
        else {
            return;
        };
        if dist(x, y, shrine.x, shrine.y) > Q5_OVERGROWTH_TILES * TILE_SIZE {
            return;
        }
        if world.players.get(&pid).map(|p| p.is_bot).unwrap_or(true) {
            return;
        }
        // The stage-II counter accrues while the player is at stage 1
        // (the condition is checked on the commune that advances to 2).
        if self.stage_of(pid, QuestShrineKind::WeepingFont) != 1 {
            return;
        }
        let n = self.q5_harvests.entry(pid).or_insert(0);
        *n = (*n + 1).min(Q5_HARVESTS_REQUIRED);
    }

    /// The 1 Hz director scan (`06` §4.1): Q-4 attunement tracking for
    /// humans at stage 2 of the Storm Stone quest. Bots skip (Q5); ≤
    /// (humans × 1) distance checks per second (cost negligible, `06` §8.6).
    pub fn step_1hz(&mut self, world: &mut World) {
        let Some(stone) = self
            .shrines
            .iter()
            .find(|s| s.kind == QuestShrineKind::StormStone)
            .copied()
        else {
            return;
        };
        let tick = world.tick;
        let pids: Vec<PlayerId> = world
            .players
            .values()
            .filter(|p| !p.is_bot)
            .map(|p| p.player_id)
            .collect();
        for pid in pids {
            if self.stage_of(pid, QuestShrineKind::StormStone) != 2 {
                continue;
            }
            let Some(eid) = world.players.get(&pid).and_then(|p| p.entity_id) else {
                continue;
            };
            let Some(e) = world.entity(eid) else { continue };
            let in_radius = dist(e.x, e.y, stone.x, stone.y) <= Q4_ATTUNE_TILES * TILE_SIZE;
            if in_radius {
                let attune = self.q4_attune.entry(pid).or_insert(0);
                *attune = attune.saturating_add(30).min(Q4_ATTUNE_TICKS);
                self.q4_left_at.insert(pid, None);
            } else {
                let left = self.q4_left_at.entry(pid).or_insert(None);
                if left.is_none() {
                    *left = Some(tick);
                }
                let left_tick = left.unwrap_or(tick);
                if tick.saturating_sub(left_tick) > Q4_LEAVE_GRACE_TICKS {
                    // Left > 1.5 s: reset the continuous timer.
                    self.q4_attune.insert(pid, 0);
                }
            }
        }
    }
}

/// The seed-stable region band per quest (`06` §1.1): `(x_lo, x_hi, y_lo,
/// y_hi)` tile ranges fed to the shrine RNG stream.
fn shrine_band(kind: QuestShrineKind) -> (i64, i64, i64, i64) {
    match kind {
        // North coastal rim.
        QuestShrineKind::DrownedBell => (20, 180, 3, 7),
        // DeepGrove mid-north.
        QuestShrineKind::AntlerGate => (60, 140, 60, 90),
        // SW interior block.
        QuestShrineKind::AshKiln => (30, 90, 120, 180),
        // DeepGrove high-north.
        QuestShrineKind::StormStone => (25, 175, 12, 28),
        // SE interior block.
        QuestShrineKind::WeepingFont => (110, 180, 110, 180),
    }
}

/// 2D distance (local; the combat helper is private to its module).
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}
