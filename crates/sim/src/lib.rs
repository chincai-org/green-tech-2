//! Green Tech 2: Eco-Wars — deterministic 30 TPS PvPvE simulation core.
//!
//! Pure Rust logic with zero network, database, or wall-clock dependencies
//! (`SPEC.md` §1 tenet 2): the whole world state is a function of
//! `(seed, tick, ordered input stream)`. `World::state_hash` proves
//! bit-exact determinism, and the engine runs headlessly at >1,500 TPS
//! inside `cargo test`.
//!
//! Module map:
//! - [`config`] — every numeric tunable from `DESIGN.md` / `SPEC.md`.
//! - [`rng`] — SplitMix64 PRNG + FNV-1a state hashing.
//! - [`grid`] — 200×200 tile occupancy index + AABB/radius queries.
//! - [`pathfind`] — binary min-heap A* with the fixed diagonal check.
//! - [`entities`] — the entity/player data model.
//! - [`combat`] — damage, projectiles, `moveBy` knockback, sliding movement.
//! - [`economy`] — resources, XP, 3×3 tech pips, build costs.
//! - [`climate`] — global carbon/temperature/event state machine.
//! - [`ai_bots`] — rival Sprout bot decision logic.
//! - [`ai_lumberjacks`] — escalating Lumberjack wave director.
//! - `step` (private) — the per-tick pipeline and snapshot builders.

pub mod ai_bots;
pub mod ai_lumberjacks;
pub mod almanac_buffs;
pub mod ambient_npcs;
pub mod boss_theatre;
pub mod chains;
pub mod climate;
pub mod combat;
pub mod config;
pub mod cryptids;
pub mod director;
pub mod economy;
pub mod entities;
pub mod grid;
pub mod living_world;
pub mod momentum;
pub mod pathfind;
pub mod quest_shrines;
pub mod relic_quests;
pub mod relics;
pub mod rng;
pub mod strains;
pub mod threads;
pub mod towns;
pub mod world_memory;
pub mod world_npcs;

mod step;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use green_tech_protocol::{
    BotPersonality, Direction, EntityId, EntityKind, EquippedCosmeticsDto, GameEventDto,
    HotbarSlot, PlayerId, SproutClass, TreeStage, UnlockedPipsDto, GRID_HEIGHT, GRID_WIDTH,
    TILE_SIZE,
};

pub use config::DT;
pub use entities::{Entity, EntityBody, Player, PlayerInputCmd, Projectile, StepEvents, WorldMetrics};
pub use grid::SpatialGrid;

use ai_lumberjacks::WaveDirector;
use climate::Climate;
use config::*;
use entities::*;
use rng::{Fnv1a, Rng};

// ===========================================================================
// World
// ===========================================================================

/// One per-tick targeting cache entry: the id and owner of an entity in a
/// targeting category. Positions are resolved from the live entity on use
/// (so mid-tick movement and deaths are seen exactly like the old
/// full-arena scans); `owner` is `None` for owner-less entities (trees
/// without a planter, etc.).
#[derive(Clone, Copy)]
struct TargetEntry {
    id: EntityId,
    owner: Option<PlayerId>,
}

impl TargetEntry {
    fn from_entity(e: &Entity) -> Self {
        TargetEntry {
            id: e.id,
            owner: e.body.owner(),
        }
    }
}

/// The authoritative game world: one flat entity slot-arena, deterministic
/// ordered player maps, the climate state, the Lumberjack wave director, and
/// cumulative telemetry.
pub struct World {
    pub tick: u64,
    pub seed: u64,
    pub rng: Rng,
    /// Entities, slot-arena style: `entities[id - 1]` when the slot is live.
    entities: Vec<Option<Entity>>,
    free_slots: Vec<EntityId>,
    next_fresh_id: EntityId,
    /// Players keyed by id; a `BTreeMap` for deterministic ordered iteration.
    players: BTreeMap<PlayerId, Player>,
    next_player_id: PlayerId,
    bots: BTreeMap<PlayerId, BotPersonality>,
    /// Live projectiles (spawned by structures/officers/lumberjacks).
    projectiles: Vec<Projectile>,
    next_projectile_id: EntityId,
    /// Live Power Core pickups on the ground (0 = skip the pickup scan).
    power_cores_live: u32,
    /// Spatial tile occupancy grid (rebuilt each tick).
    pub grid: SpatialGrid,
    pub climate: Climate,
    pub director: WaveDirector,
    pub metrics: WorldMetrics,
    /// Events accumulated during the current tick (drained into StepEvents).
    pub(crate) pending_events: Vec<GameEventDto>,
    /// Players whose evolution gate opened this tick.
    pending_evolutions: Vec<PlayerId>,
    /// Active bounties: `(placer, target, amount)`.
    bounties: Vec<(PlayerId, PlayerId, u32)>,
    /// Per-second climate evaluation accumulator.
    climate_second_accum: f32,
    /// Respawn countdowns for players whose Sprout died.
    respawn_timers: BTreeMap<PlayerId, f32>,
    /// Last death position per player: keeps the dead player's camera at the
    /// spot where they died (instead of jumping to the map center) until the
    /// respawn timer completes.
    last_death_pos: BTreeMap<PlayerId, (f32, f32)>,
    /// Per-tick cache of Lumberjack-faction positions (rebuilt at the top of
    /// `step`) so structure/officer/bot targeting is O(live_lumberjacks),
    /// not a full entity-arena scan per caller.
    lumberjack_cache: Vec<(f32, f32)>,
    /// 1 Hz per-player owned-structure count cache (stations / turrets /
    /// solar / walls) for the bot build planner: one arena pass per second
    /// instead of a full-arena scan per bot decision on the 320×320 map.
    bot_structure_counts: BTreeMap<PlayerId, (u8, u8, u8, u8)>,
    /// Per-tick caches of Lumberjack targeting categories (rebuilt once at
    /// the top of `step`): Trees, structures, Sprouts, and Police Officers.
    /// `step_lumberjacks` and the turret/officer targeting searches scan
    /// these small per-category lists, keeping them O(caller x category)
    /// instead of O(caller x all_entities) while preserving the exact
    /// id-ordered, nearest-wins tie-break of the old full-arena scans.
    tree_cache: Vec<TargetEntry>,
    structure_cache: Vec<TargetEntry>,
    sprout_cache: Vec<TargetEntry>,
    officer_cache: Vec<TargetEntry>,
    /// Scratch buffer reused by grid radius queries in per-entity loops so
    /// hot paths (turret targeting, officer retargeting, Shield Harvester
    /// slam checks) do not allocate a fresh `Vec` per entity per tick.
    /// Per-second cache of each player's solar aura energy bonus (rebuilt in
    /// `step` at 1 Hz) so sprout energy regen is O(1) per sprout per tick.
    cached_solar_bonus: BTreeMap<PlayerId, f32>,
    /// The chain ledger (GDL-1, `02` §3.1) — one writer: `chains.rs`.
    pub chain_ledger: chains::ChainLedger,
    /// Ground relic drops + Break-Bargain channels (`03` §1).
    pub relic_drops: relics::RelicDrops,
    /// The Cryptid Director (`03` §3) — owns all cryptid state.
    pub cryptid_director: cryptids::CryptidDirector,
    /// The Quest Shrine Director (`06` §1/§4.1) — 5 shrines + per-player
    /// quest state (bots never commune).
    pub quests: quest_shrines::QuestDirector,
    /// The World NPC Director (`07` §1–§2) — the Mossbound Pilgrim + the
    /// Hollowed Watchman (bots never commune/tithe/duel, W5).
    pub world_npcs: world_npcs::WorldNpcDirector,
    /// Vine Snares placed by players (`02` §1.8.1, Erratum #2).
    pub vine_snares: Vec<momentum::VineSnare>,
    /// Local Micro-Fever Pockets (Erratum #3): 18-tile radius overlays.
    pub fever_pockets: Vec<boss_theatre::FeverPocket>,
    /// Boss bark rate limiter: last bark tick.
    last_bark_tick: u64,
    /// Per-player cumulative structure emission shares (catastrophe
    /// justice rows, Erratum #3).
    justice_shares: BTreeMap<PlayerId, f32>,
    /// Pending secret hybrid offers (player, kind) awaiting Space/E.
    pub(crate) pending_hybrid_offers: Vec<(PlayerId, green_tech_protocol::HybridKind)>,
    /// Players who refused a hybrid offer (refusal is final per match).
    refused_hybrid: std::collections::BTreeSet<PlayerId>,
    /// Fever micro-objective ground state (04 §2.3).
    pub fever_objectives: living_world::FeverObjectives,
    /// Per-player event-scoped fever buffs (petal speed, ley aura).
    pub fever_buffs: std::collections::BTreeMap<PlayerId, living_world::FeverBuffs>,
    /// Singing Birch Bark chord note buffer: (player, tick) pairs within
    /// the 3 s window (relic_09).
    pub chord_notes: Vec<(PlayerId, u64)>,
    /// Rusalka's Silk Ribbon per-attacker tangle cooldown: (attacker, until).
    pub ribbon_tangles: std::collections::BTreeMap<PlayerId, u64>,
    /// Witch's Toll rent bookkeeping: (player, last rent tick, gate pos).
    pub tollgates: Vec<(PlayerId, u64, f32, f32)>,
    /// Per-player toll rent tick + toll income events (ledger hygiene).
    pub toll_rent_last: std::collections::BTreeMap<PlayerId, u64>,
    /// Whether the Mega's guaranteed first-death relic already dropped.
    pub mega_relic_dropped: bool,
    /// Match-scoped coarse event bits & counts (`09` §1.4, Loop 1).
    pub world_memory: world_memory::WorldMemory,
    /// Per-thread match-wide resonance meters (`09` §1.4, Loop 1).
    pub quest_echo: world_memory::QuestEcho,
    /// The Town Director (`09` §1.3, Loop 2) — 8 towns + 5 landmarks +
    /// per-town `TownMood` state (moods evaluated at 1 Hz in `step`).
    pub towns: towns::TownDirector,
    /// The Relic Quest Director (`09` Part III, Loop 5) — relic_01..04
    /// quest state (human-only, Q9-7; bots never allocate or step here).
    pub relic_quests: relic_quests::RelicQuestDirector,
}

impl pathfind::PathEnv for World {
    fn tile_passable(&self, tx: i32, ty: i32, ignore: Option<EntityId>) -> bool {
        if !grid::in_bounds(tx, ty) {
            return false;
        }
        for &id in self.grid.at(tx as u16, ty as u16) {
            if Some(id) == ignore {
                continue;
            }
            if let Some(e) = self.entity(id) {
                if e.blocks_tiles() {
                    return false;
                }
            }
        }
        true
    }

    fn tile_contains(&self, tx: i32, ty: i32, goal: EntityId) -> bool {
        if !grid::in_bounds(tx, ty) {
            return false;
        }
        self.grid.at(tx as u16, ty as u16).contains(&goal)
    }
}

impl World {
    // -- Construction -------------------------------------------------------

    /// Builds a fresh match world from `seed`: neutral scatter (rocks, wild
    /// trees, overgrowth), a full 24-slot bot lobby, and the minimum
    /// standing Lumberjack presence.
    pub fn new(seed: u64) -> Self {
        let mut w = World {
            tick: 0,
            seed,
            rng: Rng::new(seed),
            entities: Vec::new(),
            free_slots: Vec::new(),
            next_fresh_id: 1,
            players: BTreeMap::new(),
            next_player_id: 1,
            bots: BTreeMap::new(),
            projectiles: Vec::new(),
            next_projectile_id: 1,
            power_cores_live: 0,
            grid: SpatialGrid::new(),
            climate: Climate::new(),
            director: WaveDirector::new(),
            metrics: WorldMetrics::default(),
            pending_events: Vec::new(),
            pending_evolutions: Vec::new(),
            bounties: Vec::new(),
            climate_second_accum: 0.0,
            respawn_timers: BTreeMap::new(),
            last_death_pos: BTreeMap::new(),
            lumberjack_cache: Vec::new(),
            bot_structure_counts: BTreeMap::new(),
            tree_cache: Vec::new(),
            structure_cache: Vec::new(),
            sprout_cache: Vec::new(),
            officer_cache: Vec::new(),
            cached_solar_bonus: BTreeMap::new(),
            chain_ledger: chains::ChainLedger::default(),
            relic_drops: relics::RelicDrops::default(),
            cryptid_director: cryptids::CryptidDirector::default(),
            quests: quest_shrines::QuestDirector::default(),
            world_npcs: world_npcs::WorldNpcDirector::default(),
            vine_snares: Vec::new(),
            fever_pockets: Vec::new(),
            last_bark_tick: 0,
            justice_shares: BTreeMap::new(),
            pending_hybrid_offers: Vec::new(),
            refused_hybrid: std::collections::BTreeSet::new(),
            fever_objectives: living_world::FeverObjectives::default(),
            fever_buffs: std::collections::BTreeMap::new(),
            chord_notes: Vec::new(),
            ribbon_tangles: std::collections::BTreeMap::new(),
            tollgates: Vec::new(),
            toll_rent_last: std::collections::BTreeMap::new(),
            mega_relic_dropped: false,
            world_memory: world_memory::WorldMemory::default(),
            quest_echo: world_memory::QuestEcho::default(),
            towns: towns::TownDirector::new(seed),
            relic_quests: relic_quests::RelicQuestDirector::new(seed),
        };

        for _ in 0..INITIAL_ROCK_COUNT {
            w.scatter(EntityKind::Rock, 250, EntityBody::Rock {}, 8);
        }
        for _ in 0..INITIAL_WILD_TREE_COUNT {
            let mature = w.rng.next_f32() < 0.45;
            let stage = if mature {
                TreeStage::Mature
            } else {
                TreeStage::Young
            };
            let age = if mature {
                TREE_MATURE_AGE_SECS + 5.0
            } else {
                6.0
            };
            w.scatter(
                EntityKind::Tree,
                stage.hp(),
                EntityBody::Tree {
                    owner: None,
                    stage,
                    age,
                    growth_total: 0.0,
                    regrow_in: None,
                    blessed: false,
                    strain: None,
                },
                6,
            );
        }
        for _ in 0..INITIAL_OVERGROWTH_COUNT {
            w.scatter(
                EntityKind::OvergrowthPatch,
                30,
                EntityBody::OvergrowthPatch {},
                8,
            );
        }

        // Fill the lobby to 24 with AI Sprouts (bountiful starting resources
        // so they immediately plant and build).
        for i in 0..LOBBY_SIZE {
            let personality = ai_bots::roll_personality(&mut w.rng);
            let name = ai_bots::BOT_NAMES
                [(seed as usize + i) % ai_bots::BOT_NAMES.len()]
            .to_string();
            let pid = w.fresh_player(
                name,
                true,
                Some(personality),
                60.0,
                START_WOOD,
                START_BIOMASS,
                UnlockedPipsDto::default(),
                EquippedCosmeticsDto::default(),
                false,
            );
            w.bots.insert(pid, personality);
            w.spawn_sprout(pid);
        }

        for _ in 0..MIN_REGULAR_LUMBERJACKS {
            let (x, y) = ai_lumberjacks::spawn_position(&mut w.rng);
            w.spawn_lumberjack(EntityKind::RegularLumberjack, x, y);
        }
        // The 5 secret quest shrines, placed last from the dedicated
        // shrine RNG stream (`06` §1.1) so the legacy scatter draw order is
        // unperturbed (Q4: golden determinism stays byte-identical).
        let mut quests = std::mem::take(&mut w.quests);
        quests.place_shrines(&mut w);
        w.quests = quests;
        // The 2 World NPCs (`07` §1.2): a new dedicated RNG stream
        // `seed ^ 0x5EED_7E7C` (the shrine stream stays byte-untouched).
        let mut npcs = std::mem::take(&mut w.world_npcs);
        npcs.place_npcs(&mut w);
        w.world_npcs = npcs;
        // The 8 towns + 5 landmarks (`09` §1.3, Loop 2): town centers draw
        // from the dedicated stream `seed ^ 0x70E7_0002`, placed after the
        // shrines and World NPCs so every prior RNG stream is byte-untouched
        // (zero impact on the legacy scatter order).
        w.towns = towns::TownDirector::new(seed);
        // Loop 6 (`09` Part III relic_05..08): place the Yava-Tree, the
        // Ferryman's Post and the defector Brute (entity allocations only;
        // every RNG stream stays byte-untouched).
        w.relic_quests_place_loop6_props();
        // Loop 7 (`09` Part III relic_09..12): place the Volt-Birch
        // triangle (entity allocations only; every RNG stream stays
        // byte-untouched).
        w.relic_quests_place_loop7_props();
        // Loop 8 (`09` Part III relic_13..16): place the Far Bank mortar
        // (entity allocations only; every RNG stream stays byte-untouched).
        w.relic_quests_place_loop8_props();
        // The 18 ambient town NPCs + 8 Offering Bowls + 8 Whispering
        // Signposts (`09` §1.3–§1.4, Loop 3): placed from the already-placed
        // town centers (zero RNG draws, non-blocking neutral bodies).
        ambient_npcs::spawn_town_entities(&mut w);
        w
    }

    fn scatter(&mut self, kind: EntityKind, hp: u16, body: EntityBody, max_r: u16) {
        let tx = self.rng.next_range(2, GRID_WIDTH as i64 - 3) as u16;
        let ty = self.rng.next_range(2, GRID_HEIGHT as i64 - 3) as u16;
        if let Some((tx, ty)) = self.find_free_tile_near(tx, ty, max_r) {
            let (x, y) = grid::tile_center(tx, ty);
            self.alloc_entity(kind, x, y, hp, body);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fresh_player(
        &mut self,
        display_name: String,
        is_bot: bool,
        personality: Option<BotPersonality>,
        credits: f32,
        wood: u16,
        biomass: u16,
        unlocked_pips: UnlockedPipsDto,
        cosmetics: EquippedCosmeticsDto,
        supporter_badge: bool,
    ) -> PlayerId {
        let player_id = self.next_player_id;
        self.next_player_id += 1;
        self.players.insert(
            player_id,
            Player {
                player_id,
                display_name,
                entity_id: None,
                wood,
                biomass,
                credits,
                energy: START_ENERGY as f32,
                xp: 0,
                level: 1,
                sprout_class: SproutClass::Sproutling,
                unlocked_pips,
                cosmetics,
                supporter_badge,
                is_bot,
                personality,
                kills: 0,
                deaths: 0,
                kill_streak: 0,
                eco_score: 0,
                peak_xp: 0,
                peak_eco_score: 0,
                pending_evolution: None,
                last_input: PlayerInputCmd {
                    player_id,
                    seq: 0,
                    move_x: 0.0,
                    move_y: 0.0,
                    sprint: false,
                    aim_angle: 0.0,
                },
                input_seq: 0,
                viewport: (1920.0, 1080.0),
                combo: chains::ComboChainState::new(),
                heat: chains::PlayerHeat::new(),
                needle: relics::NeedleState::default(),
                blessings: 0,
                echo_ready: 0,
                discovered_shrines: 0,
                resonance_announced: false,
                current_biome: 0,
                cryptid_seen: 0,
                combo_seen: 0,
                fever_seen: 0,
                biomes_visited: 0,
                silent_grove_ticks: 0,
                earned_talismans: 0,
                pilgrim_boon_until: None,
                almanac_mask: 0,
                idle_secs: 0.0,
                rite_records: Vec::new(),
                tier2_bowls_claimed: 0,
                capstone_claimed: 0,
            },
        );
        player_id
    }

    // -- Accessors ----------------------------------------------------------

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        id.checked_sub(1)
            .and_then(|i| self.entities.get(i as usize))
            .and_then(|s| s.as_ref())
    }

    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        id.checked_sub(1)
            .and_then(|i| self.entities.get_mut(i as usize))
            .and_then(|s| s.as_mut())
    }

    pub fn player(&self, id: PlayerId) -> Option<&Player> {
        self.players.get(&id)
    }

    pub fn player_mut(&mut self, id: PlayerId) -> Option<&mut Player> {
        self.players.get_mut(&id)
    }

    pub fn players(&self) -> &BTreeMap<PlayerId, Player> {
        &self.players
    }

    pub fn entities_iter(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter().flatten()
    }

    // -- Entity arena -------------------------------------------------------

    pub(crate) fn alloc_entity(
        &mut self,
        kind: EntityKind,
        x: f32,
        y: f32,
        hp: u16,
        body: EntityBody,
    ) -> EntityId {
        let id = match self.free_slots.pop() {
            Some(id) => id,
            None => {
                let id = self.next_fresh_id;
                self.next_fresh_id += 1;
                id
            }
        };
        let idx = (id - 1) as usize;
        if idx >= self.entities.len() {
            self.entities.resize(idx + 1, None);
        }
        self.entities[idx] = Some(new_entity(id, kind, x, y, hp, body));
        let (tx, ty) = grid::tile_of(x, y);
        self.grid.insert(tx, ty, id);
        id
    }

    pub(crate) fn remove_entity(&mut self, id: EntityId) {
        if let Some(e) = id
            .checked_sub(1)
            .and_then(|i| self.entities.get_mut(i as usize))
            .and_then(|s| s.take())
        {
            let (tx, ty) = grid::tile_of(e.x, e.y);
            self.grid.remove(tx, ty, id);
            self.free_slots.push(id);
        }
    }

    /// True when no entity occupies `(tx, ty)`.
    fn tile_free(&self, tx: u16, ty: u16) -> bool {
        self.grid.at(tx, ty).is_empty()
    }

    /// True when `(tx, ty)` can host a new tree or structure: inside bounds
    /// and not blocked by a `Tree`, `Rock`, or existing structure. Sprouts,
    /// Police Officers, Lumberjacks, and `OvergrowthPatch`es never block a
    /// build (players and patches are displaced/harvested instead).
    pub fn tile_buildable(&self, tx: u16, ty: u16) -> bool {
        if !grid::in_bounds(tx as i32, ty as i32) {
            return false;
        }
        !self.grid.at(tx, ty).iter().any(|&id| {
            self.entity(id)
                .map(|e| e.kind == EntityKind::Tree || e.kind == EntityKind::Rock || e.kind.is_structure())
                .unwrap_or(true)
        })
    }

    /// Ring search (radius `0..=max_r`) for the nearest buildable tile.
    pub fn find_buildable_tile_near(&self, tx: u16, ty: u16, max_r: u16) -> Option<(u16, u16)> {
        for r in 0..=max_r as i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue; // only the ring at radius r
                    }
                    let nx = tx as i32 + dx;
                    let ny = ty as i32 + dy;
                    if !grid::in_bounds(nx, ny) {
                        continue;
                    }
                    if self.tile_buildable(nx as u16, ny as u16) {
                        return Some((nx as u16, ny as u16));
                    }
                }
            }
        }
        None
    }

    /// Ring search for the closest free (unblocked) tile.
    pub fn find_free_tile_near(&self, tx: u16, ty: u16, max_r: u16) -> Option<(u16, u16)> {
        for r in 0..=max_r as i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue; // only the ring at radius r
                    }
                    let nx = tx as i32 + dx;
                    let ny = ty as i32 + dy;
                    if !grid::in_bounds(nx, ny) {
                        continue;
                    }
                    if self.tile_free(nx as u16, ny as u16) {
                        return Some((nx as u16, ny as u16));
                    }
                }
            }
        }
        None
    }

    // -- Spawning -----------------------------------------------------------

    /// Spawns (or respawns) a player's Sprout on a free tile. Pure creation:
    /// resources/XP are managed by the caller.
    pub(crate) fn spawn_sprout(&mut self, player_id: PlayerId) -> Option<EntityId> {
        let p = self.players.get(&player_id)?.clone();
        let mut chosen = None;
        let attempts = if p.is_bot { 1 } else { 12 };
        for _ in 0..attempts {
            let margin = if p.is_bot { 4 } else { 20 };
            let tx = self.rng.next_range(margin, GRID_WIDTH as i64 - margin - 1) as u16;
            let ty = self.rng.next_range(margin, GRID_HEIGHT as i64 - margin - 1) as u16;
            if let Some(cand) = self.find_free_tile_near(tx, ty, 8) {
                if p.is_bot {
                    chosen = Some(cand);
                    break;
                }
                let (cx, cy) = grid::tile_center(cand.0, cand.1);
                let unsafe_near = self.grid.query_radius(cx, cy, 900.0).into_iter().any(|eid| {
                    self.entity(eid).is_some_and(|e| {
                        matches!(
                            e.kind,
                            EntityKind::Sprout | EntityKind::PoliceStation | EntityKind::EcoTurret
                        ) && e.body.owner() != Some(player_id)
                    })
                });
                chosen = Some(cand);
                if !unsafe_near {
                    break;
                }
            }
        }
        let (tx, ty) = chosen?;
        let (x, y) = grid::tile_center(tx, ty);
        let (hp, _) = p.sprout_class.base_stats();
        let brain = if p.is_bot {
            Some(BotBrain::new(
                p.personality.unwrap_or(BotPersonality::Farmer),
                (tx, ty),
            ))
        } else {
            None
        };
        let body = EntityBody::Sprout {
            owner: player_id,
            is_bot: p.is_bot,
            sprout_class: p.sprout_class,
            level: p.level,
            facing: Direction::Front,
            melee_cooldown: 0.0,
            ability_cooldown: 0.0,
            knockback: None,
            hotbar_cooldowns: [0.0; 5],
            brain,
            aoe_stomp: p.sprout_class == SproutClass::GaiaTitan,
            firebird_until: None,
            momentum: momentum::MomentumChannel::new(),
            relic_frame: relics::RelicFrame::default(),
            hybrid: None,
            hybrid_offer_until: None,
            hybrid_counters: chains::HybridCounters::default(),
            bloom_charge_at: None,
            parry_until: None,
            parry_lockout_until: None,
            secondary_cooldown: 0.0,
            overdrive_secs: 0.0,
            spawn_grace_ticks: SPAWN_GRACE_TICKS,
        };
        let id = self.alloc_entity(EntityKind::Sprout, x, y, hp, body);
        // Spawn protection: 150 HP shield so nearby bots/turrets cannot
        // spawn-kill a (re)spawned Sprout before they take their first step
        // (same policy as `add_human_player`).
        if let Some(e) = self.entity_mut(id) {
            e.shield = 150;
        }
        if let Some(p) = self.players.get_mut(&player_id) {
            p.entity_id = Some(id);
            // Fresh spawn: full energy and a clean input state so a respawned
            // Sprout never inherits the death-time momentum/sprint drain.
            p.energy = START_ENERGY as f32;
            p.last_input.move_x = 0.0;
            p.last_input.move_y = 0.0;
            p.last_input.sprint = false;
        }
        // Death position is no longer needed once the player is live again.
        self.last_death_pos.remove(&player_id);
        Some(id)
    }

    /// Places a Sapling on a free tile (pure spawn; no cost/XP side effects).
    pub fn spawn_sapling(
        &mut self,
        owner: Option<PlayerId>,
        tx: u16,
        ty: u16,
    ) -> Option<EntityId> {
        if !self.tile_buildable(tx, ty) {
            return None;
        }
        // Displace any OvergrowthPatch so planting is always frictionless.
        let patch_ids: Vec<EntityId> = self
            .grid
            .at(tx, ty)
            .iter()
            .filter(|&&id| self.entity(id).map(|e| e.kind) == Some(EntityKind::OvergrowthPatch))
            .cloned()
            .collect();
        for id in patch_ids {
            self.remove_entity(id);
        }
        let grove = owner
            .and_then(|o| self.players.get(&o))
            .map(|p| p.unlocked_pips.grove)
            .unwrap_or(0);
        let growth = sapling_growth_secs(grove, self.climate.is_gaia_bloom());
        // Leshy's Patience (Q-2 blessing, `06` §2.1 / §4.3): sapling growth
        // acceleration — `growth_total × 0.80` full / `× 0.90` Echo.
        let growth = if let Some(o) = owner {
            let b = self.players.get(&o).map(|p| p.blessings).unwrap_or(0);
            let bit = green_tech_protocol::QuestShrineKind::AntlerGate.blessing_bit();
            if b & bit != 0 {
                growth * 0.80
            } else if b & (bit << 5) != 0 {
                growth * 0.90
            } else {
                growth
            }
        } else {
            growth
        };
        let (x, y) = grid::tile_center(tx, ty);
        let id = self.alloc_entity(
            EntityKind::Tree,
            x,
            y,
            TreeStage::Sapling.hp(),
            EntityBody::Tree {
                owner,
                stage: TreeStage::Sapling,
                age: 0.0,
                growth_total: growth,
                regrow_in: None,
                blessed: false,
                strain: None,
            },
        );
        self.displace_overlapping_bodies(x, y, TILE_SIZE * 0.5, id);
        // Loop 4 (`09` Part II): planting in the frontier claws feeds the
        // threads — a sapling in the Sunken Salt-Flats rings the Salt &
        // Bell (II); a sapling in Koschei's Rail-Scar or the Ashen
        // Clearings seeds the Turncoat Seed (IV). Human-only (Q9-7; the
        // raiser checks).
        if let Some(pid) = owner {
            let thread = match cryptids::biome_at(self.seed, tx, ty) {
                cryptids::Biome::SunkenSaltFlats => Some(threads::THREAD_SALT_BELL),
                cryptids::Biome::RailScar | cryptids::Biome::AshenClearings => {
                    Some(threads::THREAD_TURNCOAT_SEED)
                }
                _ => None,
            };
            if let Some(t) = thread {
                threads::raise_thread_for_human(self, pid, t);
            }
        }
        // Loop 5 (`09` Part III relic_03): a human sapling planted in the
        // 3×3 scar ring accrues toward the 9-ring requirement.
        if let Some(pid) = owner {
            self.relic_quests_on_sapling_planted(pid, id, tx, ty);
        }
        // Loop 6 (`09` Part III relic_06): a human sapling planted on the
        // Yava-Tree's tile during its Seed-moment catches the seed.
        if let Some(pid) = owner {
            self.relic_quests_on_sapling_planted_loop6(pid, tx, ty, id);
        }
        // Loop 7 (`09` Part III relic_10): a human sapling planted on the
        // cleared crossing tile pops the Upside-Down Acorn.
        if let Some(pid) = owner {
            self.relic_quests_on_sapling_planted_loop7(pid, tx, ty);
        }
        // Loop 8 (`09` Part III relic_16): a human sapling planted into
        // the violet bloom sprouts the Midnight Fern.
        if let Some(pid) = owner {
            self.relic_quests_on_sapling_planted_loop8(pid, tx, ty, id);
            // Loop 8 (`09` Part III relic_15): a plant breaks the
            // song-pull passivity.
            self.relic_quests_on_combat_action(pid);
        }
        Some(id)
    }

    /// Authoritative hotbar placement for `player_id`: validates cost, slot
    /// cooldown, structure caps and tile occupancy; deducts resources,
    /// grants XP and updates telemetry on success.
    pub fn spawn_structure(
        &mut self,
        player_id: PlayerId,
        slot: HotbarSlot,
        tx: u16,
        ty: u16,
    ) -> Result<EntityId, &'static str> {
        let p = self
            .players
            .get(&player_id)
            .cloned()
            .ok_or("no_player")?;
        let entity_id = p.entity_id.ok_or("no_sprout")?;
        let cd = match self.entity(entity_id).map(|e| &e.body) {
            Some(EntityBody::Sprout {
                hotbar_cooldowns, ..
            }) => hotbar_cooldowns[slot.index() as usize],
            _ => return Err("no_sprout"),
        };
        if cd > 0.0 {
            return Err("cooldown_active");
        }
        let (px, py) = self
            .entity(entity_id)
            .map(|e| (e.x, e.y))
            .ok_or("no_sprout")?;
        let (cx, cy) = grid::tile_center(tx, ty);
        if ((cx - px) * (cx - px) + (cy - py) * (cy - py)).sqrt() > TILE_SIZE * 14.0 {
            return Err("too_far");
        }

        // Slot 1: plant a Sapling, or upgrade an owned Mature tree.
        if slot == HotbarSlot::Slot1Sapling {
            for &tid in self.grid.at(tx, ty) {
                let is_upgrade = matches!(
                    self.entity(tid).map(|e| &e.body),
                    Some(EntityBody::Tree {
                        owner: Some(o),
                        stage: TreeStage::Mature,
                        ..
                    }) if *o == player_id
                );
                if is_upgrade {
                    let target = economy::tree_upgrade_target(&p, TreeStage::Mature)
                        .ok_or("grove_pips_required")?;
                    let (wood, biomass) = target.upgrade_cost().ok_or("no_upgrade_cost")?;
                    if p.wood < wood {
                        return Err("insufficient_wood");
                    }
                    if p.biomass < biomass {
                        return Err("insufficient_biomass");
                    }
                    if let Some(e) = self.entity_mut(tid) {
                        if let EntityBody::Tree { stage, .. } = &mut e.body {
                            *stage = target;
                        }
                        e.max_hp = target.hp();
                        e.hp = target.hp();
                    }
                    // Fanfare when a Mature tree ascends into an Ancient
                    // World Tree or Golden Eco-Shrine.
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: cx,
                        y: cy - 20.0,
                        text: if target == TreeStage::GoldenEcoShrine {
                            "\u{2728} GOLDEN ECO-SHRINE!".into()
                        } else {
                            "\u{1f333} ANCIENT WORLD TREE!".into()
                        },
                        color: "#ffd700".into(),
                    });
                    self.pending_events.push(GameEventDto::ParticleBurst {
                        x: cx,
                        y: cy,
                        particle: "pollen".into(),
                        count: 20,
                        color: "#ffd700".into(),
                    });
                    if let Some(p) = self.player_mut(player_id) {
                        economy::spend(p, wood, biomass);
                    }
                    self.set_hotbar_cooldown(entity_id, slot);
                    self.grant_xp_to(player_id, XP_BUILD);
                    return Ok(tid);
                }
            }
            if p.wood < 2 {
                return Err("insufficient_wood");
            }
            let (sx, sy) = if self.tile_buildable(tx, ty) {
                (tx, ty)
            } else {
                self.find_buildable_tile_near(tx, ty, 2)
                    .ok_or("tile_occupied")?
            };
            let id = self.spawn_sapling(Some(player_id), sx, sy).ok_or("tile_occupied")?;
            // Blessed Golden Sapling roll (LORE.md §3.4): 8% on Slot 1
            // plant. relic_16 (Kupala's Midnight Fern, 08 §2.1): +1%.
            let blessed_chance = BLESSED_SAPLING_CHANCE
                + almanac_buffs::compute_almanac_bonuses(p.almanac_mask)
                    .relic16_blessed_sapling_chance
                    .min(almanac_buffs::caps::ECONOMY);
            if self.rng.next_f32() < blessed_chance {
                let (cx, cy) = grid::tile_center(sx, sy);
                if let Some(e) = self.entity_mut(id) {
                    if let EntityBody::Tree { growth_total, blessed, .. } = &mut e.body {
                        *blessed = true;
                        *growth_total = (*growth_total * 0.5).max(2.0);
                    }
                }
                self.pending_events.push(GameEventDto::FloatingText {
                    x: cx,
                    y: cy - 20.0,
                    text: "\u{2728} BLESSED GOLDEN SAPLING!".into(),
                    color: "#ffd700".into(),
                });
                self.pending_events.push(GameEventDto::ParticleBurst {
                    x: cx,
                    y: cy,
                    particle: "pollen".into(),
                    count: 14,
                    color: "#ffd700".into(),
                });
                self.pending_events.push(GameEventDto::SoundCue {
                    cue: "upgrade".into(),
                    x: Some(cx),
                    y: Some(cy),
                });
            }
            if let Some(p) = self.player_mut(player_id) {
                economy::spend(p, 2, 0);
            }
            self.set_hotbar_cooldown(entity_id, slot);
            self.metrics.trees_planted += 1;
            self.grant_xp_to(player_id, XP_PLANT);
            return Ok(id);
        }

        // Slots 2..5: structures.
        // Snap to an adjacent buildable tile when the exact target tile is
        // blocked by a tree/rock/structure (frictionless near-tree clicks).
        let mut tx = tx;
        let mut ty = ty;
        if !self.tile_buildable(tx, ty) {
            let is_upgrade_target = self.grid.at(tx, ty).iter().any(|&tid| {
                matches!(
                    self.entity(tid).map(|e| &e.body),
                    Some(EntityBody::Tree { owner: Some(o), stage: TreeStage::Mature, .. }) if *o == player_id
                )
            });
            if !is_upgrade_target {
                let (nx, ny) = self
                    .find_buildable_tile_near(tx, ty, 2)
                    .ok_or("tile_occupied")?;
                tx = nx;
                ty = ny;
            }
        }
        // Harvest any OvergrowthPatch on the final tile: +4 biomass.
        let patch_ids: Vec<EntityId> = self
            .grid
            .at(tx, ty)
            .iter()
            .filter(|&&id| self.entity(id).map(|e| e.kind) == Some(EntityKind::OvergrowthPatch))
            .cloned()
            .collect();
        let patches_removed = patch_ids.len() as u16;
        for id in patch_ids {
            self.remove_entity(id);
        }
        if patches_removed > 0 {
            if let Some(p) = self.player_mut(player_id) {
                economy::grant(p, 0, 4 * patches_removed);
            }
        }
        let (wood, biomass) = economy::check_build_cost(&p, slot)?;
        let kind = economy::structure_kind_for(&p, slot);
        let cap = structure_cap(p.sprout_class, slot);
        if cap != u8::MAX {
            let existing = self
                .entities_iter()
                .filter(|e| {
                    e.kind == kind
                        && matches!(&e.body, EntityBody::Structure { owner, .. } if *owner == player_id)
                })
                .count() as u8;
            if existing >= cap {
                return Err("cap_reached");
            }
        }
        if !self.tile_buildable(tx, ty) {
            return Err("tile_occupied");
        }
        let hp = economy::structure_hp(kind, &p);
        // Almanac Blessings — structure max-HP family (08 §2, cap +6.0%):
        // strain_01 (Ironbark Oak) +3% on all your structures, strain_04
        // (Bramble-Thorn) +4% on Poison Thorn Walls. Clamped once here.
        let almanac_struct_hp = {
            let ab = almanac_buffs::compute_almanac_bonuses(p.almanac_mask);
            let mut bonus = ab.strain01_struct_hp_mult;
            if kind == EntityKind::PoisonThornWall {
                bonus += ab.strain04_thorn_wall_hp_mult;
            }
            bonus.min(almanac_buffs::caps::STRUCT_HP)
        };
        let hp = ((hp as f32) * (1.0 + almanac_struct_hp)).round() as u16;
        let (x, y) = grid::tile_center(tx, ty);
        let id = self.alloc_entity(
            kind,
            x,
            y,
            hp,
            EntityBody::Structure {
                owner: player_id,
                slot,
                action_timer: 0.0,
                spawned_officers: 0,
                overclock_secs: 0.0,
            },
        );
        self.displace_overlapping_bodies(x, y, TILE_SIZE * 0.5, id);
        if let Some(p) = self.player_mut(player_id) {
            economy::spend(p, wood, biomass);
        }
        self.set_hotbar_cooldown(entity_id, slot);
        self.metrics.structures_built += 1;
        self.grant_xp_to(player_id, XP_BUILD);
        Ok(id)
    }

    /// Pushes any movable bodies (`Sprout`, `PoliceOfficer`, Lumberjack) that
    /// overlap a newly placed blocking entity at `(cx, cy)` just outside its
    /// collision radius so players never get wedged inside their own builds.
    fn displace_overlapping_bodies(
        &mut self,
        cx: f32,
        cy: f32,
        blocker_radius: f32,
        new_blocker_id: EntityId,
    ) {
        let candidates: Vec<(EntityId, f32, f32, f32, (u16, u16))> = self
            .grid
            .query_radius(cx, cy, TILE_SIZE * 1.5)
            .into_iter()
            .filter_map(|id| {
                if id == new_blocker_id {
                    return None;
                }
                let e = self.entity(id)?;
                let movable = matches!(
                    e.kind,
                    EntityKind::Sprout | EntityKind::PoliceOfficer
                ) || e.kind.is_lumberjack_faction();
                if !movable {
                    return None;
                }
                Some((id, e.x, e.y, e.radius(), e.tile()))
            })
            .collect();

        if candidates.is_empty() {
            return;
        }

        let nearby_blockers: Vec<(f32, f32, f32, EntityId)> = self
            .grid
            .query_radius(cx, cy, TILE_SIZE * 2.5)
            .into_iter()
            .filter_map(|bid| self.entity(bid))
            .filter(|b| b.blocks_tiles())
            .map(|b| (b.x, b.y, b.radius(), b.id))
            .collect();

        let is_clear = |px: f32, py: f32, r: f32| -> bool {
            !nearby_blockers.iter().any(|&(bx, by, br, _)| {
                let min_d = r + br;
                let dx = px - bx;
                let dy = py - by;
                dx * dx + dy * dy < min_d * min_d
            })
        };

        const DIRS: [(f32, f32); 8] = [
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (0.707_106_77, 0.707_106_77),
            (-0.707_106_77, 0.707_106_77),
            (0.707_106_77, -0.707_106_77),
            (-0.707_106_77, -0.707_106_77),
        ];

        for (id, ex, ey, r, old_tile) in candidates {
            let min_dist = r + blocker_radius + 0.5;
            let dx = ex - cx;
            let dy = ey - cy;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= min_dist * min_dist {
                continue;
            }
            let (ux, uy) = if dist_sq > 1e-4 {
                let d = dist_sq.sqrt();
                (dx / d, dy / d)
            } else {
                (1.0, 0.0)
            };
            let mut fx = (cx + ux * min_dist).clamp(r, WORLD_SIZE - r);
            let mut fy = (cy + uy * min_dist).clamp(r, WORLD_SIZE - r);
            if !is_clear(fx, fy, r) {
                for &(ax, ay) in &DIRS {
                    let tx = (cx + ax * min_dist).clamp(r, WORLD_SIZE - r);
                    let ty = (cy + ay * min_dist).clamp(r, WORLD_SIZE - r);
                    if is_clear(tx, ty, r) {
                        fx = tx;
                        fy = ty;
                        break;
                    }
                }
            }
            if let Some(e) = self.entity_mut(id) {
                e.x = fx;
                e.y = fy;
                let new_tile = e.tile();
                if old_tile != new_tile {
                    self.grid.remove(old_tile.0, old_tile.1, id);
                    self.grid.insert(new_tile.0, new_tile.1, id);
                }
            }
        }
    }

    fn set_hotbar_cooldown(&mut self, entity_id: EntityId, slot: HotbarSlot) {
        if let Some(e) = self.entity_mut(entity_id) {
            if let EntityBody::Sprout {
                hotbar_cooldowns, ..
            } = &mut e.body
            {
                hotbar_cooldowns[slot.index() as usize] = slot.cooldown_secs();
            }
        }
    }

    /// Spawns a Lumberjack-faction entity and registers it with the wave
    /// director (boss spawns raise a `BossAlert`).
    pub fn spawn_lumberjack(&mut self, kind: EntityKind, x: f32, y: f32) -> EntityId {
        let hp = lumberjack_hp(kind);
        let body = EntityBody::Lumberjack {
            kind,
            path: Vec::new(),
            path_index: 0,
            last_repath_tick: 0,
            attack_cooldown: 0.5,
            boss_summoned: false,
            charge_target: None,
            ranged_cooldown: 2.0,
            slam_windup: 0.0,
            saw_barrage_cd: 0.0,
        };
        let id = self.alloc_entity(kind, x, y, hp, body);
        // Shield Harvesters spawn with their namesake energy shield.
        if kind == EntityKind::ShieldHarvester {
            if let Some(e) = self.entity_mut(id) {
                e.shield = SHIELD_HARVESTER_SHIELD;
            }
        }
        self.director.observe_count(kind, 1);
        if kind.is_boss() {
            self.pending_events.push(GameEventDto::BossAlert { kind, x, y });
        }
        id
    }

    /// Applies a validated class evolution (player + entity stats).
    pub fn evolve_player(&mut self, player_id: PlayerId, target: SproutClass) {
        let (hp, _) = target.base_stats();
        if let Some(p) = self.players.get_mut(&player_id) {
            p.sprout_class = target;
            p.pending_evolution = None;
            // Re-arm the next evolution gate immediately if the player already
            // crossed it while deferring their previous evolution choice.
            if let Some(&next_gate) =
                green_tech_protocol::EVOLUTION_LEVELS.get(target.tier() as usize)
            {
                if p.level >= next_gate {
                    p.pending_evolution = Some(next_gate);
                }
            }
        }
        let new_level = self.players.get(&player_id).map(|p| p.level).unwrap_or(1);
        if let Some(eid) = self.players.get(&player_id).and_then(|p| p.entity_id) {
            if let Some(e) = self.entity_mut(eid) {
                if let EntityBody::Sprout {
                    sprout_class, level, ..
                } = &mut e.body
                {
                    *sprout_class = target;
                    *level = new_level;
                }
                // Class base HP plus the accumulated per-level bonus
                // (+8 max HP per level above 1) so evolving never erases
                // level-up growth; the evolved form spawns fully healed.
                let level_bonus =
                    (new_level.saturating_sub(1) as u16) * crate::config::LEVEL_UP_MAX_HP;
                e.max_hp = hp.saturating_add(level_bonus);
                e.hp = e.max_hp;
            }
        }
        self.metrics.evolutions_picked += 1;
    }

    // -- Server-facing account bridge --------------------------------------

    /// Fires a World-NPC projectile (the Awakened Watchman's sawblades;
    /// owner `u64::MAX` = no player, hostile to players, `07` §2.4).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fire_npc_projectile(
        &mut self,
        kind: green_tech_protocol::ProjectileKind,
        x: f32,
        y: f32,
        dir: (f32, f32),
        speed: f32,
        damage: u16,
        life_secs: f32,
    ) {
        let (dir_x, dir_y) = dir;
        let mut p = combat::spawn_projectile(
            u64::MAX,
            kind,
            x,
            y,
            dir_x,
            dir_y,
            speed,
            damage,
            life_secs,
        );
        p.id = self.next_projectile_id;
        self.next_projectile_id += 1;
        p.hostile = true;
        self.projectiles.push(p);
        self.metrics.projectiles_fired += 1;
    }

    /// Removes a player's owned entities: `Structure` and `PoliceOfficer`
    /// entities are deleted, `Tree` ownership reverts to wild (`None`) so
    /// departed players leave no orphan-turret or credit-paying trees behind.
    fn cleanup_player_entities(&mut self, player_id: PlayerId) {
        let doomed: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| {
                matches!(&e.body, EntityBody::Structure { owner, .. } if *owner == player_id)
                    || matches!(&e.body, EntityBody::PoliceOfficer { owner, .. } if *owner == player_id)
            })
            .map(|e| e.id)
            .collect();
        for id in doomed {
            self.remove_entity(id);
        }
        let trees: Vec<EntityId> = self
            .entities_iter()
            .filter(|e| {
                matches!(&e.body, EntityBody::Tree { owner: Some(o), .. } if *o == player_id)
            })
            .map(|e| e.id)
            .collect();
        for id in trees {
            if let Some(e) = self.entity_mut(id) {
                if let EntityBody::Tree { owner, .. } = &mut e.body {
                    *owner = None;
                }
            }
        }
    }

    /// Adds a human player, evicting one bot to keep the lobby at 24.
    pub fn add_human_player(
        &mut self,
        display_name: String,
        initial_credits: u32,
        unlocked_pips: UnlockedPipsDto,
        cosmetics: EquippedCosmeticsDto,
        supporter_badge: bool,
    ) -> (PlayerId, EntityId) {
        if let Some((&bot_id, _)) = self.bots.iter().next() {
            if let Some(eid) = self.players.get(&bot_id).and_then(|p| p.entity_id) {
                self.remove_entity(eid);
            }
            self.cleanup_player_entities(bot_id);
            self.players.remove(&bot_id);
            self.bots.remove(&bot_id);
            self.respawn_timers.remove(&bot_id);
            self.last_death_pos.remove(&bot_id);
        }
        let pid = self.fresh_player(
            display_name,
            false,
            None,
            initial_credits as f32,
            HUMAN_START_WOOD,
            HUMAN_START_BIOMASS,
            unlocked_pips,
            cosmetics,
            supporter_badge,
        );
        let eid = self
            .spawn_sprout(pid)
            .expect("free tile for human spawn");
        // Spawn protection: 150 HP spawn shield so nearby bots/turrets cannot
        // spawn-kill a newly joined player before they take their first step.
        if let Some(e) = self.entity_mut(eid) {
            e.shield = 150;
        }
        // Human starter content: scatter nearby wild trees, overgrowth, and
        // a couple of Regular Lumberjacks so the screen is immediately alive.
        let (px, py) = self
            .entity(eid)
            .map(|e| (e.x, e.y))
            .expect("human sprout entity");
        let (ctx, cty) = grid::tile_of(px, py);
        // Human starter grove: 3 owned Mature trees within 2..4 tiles (no
        // unsolicited endgame Shrine — Golden Eco-Shrine is a Slot-1 upgrade
        // the player must earn, DESIGN.md §3.1).
        for _ in 0..3 {
            let ox = self.rng.next_range(2, 4) as i32
                * (if self.rng.next_u64().is_multiple_of(2) { 1 } else { -1 });
            let oy = self.rng.next_range(2, 4) as i32
                * (if self.rng.next_u64().is_multiple_of(2) { 1 } else { -1 });
            let tx = (ctx as i32 + ox).clamp(0, GRID_WIDTH as i32 - 1) as u16;
            let ty = (cty as i32 + oy).clamp(0, GRID_HEIGHT as i32 - 1) as u16;
            if let Some((tx, ty)) = self.find_free_tile_near(tx, ty, 4) {
                let (x, y) = grid::tile_center(tx, ty);
                self.alloc_entity(
                    EntityKind::Tree,
                    x,
                    y,
                    TreeStage::Mature.hp(),
                    EntityBody::Tree {
                        owner: Some(pid),
                        stage: TreeStage::Mature,
                        age: TREE_MATURE_AGE_SECS + 5.0,
                        growth_total: 0.0,
                        regrow_in: None,
                        blessed: false,
                        strain: None,
                    },
                );
            }
        }
        // Wild starter forest: 4 unowned Young/Mature trees within 2..6 tiles.
        for _ in 0..4 {
            let (min_d, max_d) = (2, 6);
            let ox = self.rng.next_range(min_d, max_d) as i32 * (if self.rng.next_u64().is_multiple_of(2) { 1 } else { -1 });
            let oy = self.rng.next_range(min_d, max_d) as i32 * (if self.rng.next_u64().is_multiple_of(2) { 1 } else { -1 });
            let tx = (ctx as i32 + ox).clamp(0, GRID_WIDTH as i32 - 1) as u16;
            let ty = (cty as i32 + oy).clamp(0, GRID_HEIGHT as i32 - 1) as u16;
            let mature = self.rng.next_f32() < 0.6;
            let stage = if mature {
                TreeStage::Mature
            } else {
                TreeStage::Young
            };
            let age = if mature {
                TREE_MATURE_AGE_SECS + 5.0
            } else {
                6.0
            };
            if let Some((tx, ty)) = self.find_free_tile_near(tx, ty, 4) {
                let (x, y) = grid::tile_center(tx, ty);
                self.alloc_entity(
                    EntityKind::Tree,
                    x,
                    y,
                    stage.hp(),
                    EntityBody::Tree {
                        owner: None,
                        stage,
                        age,
                        growth_total: 0.0,
                        regrow_in: None,
                        blessed: false,
                        strain: None,
                    },
                );
            }
        }
        for _ in 0..3 {
            let ox = self.rng.next_range(3, 8) as i32 * (if self.rng.next_u64().is_multiple_of(2) { 1 } else { -1 });
            let oy = self.rng.next_range(3, 8) as i32 * (if self.rng.next_u64().is_multiple_of(2) { 1 } else { -1 });
            let tx = (ctx as i32 + ox).clamp(0, GRID_WIDTH as i32 - 1) as u16;
            let ty = (cty as i32 + oy).clamp(0, GRID_HEIGHT as i32 - 1) as u16;
            if let Some((tx, ty)) = self.find_free_tile_near(tx, ty, 4) {
                let (x, y) = grid::tile_center(tx, ty);
                self.alloc_entity(
                    EntityKind::OvergrowthPatch,
                    x,
                    y,
                    30,
                    EntityBody::OvergrowthPatch {},
                );
            }
        }
        // Exactly one Regular Lumberjack 10..14 tiles out (wave pacing is
        // owned by the WaveDirector, not by spawn-time stacking).
        {
            let angle = self.rng.next_f32() * std::f32::consts::TAU;
            let (dx, dy) = angle.sin_cos();
            let r = (self.rng.next_range(10, 14) as f32) * TILE_SIZE;
            let (x, y) = grid::clamp_to_world(px + dx * r, py + dy * r, LUMBERJACK_RADIUS);
            self.spawn_lumberjack(EntityKind::RegularLumberjack, x, y);
        }
        (pid, eid)
    }

    /// Grants Firebird Frenzy (LORE.md §3.2) to `pid` for
    /// `FIREBIRD_DURATION_TICKS`: sets the Sprout's expiry tick and emits
    /// the banner + ember particle burst. Deterministic (no RNG).
    pub(crate) fn grant_firebird_frenzy(&mut self, pid: PlayerId, x: f32, y: f32) {
        // cryptid_01 (Zhar-Ptitsa, 08 §2.3): Frenzy duration +2 s
        // (300 → 360 ticks) — she remembers your warmth.
        let extra_ticks = self
            .players
            .get(&pid)
            .map(|p| {
                (almanac_buffs::compute_almanac_bonuses(p.almanac_mask)
                    .cryptid01_frenzy_extra_secs
                    * green_tech_protocol::TICK_RATE as f32) as u64
            })
            .unwrap_or(0);
        let until = self.tick + FIREBIRD_DURATION_TICKS + extra_ticks;
        let Some(eid) = self.players.get(&pid).and_then(|p| p.entity_id) else {
            return;
        };
        if let Some(e) = self.entity_mut(eid) {
            if let EntityBody::Sprout { firebird_until, .. } = &mut e.body {
                *firebird_until = Some(until);
            }
        }
        self.pending_events.push(GameEventDto::FloatingText {
            x,
            y: y - 16.0,
            text: "\u{1f525} FIREBIRD FRENZY! (+35% SPD / +50% DMG)".into(),
            color: "#ff7b25".into(),
        });
        self.pending_events.push(GameEventDto::ParticleBurst {
            x,
            y,
            particle: "pollen".into(),
            count: 16,
            color: "#ff7b25".into(),
        });
    }

    /// Removes a human player and refills the lobby with a bot.
    pub fn remove_human_player(&mut self, player_id: PlayerId) {
        if let Some(eid) = self.players.get(&player_id).and_then(|p| p.entity_id) {
            self.remove_entity(eid);
        }
        self.cleanup_player_entities(player_id);
        self.players.remove(&player_id);
        self.respawn_timers.remove(&player_id);
        self.last_death_pos.remove(&player_id);
        // Refill to LOBBY_SIZE with a fresh bot.
        let personality = ai_bots::roll_personality(&mut self.rng);
        let name = ai_bots::BOT_NAMES
            [(self.rng.next_u64() % ai_bots::BOT_NAMES.len() as u64) as usize]
            .to_string();
        let pid = self.fresh_player(
            name,
            true,
            Some(personality),
            60.0,
            START_WOOD,
            START_BIOMASS,
            UnlockedPipsDto::default(),
            EquippedCosmeticsDto::default(),
            false,
        );
        self.bots.insert(pid, personality);
        self.spawn_sprout(pid);
    }

    pub fn update_player_cosmetics(&mut self, player_id: PlayerId, cosmetics: EquippedCosmeticsDto) {
        if let Some(p) = self.players.get_mut(&player_id) {
            p.cosmetics = cosmetics;
        }
    }

    pub fn sync_player_credits(&mut self, player_id: PlayerId, credits: u32) {
        if let Some(p) = self.players.get_mut(&player_id) {
            p.credits = credits as f32;
        }
    }

    /// Loads the account's earned secret-trophy mask for the Talisman
    /// Echo (`06` §2.3; called by the server right after
    /// `add_human_player`). Bits map to `QuestShrineKind::ALL` index order.
    pub fn set_player_earned_talismans(&mut self, player_id: PlayerId, mask: u8) {
        if let Some(p) = self.players.get_mut(&player_id) {
            p.earned_talismans = mask;
            p.echo_ready = mask as u16;
        }
    }

    /// Loads the account's 60-bit Almanac Blessings mask (`08` §1.2;
    /// called by the server right after `add_human_player`, the same
    /// ordering guarantee as `update_player_cosmetics` — a join-time
    /// initial condition, not a mid-match mutation, A4). Bits 60..63 are
    /// stripped (reserved zero, A5). The per-match discovery guards for
    /// the categories that have them are seeded from the mask
    /// (`cryptid_seen` bits 26..37, `fever_seen` 38..43, `combo_seen`
    /// 50..59) so already-known entries do not re-emit
    /// `AlmanacDiscovery` for a returning veteran.
    pub fn set_player_almanac_mask(&mut self, player_id: PlayerId, mask: u64) {
        let mask = almanac_buffs::clean_mask(mask);
        if let Some(p) = self.players.get_mut(&player_id) {
            p.almanac_mask = mask;
            p.cryptid_seen = (mask >> 26 & 0xFFF) as u16;
            p.fever_seen = (mask >> 38 & 0x3F) as u8;
            p.combo_seen = (mask >> 50 & 0x3FF) as u16;
        }
    }

    // -- Living-world public API (server-facing; 05 §3.3 input handling) --

    /// `ClientMsg::DropRelic`: instantly drops the active *non-cursed*
    /// relic at the player's feet (`03` §1.0). Cursed relics reject with a
    /// Notice (see [`World::begin_break_bargain`]). Idempotent + rate-safe.
    pub fn drop_relic(&mut self, player_id: PlayerId) -> Option<green_tech_protocol::RelicId> {
        let eid = self.players.get(&player_id)?.entity_id?;
        let (x, y, dropped) = {
            let e = self.entity_mut(eid)?;
            let EntityBody::Sprout { relic_frame, .. } = &mut e.body else {
                return None;
            };
            let dropped = relic_frame.drop();
            (e.x, e.y, dropped)
        };
        if let Some(relic) = dropped {
            self.relic_drops.drop(relic, x, y, self.tick);
            self.pending_events.push(GameEventDto::RelicDropped {
                player_id,
                relic,
                x,
                y,
            });
            // Loop 7 (`09` Part III relic_12): a drop within 8 tiles of
            // the Whirlpool sinks into the pool instead of landing.
            self.relic_quests_on_relic_dropped(x, y, relic);
            // Loop 8 (`09` Part III relic_15): a drop within 4 tiles of
            // the Rusalka returns the silk thread (the pull stills).
            self.relic_quests_on_silk_thread_returned(player_id, x, y);
            // Loop 7 (`09` Part III relic_12 climax): a voluntary drop
            // after standing still on the reflection 10 beats awakens
            // the Mirror.
            self.relic_quests_on_voluntary_drop(player_id, Some(relic));
            // Loop 8 (`09` Part III relic_13): a drop onto the armed
            // Far Bank mortar resolves the 5th rung (cursed relics
            // blast the feeder).
            self.relic_quests_on_relic_dropped_loop8(player_id, relic, x, y);
            Some(relic)
        } else if let Some(e) = self.entity(eid) {
            if let EntityBody::Sprout { relic_frame, .. } = &e.body {
                if relic_frame.cursed() {
                    self.pending_events.push(GameEventDto::FloatingText {
                        x: e.x,
                        y: e.y - 24.0,
                        text: "The bargain holds. Hold Q to break it.".into(),
                        color: "#ff6b6b".into(),
                    });
                }
            }
            None
        } else {
            None
        }
    }

    /// `ClientMsg::BreakBargain`: begins the 2 s rooted, interruptible
    /// channel on a cursed relic (`03` §1.0). Server-authoritative rooting.
    pub fn begin_break_bargain(&mut self, player_id: PlayerId) -> bool {
        let eid = match self.players.get(&player_id).and_then(|p| p.entity_id) {
            Some(e) => e,
            None => return false,
        };
        let frame_cursed = matches!(
            self.entity(eid).map(|e| &e.body),
            Some(EntityBody::Sprout { relic_frame, .. }) if relic_frame.cursed()
        );
        if !frame_cursed {
            return false;
        }
        let frame_copy = match self.entity(eid).map(|e| &e.body) {
            Some(EntityBody::Sprout { relic_frame, .. }) => *relic_frame,
            _ => relics::RelicFrame::default(),
        };
        let ok = self
            .relic_drops
            .begin_break_bargain(player_id, self.tick, &frame_copy);
        if ok {
            // Root the channeler for the full 2 s.
            if let Some(e) = self.entity_mut(eid) {
                e.statuses.rooted = BREAK_BARGAIN_SECS;
            }
        }
        ok
    }

    /// `ClientMsg::AcceptHybridEvo { accept }`: responds to a pending
    /// secret hybrid offer (`03` §4.2 rule 1). Accepting transforms,
    /// consuming the trigger relic where required and locking the evolution
    /// slot (one transformation per player per match); declining is final
    /// for the match.
    pub fn accept_hybrid_evo(&mut self, player_id: PlayerId, accept: bool) -> bool {
        use green_tech_protocol::HybridKind;
        let eid = match self.players.get(&player_id).and_then(|p| p.entity_id) {
            Some(e) => e,
            None => return false,
        };
        let offer = {
            let Some(e) = self.entity(eid) else {
                return false;
            };
            let EntityBody::Sprout {
                hybrid,
                hybrid_offer_until,
                relic_frame,
                ..
            } = &e.body else {
                return false;
            };
            match (hybrid_offer_until, hybrid) {
                (Some(until), None) if self.tick < *until => {
                    // The offer is live; declining is final for the match.
                    Some(*relic_frame)
                }
                _ => None,
            }
        };
        let Some(frame) = offer else {
            return false;
        };
        // Determine the kind from the offer we recorded at grant time.
        let kind: HybridKind = match self
            .pending_hybrid_offers
            .iter()
            .find(|(pid, _)| *pid == player_id)
        {
            Some((_, k)) => *k,
            None => return false,
        };
        // Clear the offer either way (declining is final for the match).
        if let Some(e) = self.entity_mut(eid) {
            if let EntityBody::Sprout {
                hybrid,
                hybrid_offer_until,
                relic_frame,
                ..
            } = &mut e.body
            {
                *hybrid_offer_until = None;
                if !accept {
                    // Refusal is final for the match (03 §4.2 rule 1).
                    self.refused_hybrid.insert(player_id);
                } else {
                    *hybrid = Some(kind);
                    // Consume the trigger relic where required (03 §4.2).
                    let needs_relic = matches!(
                        kind,
                        HybridKind::VodyanoyConductor
                            | HybridKind::IronSapling
                            | HybridKind::ZharPtitsaHerald
                            | HybridKind::YagaApprentice
                    );
                    if needs_relic {
                        *relic_frame = relics::RelicFrame {
                            relic: None,
                            charm: frame.charm,
                            charges: 0,
                            cryptid_rewards_claimed: frame.cryptid_rewards_claimed,
                        };
                    }
                }
            }
        }
        self.pending_hybrid_offers.retain(|(pid, _)| *pid != player_id);
        if accept {
            // Almanac discovery (`06` §6.1): every accepted transformation
            // emits `hybrid_0N` — one transformation per player per match,
            // so the dedupe is inherent.
            if !self.players.get(&player_id).map(|p| p.is_bot).unwrap_or(true) {
                // Mid-match Almanac Blessing unlock (08 §1.2): the bit ORs
                // on the same tick as the event.
                let entry_id = kind.entry_id().to_string();
                if let Some(p) = self.players.get_mut(&player_id) {
                    if let Some(bit) = almanac_buffs::entry_bit(&entry_id) {
                        p.almanac_mask |= 1u64 << bit;
                    }
                }
                self.pending_events.push(GameEventDto::AlmanacDiscovery {
                    player_id,
                    entry_id,
                });
            }
            // Broadcast rule (03 §4.2 rule 4): public only when bounty-
            // visible (Hunted+) or SSS-active; else private.
            let public = self
                .players
                .get(&player_id)
                .map(|p| p.heat.tier() >= 2 || p.heat.sss_active())
                .unwrap_or(false);
            self.pending_events.push(GameEventDto::HybridTransformed {
                player_id,
                kind,
                public,
            });
        }
        true
    }

    // -- Determinism --------------------------------------------------------

    /// FNV-1a hash over the full ordered world state (players, entities,
    /// projectiles, climate, director, timers). Two worlds evolving from the
    /// same seed with the same input stream produce identical hashes.
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv1a::new();
        h.write_u64(self.tick);
        h.write_u64(self.seed);
        self.climate.state_hash(&mut h);
        let m = &self.metrics;
        for v in [
            m.trees_planted,
            m.trees_harvested,
            m.trees_chopped_by_lumberjacks,
            m.structures_built,
            m.lumberjacks_killed,
            m.sprout_kills,
            m.level_ups,
            m.tech_pips_bought,
            m.evolutions_picked,
            m.projectiles_fired,
            m.boss_kills,
            m.era_resets,
        ] {
            h.write_u32(v);
        }
        for (pid, p) in &self.players {
            h.write_u64(*pid);
            h.write_u64(p.entity_id.unwrap_or(0));
            h.write_u16(p.wood);
            h.write_u16(p.biomass);
            h.write_f32(p.credits);
            h.write_f32(p.energy);
            h.write_u32(p.xp);
            h.write_u64(p.level as u64);
            h.write_u64(p.sprout_class as u64);
            h.write_u16(p.unlocked_pips.grove as u16);
            h.write_u16(p.unlocked_pips.law as u16);
            h.write_u16(p.unlocked_pips.tech as u16);
            h.write_u32(p.kills);
            h.write_u32(p.deaths);
            h.write_bool(p.pending_evolution.is_some());
            h.write_u32(p.input_seq);
            p.combo.state_hash(&mut h);
            h.write_f32(p.heat.heat);
            h.write_u8(p.heat.sss_broadcasts);
            h.write_u8(p.heat.telemetry.peak_rank);
            h.write_u8(p.heat.telemetry.longest_chain);
            h.write_u8(p.heat.telemetry.sss_count);
            h.write_u8(p.heat.telemetry.relics_stolen);
            h.write_u8(p.heat.telemetry.bosses_redirected);
            h.write_bool(p.heat.underdog);
            h.write_u64(p.heat.underdog_until_tick);
            h.write_u64(p.needle.cooldown_until);
            h.write_u8(p.needle.cracks);
            // Quest layer (`06` §4.1): all per-player quest state is hashed
            // (blessings, echo readiness, biome cache, discovery masks,
            // silent-grove idle counter, earned talismans).
            h.write_u16(p.blessings);
            h.write_u16(p.echo_ready);
            h.write_u8(p.current_biome);
            h.write_u16(p.cryptid_seen);
            h.write_u16(p.combo_seen);
            h.write_u8(p.fever_seen);
            h.write_u8(p.biomes_visited);
            h.write_u16(p.silent_grove_ticks);
            h.write_u8(p.earned_talismans);
            // 60-bit Almanac Blessings mask (`08` §1.3): hashed beside the
            // seen-mask family — the mask is part of the input state.
            h.write_u64(p.almanac_mask);
            // World-NPC layer (`07`): shrine discovery mask, resonance
            // edge flag, and the Pilgrim's Tithe boon expiry.
            h.write_u8(p.discovered_shrines);
            h.write_bool(p.resonance_announced);
            h.write_bool(p.pilgrim_boon_until.is_some());
            if let Some(u) = p.pilgrim_boon_until {
                h.write_u64(u);
            }
            // Loop 1 rite records (`09` §1.4): per-player rite stage state.
            h.write_u64(p.rite_records.len() as u64);
            for r in &p.rite_records {
                r.state_hash(&mut h);
            }
            // Loop 4 claim masks (`09` Part II): tier-2 bowl and capstone
            // signpost payouts.
            h.write_u8(p.tier2_bowls_claimed);
            h.write_u8(p.capstone_claimed);
        }
        for e in self.entities_iter() {
            h.write_u64(e.id);
            h.write_u64(crate::entities::kind_hash(e.kind));
            h.write_f32(e.x);
            h.write_f32(e.y);
            h.write_u16(e.hp);
            h.write_u16(e.max_hp);
            h.write_u16(e.shield);
            h.write_f32(e.angle);
            h.write_u64(e.last_hit_by.unwrap_or(0));
            h.write_f32(e.statuses.stunned);
            h.write_f32(e.statuses.rooted);
            h.write_f32(e.statuses.slowed);
            h.write_f32(e.statuses.slow_factor);
            h.write_f32(e.statuses.poisoned);
            h.write_u64(e.statuses.poison_dps as u64);
            h.write_f32(e.statuses.dashing);
            h.write_f32(e.statuses.invisible);
            h.write_f32(e.statuses.wet);
            h.write_f32(e.statuses.overcharged);
            match &e.body {
                EntityBody::Sprout {
                    owner,
                    is_bot,
                    sprout_class,
                    level,
                    melee_cooldown,
                    ability_cooldown,
                    knockback,
                    hotbar_cooldowns,
                    firebird_until,
                    momentum,
                    relic_frame,
                    hybrid,
                    hybrid_offer_until,
                    hybrid_counters,
                    bloom_charge_at,
                    parry_until,
                    parry_lockout_until,
                    secondary_cooldown,
                    overdrive_secs,
                    spawn_grace_ticks,
                    ..
                } => {
                    h.write_u64(0);
                    h.write_u64(*owner);
                    h.write_bool(*is_bot);
                    h.write_u64(*sprout_class as u64);
                    h.write_u64(*level as u64);
                    h.write_f32(*melee_cooldown);
                    h.write_f32(*ability_cooldown);
                    match knockback {
                        Some(kb) => {
                            h.write_bool(true);
                            h.write_f32(kb.vx);
                            h.write_f32(kb.vy);
                            h.write_u64(kb.ticks_remaining as u64);
                        }
                        None => h.write_bool(false),
                    }
                    for cd in hotbar_cooldowns {
                        h.write_f32(*cd);
                    }
                    match firebird_until {
                        Some(u) => {
                            h.write_bool(true);
                            h.write_u64(*u);
                        }
                        None => h.write_bool(false),
                    }
                    // Momentum channel (02 §1.2): full authoritative state.
                    h.write_f32(momentum.vx);
                    h.write_f32(momentum.vy);
                    h.write_u32(momentum.surf_tail_ticks);
                    h.write_u32(momentum.thorn_tail_ticks);
                    h.write_u32(momentum.skip_lockout_ticks);
                    h.write_u8(momentum.flow_grants);
                    h.write_bool(momentum.flow);
                    // Relic frame (03 §1): relic + charm + charges + claims.
                    relic_frame.state_hash(&mut h);
                    match hybrid {
                        Some(hy) => {
                            h.write_bool(true);
                            h.write_u64(*hy as u64);
                        }
                        None => h.write_bool(false),
                    }
                    h.write_bool(hybrid_offer_until.is_some());
                    if let Some(u) = hybrid_offer_until {
                        h.write_u64(*u);
                    }
                    h.write_u64(hybrid_counters.boss_kill_credit as u64);
                    h.write_u64(hybrid_counters.parry_streak as u64);
                    h.write_u64(hybrid_counters.strain_count as u64);
                    h.write_u64(hybrid_counters.poison_chain_progress as u64);
                    h.write_bool(bloom_charge_at.is_some());
                    if let Some(u) = bloom_charge_at {
                        h.write_u64(*u);
                    }
                    h.write_bool(parry_until.is_some());
                    if let Some(u) = parry_until {
                        h.write_u64(*u);
                    }
                    h.write_bool(parry_lockout_until.is_some());
                    if let Some(u) = parry_lockout_until {
                        h.write_u64(*u);
                    }
                    // Secondary power + Overdrive (new evolution loop).
                    h.write_f32(*secondary_cooldown);
                    h.write_f32(*overdrive_secs);
                    // Spawn Grace (`07` §5.5).
                    h.write_u16(*spawn_grace_ticks);
                }
                EntityBody::Tree {
                    owner,
                    stage,
                    age,
                    growth_total,
                    regrow_in,
                    blessed,
                    strain,
                } => {
                    h.write_u64(1);
                    h.write_bool(owner.is_some());
                    h.write_u64(*stage as u64);
                    h.write_f32(*age);
                    h.write_f32(*growth_total);
                    match regrow_in {
                        Some(t) => {
                            h.write_bool(true);
                            h.write_f32(*t);
                        }
                        None => h.write_bool(false),
                    }
                    h.write_bool(*blessed);
                    h.write_bool(strain.is_some());
                    if let Some(s) = strain {
                        h.write_u64(*s as u64);
                    }
                }
                EntityBody::Structure {
                    owner,
                    slot,
                    action_timer,
                    spawned_officers,
                    overclock_secs,
                } => {
                    h.write_u64(2);
                    h.write_u64(*owner);
                    h.write_u64(*slot as u64);
                    h.write_f32(*action_timer);
                    h.write_u64(*spawned_officers as u64);
                    h.write_f32(*overclock_secs);
                }
                EntityBody::PoliceOfficer {
                    owner,
                    station_id,
                    fire_cooldown,
                    ..
                } => {
                    h.write_u64(3);
                    h.write_u64(*owner);
                    h.write_u64(*station_id);
                    h.write_f32(*fire_cooldown);
                }
                EntityBody::Lumberjack {
                    kind,
                    path,
                    path_index,
                    last_repath_tick,
                    attack_cooldown,
                    boss_summoned,
                    ranged_cooldown,
                    slam_windup,
                    saw_barrage_cd,
                    ..
                } => {
                    h.write_u64(4);
                    h.write_u64(crate::entities::kind_hash(*kind));
                    h.write_u64(path.len() as u64);
                    h.write_u64(*path_index as u64);
                    h.write_u64(*last_repath_tick);
                    h.write_f32(*attack_cooldown);
                    h.write_bool(*boss_summoned);
                    h.write_f32(*ranged_cooldown);
                    h.write_f32(*slam_windup);
                    h.write_f32(*saw_barrage_cd);
                }
                EntityBody::Rock {} => h.write_u64(5),
                EntityBody::OvergrowthPatch {} => h.write_u64(6),
                EntityBody::Cryptid { kind } => {
                    h.write_u64(7);
                    h.write_u64(*kind as u64);
                }
                EntityBody::PowerCore { kind, ttl } => {
                    h.write_u64(8);
                    h.write_u64(*kind as u64);
                    h.write_f32(*ttl);
                }
                EntityBody::QuestShrine { kind } => {
                    h.write_u64(9);
                    h.write_u64(*kind as u64);
                }
                EntityBody::WorldNpc { kind } => {
                    h.write_u64(10);
                    h.write_u64(*kind as u64);
                }
                EntityBody::AmbientNpc { kind } => {
                    h.write_u64(11);
                    h.write_u64(*kind as u64);
                }
                EntityBody::OfferingBowl { town } => {
                    h.write_u64(12);
                    h.write_u64(*town as u64);
                }
                EntityBody::WhisperingSignpost { town } => {
                    h.write_u64(13);
                    h.write_u64(*town as u64);
                }
            }
            // Boss phase machine (04 Part 2): phase + channel + stagger.
            h.write_bool(e.boss_phase.is_some());
            if let Some(bp) = &e.boss_phase {
                h.write_u64(bp.phase as u64);
                h.write_f32(bp.channel);
                h.write_u32(bp.staggered_ticks);
                h.write_u8(bp.parries_landed);
                h.write_bool(bp.axe_shattered_until.is_some());
                if let Some(u) = bp.axe_shattered_until {
                    h.write_u64(u);
                }
            }
        }
        for p in &self.projectiles {
            h.write_u64(p.id);
            h.write_u64(p.owner);
            h.write_u64(p.kind as u64);
            h.write_f32(p.x);
            h.write_f32(p.y);
            h.write_f32(p.vx);
            h.write_f32(p.vy);
            h.write_u16(p.damage);
            h.write_f32(p.life);
            h.write_f32(p.radius);
            h.write_bool(p.slow.is_some());
            if let Some((f, d)) = p.slow {
                h.write_f32(f);
                h.write_f32(d);
            }
            h.write_bool(p.aoe_radius.is_some());
            if let Some(r) = p.aoe_radius {
                h.write_f32(r);
            }
            h.write_bool(p.hostile);
            h.write_bool(p.sprout_sapling);
        }
        for (&pid, &t) in &self.respawn_timers {
            h.write_u64(pid);
            h.write_f32(t);
        }
        for &(placer, target, amount) in &self.bounties {
            h.write_u64(placer);
            h.write_u64(target);
            h.write_u32(amount);
        }
        for i in 0..5 {
            h.write_u32(self.director.counts[i]);
        }
        h.write_f32(self.director.time_secs);
        // New deterministic subsystem state (C6): chain ledger, relic drops,
        // cryptid director, vine snares, fever pockets, justice shares,
        // bark limiter.
        self.chain_ledger.state_hash(&mut h);
        self.relic_drops.state_hash(&mut h);
        self.cryptid_director.state_hash(&mut h);
        // The quest shrine director (`06` §4.1) — full per-player state.
        self.quests.state_hash(&mut h);
        // The World NPC director (`07` §1.2 item 1) — full state.
        self.world_npcs.state_hash(&mut h);
        h.write_u64(self.vine_snares.len() as u64);
        for s in &self.vine_snares {
            h.write_u64(s.owner);
            h.write_u16(s.tx);
            h.write_u16(s.ty);
            h.write_u64(s.armed_at);
            h.write_u64(s.despawn_at);
            h.write_bool(s.snap_until.is_some());
            if let Some(u) = s.snap_until {
                h.write_u64(u);
            }
            h.write_bool(s.snap_victim.is_some());
            if let Some(v) = s.snap_victim {
                h.write_u64(v);
            }
        }
        h.write_u64(self.fever_pockets.len() as u64);
        for p in &self.fever_pockets {
            h.write_f32(p.x);
            h.write_f32(p.y);
            h.write_f32(p.delta_per_sec);
        }
        h.write_u64(self.last_bark_tick);
        for (&pid, &share) in &self.justice_shares {
            h.write_u64(pid);
            h.write_f32(share);
        }
        // Fever micro-objectives + event-scoped buffs (04 §2.3).
        self.fever_objectives.state_hash(&mut h);
        h.write_u64(self.fever_buffs.len() as u64);
        for (&pid, b) in &self.fever_buffs {
            h.write_u64(pid);
            b.state_hash(&mut h);
        }
        h.write_u64(self.chord_notes.len() as u64);
        for &(pid, t) in &self.chord_notes {
            h.write_u64(pid);
            h.write_u64(t);
        }
        h.write_u64(self.ribbon_tangles.len() as u64);
        for (&pid, &until) in &self.ribbon_tangles {
            h.write_u64(pid);
            h.write_u64(until);
        }
        h.write_u64(self.tollgates.len() as u64);
        for &(pid, t, x, y) in &self.tollgates {
            h.write_u64(pid);
            h.write_u64(t);
            h.write_f32(x);
            h.write_f32(y);
        }
        h.write_u64(self.toll_rent_last.len() as u64);
        for (&pid, &t) in &self.toll_rent_last {
            h.write_u64(pid);
            h.write_u64(t);
        }
        h.write_bool(self.mega_relic_dropped);
        // Loop 1 world-memory primitives (`09` §1.4): coarse event memory
        // and per-thread resonance, hashed as part of the input state.
        self.world_memory.state_hash(&mut h);
        self.quest_echo.state_hash(&mut h);
        // The Town Director (`09` §1.3, Loop 2) — town/landmark placement
        // and per-town mood state.
        self.towns.state_hash(&mut h);
        // The Relic Quest Director (`09` Part III, Loop 5) — relic_01..04
        // quest state (scar center, burn scars, the golden egg, and the
        // per-human stage machines).
        self.relic_quests.state_hash(&mut h);
        // RNG stream position + id allocators: two worlds that diverged only
        // through RNG consumption or entity/projectile id allocation must
        // hash differently (covers late-tick divergence).
        h.write_u64(self.rng.state());
        h.write_u64(self.next_fresh_id);
        h.write_u64(self.next_projectile_id);
        h.hash
    }
}
