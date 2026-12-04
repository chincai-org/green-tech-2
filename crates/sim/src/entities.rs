//! Entity data model: Sprouts (players & bots), trees, structures, police
//! officers, the Lumberjack faction, rocks, and projectiles. One flat
//! `Vec<Entity>` slot-arena keyed by `EntityId` (deterministic ordering).

use green_tech_protocol::{
    BotPersonality, Direction, EntityId, EntityKind, HotbarSlot, HybridKind, PlayerId,
    ProjectileKind, SproutClass, TreeStage, TreeStrain, TILE_SIZE,
};
use crate::config::*;
use crate::{boss_theatre::BossPhase, chains::ComboChainState, chains::PlayerHeat,
    momentum::MomentumChannel, relics::NeedleState, relics::RelicFrame,
    world_memory::RiteRecord};

/// Status effect timers (seconds remaining); `0.0` = inactive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statuses {
    pub stunned: f32,
    pub rooted: f32,
    pub slowed: f32,
    pub slow_factor: f32,
    pub poisoned: f32,
    pub poison_dps: u16,
    pub dashing: f32,
    pub invisible: f32,
    /// Water-film (Weeping Willow aura / Acid Rain): seconds remaining;
    /// `0.0` = dry. Fulfills the C1 hop-3 wet primer (03 §2 table 10) and
    /// gates the almanac wet bonuses (relic_11 / relic_12).
    pub wet: f32,
    /// EMP overcharge (Bio-Engineer line): friendly turret fire-rate
    /// boost window in seconds (design: +50% fire rate).
    pub overcharged: f32,
}

impl Statuses {
    pub fn idle() -> Self {
        Statuses {
            stunned: 0.0,
            rooted: 0.0,
            slowed: 0.0,
            slow_factor: 0.0,
            poisoned: 0.0,
            poison_dps: 0,
            dashing: 0.0,
            invisible: 0.0,
            wet: 0.0,
            overcharged: 0.0,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.stunned = (self.stunned - dt).max(0.0);
        self.rooted = (self.rooted - dt).max(0.0);
        self.slowed = (self.slowed - dt).max(0.0);
        self.poisoned = (self.poisoned - dt).max(0.0);
        self.dashing = (self.dashing - dt).max(0.0);
        self.invisible = (self.invisible - dt).max(0.0);
        self.wet = (self.wet - dt).max(0.0);
        self.overcharged = (self.overcharged - dt).max(0.0);
    }
}

/// Per-player persistent state mirrored from/to the account layer.
#[derive(Debug, Clone)]
pub struct Player {
    pub player_id: PlayerId,
    pub display_name: String,
    pub entity_id: Option<EntityId>,
    pub wood: u16,
    pub biomass: u16,
    pub credits: f32,
    pub energy: f32,
    pub xp: u32,
    pub level: u8,
    pub sprout_class: SproutClass,
    pub unlocked_pips: UnlockedPips,
    pub cosmetics: EquippedCosmetics,
    pub supporter_badge: bool,
    pub is_bot: bool,
    pub personality: Option<BotPersonality>,
    pub kills: u32,
    pub deaths: u32,
    /// Consecutive kills without dying (reset on death). Milestones at
    /// 3/5/10/15/25 burst a golden floating text at the killer's position.
    pub kill_streak: u16,
    pub eco_score: u32,
    /// Lifetime in-match high-water marks: the max `xp` / `eco_score` the
    /// player reached before dying. Death resets `xp`/`eco_score`, so these
    /// peaks carry the run's best values to the account persistence layer.
    pub peak_xp: u32,
    pub peak_eco_score: u32,
    /// Pending evolution gate (level 5/10/15 awaiting a choice).
    pub pending_evolution: Option<u8>,
    /// Last movement input applied this tick (human input or bot steering).
    pub last_input: PlayerInputCmd,
    /// Credit purchases inside the match consume from this authoritative value.
    pub input_seq: u32,
    pub viewport: (f32, f32),
    /// Live style-verb chain state (`02` §4.1, Erratum #1).
    pub combo: ComboChainState,
    /// Bounty heat + telemetry accumulators (`02` §4.3, §4.5).
    pub heat: PlayerHeat,
    /// Koschei's Hollow Needle death-refusal state (`03` §1.2.1).
    pub needle: NeedleState,
    /// Active quest-blessing bitmask (`06` §2.1). Low 5 bits = full
    /// blessings; bits 5..9 = 50% Echo attunements (upgraded away by a
    /// full completion). Survives death (the shrine's gift, not the body).
    pub blessings: u16,
    /// Which shrines still offer a free Talisman Echo attunement this
    /// match (`06` §2.3; the earned-talisman mask loaded at Join).
    pub echo_ready: u16,
    /// Discovered quest shrine bitmask (bit i = `QuestShrineKind::ALL[i]`;
    /// `07` §3). Survives death; bots never discover (W5).
    pub discovered_shrines: u8,
    /// Grove Resonance 1 Hz edge-announced flag (`07` §4).
    pub resonance_announced: bool,
    /// 1 Hz-cached biome code (the `Biome` discriminant; `06` §4.3).
    pub current_biome: u8,
    /// Per-player cryptid first-contact seen bitmask (`06` §6.1).
    pub cryptid_seen: u16,
    /// Per-player named-combo seen bitmask (`06` §6.1).
    pub combo_seen: u16,
    /// Per-player climate-event fever seen bitmask (`06` §6.1).
    pub fever_seen: u8,
    /// Per-player visited-biome bitmask (`06` §6.1 combo_09).
    pub biomes_visited: u8,
    /// Continuous idle-ticks near a live GhostSapling (`06` §6.1 combo_10).
    pub silent_grove_ticks: u16,
    /// Earned secret trophy mask loaded at Join (`06` §2.3 Talisman Echo).
    pub earned_talismans: u8,
    /// Pilgrim's Tithe energy-regen boon expiry tick (`07` §1.3;
    /// +6.0 energy/s for 1800 ticks while `tick < until`).
    pub pilgrim_boon_until: Option<u64>,
    /// 60-bit Almanac Blessings mask (`08` §1.1): one bit per discovered
    /// entry (relic 0..15, strain 16..25, cryptid 26..37, fever 38..43,
    /// hybrid 44..49, combo 50..59; bits 60..63 reserved zero). Join-time
    /// initial condition + in-`step()` bit ORs at discovery sites; hashed
    /// beside the seen-mask family. Bots always 0 (A4).
    pub almanac_mask: u64,
    /// Continuous input-quiet seconds (combo_10 stillness Blessing reader,
    /// 08 §2.6). Derived from the input stream, not hashed (like the
    /// Blessing totals — derived state, 08 §1.3).
    pub idle_secs: f32,
    /// Per-player rite tracking (`09` §1.4 `RiteRecord`, Loop 1): the
    /// deterministic strain/hybrid/relic rite stage state. Default empty;
    /// bots never progress a rite (Q9-7). Hashed in `state_hash()`.
    pub rite_records: Vec<RiteRecord>,
    /// Loop 4 (`09` Part II): Tier-2 Offering Bowl payout mask (bit i =
    /// town i; +15 credits once per player per town while thread VI
    /// holds capstone resonance). Hashed in `state_hash()`; bots never
    /// claim (Q9-7).
    pub tier2_bowls_claimed: u8,
    /// Loop 4 (`09` Part II): capstone signpost payout mask (bit i =
    /// thread i; +25 XP / +10 credits once per player per thread once
    /// the thread arms). Hashed in `state_hash()`; bots never claim
    /// (Q9-7).
    pub capstone_claimed: u8,
}

/// Player-visible pip unlocks (grove/law/tech 0..=3).
pub type UnlockedPips = green_tech_protocol::UnlockedPipsDto;
/// Player cosmetic loadout.
pub type EquippedCosmetics = green_tech_protocol::EquippedCosmeticsDto;

/// A tick of live movement input (from a human or a bot's AI).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerInputCmd {
    pub player_id: PlayerId,
    pub seq: u32,
    pub move_x: f32,
    pub move_y: f32,
    pub sprint: bool,
    pub aim_angle: f32,
}

impl From<PlayerInputCmd> for green_tech_protocol::InputCmd {
    fn from(cmd: PlayerInputCmd) -> Self {
        green_tech_protocol::InputCmd {
            player_id: cmd.player_id,
            seq: cmd.seq,
            move_x: cmd.move_x,
            move_y: cmd.move_y,
            sprint: cmd.sprint,
            aim_angle: cmd.aim_angle,
        }
    }
}

/// Bot AI working memory.
#[derive(Debug, Clone)]
pub struct BotBrain {
    pub personality: BotPersonality,
    /// Home tile (quadrant claim for Farmers, roam anchor for others).
    pub home_tile: (u16, u16),
    /// Current movement goal tile.
    pub goal_tile: Option<(u16, u16)>,
    /// Cached A* path toward the goal.
    pub path: Vec<(u16, u16)>,
    pub path_index: usize,
    /// Tick of the last successful re-path.
    pub last_repath_tick: u64,
    /// Decision tick (throttled to ~10 Hz).
    pub last_decision_tick: u64,
    /// Cooldowns for bot actions (build/plant/chop/evolve/buy pip).
    pub build_cooldown: f32,
    pub plant_cooldown: f32,
    pub chop_cooldown: f32,
    /// Countdown before respawning.
    pub respawn_in: f32,
    /// Preferred branch order when buying pips.
    pub pip_preferences: [green_tech_protocol::TechBranch; 3],
}

impl BotBrain {
    pub fn new(personality: BotPersonality, home_tile: (u16, u16)) -> Self {
        let pip_preferences = match personality {
            BotPersonality::Farmer => [
                green_tech_protocol::TechBranch::Grove,
                green_tech_protocol::TechBranch::Tech,
                green_tech_protocol::TechBranch::Law,
            ],
            BotPersonality::EcoGuardian => [
                green_tech_protocol::TechBranch::Law,
                green_tech_protocol::TechBranch::Grove,
                green_tech_protocol::TechBranch::Tech,
            ],
            BotPersonality::Raider => [
                green_tech_protocol::TechBranch::Tech,
                green_tech_protocol::TechBranch::Grove,
                green_tech_protocol::TechBranch::Law,
            ],
        };
        BotBrain {
            personality,
            home_tile,
            goal_tile: None,
            path: Vec::new(),
            path_index: 0,
            last_repath_tick: 0,
            last_decision_tick: 0,
            build_cooldown: 0.0,
            plant_cooldown: 0.0,
            chop_cooldown: 0.0,
            respawn_in: 0.0,
            pip_preferences,
        }
    }
}

/// The one entity enum covering every body in the world.
///
/// The `Sprout` variant is intentionally large (278 bytes: brain, combo
/// chain, relic frame, hybrid counters); boxing the hot-path variant would
/// add per-tick allocations, so the size disparity is accepted.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum EntityBody {
    Sprout {
        owner: PlayerId,
        is_bot: bool,
        sprout_class: SproutClass,
        level: u8,
        facing: Direction,
        melee_cooldown: f32,
        ability_cooldown: f32,
        /// moveBy knockback impulse, applied over `KNOCKBACK_TICKS`.
        knockback: Option<Knockback>,
        hotbar_cooldowns: [f32; 5],
        brain: Option<BotBrain>,
        /// Sprout melees cleave slightly (AoE stomp for Gaia Titan).
        aoe_stomp: bool,
        /// Firebird Frenzy expiry tick (LORE.md §3.2); `None` = inactive.
        firebird_until: Option<u64>,
        /// Additive momentum channel (`02` §1.2). The legacy `knockback`
        /// above keeps its displacement behavior for dash; momentum is the
        /// additive channel for impulses.
        momentum: MomentumChannel,
        /// Active relic (1-slot; `03` §1.0) + charm + charges + cryptid
        /// reward claim bits.
        relic_frame: RelicFrame,
        /// Secret hybrid evolution (`03` §4.2).
        hybrid: Option<HybridKind>,
        /// Pending hybrid offer expiry tick (`None` = no offer).
        hybrid_offer_until: Option<u64>,
        /// Per-hybrid scratch counters (`05` §2.2).
        hybrid_counters: crate::chains::HybridCounters,
        /// Perfect-Bloom charge release window (`02` §2.1): the tick the
        /// full charge completed (release within 6 ticks = Perfect).
        bloom_charge_at: Option<u64>,
        /// Parry window (`02` §2.2, Erratum #4): the tick an `E`-tap parry
        /// became active (7-tick window).
        parry_until: Option<u64>,
        /// Parry success lockout (`02` §2.2).
        parry_lockout_until: Option<u64>,
        /// Secondary power (right-click) cooldown seconds remaining.
        secondary_cooldown: f32,
        /// Overdrive buff seconds remaining (0 = inactive).
        overdrive_secs: f32,
        /// Spawn Grace (`07` §5.5): 150 ticks (5 s) after every spawn /
        /// respawn during which bot turret/projectile damage is blocked.
        /// Zeroed early when the player deals outgoing damage.
        spawn_grace_ticks: u16,
    },
    Tree {
        owner: Option<PlayerId>,
        stage: TreeStage,
        age: f32,
        /// Countdown displayed above saplings (whole seconds, 60..0).
        growth_total: f32,
        /// Ancient trees regrow instead of dying: remaining seconds.
        regrow_in: Option<f32>,
        /// Blessed Golden Sapling flag (LORE.md §3.4): halved growth,
        /// doubled sequestration/credits and crit-stacking yields.
        blessed: bool,
        /// Mutated strain overlay (`03` §2; `None` = base tree).
        strain: Option<TreeStrain>,
    },
    Structure {
        owner: PlayerId,
        slot: HotbarSlot,
        /// Station spawn cadence / turret fire cadence accumulator.
        action_timer: f32,
        /// Officers alive attributed to a station.
        spawned_officers: u8,
        /// Overclock fire-rate boost seconds remaining (0 = inactive).
        overclock_secs: f32,
    },
    PoliceOfficer {
        owner: PlayerId,
        station_id: EntityId,
        fire_cooldown: f32,
        facing: Direction,
    },
    Lumberjack {
        kind: EntityKind,
        /// A* cached path (throttled re-path).
        path: Vec<(u16, u16)>,
        path_index: usize,
        last_repath_tick: u64,
        attack_cooldown: f32,
        /// CEO summons brutes at half HP (one-shot flag).
        boss_summoned: bool,
        /// Dashed charge state for Bulldozer Mechs.
        charge_target: Option<(f32, f32)>,
        /// Flame-trail / smog ranged attack cadence.
        ranged_cooldown: f32,
        /// Shield Harvester slam windup seconds remaining (0 = ready).
        slam_windup: f32,
        /// Pyro-Sawyer saw-barrage cadence seconds remaining.
        saw_barrage_cd: f32,
    },
    Rock {},
    OvergrowthPatch {},
    /// Roaming neutral cryptid body (`03` §3; the Cryptid Director owns
    /// the lifecycle state keyed by entity id).
    Cryptid {
        kind: green_tech_protocol::CryptidKind,
    },
    /// Dropped Power Core pickup (one of the 3 kinds; `ttl` seconds until
    /// despawn).
    PowerCore {
        kind: green_tech_protocol::PowerCoreKind,
        ttl: f32,
    },
    /// A fixed, world-placed neutral quest shrine (`06` §1.1). Positions
    /// are pure functions of the seed; indestructible by construction
    /// (nothing targets neutral kinds), non-blocking, non-targetable.
    QuestShrine {
        kind: green_tech_protocol::QuestShrineKind,
    },
    /// A wandering/fixed neutral World NPC (`07` §1.2): the Mossbound
    /// Pilgrim (shrine circuit) or the Hollowed Watchman (fixed post).
    /// HP `1/1` while dormant/pilgriming (indestructible by construction —
    /// nothing targets neutral kinds, W3); the Awakened Watchman's HP is
    /// director-owned (`WatchmanState.hp`).
    WorldNpc {
        kind: green_tech_protocol::WorldNpcKind,
    },
    /// Ambient town villager (`09` §1.3, Loop 3): neutral, non-blocking,
    /// non-targetable. HP `9999/9999` so no stray damage path can remove it.
    AmbientNpc {
        kind: green_tech_protocol::AmbientNpcKind,
    },
    /// Town Offering Bowl (`09` §1.4, Loop 3): `[F]` = Offer (5 wood /
    /// 10 energy, pulsing the town's thread echo).
    OfferingBowl {
        town: green_tech_protocol::TownId,
    },
    /// Town Whispering Signpost (`09` §1.4, Loop 3): `[F]` = Read
    /// (progressive riddle fragments as `QuestEcho` rises).
    WhisperingSignpost {
        town: green_tech_protocol::TownId,
    },
}

/// Legacy `moveBy` knockback: an impulse vector applied over 6 ticks
/// (`200ms`), coexisting with the additive `MomentumChannel` (`docs/design/02` §1.2)
/// which owns impulse chaining.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knockback {
    pub vx: f32,
    pub vy: f32,
    pub ticks_remaining: u32,
    pub total_ticks: u32,
}

/// A live projectile.
#[derive(Debug, Clone, Copy)]
pub struct Projectile {
    pub id: EntityId,
    pub owner: PlayerId,
    pub kind: ProjectileKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub damage: u16,
    /// Lifetime in seconds (range limit).
    pub life: f32,
    pub radius: f32,
    /// Cryo / slow / poison payload.
    pub slow: Option<(f32, f32)>,
    /// AoE blast radius (Seed Mortar).
    pub aoe_radius: Option<f32>,
    /// Shot by a lumberjack-faction entity.
    pub hostile: bool,
    /// Sprouts a sapling on impact (Seed Mortar).
    pub sprout_sapling: bool,
    /// Twin-laser / burst visual flag.
    pub color: &'static str,
}

impl Projectile {
    pub fn speed(&self) -> f32 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }
}

/// One entity in the world (slot-arena entry).
#[derive(Debug, Clone)]
pub struct Entity {
    pub id: EntityId,
    pub kind: EntityKind,
    pub x: f32,
    pub y: f32,
    pub hp: u16,
    pub max_hp: u16,
    pub statuses: Statuses,
    pub body: EntityBody,
    /// Angle for turrets & directional rendering (radians).
    pub angle: f32,
    /// Attacker entity id credited with the kill on lethal damage.
    pub last_hit_by: Option<EntityId>,
    /// Energy shield HP (LAW pip 3 Eco-Rangers, Gaia-tier effects).
    pub shield: u16,
    /// Boss phase machine (`04` Part 2): phase + channel + stagger.
    pub boss_phase: Option<Box<BossPhase>>,
}

/// Deterministic discriminant + payload hash for any `EntityKind`
/// (covers the data-carrying `Cryptid(kind)` variant).
pub(crate) fn kind_hash(kind: EntityKind) -> u64 {
    match kind {
        EntityKind::Cryptid(k) => 1000 + (k as u64),
        EntityKind::Sprout => 1,
        EntityKind::Tree => 2,
        EntityKind::PoliceStation => 3,
        EntityKind::SwatBarracks => 4,
        EntityKind::EcoRangerOutpost => 5,
        EntityKind::PoliceOfficer => 6,
        EntityKind::SolarPanel => 7,
        EntityKind::VineWall => 8,
        EntityKind::PoisonThornWall => 9,
        EntityKind::EcoTurret => 10,
        EntityKind::SeedMortar => 11,
        EntityKind::RegularLumberjack => 12,
        EntityKind::ChainsawBrute => 13,
        EntityKind::BulldozerMech => 14,
        EntityKind::CeoPolluterBoss => 15,
        EntityKind::MegaLumberjack => 16,
        EntityKind::Rock => 17,
        EntityKind::OvergrowthPatch => 18,
        EntityKind::PyroSawyer => 19,
        EntityKind::ShieldHarvester => 20,
        EntityKind::PowerCore(k) => 1100 + (k as u64),
        EntityKind::QuestShrine(k) => 1200 + (k as u64),
        EntityKind::WorldNpc(k) => 1300 + (k as u64),
        EntityKind::AmbientNpc(k) => 1400 + (k as u64),
        EntityKind::OfferingBowl(t) => 1500 + (t as u64),
        EntityKind::WhisperingSignpost(t) => 1600 + (t as u64),
    }
}

impl Entity {
    pub fn is_dead(&self) -> bool {
        self.hp == 0
    }

    /// Applies shield-then-HP damage. Returns `true` when HP reached zero.
    pub fn take_damage(&mut self, raw: u16) -> bool {
        if matches!(self.body, EntityBody::Tree { regrow_in: Some(_), .. }) {
            return false;
        }
        let mut dmg = raw.max(1);
        if self.shield > 0 {
            let absorbed = self.shield.min(dmg);
            self.shield -= absorbed;
            dmg -= absorbed;
        }
        if dmg == 0 {
            return false;
        }
        if dmg >= self.hp {
            self.hp = 0;
            true
        } else {
            self.hp -= dmg;
            false
        }
    }

    pub fn facing(&self) -> Direction {
        match &self.body {
            EntityBody::Sprout { facing, .. } => *facing,
            EntityBody::PoliceOfficer { facing, .. } => *facing,
            _ => Direction::Front,
        }
    }

    /// Entity body collision radius in world units.
    pub fn radius(&self) -> f32 {
        use green_tech_protocol::EntityKind::*;
        match self.kind {
            Sprout => SPROUT_RADIUS,
            PoliceOfficer => POLICE_RADIUS,
            RegularLumberjack | ChainsawBrute | BulldozerMech | CeoPolluterBoss
            | MegaLumberjack => LUMBERJACK_RADIUS,
            Rock => TILE_SIZE * 0.5,
            _ => TILE_SIZE * 0.5,
        }
    }

    /// Does this entity block tile-based movement?
    pub fn blocks_tiles(&self) -> bool {
        use green_tech_protocol::EntityKind::*;
        matches!(
            self.kind,
            Rock | Tree
                | PoliceStation
                | SwatBarracks
                | EcoRangerOutpost
                | SolarPanel
                | VineWall
                | PoisonThornWall
                | EcoTurret
                | SeedMortar
        )
    }

    /// Tile position of the entity.
    pub fn tile(&self) -> (u16, u16) {
        crate::grid::tile_of(self.x, self.y)
    }
}

impl EntityBody {
    /// Owner player id, if any.
    pub fn owner(&self) -> Option<PlayerId> {
        match self {
            EntityBody::Sprout { owner, .. } => Some(*owner),
            EntityBody::Tree { owner, .. } => *owner,
            EntityBody::Structure { owner, .. } => Some(*owner),
            EntityBody::PoliceOfficer { owner, .. } => Some(*owner),
            _ => None,
        }
    }
}

/// Creation helper: fresh entity shell.
pub(crate) fn new_entity(
    id: EntityId,
    kind: EntityKind,
    x: f32,
    y: f32,
    hp: u16,
    body: EntityBody,
) -> Entity {
    Entity {
        id,
        kind,
        x,
        y,
        hp,
        max_hp: hp,
        statuses: Statuses::idle(),
        body,
        angle: 0.0,
        last_hit_by: None,
        shield: 0,
        boss_phase: None,
    }
}

/// Cumulative telemetry tracked across the whole simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorldMetrics {
    pub trees_planted: u32,
    pub trees_harvested: u32,
    pub trees_chopped_by_lumberjacks: u32,
    pub structures_built: u32,
    pub lumberjacks_killed: u32,
    pub sprout_kills: u32,
    pub level_ups: u32,
    pub tech_pips_bought: u32,
    pub evolutions_picked: u32,
    pub projectiles_fired: u32,
    pub boss_kills: u32,
    pub era_resets: u32,
}

/// Events emitted by one `World::step` for HUD/kill-feed/sound rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct StepEvents {
    pub events: Vec<green_tech_protocol::GameEventDto>,
    /// Players that leveled past an evolution gate this tick.
    pub evolution_prompts: Vec<PlayerId>,
}

impl StepEvents {
    pub fn new() -> Self {
        StepEvents {
            events: Vec::new(),
            evolution_prompts: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty() && self.evolution_prompts.is_empty()
    }
}

impl Default for StepEvents {
    fn default() -> Self {
        Self::new()
    }
}
