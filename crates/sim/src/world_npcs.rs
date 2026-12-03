//! The World NPC director (`07` §1–§2): the Mossbound Pilgrim (a
//! deterministic shrine-circuit wanderer offering the Pilgrim's Tithe) and
//! the Hollowed Watchman (a fixed, seed-stable border watchpost duel boss).
//!
//! Invariants (W1–W10, `07` §0):
//! - **W3:** `EntityKind::WorldNpc(_)` is neutral and passive — not in any
//!   faction list, `blocks_tiles() == false`, never a structure/tree/melee
//!   target. Only the Awakened Watchman is damageable, and only by its
//!   challenger (the dedicated `watchman_take_damage` dispatch arm).
//! - **W4:** placement runs on a new dedicated RNG stream
//!   `seed ^ 0x5EED_7E7C` (the shrine stream `0x5EED_5E5A` is untouched);
//!   all state is integer-tick and hashed into `World::state_hash()`.
//! - **W5:** bots never commune, tithe, or duel; the Pilgrim/Watchman AI
//!   run but never touch quest/duel state.
//! - **W7:** the Watchman is never registered with
//!   `WaveDirector::observe_count` — it is a fixed world feature, not a
//!   wave unit.
//! - **W10:** commune is rate-limited (30-tick cooldown shared with the
//!   quest shrines via this director's own cooldown map); Tithe/duel state
//!   transitions are monotonic so a duplicated frame is a no-op.

use std::collections::BTreeMap;

use green_tech_protocol::{
    EntityId, EntityKind, GameEventDto, PlayerId, PowerCoreKind, ProjectileKind, QuestShrineKind,
    TILE_SIZE,
};

use crate::entities::EntityBody;
use crate::grid;
use crate::rng::{Fnv1a, Rng};
use crate::World;

/// Pilgrim commune/dialogue range (`07` §1.3: 2.5 tiles, matching the
/// shrine `COMMUNE_RANGE`).
const NPC_COMMUNE_RANGE: f32 = TILE_SIZE * 2.5;
/// Pilgrim walking speed (`07` §1.3: 96 u/s — a slow, readable walk).
const PILGRIM_SPEED: f32 = 96.0;
/// Pilgrim pause at each shrine: 180 ticks (6.0 s, `07` §1.3).
const PILGRIM_PAUSE_TICKS: u16 = 180;
/// Pilgrim arrival radius at a shrine: 1.5 tiles (`07` §1.3).
const PILGRIM_ARRIVE_TILES: f32 = 1.5;
/// Pilgrim's Tithe cost: 25 Wood + 15 Biomass (`07` §1.3).
const TITHE_WOOD: u16 = 25;
const TITHE_BIOMASS: u16 = 15;
/// Tithe XP reward (`07` §1.3).
const TITHE_XP: u32 = 200;
/// Tithe energy-regen boon: 1800 ticks (60 s) of +6.0 energy/s (`07` §1.3).
pub const TITHE_BOON_TICKS: u64 = 1800;
pub const TITHE_BOON_ENERGY_PER_SEC: f32 = 6.0;


/// Watchman watchpost tile band (`07` §2.1: tx 95..115, ty 135..155).
const WATCHMAN_TX_BAND: (i64, i64) = (95, 116);
const WATCHMAN_TY_BAND: (i64, i64) = (135, 156);
/// Watchman maximum HP (`07` §2.4: 1,400, director-owned).
const WATCHMAN_HP: u16 = 1400;
/// Awaken transition duration: 90 ticks (3.0 s, `07` §2.3).
const WATCHMAN_ROUSE_TICKS: u64 = 90;
/// Watchman AoE slam cadence: 150 ticks (5.0 s, `07` §2.4) while a
/// challenger is within 4 tiles.
const WATCHMAN_SLAM_TICKS: u64 = 150;
const WATCHMAN_SLAM_RANGE_TILES: f32 = 4.0;
const WATCHMAN_SLAM_RADIUS_TILES: f32 = 3.5;
const WATCHMAN_SLAM_FILL_SECS: f32 = 1.2;
const WATCHMAN_SLAM_DAMAGE: u16 = 110;
/// Watchman 4-way sawblade spin cadence: 240 ticks (8.0 s, `07` §2.4),
/// regardless of distance.
const WATCHMAN_SPIN_TICKS: u64 = 240;
const WATCHMAN_SPIN_RADIUS_TILES: f32 = 5.0;
const WATCHMAN_SPIN_FILL_SECS: f32 = 2.0;
const WATCHMAN_SPIN_SPEED: f32 = 260.0;
const WATCHMAN_SPIN_DAMAGE: u16 = 45;
const WATCHMAN_SPIN_LIFE_SECS: f32 = 3.0;
/// Watchman duel reset: the challenger leaving > 12 tiles for > 90 ticks
/// resets the duel (`07` §2.6).
const WATCHMAN_LEAVE_TILES: f32 = 12.0;
const WATCHMAN_LEAVE_GRACE_TICKS: u64 = 90;
/// Watchman respawn: 3600 ticks (120 s, `07` §2.6).
const WATCHMAN_RESPAWN_TICKS: u64 = 3600;
/// Watchman reward package (`07` §2.5).
const WATCHMAN_XP: u32 = 800;
const WATCHMAN_CREDITS: f32 = 100.0;
/// Watchman discovery radius: 8 tiles (`07` §2.2, 1 Hz scan).
const WATCHMAN_SEEN_TILES: f32 = 8.0;
/// Shrine proximity discovery radius: 6 tiles (`07` §3, 1 Hz scan).
const SHRINE_DISCOVER_TILES: f32 = 6.0;
/// Commune rate limit (shared policy with the quest shrines, W10).
const NPC_COMMUNE_COOLDOWN_TICKS: u64 = 30;

// -- Watchman phase codes (mirror the protocol `npc_phase` convention) ----
/// Dormant (neutral, untargetable).
const PHASE_DORMANT: u8 = 0;
/// Rousing (the 3 s awaken transition).
const PHASE_ROUSING: u8 = 1;
/// Awakened (duel combat).
const PHASE_AWAKENED: u8 = 2;
/// Collapsed post (dead, awaiting the 120 s respawn).
const PHASE_RESPAWNING: u8 = 3;

/// One placed world NPC.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NpcState {
    pub kind: green_tech_protocol::WorldNpcKind,
    pub entity_id: EntityId,
    pub x: f32,
    pub y: f32,
}

/// The Pilgrim's deterministic circuit brain (`07` §1.3).
#[derive(Debug, Clone, Default)]
pub struct PilgrimBrain {
    /// Roster index of the shrine the Pilgrim is currently walking toward
    /// (Q-1 → Q-2 → … → Q-5 → Q-1, `07` §1.3).
    pub next_shrine: u8,
    /// Pause ticks remaining at the current shrine (180 = just arrived).
    pub pause_ticks: u16,
    /// Cached A* path toward the next shrine, traversed across ticks
    /// (never recomputed per tick; AGENTS §5.4 rule 4).
    pub path: Vec<(u16, u16)>,
    pub path_index: usize,
}

/// The Watchman's full duel state (`07` §2).
#[derive(Debug, Clone, Default)]
pub struct WatchmanState {
    /// Phase: 0 Dormant, 1 Rousing, 2 Awakened, 3 Respawning.
    pub phase: u8,
    /// Director-owned HP while Awakened (entity HP stays 1/1, W3).
    pub hp: u16,
    /// The fixed seed-stable post tile (cached at placement).
    pub post_tx: u16,
    pub post_ty: u16,
    /// Rouse countdown (set to 90 on challenge).
    pub rouse_ticks: u64,
    /// The challenger (only this player may damage the Awakened Watchman).
    pub challenger: Option<PlayerId>,
    /// Ticks the challenger has been out of the 12-tile duel radius.
    pub leave_ticks: u64,
    /// Slam cadence timer (counts up from Awakened).
    pub slam_cd_ticks: u64,
    /// Spin cadence timer (counts up from Awakened).
    pub spin_cd_ticks: u64,
    /// Respawn countdown (PHASE_RESPAWNING only).
    pub respawn_in: u64,
}

/// The World NPC director: exactly 2 NPCs (Pilgrim + Watchman) plus all
/// per-player-per-match interaction state. Fully hashed into
/// `World::state_hash()` (W4).
#[derive(Debug, Clone, Default)]
pub struct WorldNpcDirector {
    /// Exactly 2: the Pilgrim and the Watchman.
    pub npcs: Vec<NpcState>,
    /// The Pilgrim's circuit brain (indexed by roster position 0).
    pub pilgrim: PilgrimBrain,
    /// The Watchman's duel state (roster position 1).
    pub watchman: WatchmanState,
    /// Shared 30-tick commune rate limit (W10).
    pub commune_cd: BTreeMap<PlayerId, u64>,
    /// Pilgrim's Tithe once-per-match-per-player flag (W10; survives death).
    pub tithe_used: BTreeMap<PlayerId, u8>,
    /// Watchman watchpost discovery bit per viewer (bit 0, `07` §3).
    pub watchman_seen: BTreeMap<PlayerId, u8>,
    /// One duel at a time per match (`07` §2.3).
    pub challenge_locked: bool,
}

/// Commune outcome for one world-NPC commune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NpcCommuneOutcome {
    /// Rejected (dead, not an NPC, too far, rate-limited).
    Rejected,
    /// Handled (dialogue / tithe / duel challenge resolved).
    Handled,
}

impl WorldNpcDirector {
    /// Places the two World NPCs at `World::new` from the dedicated stream
    /// `seed ^ 0x5EED_7E7C` (`07` §1.2 item 3 — a new constant; the shrine
    /// stream and legacy scatter order are byte-untouched).
    ///
    /// - The Pilgrim spawns at the Drowned Bell's tile center (the circuit
    ///   starts at a shrine by construction — zero RNG draws).
    /// - The Watchman draws its post inside `tx 95..115, ty 135..155` via
    ///   `find_free_tile_near(_, _, 4)`.
    pub fn place_npcs(&mut self, world: &mut World) {
        let mut rng = Rng::new(world.seed ^ 0x5EED_7E7C);
        use green_tech_protocol::WorldNpcKind;

        // Pilgrim: starts at shrine[0] (the Drowned Bell, roster order).
        let (px, py) = world
            .quests
            .shrines
            .first()
            .map(|s| (s.x, s.y))
            .unwrap_or_else(|| {
                let (tx, ty) = (GRID_CENTER, GRID_CENTER);
                grid::tile_center(tx, ty)
            });
        let pilgrim_id = world.alloc_entity(
            EntityKind::WorldNpc(WorldNpcKind::MossboundPilgrim),
            px,
            py,
            1,
            EntityBody::WorldNpc {
                kind: WorldNpcKind::MossboundPilgrim,
            },
        );
        self.npcs.push(NpcState {
            kind: WorldNpcKind::MossboundPilgrim,
            entity_id: pilgrim_id,
            x: px,
            y: py,
        });
        // The Pilgrim begins paused at its first shrine, then walks to Q-2.
        self.pilgrim.pause_ticks = PILGRIM_PAUSE_TICKS;
        self.pilgrim.next_shrine = 1;

        // Watchman: seed-stable post in the far-south border band.
        let tx = rng.next_range(WATCHMAN_TX_BAND.0, WATCHMAN_TX_BAND.1) as u16;
        let ty = rng.next_range(WATCHMAN_TY_BAND.0, WATCHMAN_TY_BAND.1) as u16;
        let (tx, ty) = world
            .find_free_tile_near(tx, ty, 4)
            .unwrap_or((tx.clamp(95, 115), ty.clamp(135, 155)));
        let (wx, wy) = grid::tile_center(tx, ty);
        let watchman_id = world.alloc_entity(
            EntityKind::WorldNpc(WorldNpcKind::HollowedWatchman),
            wx,
            wy,
            1,
            EntityBody::WorldNpc {
                kind: WorldNpcKind::HollowedWatchman,
            },
        );
        self.npcs.push(NpcState {
            kind: WorldNpcKind::HollowedWatchman,
            entity_id: watchman_id,
            x: wx,
            y: wy,
        });
        self.watchman.post_tx = tx;
        self.watchman.post_ty = ty;
    }

    /// The Watchman's entity id (roster position 1).
    pub fn watchman_entity_id(&self) -> EntityId {
        self.npcs[1].entity_id
    }

    /// The Pilgrim's entity id (roster position 0).
    pub fn pilgrim_entity_id(&self) -> EntityId {
        self.npcs[0].entity_id
    }

    /// Is `id` the Awakened Watchman (the only damageable NPC form)?
    pub fn is_awakened_watchman(&self, id: EntityId) -> bool {
        id == self.watchman_entity_id() && self.watchman.phase == PHASE_AWAKENED
    }

    /// Routes `ClientMsg::Commune { shrine_id }` by entity kind
    /// (`07` §1.1 item 7): `WorldNpc(MossboundPilgrim)` → dialogue/Tithe,
    /// `WorldNpc(HollowedWatchman)` + Dormant → duel challenge. Returns
    /// `None` when `shrine_id` is not a World NPC (the caller falls back to
    /// the quest path).
    pub fn commune(
        &mut self,
        world: &mut World,
        player_id: PlayerId,
        npc_entity_id: EntityId,
    ) -> Option<NpcCommuneOutcome> {
        let kind = world
            .entity(npc_entity_id)
            .and_then(|e| e.kind.world_npc_kind())?;
        // Validation: alive player, in range, cooldown.
        let eid = world
            .players
            .get(&player_id)
            .and_then(|p| p.entity_id)
            .filter(|_| {
                !world
                    .players
                    .get(&player_id)
                    .map(|p| p.is_bot)
                    .unwrap_or(true)
            })?;
        let (px, py) = world.entity(eid).map(|e| (e.x, e.y))?;
        let (nx, ny) = world.entity(npc_entity_id).map(|e| (e.x, e.y))?;
        if dist(px, py, nx, ny) > NPC_COMMUNE_RANGE {
            return Some(NpcCommuneOutcome::Rejected);
        }
        let tick = world.tick;
        if let Some(&last) = self.commune_cd.get(&player_id) {
            if tick.saturating_sub(last) < NPC_COMMUNE_COOLDOWN_TICKS {
                return Some(NpcCommuneOutcome::Rejected);
            }
        }
        self.commune_cd.insert(player_id, tick);
        // Human commune near a shrine also sets the discovery bit
        // (`07` §3: commune range 2.5 tiles ⊂ discovery range 6 tiles).
        Self::discover_shrines_at(world, player_id, px, py);

        match kind {
            green_tech_protocol::WorldNpcKind::MossboundPilgrim => {
                self.pilgrim_commune(world, player_id);
                Some(NpcCommuneOutcome::Handled)
            }
            green_tech_protocol::WorldNpcKind::HollowedWatchman => {
                self.watchman_commune(world, player_id, eid);
                Some(NpcCommuneOutcome::Handled)
            }
        }
    }

    /// The Pilgrim's commune: dialogue (always) + the Pilgrim's Tithe
    /// (once per match per player, when the Pilgrim is paused at a shrine
    /// and the player holds 25 Wood / 15 Biomass; `07` §1.3).
    fn pilgrim_commune(&mut self, world: &mut World, player_id: PlayerId) {
        // Tithe offer window: the Pilgrim must be paused at a shrine
        // (`07` §1.3 — the Tithe is offered only at a place of power).
        let paused_at_shrine = self.pilgrim.pause_ticks > 0 || self.pilgrim.path.is_empty();
        let mut offered_tithe = false;
        if paused_at_shrine
            && world
                .players
                .get(&player_id)
                .map(|p| p.wood >= TITHE_WOOD && p.biomass >= TITHE_BIOMASS)
                .unwrap_or(false)
            && self.tithe_used.get(&player_id).copied().unwrap_or(0) == 0
        {
            offered_tithe = true;
            self.grant_tithe(world, player_id);
        }
        world.pending_events.push(GameEventDto::PilgrimDialogue {
            player_id,
            offered_tithe,
        });
    }

    /// Grants the Pilgrim's Tithe (`07` §1.3): deducts 25 Wood / 15
    /// Biomass, grants one non-cursed Relic (re-rolled on a cursed draw),
    /// +200 XP, a 60 s +6.0 energy/s boon, and the acceptance event.
    /// Monotonic (`tithe_used` flips inside this rate-limited turn, W10).
    fn grant_tithe(&mut self, world: &mut World, player_id: PlayerId) {
        let eid = match world.players.get(&player_id).and_then(|p| p.entity_id) {
            Some(e) => e,
            None => return,
        };
        // Refuse when the relic slot is occupied (no deduction, `07` §1.3).
        let slot_occupied = world
            .entity(eid)
            .map(|e| {
                matches!(
                    &e.body,
                    EntityBody::Sprout { relic_frame, .. } if relic_frame.relic.is_some()
                )
            })
            .unwrap_or(false);
        let (x, y) = world
            .entity(self.pilgrim_entity_id())
            .map(|e| (e.x, e.y))
            .unwrap_or((0.0, 0.0));
        if slot_occupied {
            world.pending_events.push(GameEventDto::FloatingText {
                x,
                y: y - 16.0,
                text: "Your hands are full — the forest keeps its gift.".into(),
                color: "#d9c48a".into(),
            });
            return;
        }
        // Deduct the resources.
        if let Some(p) = world.players.get_mut(&player_id) {
            p.wood = p.wood.saturating_sub(TITHE_WOOD);
            p.biomass = p.biomass.saturating_sub(TITHE_BIOMASS);
        }
        // The Tithe flag flips here — a replayed commune frame is a no-op.
        self.tithe_used.insert(player_id, 1);

        // One non-cursed Relic: the `03` §1.1 rarity roll (Rare .60 / Epic
        // .30 / Legendary .10), re-rolled on a cursed draw. Deterministic
        // draws from the world RNG stream in id-ordered call order.
        let rank = world
            .players
            .get(&player_id)
            .map(|p| p.level as u16)
            .unwrap_or(0);
        let mut relic = None;
        for _ in 0..16 {
            let roll = world.rng.next_f32();
            let candidate = crate::relics::RelicFrame::roll_relic(roll, rank);
            if candidate.is_some_and(|r| !r.cursed()) {
                relic = candidate;
                break;
            }
        }
        if let Some(relic) = relic {
            if let Some(e) = world.entity_mut(eid) {
                if let EntityBody::Sprout { relic_frame, .. } = &mut e.body {
                    relic_frame.relic = Some(relic);
                }
            }
        }
        // +200 XP.
        world.grant_xp_to(player_id, TITHE_XP);
        // The 60 s energy-regen boon.
        if let Some(p) = world.players.get_mut(&player_id) {
            p.pilgrim_boon_until = Some(world.tick + TITHE_BOON_TICKS);
        }
        // Events (toast + HUD + juice): the dialogue event with
        // `offered_tithe = true` drives the Tithe banner client-side.
        world.pending_events.push(GameEventDto::PilgrimDialogue {
            player_id,
            offered_tithe: true,
        });
        world.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "pollen".into(),
            count: 16,
            color: "#d9c48a".into(),
        });
        world.pending_events.push(GameEventDto::SoundCue {
            cue: "upgrade".into(),
            x: Some(x),
            y: Some(y),
        });
        world.pending_events.push(GameEventDto::FloatingText {
            x,
            y: y - 24.0,
            text: "\u{2726} The Pilgrim's Tithe".into(),
            color: "#d9c48a".into(),
        });
    }

    /// The Watchman's commune: a Dormant challenge starts the rouse
    /// transition (`07` §2.3). One duel at a time per match.
    fn watchman_commune(&mut self, world: &mut World, player_id: PlayerId, _eid: EntityId) {
        if self.watchman.phase != PHASE_DORMANT {
            // Already rousing/awakened: the duel is live (or the post is
            // collapsed) — a notice only.
            if (self.watchman.phase == PHASE_ROUSING || self.watchman.phase == PHASE_AWAKENED)
                && self.watchman.challenger != Some(player_id)
            {
                    let (x, y) = world
                        .entity(self.watchman_entity_id())
                        .map(|e| (e.x, e.y))
                        .unwrap_or((0.0, 0.0));
                    world.pending_events.push(GameEventDto::FloatingText {
                        x,
                        y: y - 16.0,
                        text: "The Watchman already has a challenger.".into(),
                        color: "#8a9bb5".into(),
                    });
            }
            return;
        }
        if self.challenge_locked {
            let (x, y) = world
                .entity(self.watchman_entity_id())
                .map(|e| (e.x, e.y))
                .unwrap_or((0.0, 0.0));
            world.pending_events.push(GameEventDto::FloatingText {
                x,
                y: y - 16.0,
                text: "The Watchman already has a challenger.".into(),
                color: "#8a9bb5".into(),
            });
            return;
        }
        self.challenge_locked = true;
        self.watchman.phase = PHASE_ROUSING;
        self.watchman.rouse_ticks = WATCHMAN_ROUSE_TICKS;
        self.watchman.challenger = Some(player_id);
        self.watchman.leave_ticks = 0;
        self.watchman.slam_cd_ticks = 0;
        self.watchman.spin_cd_ticks = 0;
        let (wx, wy) = world
            .entity(self.watchman_entity_id())
            .map(|e| (e.x, e.y))
            .unwrap_or((0.0, 0.0));
        world.pending_events.push(GameEventDto::TelegraphPainted {
            kind: green_tech_protocol::TELEGRAPH_RING,
            x: wx,
            y: wy,
            radius: 6.0 * TILE_SIZE,
            fill_secs: 3.0,
        });
        world.pending_events.push(GameEventDto::SoundCue {
            cue: "thunder".into(),
            x: Some(wx),
            y: Some(wy),
        });
        world.pending_events.push(GameEventDto::ParticleBurst {
            x: wx,
            y: wy,
            particle: "sparks".into(),
            count: 24,
            color: "#cfe8ff".into(),
        });
        world.pending_events.push(GameEventDto::WatchmanChallenge {
            player_id,
            awakened: false,
        });
    }

    /// Challenger-only Watchman damage (`07` §2.4). Returns `true` when the
    /// Watchman died (rewards + reset already resolved). Non-challenger
    /// damage is ignored (W3/W6: the duel is a private contract).
    pub fn watchman_take_damage(&mut self, world: &mut World, source: PlayerId, dmg: u16) -> bool {
        if self.watchman.phase != PHASE_AWAKENED || self.watchman.challenger != Some(source) {
            return false;
        }
        self.watchman.hp = self.watchman.hp.saturating_sub(dmg);
        if self.watchman.hp == 0 {
            let mut watch = self.watchman.clone();
            let npcs = self.npcs.clone();
            let mut locked = self.challenge_locked;
            Self::watchman_defeated(world, &mut watch, &npcs, &mut locked);
            self.watchman = watch;
            self.challenge_locked = locked;
            true
        } else {
            false
        }
    }

    /// Victory rewards + reset (`07` §2.5 / §2.6).
    fn watchman_defeated(
        world: &mut World,
        watch: &mut WatchmanState,
        npcs: &[NpcState],
        challenge_locked: &mut bool,
    ) {
        let killer = watch.challenger;
        let (wx, wy) = npcs
            .get(1)
            .map(|n| (n.x, n.y))
            .or_else(|| world.entity(watch_post_entity(npcs)).map(|e| (e.x, e.y)))
            .unwrap_or((0.0, 0.0));
        if let Some(pid) = killer {
            // Guaranteed Overdrive Power Core at the post (live-core
            // accounting invariant; never through `spawn_lumberjack`, W7).
            world.spawn_power_core(PowerCoreKind::Overdrive, wx, wy);
            // One non-cursed Relic into the killer's empty slot.
            let eid = world.players.get(&pid).and_then(|p| p.entity_id);
            if let Some(eid) = eid {
                let slot_occupied = world
                    .entity(eid)
                    .map(|e| {
                        matches!(
                            &e.body,
                            EntityBody::Sprout { relic_frame, .. } if relic_frame.relic.is_some()
                        )
                    })
                    .unwrap_or(false);
                if !slot_occupied {
                    let rank = world.players.get(&pid).map(|p| p.level as u16).unwrap_or(0);
                    for _ in 0..16 {
                        let roll = world.rng.next_f32();
                        if let Some(relic) = crate::relics::RelicFrame::roll_relic(roll, rank) {
                            if !relic.cursed() {
                                if let Some(e) = world.entity_mut(eid) {
                                    if let EntityBody::Sprout { relic_frame, .. } = &mut e.body {
                                        relic_frame.relic = Some(relic);
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
            }
            // +800 XP, +100 Carbon Credits.
            world.grant_xp_to(pid, WATCHMAN_XP);
            if let Some(p) = world.players.get_mut(&pid) {
                p.credits += WATCHMAN_CREDITS;
            }
        }
        // Broadcast + kill-feed juice.
        world.pending_events.push(GameEventDto::WatchmanDefeated {
            player_id: killer.unwrap_or(0),
        });
        world.pending_events.push(GameEventDto::ParticleBurst {
            x: wx,
            y: wy,
            particle: "embers".into(),
            count: 32,
            color: "#cfe8ff".into(),
        });
        world.pending_events.push(GameEventDto::SoundCue {
            cue: "boss".into(),
            x: Some(wx),
            y: Some(wy),
        });
        // Despawn + reset (`07` §2.6): the duel may repeat after the 120 s
        // respawn, so `challenge_locked` is released here.
        let wid = watch_post_entity(npcs);
        world.remove_entity(wid);
        watch.phase = PHASE_RESPAWNING;
        watch.respawn_in = WATCHMAN_RESPAWN_TICKS;
        watch.challenger = None;
        watch.leave_ticks = 0;
        *challenge_locked = false;
    }

    /// The 1 Hz director scan (`07` §1.2 item 4): proximity discovery for
    /// humans (shrine bits ≤ 6 tiles, Watchman post bit ≤ 8 tiles), the
    /// Pilgrim pause timer, Grove Resonance edge detection, and the
    /// Watchman timers (rouse / duel-reset / respawn).
    pub fn step_1hz(&mut self, world: &mut World) {
        let humans: Vec<PlayerId> = world
            .players
            .values()
            .filter(|p| !p.is_bot)
            .map(|p| p.player_id)
            .collect();

        // -- Proximity discovery: shrines + the Watchman post -------------
        let watchman_pos = world
            .entity(self.watchman_entity_id())
            .map(|e| (e.x, e.y))
            .or_else(|| {
                let (tx, ty) = (self.watchman.post_tx, self.watchman.post_ty);
                let (x, y) = grid::tile_center(tx, ty);
                Some((x, y))
            });
        for pid in &humans {
            let Some(eid) = world.players.get(pid).and_then(|p| p.entity_id) else {
                continue;
            };
            let Some(e) = world.entity(eid) else { continue };
            let (ex, ey) = (e.x, e.y);
            // Shrine discovery (≤ 6 tiles; commune path is belt-and-braces).
            Self::discover_shrines_at(world, *pid, ex, ey);
            // Watchman post discovery (≤ 8 tiles; no event, Q7).
            if let Some((wx, wy)) = watchman_pos {
                if dist(ex, ey, wx, wy) <= WATCHMAN_SEEN_TILES * TILE_SIZE {
                    let entry = self.watchman_seen.entry(*pid).or_insert(0);
                    *entry |= 1;
                }
            }
        }

        // -- Grove Resonance edge detection (`07` §4) ----------------------
        for pid in &humans {
            let resonance = world
                .players
                .get(pid)
                .map(|p| (p.blessings & 0x1F).count_ones() >= 2)
                .unwrap_or(false);
            let announced = world
                .players
                .get(pid)
                .map(|p| p.resonance_announced)
                .unwrap_or(false);
            if resonance && !announced {
                if let Some(p) = world.players.get_mut(pid) {
                    p.resonance_announced = true;
                }
                // Grove Resonance edge: announce with a HUD-adjacent
                // floating banner at the player's sprout.
                let (x, y) = world
                    .players
                    .get(pid)
                    .and_then(|p| p.entity_id)
                    .and_then(|eid| world.entity(eid))
                    .map(|e| (e.x, e.y))
                    .unwrap_or((0.0, 0.0));
                world.pending_events.push(GameEventDto::FloatingText {
                    x,
                    y: y - 28.0,
                    text: "\u{2726} GROVE RESONANCE (+8% HP / +2 HP/s)".into(),
                    color: "#50fa7b".into(),
                });
                world.pending_events.push(GameEventDto::SoundCue {
                    cue: "upgrade".into(),
                    x: Some(x),
                    y: Some(y),
                });
            } else if !resonance && announced {
                if let Some(p) = world.players.get_mut(pid) {
                    p.resonance_announced = false;
                }
            }
        }

        // -- Pilgrim pause timer (`07` §1.3; 1 Hz decrement by 30) ---------
        if self.pilgrim.pause_ticks > 0 {
            self.pilgrim.pause_ticks = self.pilgrim.pause_ticks.saturating_sub(30);
        }

        // -- Watchman state machine timers ---------------------------------
        let mut watch = self.watchman.clone();
        let npcs = self.npcs.clone();
        let _ = &npcs;
        match watch.phase {
            PHASE_ROUSING => {
                watch.rouse_ticks = watch.rouse_ticks.saturating_sub(30);
                if watch.rouse_ticks == 0 {
                    watch.phase = PHASE_AWAKENED;
                    watch.hp = WATCHMAN_HP;
                    watch.slam_cd_ticks = WATCHMAN_SLAM_TICKS;
                    watch.spin_cd_ticks = WATCHMAN_SPIN_TICKS;
                    if let Some(pid) = watch.challenger {
                        world.pending_events.push(GameEventDto::WatchmanChallenge {
                            player_id: pid,
                            awakened: true,
                        });
                    }
                }
            }
            PHASE_AWAKENED => {
                // Duel reset check: challenger dead, gone, or left > 12
                // tiles for > 90 ticks (`07` §2.6).
                let challenger_alive = watch
                    .challenger
                    .and_then(|pid| world.players.get(&pid).and_then(|p| p.entity_id))
                    .and_then(|eid| world.entity(eid))
                    .map(|e| (e.x, e.y));
                let (wx, wy) = world
                    .entity(self.watchman_entity_id())
                    .map(|e| (e.x, e.y))
                    .unwrap_or((0.0, 0.0));
                match challenger_alive {
                    Some((cx, cy)) => {
                        if dist(cx, cy, wx, wy) > WATCHMAN_LEAVE_TILES * TILE_SIZE {
                            watch.leave_ticks = watch.leave_ticks.saturating_add(30);
                            if watch.leave_ticks > WATCHMAN_LEAVE_GRACE_TICKS {
                                Self::watchman_reset(world, &mut watch, &npcs);
                                self.challenge_locked = false;
                            }
                        } else {
                            watch.leave_ticks = 0;
                        }
                    }
                    None => {
                        // Challenger dead or despawned: reset without
                        // rewards.
                        Self::watchman_reset(world, &mut watch, &npcs);
                        self.challenge_locked = false;
                    }
                }
            }
            PHASE_RESPAWNING => {
                watch.respawn_in = watch.respawn_in.saturating_sub(30);
                if watch.respawn_in == 0 {
                    // Respawn at the same fixed post (seed-stable).
                    let (x, y) = grid::tile_center(watch.post_tx, watch.post_ty);
                    let id = world.alloc_entity(
                        EntityKind::WorldNpc(green_tech_protocol::WorldNpcKind::HollowedWatchman),
                        x,
                        y,
                        1,
                        EntityBody::WorldNpc {
                            kind: green_tech_protocol::WorldNpcKind::HollowedWatchman,
                        },
                    );
                    if let Some(n) = self.npcs.get_mut(1) {
                        n.entity_id = id;
                        n.x = x;
                        n.y = y;
                    }
                    watch.phase = PHASE_DORMANT;
                    watch.hp = WATCHMAN_HP;
                    watch.challenger = None;
                    watch.leave_ticks = 0;
                    self.challenge_locked = false;
                }
            }
            _ => {}
        }
        self.watchman = watch;
    }

    /// Per-tick Pilgrim movement (`07` §1.3): walks the 5 shrines in
    /// roster order Q-1 → Q-2 → … → Q-5 → Q-1 at 96 u/s using the throttled
    /// A* queue — the path is cached on the brain and traversed across
    /// ticks (never recomputed per tick; AGENTS §5.4 rule 4). On arrival
    /// within 1.5 tiles: pauses 180 ticks, then re-paths to the next shrine.
    /// Non-blocking, no collision push (W3: players walk through).
    pub fn step_pilgrim(&mut self, world: &mut World) {
        let pilgrim_id = self.pilgrim_entity_id();
        let Some(pe) = world.entity(pilgrim_id) else { return };
        let (px, py) = (pe.x, pe.y);
        let dt = crate::config::DT;

        // Paused at a shrine: countdown handled by the 1 Hz scan (30 ticks
        // per second). The pause only expires there, then we re-path.
        if self.pilgrim.pause_ticks > 0 {
            if self.pilgrim.pause_ticks == PILGRIM_PAUSE_TICKS {
                // Just arrived: record nothing further (state is hashed).
            }
            return;
        }

        // Target shrine for the current leg.
        let next = (self.pilgrim.next_shrine as usize) % world.quests.shrines.len().max(1);
        let Some(shrine) = world.quests.shrines.get(next).copied() else {
            return;
        };
        // Arrival: within 1.5 tiles of the target shrine.
        if dist(px, py, shrine.x, shrine.y) <= PILGRIM_ARRIVE_TILES * TILE_SIZE {
            self.pilgrim.pause_ticks = PILGRIM_PAUSE_TICKS;
            self.pilgrim.next_shrine = ((self.pilgrim.next_shrine as usize + 1)
                % world.quests.shrines.len()) as u8;
            self.pilgrim.path.clear();
            self.pilgrim.path_index = 0;
            return;
        }

        // (Re)path: only when the cached path is exhausted (arrival pushes
        // a fresh leg; the walk itself follows the cached waypoints).
        if self.pilgrim.path.is_empty() || self.pilgrim.path_index >= self.pilgrim.path.len() {
            let start = grid::tile_of(px, py);
            let goal = grid::tile_of(shrine.x, shrine.y);
            if let Some(path) = crate::pathfind::astar(world, start, goal, Some(pilgrim_id)) {
                self.pilgrim.path = path;
                self.pilgrim.path_index = 1;
            } else {
                // Unreachable (fully walled): fall through to a direct
                // steer so the pilgrimage never hard-stalls.
                self.pilgrim.path.clear();
                self.pilgrim.path_index = 0;
            }
        }

        // Follow the cached path waypoint by waypoint (or steer straight).
        let (steer_x, steer_y) = if let Some(&(wtx, wty)) = self.pilgrim.path.get(self.pilgrim.path_index) {
            let (nx, ny) = grid::tile_center(wtx, wty);
            if dist(px, py, nx, ny) < TILE_SIZE * 0.35 {
                self.pilgrim.path_index += 1;
            }
            (nx - px, ny - py)
        } else {
            (shrine.x - px, shrine.y - py)
        };
        let (mx, my) = normalize_or_up(steer_x, steer_y);
        let (nx, ny) = grid::clamp_to_world(
            px + mx * PILGRIM_SPEED * dt,
            py + my * PILGRIM_SPEED * dt,
            TILE_SIZE * 0.5,
        );
        if let Some(e) = world.entity_mut(pilgrim_id) {
            let old_tile = e.tile();
            e.x = nx;
            e.y = ny;
            e.angle = my.atan2(mx);
            let new_tile = e.tile();
            if old_tile != new_tile {
                world.grid.remove(old_tile.0, old_tile.1, pilgrim_id);
                world.grid.insert(new_tile.0, new_tile.1, pilgrim_id);
            }
        }
        // Keep the director's cached position in lockstep.
        if let Some(n) = self.npcs.get_mut(0) {
            n.x = nx;
            n.y = ny;
        }
    }

    /// Per-tick Watchman combat (cadence timers, telegraphs, attacks).
    /// Runs only while Awakened; called from `World::step`.
    pub fn step_watchman_combat(&mut self, world: &mut World) {
        if self.watchman.phase != PHASE_AWAKENED {
            return;
        }
        let wid = self.watchman_entity_id();
        let Some(w) = world.entity(wid) else { return };
        let (wx, wy) = (w.x, w.y);
        // Mirror the director-owned HP into the entity so the client boss
        // bar (driven by the snapshot's `hp`/`max_hp`) tracks the duel
        // (`07` §2.4). The entity's own damage path is never used (W3).
        let (hp, max_hp) = (self.watchman.hp, WATCHMAN_HP);
        if let Some(e) = world.entity_mut(wid) {
            e.hp = hp;
            e.max_hp = max_hp;
        }
        let challenger = self.watchman.challenger;
        let challenger_pos = challenger
            .and_then(|pid| world.players.get(&pid).and_then(|p| p.entity_id))
            .and_then(|eid| world.entity(eid))
            .map(|e| (e.x, e.y));

        // AoE Slam: every 150 ticks while the challenger is within 4 tiles.
        self.watchman.slam_cd_ticks = self.watchman.slam_cd_ticks.saturating_sub(1);
        if self.watchman.slam_cd_ticks == 0 {
            self.watchman.slam_cd_ticks = WATCHMAN_SLAM_TICKS;
            let in_range = challenger_pos
                .map(|(cx, cy)| dist(cx, cy, wx, wy) <= WATCHMAN_SLAM_RANGE_TILES * TILE_SIZE)
                .unwrap_or(false);
            if in_range {
                world.pending_events.push(GameEventDto::TelegraphPainted {
                    kind: green_tech_protocol::TELEGRAPH_RING,
                    x: wx,
                    y: wy,
                    radius: WATCHMAN_SLAM_RADIUS_TILES * TILE_SIZE,
                    fill_secs: WATCHMAN_SLAM_FILL_SECS,
                });
                // Resolve immediately after the tell paint (the telegraph
                // decal is client-side; the sim damage is tick-cadenced).
                let radius = WATCHMAN_SLAM_RADIUS_TILES * TILE_SIZE;
                let victims: Vec<EntityId> = world
                    .grid
                    .query_radius(wx, wy, radius)
                    .into_iter()
                    .filter(|&id| {
                        world
                            .entity(id)
                            .map(|e| {
                                e.kind == EntityKind::Sprout && dist(e.x, e.y, wx, wy) <= radius
                            })
                            .unwrap_or(false)
                    })
                    .collect();
                for vid in victims {
                    let killed = world
                        .entity_mut(vid)
                        .map(|e| e.take_damage(WATCHMAN_SLAM_DAMAGE))
                        .unwrap_or(false);
                    // 300 u/s radial knockback via the moveBy impulse path.
                    if let Some(e) = world.entity_mut(vid) {
                        let (dx, dy) = normalize_or_up(e.x - wx, e.y - wy);
                        combat_knockback(e, dx, dy, 300.0);
                    }
                    if killed {
                        world.kill_sprout(vid, None, "watchman_slam");
                    }
                }
            }
        }

        // 4-way sawblade spin: every 240 ticks regardless of distance.
        self.watchman.spin_cd_ticks = self.watchman.spin_cd_ticks.saturating_sub(1);
        if self.watchman.spin_cd_ticks == 0 {
            self.watchman.spin_cd_ticks = WATCHMAN_SPIN_TICKS;
            world.pending_events.push(GameEventDto::TelegraphPainted {
                kind: green_tech_protocol::TELEGRAPH_CHARGE,
                x: wx,
                y: wy,
                radius: WATCHMAN_SPIN_RADIUS_TILES * TILE_SIZE,
                fill_secs: WATCHMAN_SPIN_FILL_SECS,
            });
            // Four BossSawblade projectiles along the cardinal axes.
            for (dx, dy) in [(1.0f32, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
                world.fire_npc_projectile(
                    ProjectileKind::BossSawblade,
                    wx,
                    wy,
                    (dx, dy),
                    WATCHMAN_SPIN_SPEED,
                    WATCHMAN_SPIN_DAMAGE,
                    WATCHMAN_SPIN_LIFE_SECS,
                );
            }
        }

        // Turn-to-face the challenger (stationary otherwise).
        if let Some((cx, cy)) = challenger_pos {
            if let Some(e) = world.entity_mut(wid) {
                e.angle = (cy - wy).atan2(cx - wx);
            }
        }
    }

    /// Duel reset without rewards (`07` §2.6): full HP, Dormant. The
    /// caller releases `challenge_locked`.
    fn watchman_reset(_world: &mut World, watch: &mut WatchmanState, _npcs: &[NpcState]) {
        watch.phase = PHASE_DORMANT;
        watch.hp = WATCHMAN_HP;
        watch.challenger = None;
        watch.leave_ticks = 0;
        watch.slam_cd_ticks = 0;
        watch.spin_cd_ticks = 0;
        // The caller releases `challenge_locked`.
    }

    /// Sets the shrine discovery bits for a player at `(x, y)` (proximity
    /// ≤ 6 tiles or commune; emits `ShrineDiscovered` exactly once per
    /// bit, `07` §3). Idempotent under replay (bit guard, W10).
    pub(crate) fn discover_shrines_at(world: &mut World, pid: PlayerId, x: f32, y: f32) {
        let shrines: Vec<(QuestShrineKind, f32, f32)> = world
            .quests
            .shrines
            .iter()
            .map(|s| (s.kind, s.x, s.y))
            .collect();
        for (i, (kind, sx, sy)) in shrines.iter().enumerate() {
            let bit = 1u8 << i;
            let discovered = world
                .players
                .get(&pid)
                .map(|p| p.discovered_shrines & bit != 0)
                .unwrap_or(false);
            if discovered {
                continue;
            }
            if dist(x, y, *sx, *sy) <= SHRINE_DISCOVER_TILES * TILE_SIZE {
                if let Some(p) = world.players.get_mut(&pid) {
                    p.discovered_shrines |= bit;
                }
                world.pending_events.push(GameEventDto::ShrineDiscovered {
                    player_id: pid,
                    quest: *kind,
                });
            }
        }
    }

    /// FNV-1a contribution (full director state, deterministic order).
    pub fn state_hash(&self, h: &mut Fnv1a) {
        h.write_u64(self.npcs.len() as u64);
        for n in &self.npcs {
            h.write_u64(n.entity_id);
            h.write_u64(n.kind as u64);
            h.write_f32(n.x);
            h.write_f32(n.y);
        }
        h.write_u64(self.pilgrim.next_shrine as u64);
        h.write_u64(self.pilgrim.pause_ticks as u64);
        h.write_u64(self.pilgrim.path.len() as u64);
        h.write_u64(self.pilgrim.path_index as u64);
        h.write_u64(self.watchman.phase as u64);
        h.write_u16(self.watchman.hp);
        h.write_u16(self.watchman.post_tx);
        h.write_u16(self.watchman.post_ty);
        h.write_u64(self.watchman.rouse_ticks);
        h.write_u64(self.watchman.challenger.unwrap_or(0));
        h.write_u64(self.watchman.leave_ticks);
        h.write_u64(self.watchman.slam_cd_ticks);
        h.write_u64(self.watchman.spin_cd_ticks);
        h.write_u64(self.watchman.respawn_in);
        h.write_u64(self.commune_cd.len() as u64);
        for (&pid, &cd) in &self.commune_cd {
            h.write_u64(pid);
            h.write_u64(cd);
        }
        h.write_u64(self.tithe_used.len() as u64);
        for (&pid, &used) in &self.tithe_used {
            h.write_u64(pid);
            h.write_u8(used);
        }
        h.write_u64(self.watchman_seen.len() as u64);
        for (&pid, &mask) in &self.watchman_seen {
            h.write_u64(pid);
            h.write_u8(mask);
        }
        h.write_bool(self.challenge_locked);
    }
}

/// Center fallback tile for the Pilgrim (world center; never used in
/// practice because `place_shrines` always runs first).
const GRID_CENTER: u16 = 100;

/// The Watchman's entity id from a borrowed NPC slice.
fn watch_post_entity(npcs: &[NpcState]) -> EntityId {
    npcs.get(1).map(|n| n.entity_id).unwrap_or(0)
}

/// A normalized vector or straight-up fallback.
fn normalize_or_up(dx: f32, dy: f32) -> (f32, f32) {
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-5 {
        (0.0, -1.0)
    } else {
        (dx / len, dy / len)
    }
}

/// Applies a knockback impulse in the given direction at `speed` u/s over
/// the standard `moveBy` window (the existing `Knockback` path).
fn combat_knockback(target: &mut crate::entities::Entity, dx: f32, dy: f32, speed: f32) {
    use crate::entities::Knockback;
    let total = 6u32; // matches `apply_knockback`'s impulse window.
    if let EntityBody::Sprout { knockback, .. } = &mut target.body {
        *knockback = Some(Knockback {
            vx: dx * speed,
            vy: dy * speed,
            ticks_remaining: total,
            total_ticks: total,
        });
    }
}

/// 2D distance.
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}
