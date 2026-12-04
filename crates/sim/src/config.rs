//! All numeric tunables for the simulation core, transcribed from
//! `DESIGN.md` §2–§5 and `SPEC.md` §4. One place to read (and, if ever
//! needed, re-balance) every gameplay constant.

use green_tech_protocol::{
    HotbarSlot, SproutClass, TreeStage, CARBON_MAX, CARBON_START, TICK_RATE,
};

/// Simulation timestep in seconds (`30 TPS`, `SPEC.md` §4.1).
pub const DT: f32 = 1.0 / (TICK_RATE as f32);

/// Re-exports of the protocol's world geometry constants (public within
/// the sim crate: `TILE_SIZE`, `GRID_WIDTH`, `GRID_HEIGHT`).
pub use green_tech_protocol::{GRID_HEIGHT, GRID_WIDTH, TILE_SIZE};

/// World extent on each axis (world units).
pub const WORLD_SIZE: f32 = GRID_WIDTH as f32 * TILE_SIZE;

// ---------------------------------------------------------------------------
// Sprout movement (DESIGN.md §4 baseline)
// ---------------------------------------------------------------------------

/// Sprout walk speed (units/s).
pub const WALK_SPEED: f32 = 180.0;
/// Sprout sprint speed (units/s, Shift).
pub const SPRINT_SPEED: f32 = 320.0;
/// Sprout body collision radius (world units, ~tile/2 like legacy).
pub const SPROUT_RADIUS: f32 = TILE_SIZE * 0.45;
/// Sprout melee reach (world units): adjacent tile centers.
pub const MELEE_REACH: f32 = TILE_SIZE * 1.25;
/// Melee attack cooldown (seconds).
pub const MELEE_COOLDOWN: f32 = 0.5;
/// Ranged primary (Seed Dart / Seed Burst) cooldown (seconds).
pub const RANGED_COOLDOWN: f32 = 0.4;
/// Seed Dart / Seed Burst projectile speed (units/s).
pub const SEED_DART_SPEED: f32 = 900.0;
/// Seed Dart damage; Stalker dual darts fire 2 projectiles.
pub const SEED_DART_DAMAGE: u16 = 40;
/// Energy cost per ranged seed dart.
pub const SEED_DART_ENERGY: u8 = 10;
/// Energy cost per second while sprinting.
pub const SPRINT_ENERGY_PER_SEC: f32 = 12.0;
/// Passive energy regeneration (`DESIGN.md` §2.1 `+3/s`).
pub const ENERGY_REGEN_PER_SEC: f32 = 3.0;
/// Solar panel bonus energy regen per owned panel (cap `+5/s` at 2 panels,
/// matching `DESIGN.md` §2.1 "plus +2/s (up to +5/s)").
pub const SOLAR_ENERGY_PER_PANEL: f32 = 2.0;
/// Biomass consumed per second while sprinting when energy is exhausted
/// (bio-fuel stamina, `DESIGN.md` §2.1).
pub const SPRINT_BIOMASS_PER_SEC: f32 = 4.0;
/// Respawn delay after elimination (seconds).
pub const RESPAWN_SECS: f32 = 3.0;

// ---------------------------------------------------------------------------
// Economy caps & XP (DESIGN.md §2.1 / §2.2)
// ---------------------------------------------------------------------------

/// Wood resource cap.
pub const WOOD_CAP: u16 = 999;
/// Biomass resource cap.
pub const BIOMASS_CAP: u16 = 999;
/// Starting wood for a new Sprout.
pub const START_WOOD: u16 = 50;
/// Starting biomass for a new Sprout.
pub const START_BIOMASS: u16 = 20;
/// Human players start with a richer kit (instant build options).
pub const HUMAN_START_WOOD: u16 = 120;
pub const HUMAN_START_BIOMASS: u16 = 40;
/// Starting energy (`DESIGN.md` §2.1).
pub const START_ENERGY: u8 = 100;
/// Credits earned per second per living sequestration point of the player's
/// own trees (`DESIGN.md` §2.1: `+0.25 Credits` per sequestration point /s).
pub const CREDITS_PER_SEQUESTRATION_PER_SEC: f32 = 0.25;
/// Fraction of the victim's current-level XP progress awarded on a PvP kill.
pub const KILL_XP_VICTIM_PROGRESS_FRACTION: f32 = 0.25;

// ---------------------------------------------------------------------------
// Trees (DESIGN.md §2.3)
// ---------------------------------------------------------------------------

/// Age at which Young becomes Mature (`14s`, snappy grove-tycoon pacing).
pub const TREE_MATURE_AGE_SECS: f32 = TreeStage::MATURE_AGE_SECS;
/// Ancient World Tree chop regrow delay (seconds, `DESIGN.md` §2.3).
pub const ANCIENT_REGROW_SECS: f32 = 8.0;
/// Credits generated per second by a Golden Eco-Shrine for its owner.
pub const SHRINE_CREDITS_PER_SEC: f32 = 2.0;
/// HP per second healed by a Golden Eco-Shrine aura (8-tile radius).
/// The step-loop heal is applied as an exact integer `+1 HP` every 4th tick
/// (`7.5 HP/s` at 30 TPS); this constant documents that rate and is derived
/// from it (`TICK_RATE / 4.0`) rather than being applied per-tick.
pub const SHRINE_HEAL_PER_SEC: f32 = TICK_RATE as f32 / 4.0;
/// Golden Eco-Shrine aura radius (tiles).
pub const SHRINE_AURA_TILES: f32 = 8.0;

// ---------------------------------------------------------------------------
// Structures (DESIGN.md §3.1)
// ---------------------------------------------------------------------------

/// Police Station HP (Legacy Bug Fix #3: vulnerable, `SPEC.md` §4.1).
pub const POLICE_STATION_HP: u16 = 400;
/// SWAT Barracks HP (LAW pip 2).
pub const SWAT_BARRACKS_HP: u16 = 650;
/// Eco-Ranger Outpost HP (LAW pip 3).
pub const ECO_RANGER_OUTPOST_HP: u16 = 850;
/// Police officer spawn interval per station (seconds).
pub const POLICE_SPAWN_INTERVAL_SECS: f32 = 3.0;
/// Officer spawn cap per station; `5` with LAW pip 1.
pub const POLICE_SPAWN_CAP_BASE: u8 = 3;
pub const POLICE_SPAWN_CAP_LAW1: u8 = 5;
/// Officer base HP; `150` with LAW pip 1 (`DESIGN.md` §3.2).
pub const POLICE_HP_BASE: u16 = 100;
pub const POLICE_HP_LAW1: u16 = 150;
/// Officer shield HP with LAW pip 3 (Eco-Rangers).
pub const POLICE_SHIELD_LAW3: u16 = 220;
/// Officer patrol leash (tiles around the parent station).
pub const POLICE_PATROL_TILES: f32 = 14.0;
/// Police laser damage / fire interval / range (tiles).
pub const POLICE_LASER_DAMAGE: u16 = 30;
pub const POLICE_FIRE_INTERVAL_SECS: f32 = 0.5;
pub const POLICE_RANGE_TILES: f32 = 10.0;
/// SWAT cryo round damage / slow fraction / slow duration (LAW pip 2).
pub const SWAT_CRYO_DAMAGE: u16 = 42;
pub const CRYO_SLOW_FRACTION: f32 = 0.40;
pub const CRYO_SLOW_SECS: f32 = 1.5;
/// Eco-Ranger twin laser damage (LAW pip 3).
pub const RANGER_TWIN_LASER_DAMAGE: u16 = 55;
/// Eco-Ranger Outpost structure repair aura (HP/s within 8 tiles).
pub const OUTPOST_REPAIR_PER_SEC: f32 = 8.0;
/// Officer movement speed bonus with LAW pip 1 (`+35%`).
pub const POLICE_SPEED_LAW1_BONUS: f32 = 0.35;
/// Officer projectile speed (units/s).
pub const POLICE_BULLET_SPEED: f32 = 1000.0;
/// Officer body radius.
pub const POLICE_RADIUS: f32 = TILE_SIZE * 0.35;

/// Solar Capacitor HP.
pub const SOLAR_PANEL_HP: u16 = 220;
/// Solar energy generation per second (base / TECH pip 1).
pub const SOLAR_ENERGY_PER_SEC: f32 = 3.0;
pub const SOLAR_ENERGY_PER_SEC_TECH1: f32 = 6.0;
/// Solar credits generation per second.
pub const SOLAR_CREDITS_PER_SEC: f32 = 0.5;
/// Solar smog output penalty (`DESIGN.md` §2.5 Smog Haze `-25%`).
pub const SOLAR_SMOG_OUTPUT_FACTOR: f32 = 0.75;
/// TECH pip 1 speed aura: `+15%` within 6 tiles.
pub const SOLAR_AURA_TILES: f32 = 6.0;
pub const SOLAR_AURA_SPEED_BONUS: f32 = 0.15;

/// Vine Wall HP (base / TECH pip 2 poison wall).
pub const VINE_WALL_HP: u16 = 450;
pub const POISON_WALL_HP: u16 = 700;
/// Wall contact thorn damage + slow (`DESIGN.md` §3.1 Slot 4).
pub const WALL_THORN_DAMAGE: u16 = 20;
pub const WALL_THORN_SLOW_SECS: f32 = 1.0;
/// Poison wall DoT / duration (TECH pip 2).
pub const WALL_POISON_DAMAGE_PER_SEC: u16 = 8;
pub const WALL_POISON_SECS: f32 = 4.0;

/// Eco-Turret HP / damage / interval / range (tiles).
pub const ECO_TURRET_HP: u16 = 350;
pub const ECO_TURRET_DAMAGE: u16 = 25;
pub const ECO_TURRET_INTERVAL_SECS: f32 = 0.6;
pub const ECO_TURRET_RANGE_TILES: f32 = 12.0;
/// Seed Mortar (TECH pip 3): range (tiles) + AoE damage.
pub const SEED_MORTAR_RANGE_TILES: f32 = 16.0;
pub const SEED_MORTAR_DAMAGE: u16 = 45;
/// Seed Mortar AoE blast radius (tiles).
pub const MORTAR_AOE_TILES: f32 = 2.0;
/// Chance a Mortar impact sprouts a free Sapling on an empty adjacent tile.
pub const MORTAR_SAPLING_CHANCE: f32 = 0.25;
/// Turret projectile speed (units/s).
pub const TURRET_PROJECTILE_SPEED: f32 = 1100.0;
/// Structure placement search (which tile does the player occupy).
pub const TURRET_PROJECTILE_RADIUS: f32 = 4.0;

/// Bio-Engineer / Bio-Architect / Eco-Mogul build cost reduction (`-20%`).
pub const BIO_BUILD_COST_FACTOR: f32 = 0.8;
/// Bio-Architect structure cap: station `3 -> 5` (turrets are unlimited).
pub const STATION_CAP_BASE: u8 = 3;
pub const STATION_CAP_ARCHITECT: u8 = 5;
/// Grove Warden structure armor aura (`+25%` effective HP within 8 tiles).
pub const GROVE_WARDEN_ARMOR_TILES: f32 = 8.0;
pub const GROVE_WARDEN_ARMOR_FACTOR: f32 = 0.25;
/// Eco-Mogul passive credits per owned structure per second.
pub const ECO_MOGUL_CREDITS_PER_STRUCTURE: f32 = 0.5;
/// Warden harvest bonus (`+20%`) and Raider speed bonus (`+15%`).
pub const WARDEN_HARVEST_BONUS: f32 = 0.20;
pub const RAIDER_SPEED_BONUS: f32 = 0.15;
/// Gaia Titan stomp melee is AoE (75 dmg); Titan Stomp ability: 90 AoE dmg.
pub const TITAN_STOMP_DAMAGE: u16 = 90;
pub const TITAN_STOMP_ROOT_SECS: f32 = 2.5;
pub const TITAN_STOMP_SAPLINGS: u8 = 3;
/// One-shot `moveBy` displacement applied to Lumberjack-faction bodies hit
/// by Titan Stomp (axis-wise, away from the epicenter).
pub const TITAN_STOMP_KNOCKBACK_UNITS: f32 = 96.0;
/// Bio-Engineer EMP Vine-Net: stun radius / duration.
pub const EMP_NET_RADIUS_TILES: f32 = 5.0;
pub const EMP_NET_STUN_SECS: f32 = 2.0;
/// Bulldozer Mech is stunned 3s by EMP (`DESIGN.md` §5.2).
pub const EMP_BULLDOZER_STUN_SECS: f32 = 3.0;
/// Eco-Mogul EMP overcharge (+50% friendly turret fire rate).
pub const EMP_OVERCHARGE_FACTOR: f32 = 0.5;
/// Warden Overgrowth: instantly matures Saplings in 5-tile radius + 35 HP heal.
pub const OVERGROWTH_RADIUS_TILES: f32 = 5.0;
pub const OVERGROWTH_HEAL: u16 = 35;
/// Grove Warden Overgrowth+: mature Saplings + 60 HP self-heal + repair
/// nearby owned structures (+40 HP).
pub const OVERGROWTH_PLUS_HEAL: u16 = 60;
pub const OVERGROWTH_PLUS_STRUCTURE_REPAIR: u16 = 40;
/// Dash / Razor Dash speed multiplier and duration; dash i-frames.
pub const DASH_SPEED_MULTIPLIER: f32 = 3.0;
pub const DASH_DURATION_SECS: f32 = 0.35;
/// Leaf Dash (Sproutling) damage along the dash path.
pub const LEAF_DASH_DAMAGE: u16 = 25;
/// Razor Dash damage: Raider 45, Stalker 65, ApexStalker 85.
pub const RAZOR_DASH_DAMAGE: u16 = 45;
pub const RAZOR_DASH_PLUS_DAMAGE: u16 = 65;
pub const PHANTOM_DASH_DAMAGE: u16 = 85;
/// Seed Darts fired by the Stalker (3) / ApexStalker (5) ability fan.
pub const RAZOR_DASH_DARTS: u8 = 3;
pub const PHANTOM_DASH_DARTS: u8 = 5;
pub const PHANTOM_INVIS_SECS: f32 = 3.0;
/// Bio-Engineer EMP Vine-Net damage.
pub const EMP_NET_DAMAGE: u16 = 30;
/// EMP overcharge duration on friendly structures (matches the EMP stun
/// window; +50% turret fire rate while active).
pub const EMP_OVERCHARGE_SECS: f32 = 2.5;
/// Bio-Architect EMP+ radius (7 tiles), stun, damage and repair.
pub const EMP_PLUS_RADIUS_TILES: f32 = 7.0;
pub const EMP_PLUS_STUN_SECS: f32 = 2.5;
pub const EMP_PLUS_DAMAGE: u16 = 45;
pub const EMP_PLUS_STRUCTURE_REPAIR: u16 = 50;
/// Eco-Mogul Eco-Surge: EMP stun/damage, +8 credits per enemy hit,
/// +25 energy on cast.
pub const ECO_SURGE_CREDITS_PER_HIT: f32 = 8.0;
pub const ECO_SURGE_ENERGY: f32 = 25.0;
/// Per-level stat growth: +8 max HP per level above 1, +15 HP heal on
/// every level-up, +3% melee damage per level above 1.
pub const LEVEL_UP_MAX_HP: u16 = 8;
pub const LEVEL_UP_HEAL: u16 = 15;
pub const LEVEL_MELEE_DMG_PER_LEVEL: f32 = 0.03;
/// Apex Stalker camouflage while sprinting (renderer flag; sim sets `slowed`-free
/// channel via entity flags).
pub const SEED_BURST_PROJECTILES: u8 = 3;
/// Sprout ability energy cost (`Space`).
pub const ABILITY_ENERGY_COST: u8 = 25;

// ---------------------------------------------------------------------------
// Climate (DESIGN.md §2.4 / §2.5)
// ---------------------------------------------------------------------------

/// Global carbon at match start.
pub const CARBON_INITIAL: f32 = CARBON_START;
/// Carbon clamp bounds.
pub const CARBON_CLAMP: (f32, f32) = (0.0, CARBON_MAX);
/// Wild (unowned) trees apply only this tiny per-second sequestration rate
/// so the ~750 starting wild trees cannot crush the global carbon meter to
/// 0; full stage-based sequestration applies to owned trees only.
pub const WILD_TREE_SEQUESTRATION_PER_SEC: f32 = -0.01;
/// Base carbon emission rate. Raised from the DESIGN.md `1.5/s` baseline
/// to `10.0/s` alongside the wild-tree sequestration nerf (wild trees apply
/// only a negligible natural equilibrium rate in `step_trees`): with ~4
/// starting Lumberjacks the meter now rises gently from 500 until players
/// and bots plant & own trees, keeping Cool / Smog Haze / Acid Rain / boss
/// waves naturally reachable instead of pinning Carbon at 0.
pub const BASE_CARBON_EMISSION_PER_SEC: f32 = 10.0;
/// Carbon added per tree death in a second window (`×2.0`).
pub const TREE_DEATH_CARBON: f32 = 2.0;
/// Temperature lag: `Temp += (Target - Temp) * 0.04 * dt` (`DESIGN.md` §2.4).
pub const TEMP_LAG_ALPHA: f32 = 0.04;
/// Global temperature start (°C).
pub const TEMP_INITIAL_C: f32 = 22.0;
/// Temperature formula target: `14 + 16 * Carbon/1000`.
pub const TEMP_OFFSET_C: f32 = 14.0;
pub const TEMP_CARBON_SCALE_C: f32 = 16.0;
/// Temperature display/physics bounds (°C).
pub const TEMP_MIN_C: f32 = green_tech_protocol::TEMP_MIN_C;
pub const TEMP_MAX_C: f32 = green_tech_protocol::TEMP_MAX_C;
/// Catastrophe emergency countdown (seconds) and escape threshold.
pub const CATASTROPHE_TIMER_SECS: f32 = 30.0;
pub const CATASTROPHE_ESCAPE_TEMP_C: f32 = 28.0;
/// Era Reset: firestorm damage per second to structures and fraction of outer
/// structures destroyed per the `DESIGN.md` §2.5 Catastrophe entry.
pub const CATASTROPHE_FIRESTORM_DPS: u16 = 40;
/// Gaia Bloom tree growth multiplier and harvest bonus.
pub const GAIA_GROWTH_FACTOR: f32 = 2.0;
pub const GAIA_HARVEST_BONUS: f32 = 0.5;
/// Gaia Bloom player regen (+3 HP/s, +2 credits/s).
pub const GAIA_REGEN_PER_SEC: f32 = 3.0;
pub const GAIA_CREDITS_PER_SEC: f32 = 2.0;
/// Smog Haze lumberjack speed bonus.
pub const SMOG_LUMBERJACK_SPEED_FACTOR: f32 = 1.15;
/// Acid Rain corrosion on unprotected structures (HP/s).
pub const ACID_RAIN_DPS: u16 = 2;
/// Acid rain event tick banner cadence (seconds) — reused for event evaluation.
pub const CLIMATE_EVENT_RECHECK_SECS: f32 = 1.0;
/// Mega-Lumberjack boss wave size.
pub const MEGA_BOSS_BRUTES: u8 = 6;
/// Spawn Grace (`07` §5.5): 150 ticks (5.0 s at 30 TPS) of bot
/// turret/projectile damage immunity on every Sprout spawn/respawn.
/// Zeroed early when the player deals outgoing damage.
pub const SPAWN_GRACE_TICKS: u16 = 150;

// ---------------------------------------------------------------------------
// Lumberjack faction (DESIGN.md §5.2)
// ---------------------------------------------------------------------------

/// Regular Lumberjack speed (units/s).
pub const LUMBERJACK_SPEED: f32 = 140.0;
pub const LUMBERJACK_HP: u16 = 100;
pub const LUMBERJACK_DAMAGE: u16 = 10;
pub const LUMBERJACK_ATTACK_SECS: f32 = 1.0;
pub const LUMBERJACK_EMISSION_PER_SEC: f32 = 0.8;
/// Chainsaw Brute.
pub const BRUTE_HP: u16 = 320;
pub const BRUTE_SPEED: f32 = 125.0;
pub const BRUTE_DAMAGE: u16 = 25;
pub const BRUTE_ATTACK_SECS: f32 = 0.8;
pub const BRUTE_TREE_DAMAGE_FACTOR: f32 = 2.0;
pub const BRUTE_EMISSION_PER_SEC: f32 = 2.5;
/// Bulldozer Mech.
pub const BULLDOZER_HP: u16 = 850;
pub const BULLDOZER_SPEED: f32 = 105.0;
pub const BULLDOZER_DAMAGE: u16 = 45;
pub const BULLDOZER_ATTACK_SECS: f32 = 1.2;
pub const BULLDOZER_EMISSION_PER_SEC: f32 = 6.0;
/// CEO Polluter Boss.
pub const CEO_HP: u16 = 2800;
pub const CEO_SPEED: f32 = 95.0;
pub const CEO_RANGED_DAMAGE: u16 = 55;
pub const CEO_MELEE_DAMAGE: u16 = 35;
pub const CEO_EMISSION_PER_SEC: f32 = 15.0;
/// CEO summons 3 brutes at half HP.
pub const CEO_SUMMON_BRUTES: u8 = 3;
/// Mega-Lumberjack.
pub const MEGA_HP: u16 = 4800;
pub const MEGA_SPEED: f32 = 100.0;
pub const MEGA_DAMAGE: u16 = 65;
pub const MEGA_EMISSION_PER_SEC: f32 = 20.0;
/// Pyro-Sawyer (mid-tier boss-faction flanker with a fiery bolt).
pub const PYRO_SAWYER_HP: u16 = 260;
pub const PYRO_SAWYER_SPEED: f32 = 155.0;
pub const PYRO_SAWYER_DAMAGE: u16 = 22;
pub const PYRO_SAWYER_RANGE: f32 = 340.0;
pub const PYRO_SAWYER_XP: u32 = 55;
pub const PYRO_SAWYER_CREDITS: u32 = 18;
pub const MAX_PYRO_SAWYERS: usize = 4;
/// Pyro-Sawyer emission rate (between a Brute and a Bulldozer).
pub const PYRO_SAWYER_EMISSION_PER_SEC: f32 = 4.0;
/// Shield Harvester (boss-faction tank with a slam AoE and shield).
pub const SHIELD_HARVESTER_HP: u16 = 520;
pub const SHIELD_HARVESTER_SHIELD: u16 = 180;
pub const SHIELD_HARVESTER_SPEED: f32 = 115.0;
pub const SHIELD_HARVESTER_DAMAGE: u16 = 28;
pub const SHIELD_HARVESTER_SLAM_RADIUS: f32 = 145.0;
pub const SHIELD_HARVESTER_XP: u32 = 85;
pub const SHIELD_HARVESTER_CREDITS: u32 = 28;
pub const MAX_SHIELD_HARVESTERS: usize = 3;
/// Shield Harvester emission rate (heavy industrial harvester).
pub const SHIELD_HARVESTER_EMISSION_PER_SEC: f32 = 8.0;

// ---------------------------------------------------------------------------
// Secondary powers, Overdrive & Power Cores
// ---------------------------------------------------------------------------

/// Secondary power (right-click) cooldown (seconds).
pub const SECONDARY_POWER_COOLDOWN_SECS: f32 = 7.0;
/// Secondary power energy cost.
pub const SECONDARY_POWER_ENERGY_COST: u8 = 20;
/// Overdrive buff duration (seconds) from an Overdrive Power Core.
pub const OVERDRIVE_DURATION_SECS: f32 = 8.0;
/// Power Core pickup lifetime before despawn (seconds).
pub const POWER_CORE_TTL_SECS: f32 = 25.0;
/// Power Core pickup magnet/collect radius (world units).
pub const POWER_CORE_PICKUP_RADIUS: f32 = 42.0;

// ---------------------------------------------------------------------------
// New boss-faction / evolution projectile damage & speed
// ---------------------------------------------------------------------------

/// Pyro-Sawyer Scorch Bolt.
pub const SCORCH_BOLT_DAMAGE: u16 = 24;
pub const SCORCH_BOLT_SPEED: f32 = 420.0;
/// Boss-faction spinning sawblade.
pub const BOSS_SAWBLADE_DAMAGE: u16 = 34;
pub const BOSS_SAWBLADE_SPEED: f32 = 360.0;
/// Bramble-thorn lance.
pub const THORN_LANCE_DAMAGE: u16 = 55;
pub const THORN_LANCE_SPEED: f32 = 620.0;
/// Chain-lightning arc bolt.
pub const ARC_BOLT_DAMAGE: u16 = 45;
pub const ARC_BOLT_SPEED: f32 = 680.0;
/// Gale chakram disc.
pub const GALE_CHAKRAM_DAMAGE: u16 = 48;
pub const GALE_CHAKRAM_SPEED: f32 = 540.0;

/// Lumberjack body collision radius.
pub const LUMBERJACK_RADIUS: f32 = TILE_SIZE * 0.45;
/// A* search range (tiles) for the Lumberjack faction.
pub const LUMBERJACK_PATHFIND_RANGE_TILES: i32 = 50;
/// Minimum simultaneous regular Lumberjacks ("always" present; DESIGN.md
/// caps the escalation at 16 via `MAX_REGULAR_LUMBERJACKS`).
/// Minimum simultaneous regular Lumberjacks (time & carbon baseline).
pub const MIN_REGULAR_LUMBERJACKS: u32 = 6;
/// Maximum simultaneous regular Lumberjacks (DESIGN.md §5.2: 2–16 active).
pub const MAX_REGULAR_LUMBERJACKS: u32 = 16;
/// Knockback: moveBy impulse decayed over this many ticks (`SPEC.md` §4.2).
pub const KNOCKBACK_TICKS: u32 = 6;
/// Knockback impulse magnitude relative to displacement (legacy `1.5×`).
pub const KNOCKBACK_FORCE_FACTOR: f32 = 1.5;
/// Lumberjack knockback push distance (world units, legacy feel).
pub const KNOCKBACK_DISTANCE: f32 = TILE_SIZE * 1.5;

// ---------------------------------------------------------------------------
// Deterministic luck systems (LORE.md §3 — Slavic folklore luck layer)
// ---------------------------------------------------------------------------

/// Lucky Critical Chops: chance a grown-tree chop crits (LORE.md §3.1).
pub const LUCKY_CRIT_CHANCE: f32 = 0.15;
/// Lucky Critical Chops: Wood/XP yield multiplier on a crit.
pub const LUCKY_CRIT_MULT: f32 = 2.5;
/// Firebird Feather: drop chance on tree fell and Lumberjack kill (§3.2).
pub const FIREBIRD_DROP_CHANCE: f32 = 0.10;
/// Firebird Frenzy duration (10s at 30 TPS).
pub const FIREBIRD_DURATION_TICKS: u64 = 300;
/// Firebird Frenzy move-speed bonus (+35%).
pub const FIREBIRD_SPEED_BONUS: f32 = 0.35;
/// Firebird Frenzy melee/chop damage bonus (+50%).
pub const FIREBIRD_DMG_BONUS: f32 = 0.50;
/// Hard cap on the total additive speed bonus (+50%, no Stalker runaway).
pub const SPEED_BONUS_CAP: f32 = 0.50;
/// Leshy's Lucky Stump: jackpot chance on overgrowth harvest (§3.3).
pub const STUMP_JACKPOT_CHANCE: f32 = 0.25;
/// Blessed Golden Sapling: chance on Slot 1 plant (§3.4).
pub const BLESSED_SAPLING_CHANCE: f32 = 0.08;

// ---------------------------------------------------------------------------
// Bots (DESIGN.md §5.1)
// ---------------------------------------------------------------------------

/// Total lobby size (humans + bots).
pub const LOBBY_SIZE: usize = 24;
/// Bot decision cadence: utility AI runs every N ticks (10 Hz).
pub const BOT_DECISION_INTERVAL_TICKS: u64 = 3;
/// Bot re-path cadence (`SPEC.md` §4.3: at most once per 30 ticks).
pub const BOT_REPATH_INTERVAL_TICKS: u64 = 30;
/// Bot retreat HP threshold (Raider personality `<30%`).
pub const BOT_RETREAT_HP_FRACTION: f32 = 0.30;
/// Bots gain a trickle of credits so they can buy pips mid-match.
pub const BOT_CREDIT_TRICKLE_PER_SEC: f32 = 1.0;

// ---------------------------------------------------------------------------
// A* pathfinding budget (SPEC.md §4.3)
// ---------------------------------------------------------------------------

/// Maximum A* searches resolved per tick.
pub const MAX_PATHFINDS_PER_TICK: usize = 32;
/// Maximum node expansions per A* search.
pub const A_STAR_MAX_ITERATIONS: u32 = 240;
/// 8-directional neighbor expansion cost for diagonal moves.
pub const SQRT_2: f32 = std::f32::consts::SQRT_2;

// ---------------------------------------------------------------------------
// World generation
// ---------------------------------------------------------------------------

/// Initial neutral Rocks scattered across the map (scaled from legacy 20 on a
/// 100×100 grid to 200×200, then to the 320×320 grid at the same density,
/// `09` §1.1).
pub const INITIAL_ROCK_COUNT: u32 = 564;
/// Initial neutral tree clusters seed the carbon economy (same 200×200
/// density on the 320×320 grid, `09` §1.1).
pub const INITIAL_WILD_TREE_COUNT: u32 = 650;
/// Overgrowth patches that grant biomass to the first harvester (same
/// 200×200 density on the 320×320 grid, `09` §1.1).
pub const INITIAL_OVERGROWTH_COUNT: u32 = 512;
/// Overgrowth biomass yield.
pub const OVERGROWTH_BIOMASS_YIELD: u16 = 15;
/// Overgrowth XP.
pub const OVERGROWTH_XP: u32 = 15;

// ---------------------------------------------------------------------------
// XP rewards (DESIGN.md §2.2)
// ---------------------------------------------------------------------------

pub const XP_PLANT: u32 = 10;
pub const XP_HARVEST: u32 = 18;
pub const XP_BUILD: u32 = 18;
pub const XP_KILL_LUMBERJACK: u32 = 40;
pub const XP_KILL_BRUTE: u32 = 150;
pub const XP_KILL_BULLDOZER: u32 = 400;
pub const XP_KILL_SPROUT: u32 = 100;
pub const XP_KILL_BOSS: u32 = 1_500;

/// Lumberjack death drops `(wood, biomass, credits)`.
pub fn lumberjack_drop(kind: green_tech_protocol::EntityKind) -> (u16, u16, u32) {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::RegularLumberjack => (20, 8, 20),
        EntityKind::ChainsawBrute => (40, 18, 45),
        EntityKind::BulldozerMech => (75, 35, 90),
        EntityKind::CeoPolluterBoss => (150, 80, 220),
        EntityKind::MegaLumberjack => (250, 140, 400),
        EntityKind::PyroSawyer => (25, 12, PYRO_SAWYER_CREDITS),
        EntityKind::ShieldHarvester => (45, 22, SHIELD_HARVESTER_CREDITS),
        _ => (0, 0, 0),
    }
}

/// Boss kills also reduce global carbon (`DESIGN.md` §5.2).
pub fn boss_carbon_relief(kind: green_tech_protocol::EntityKind) -> f32 {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::CeoPolluterBoss => 180.0,
        EntityKind::MegaLumberjack => 300.0,
        _ => 0.0,
    }
}

/// Emission rate of each Lumberjack-faction entity (`DESIGN.md` §5.2).
pub fn lumberjack_emission_per_sec(kind: green_tech_protocol::EntityKind) -> f32 {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::RegularLumberjack => LUMBERJACK_EMISSION_PER_SEC,
        EntityKind::ChainsawBrute => BRUTE_EMISSION_PER_SEC,
        EntityKind::BulldozerMech => BULLDOZER_EMISSION_PER_SEC,
        EntityKind::CeoPolluterBoss => CEO_EMISSION_PER_SEC,
        EntityKind::MegaLumberjack => MEGA_EMISSION_PER_SEC,
        EntityKind::PyroSawyer => PYRO_SAWYER_EMISSION_PER_SEC,
        EntityKind::ShieldHarvester => SHIELD_HARVESTER_EMISSION_PER_SEC,
        _ => 0.0,
    }
}

/// XP awarded for killing each Lumberjack-faction entity.
pub fn lumberjack_kill_xp(kind: green_tech_protocol::EntityKind) -> u32 {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::RegularLumberjack => XP_KILL_LUMBERJACK,
        EntityKind::ChainsawBrute => XP_KILL_BRUTE,
        EntityKind::BulldozerMech => XP_KILL_BULLDOZER,
        EntityKind::CeoPolluterBoss | EntityKind::MegaLumberjack => XP_KILL_BOSS,
        EntityKind::PyroSawyer => PYRO_SAWYER_XP,
        EntityKind::ShieldHarvester => SHIELD_HARVESTER_XP,
        _ => 0,
    }
}

/// Lumberjack melee attack cadence & damage per kind.
pub fn lumberjack_attack(kind: green_tech_protocol::EntityKind) -> (u16, f32) {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::RegularLumberjack => (LUMBERJACK_DAMAGE, LUMBERJACK_ATTACK_SECS),
        EntityKind::ChainsawBrute => (BRUTE_DAMAGE, BRUTE_ATTACK_SECS),
        EntityKind::BulldozerMech => (BULLDOZER_DAMAGE, BULLDOZER_ATTACK_SECS),
        EntityKind::CeoPolluterBoss => (CEO_MELEE_DAMAGE, 1.0),
        EntityKind::MegaLumberjack => (MEGA_DAMAGE, 1.0),
        EntityKind::PyroSawyer => (PYRO_SAWYER_DAMAGE, 1.2),
        EntityKind::ShieldHarvester => (SHIELD_HARVESTER_DAMAGE, 1.4),
        _ => (0, 1.0),
    }
}

/// Max HP per Lumberjack-faction kind.
pub fn lumberjack_hp(kind: green_tech_protocol::EntityKind) -> u16 {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::RegularLumberjack => LUMBERJACK_HP,
        EntityKind::ChainsawBrute => BRUTE_HP,
        EntityKind::BulldozerMech => BULLDOZER_HP,
        EntityKind::CeoPolluterBoss => CEO_HP,
        EntityKind::MegaLumberjack => MEGA_HP,
        EntityKind::PyroSawyer => PYRO_SAWYER_HP,
        EntityKind::ShieldHarvester => SHIELD_HARVESTER_HP,
        _ => 0,
    }
}

/// Base movement speed per Lumberjack-faction kind (units/s).
pub fn lumberjack_speed(kind: green_tech_protocol::EntityKind) -> f32 {
    use green_tech_protocol::EntityKind;
    match kind {
        EntityKind::RegularLumberjack => LUMBERJACK_SPEED,
        EntityKind::ChainsawBrute => BRUTE_SPEED,
        EntityKind::BulldozerMech => BULLDOZER_SPEED,
        EntityKind::CeoPolluterBoss => CEO_SPEED,
        EntityKind::MegaLumberjack => MEGA_SPEED,
        EntityKind::PyroSawyer => PYRO_SAWYER_SPEED,
        EntityKind::ShieldHarvester => SHIELD_HARVESTER_SPEED,
        _ => 0.0,
    }
}

/// Turret/Mortar per-player cap; Bio-line endgame classes build more.
pub const TURRET_CAP_BASE: u8 = 6;
pub const TURRET_CAP_BIO: u8 = 10;

/// Structure cap per class for stations and turrets.
pub fn structure_cap(player_class: SproutClass, slot: HotbarSlot) -> u8 {
    match (player_class, slot) {
        (SproutClass::BioArchitect, HotbarSlot::Slot2PoliceStation) => STATION_CAP_ARCHITECT,
        (_, HotbarSlot::Slot2PoliceStation) => STATION_CAP_BASE,
        // Eco-Turrets / Seed Mortars are capped: an uncapped turret rush
        // lets one player lock down the whole map. Bio line endgame
        // (Architect/Mogul) build more, other classes 6.
        (SproutClass::BioArchitect | SproutClass::EcoMogul, HotbarSlot::Slot5Turret) => {
            TURRET_CAP_BIO
        }
        (_, HotbarSlot::Slot5Turret) => TURRET_CAP_BASE,
        _ => u8::MAX,
    }
}

/// Building cost for a slot given the player's class (Bio line: -20%).
pub fn build_cost(slot: HotbarSlot, player_class: SproutClass) -> (u16, u16) {
    let wood = slot.wood_cost().unwrap_or(0);
    let biomass = slot.biomass_cost().unwrap_or(0);
    if player_class == SproutClass::BioEngineer
        || player_class == SproutClass::BioArchitect
        || player_class == SproutClass::EcoMogul
    {
        (
            ((wood as f32) * BIO_BUILD_COST_FACTOR).round() as u16,
            ((biomass as f32) * BIO_BUILD_COST_FACTOR).round() as u16,
        )
    } else {
        (wood, biomass)
    }
}

/// Wall HP given TECH pip count.
pub fn wall_hp(tech_pips: u8) -> u16 {
    if tech_pips >= 2 {
        POISON_WALL_HP
    } else {
        VINE_WALL_HP
    }
}

/// Solar energy output given TECH pips and active Smog Haze.
pub fn solar_energy_per_sec(tech_pips: u8, smog_active: bool) -> f32 {
    let base = if tech_pips >= 1 {
        SOLAR_ENERGY_PER_SEC_TECH1
    } else {
        SOLAR_ENERGY_PER_SEC
    };
    if smog_active {
        base * SOLAR_SMOG_OUTPUT_FACTOR
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// MOMENTUM_* — the unified additive momentum law (`02` §1.2, `05` §2.4).
// `WALK_SPEED` / `SPRINT_SPEED` above are NEVER edited by this block (C1).
// ---------------------------------------------------------------------------

/// Velocity retained per tick on the momentum channel.
pub const MOMENTUM_FRICTION: f32 = 0.78;
/// Hard cap on the additive momentum channel (u/s).
pub const MOMENTUM_CHANNEL_CAP: f32 = 480.0;
/// Composed-speed soft-cap onset (u/s).
pub const SOFT_CAP_ONSET: f32 = 480.0;
/// Composed-speed soft-cap slope (above-onset conversion rate).
pub const SOFT_CAP_SLOPE: f32 = 0.25;
/// Composed-speed asymptote (u/s).
pub const SPEED_ASYMPTOTE: f32 = 640.0;
/// Extra bleed while input opposes momentum.
pub const MOMENTUM_INPUT_BRAKE: f32 = 0.85;
/// Decay on impulses born from the player's own chain (hop-class, G5).
pub const IMPULSE_CHAIN_DECAY: f32 = 0.6;
/// Hostile impulse magnitudes (`02` §1.2 table): police laser / turret hit.
pub const IMPULSE_LASER: f32 = 330.0;
/// Spike wall contact.
pub const IMPULSE_SPIKE_WALL: f32 = 240.0;
/// Boss slam (Bulldozer Mech / Mega-Lumberjack), 6-tick telegraph.
pub const IMPULSE_BOSS_SLAM: f32 = 420.0;
/// Any-faction melee hit.
pub const IMPULSE_MELEE: f32 = 180.0;
/// Surf window: the impulse tick only (±60° input alignment).
pub const SURF_WINDOW_TICKS: u32 = 1;
/// Surf boost multiplier on the converted impulse.
pub const SURF_BOOST: f32 = 1.25;
/// Surf-tail friction (halved decay, ~9 ticks).
pub const SURF_TAIL_FRICTION: f32 = 0.89;
pub const SURF_TAIL_TICKS: u32 = 9;
/// Energy refunded for dashing into a live surf tail.
pub const SURF_DASH_ENERGY_REFUND: f32 = 10.0;
/// Thorn-Skip: fraction of SPRINT_SPEED × remaining-slow granted on break.
pub const THORN_SKIP_BONUS_FRAC: f32 = 0.25;
pub const THORN_SKIP_TAIL_TICKS: u32 = 18;
pub const THORN_SKIP_TAIL_FRICTION: f32 = 0.90;
/// Thorn-Skip lockout (one conversion per slow instance).
pub const THORN_SKIP_LOCKOUT_TICKS: u32 = 8;
/// Self-inflicted slows convert at 0.5×.
pub const THORN_SKIP_SELF_FRAC: f32 = 0.5;
/// Grove-Glide plant buffer (press-`1`-while-sprinting window).
pub const GROVE_GLIDE_BUFFER_TICKS: u32 = 6;
/// Grove-Glide streak bonus impulse (u/s, chain-class).
pub const GROVE_GLIDE_STREAK_BONUS: f32 = 30.0;
pub const GROVE_GLIDE_STREAK_THRESHOLD: u32 = 3;
/// Recoil-Glide: impulses doubled only while already ≥ this speed.
pub const RECOIL_GLIDE_THRESHOLD: f32 = 200.0;
pub const RECOIL_GLIDE_MULT: f32 = 2.0;
/// Flow State: tech window, speed floor, distinct-tech threshold.
pub const FLOW_WINDOW_TICKS: u64 = 90;
pub const FLOW_SPEED_FLOOR: f32 = 260.0;
pub const FLOW_TECH_COUNT: u8 = 3;
/// Flow chop-speed bonus (+15%: melee cd 0.5 → 0.425 s).
pub const FLOW_MELEE_CD_SECS: f32 = 0.425;

// ---------------------------------------------------------------------------
// TRAP_* — the binned trap law (`02` §1.7/§1.8, Errata #2)
// ---------------------------------------------------------------------------

/// Trigger floor: below this effective speed snares never fire.
pub const TRAP_TRIGGER_FLOOR: f32 = 260.0;
/// Bin 1 (260–320): CLIP — 1.0 s slow (0.4×), no root.
pub const TRAP_BIN1_MAX: f32 = 320.0;
pub const TRAP_BIN1_SLOW_SECS: f32 = 1.0;
pub const TRAP_BIN1_SLOW_FACTOR: f32 = 0.4;
/// Bin 2 (320–480): SNARE — 1.2 s root + 0.6 s slow + momentum zeroing.
pub const TRAP_BIN2_MAX: f32 = 480.0;
pub const TRAP_BIN2_ROOT_SECS: f32 = 1.2;
pub const TRAP_BIN2_SLOW_SECS: f32 = 0.6;
pub const TRAP_BIN2_SLOW_FACTOR: f32 = 0.5;
/// Bin 3 (> 480): SHATTER — 1.8 s root + momentum zeroing.
pub const TRAP_BIN3_ROOT_SECS: f32 = 1.8;
/// Root-immunity: 1.5× root duration (min 1.5 s) after any root ≥ 1 s.
pub const ROOT_IMMUNITY_MULT: f32 = 1.5;
pub const ROOT_IMMUNITY_MIN_SECS: f32 = 1.5;
/// Vine Snare: arm time, lifetime, per-player live cap, snap telegraph
/// (Erratum #2: 0.35 s = 11 ticks of audio/visual snap windup before the
/// root locks — Shimmering Stealth's honest tell).
pub const VINE_SNARE_ARM_TICKS: u64 = 12;
pub const VINE_SNARE_LIFETIME_SECS: f32 = 45.0;
pub const VINE_SNARE_MAX_LIVE: u32 = 2;
pub const VINE_SNARE_SNAP_TICKS: u64 = 11;
pub const VINE_SNARE_DAMAGE: u16 = 25;

// ---------------------------------------------------------------------------
// CHAIN_* — the Geometric Decay Law GDL-1 (`02` §3.1)
// ---------------------------------------------------------------------------

pub const CHAIN_DECAY: f32 = 0.6;
pub const MAX_CHAIN_DEPTH: u8 = 4;
/// (1 − 0.6^5) / 0.4 — asserted in `chain_budget`.
pub const CHAIN_CEILING_ANALYTIC: f32 = 2.3056;
/// One chain ≤ 85% of a target's max HP.
pub const CHAIN_BURST_CAP_FRAC: f32 = 0.85;
/// Self-feeding loop corollary (C1).
pub const CHAIN_ENV_DECAY: f32 = 0.85;
/// Global floor: below 1 effective point the chain ends.
pub const CHAIN_FLOOR: f32 = 1.0;
/// Ledger records older than this are pruned.
pub const CHAIN_RECORD_TTL_TICKS: u64 = 600;

// ---------------------------------------------------------------------------
// STYLE_* — the hidden Eco-Combo layer (`02` §4.1, Erratum #1)
// ---------------------------------------------------------------------------

/// 6.0 s chain window (180 ticks).
pub const STYLE_WINDOW_TICKS: u64 = 180;
/// Repeat-verb rhythm bonus, capped at `+0.10`.
pub const STYLE_RHYTHM_BONUS: f32 = 0.02;
pub const STYLE_RHYTHM_CAP: f32 = 0.10;
/// Max SSS map broadcasts per player per match.
pub const SSS_BROADCAST_MAX_PER_MATCH: u8 = 3;
/// SSS boss aggro pull (`02` §4.1.5) — targeting hint only, never a spawn
/// change (`observe_count` untouched, C2).
pub const SSS_BOSS_AGGRO_BONUS: f32 = 0.25;
/// Erratum #1: Eco-Combo escalation requires a hostile source or an active
/// threat within this many tiles.
pub const HOSTILE_THREAT_TILES: f32 = 10.0;

// ---------------------------------------------------------------------------
// COMBAT WINDOWS — Perfect Bloom, Axe-Parry (Erratum #4: 0.22 s / 7 ticks),
// Wall-Slam, Domino Timber (`02` §2)
// ---------------------------------------------------------------------------

pub const PERFECT_BLOOM_TICKS: u64 = 6;
pub const PERFECT_BLOOM_MULT: f32 = 1.5;
pub const PERFECT_BLOOM_ENERGY_REFUND: f32 = 0.5;
pub const PARRY_WINDOW_TICKS: u32 = 7;
pub const PARRY_ARC_COS: f32 = 0.707_106_77; // cos(45°)
pub const PARRY_SPEED_MULT: f32 = 1.25;
pub const PARRY_LOCKOUT_TICKS: u32 = 8;
pub const PARRY_REACH_TILES: f32 = 1.6;
pub const WALL_SLAM_THRESHOLD: f32 = 240.0;
pub const WALL_SLAM_DMG_AT_CAP: f32 = 55.0;
pub const WALL_SLAM_STUN_SECS: f32 = 0.5;
pub const WALL_SLAM_CREDIT_TICKS: u64 = 30;
pub const WALL_SLAM_WALL_DMG_FRAC: f32 = 0.25;
/// Bulldozer Mech slam reflection factor (onto the slammer).
pub const WALL_SLAM_MECH_REFLECT: f32 = 0.6;
pub const DOMINO_TELEGRAPH_TICKS: u64 = 36;
pub const DOMINO_CRUSH_TICKS: u64 = 9;
pub const DOMINO_AIM_TOLERANCE_COS: f32 = 0.866_025_4; // cos(30°)
pub const DOMINO_KNOCK_IMPULSE: f32 = 300.0;
pub const DOMINO_DAMAGE_MATURE: u16 = 60;
pub const DOMINO_DAMAGE_ANCIENT: u16 = 90;
pub const DOMINO_DAMAGE_GOLDEN: u16 = 120;
pub const DOMINO_CRUSH_TILES: f32 = 3.0;
/// Dominoed trunk drops only 50% wood (anti-farming balance).
pub const DOMINO_WOOD_FRAC: f32 = 0.5;

// ---------------------------------------------------------------------------
// BOUNTY / DEATH-DROP (`02` §4.3)
// ---------------------------------------------------------------------------

/// Heat tiers: Wanted / Hunted / Koschei's Most Wanted.
pub const BOUNTY_TIER_WANTED: f32 = 50.0;
pub const BOUNTY_TIER_HUNTED: f32 = 150.0;
pub const BOUNTY_TIER_MOST_WANTED: f32 = 400.0;
/// Idle heat decay: −10% per minute.
pub const HEAT_DECAY_PER_SEC: f32 = 0.1 / 60.0;
/// Death drops: 30% of carried Wood/Biomass/Credits (relic always).
pub const DEATH_DROP_RESOURCE_FRAC: f32 = 0.30;

// ---------------------------------------------------------------------------
// RELIC_* — Leshy's Curiosities frame (`03` §1)
// ---------------------------------------------------------------------------

pub const RELIC_GROUND_DESPAWN_SECS: f32 = 90.0;
pub const RELIC_PICKUP_RADIUS_TILES: f32 = 1.5;
/// "Break the Bargain" channel: 2 s rooted, interruptible by damage.
pub const BREAK_BARGAIN_SECS: f32 = 2.0;
pub const RELIC_TREE_FELL_CHANCE: f32 = 0.008;
pub const RELIC_BRUTE_KILL_CHANCE: f32 = 0.03;
pub const RELIC_CEO_KILL_CHANCE: f32 = 0.40;
/// Koschei's Hollow Needle: one death refusal per 30 s.
pub const NEEDLE_REFUSAL_COOLDOWN_TICKS: u64 = 900;
/// Needle refusal: survivor HP fraction, root, heat spike, cracks to shatter.
pub const NEEDLE_REFUSAL_HP_FRAC: f32 = 0.30;
pub const NEEDLE_REFUSAL_ROOT_SECS: f32 = 5.0;
pub const NEEDLE_REFUSAL_HEAT_SPIKE: f32 = 80.0;
pub const NEEDLE_CRACKS_TO_SHATTER: u8 = 5;
/// Lightning Jar: max stored charges.
pub const LIGHTNING_JAR_MAX_CHARGES: u8 = 3;
pub const LIGHTNING_JAR_BOLT_DAMAGE_PER_CHARGE: u16 = 80;
pub const LIGHTNING_JAR_BOLT_RANGE_TILES: f32 = 12.0;
/// Lightning Jar: +15% damage taken from electrical sources while storing.
pub const LIGHTNING_JAR_ELEC_VULN: f32 = 0.15;
/// Midnight Fern: strain-bloom chance on plant.
pub const MIDNIGHT_FERN_BLOOM_CHANCE: f32 = 0.30;
/// Midnight Fern: XP stolen per strain bloom + max-HP cost (floor 40).
pub const MIDNIGHT_FERN_XP_COST: u32 = 25;
pub const MIDNIGHT_FERN_HP_COST: u16 = 10;
pub const MIDNIGHT_FERN_HP_FLOOR: u16 = 40;
/// Stump jackpot: chance the 25% jackpot awards a relic instead (`03` §1.1).
pub const STUMP_JACKPOT_RELIC_CHANCE: f32 = 0.20;
/// Firebird Feather holder: Frenzy drop chance 10% -> 20% (relic_02).
pub const FIREBIRD_FEATHER_DROP_CHANCE: f32 = 0.20;
/// Firebird Feather ember trail: radius, enemy DPS, ally HPS (relic_02).
pub const EMBER_TRAIL_RADIUS_TILES: f32 = 2.0;
pub const EMBER_TRAIL_ENEMY_DPS: u16 = 8;
pub const EMBER_TRAIL_ALLY_HPS: u16 = 5;
/// Witch's Toll: gate radius / lifetime / leash / tax / rent (relic_05).
pub const TOLLGATE_RADIUS_TILES: f32 = 3.0;
pub const TOLLGATE_LIFETIME_SECS: f32 = 60.0;
pub const TOLLGATE_LEASH_TILES: f32 = 8.0;
pub const TOLLGATE_TAX_FRAC: f32 = 0.15;
pub const TOLLGATE_RENT_INTERVAL_TICKS: u64 = 300;
/// Witch's Toll debt collection at zero credits (wood/s).
pub const TOLLGATE_WOOD_DEBT_PER_SEC: u16 = 5;
/// Echoing Acorn: echo delay / energy cost / strength (relic_04).
pub const ECHO_DELAY_TICKS: u64 = 30;
pub const ECHO_ENERGY_COST: f32 = 10.0;
pub const ECHO_AMP: f32 = 0.6;
/// Hourglass Bark: personal cooldown time factor (relic_06).
pub const HOURGLASS_CD_FACTOR: f32 = 0.7;
/// Bottled Acid Cloud carried aura radius (relic_07).
pub const ACID_CLOUD_RADIUS_TILES: f32 = 3.0;
/// Singing Birch Bark chord law (relic_09).
pub const CHORD_NOTE_WINDOW_TICKS: u64 = 90;
pub const CHORD_NOTES_REQUIRED: u8 = 3;
pub const CHORD_RADIUS_TILES: f32 = 4.0;
pub const CHORD_DAMAGE: u16 = 60;
/// Mirror of Vodyanoy reflection law (relic_12).
pub const MIRROR_REFLECT_FRAC: f32 = 0.6;
pub const MIRROR_TAKEN_FRAC: f32 = 0.7;
pub const MIRROR_REFLECT_RANGE_TILES: f32 = 6.0;
/// Rusalka's Silk Ribbon tangle law (relic_15).
pub const RIBBON_TANGLE_ROOT_SECS: f32 = 1.0;
pub const RIBBON_TANGLE_DRAG_TILES: f32 = 2.0;
pub const RIBBON_TANGLE_COOLDOWN_TICKS: u64 = 90;
/// Domovoi's Hearth-Debt (relic_14): repair / sulk / rent.
pub const HEARTH_REPAIR_PER_SEC: u16 = 2;
pub const HEARTH_SULK_SECS: f32 = 60.0;
pub const HEARTH_RENT_INTERVAL_TICKS: u64 = 900;
/// Leshy's Compass on-path speed rider (relic_03).
pub const COMPASS_SPEED_BONUS: f32 = 0.12;
pub const COMPASS_BEARING_COS: f32 = 0.866_025_4; // cos(30°)
/// Chainsaw Tooth cleave: extra-target wood bonus (relic_08).
pub const CHAINSAW_CLEAVE_WOOD: u16 = 1;
/// Koschei's Hollow Needle: max HP halved while held.
pub const NEEDLE_MAX_HP_FRAC: f32 = 0.5;

// ---------------------------------------------------------------------------
// STRAIN_* — Grove Genetics (`03` §2, Erratum #5 chunk cap)
// ---------------------------------------------------------------------------

/// Pair roll once per 10 s of co-existence.
pub const STRAIN_BREED_CHANCE: f32 = 0.06;
pub const STRAIN_BREED_INTERVAL_TICKS: u64 = 300;
/// Max 6 live strains per player.
pub const STRAIN_CAP_PER_PLAYER: usize = 6;
/// Max 3 strains per 16×16-tile region.
pub const STRAIN_CAP_PER_REGION: usize = 3;
pub const STRAIN_REGION_TILES: u16 = 16;
/// Erratum #5: sapling density cap per 5×5 tile chunk so Offensive
/// Terraforming + Echoing Acorn cannot lock lanes or thrash the A* queue.
pub const SAPLING_CHUNK_SIZE: u16 = 5;
pub const SAPLING_CHUNK_CAP: usize = 6;
/// Pair adjacency (Chebyshev tiles, center-to-center).
pub const STRAIN_PAIR_TILES: f32 = 2.0;

// ---------------------------------------------------------------------------
// CRYPTID_* — the Cryptid Director (`03` §3)
// ---------------------------------------------------------------------------

pub const CRYPTID_MAX_ACTIVE: usize = 3;
/// Never spawns within 20 tiles of any player (anti-camp invariant 2).
pub const CRYPTID_SPAWN_MIN_DIST_TILES: f32 = 20.0;
/// Per-kind cooldown floor after despawn (90 s).
pub const CRYPTID_KIND_COOLDOWN_TICKS: u64 = 2700;
/// Secondary contacts grant XP only (40).
pub const CRYPTID_XP: u32 = 40;
/// Director evaluation cadence.
pub const CRYPTID_EVAL_INTERVAL_TICKS: u64 = 30;

// ---------------------------------------------------------------------------
// HYBRID_* — secret evolutions (`03` §4)
// ---------------------------------------------------------------------------

/// Hybrid offer expiry (6 s whisper window).
pub const HYBRID_OFFER_EXPIRY_TICKS: u64 = 180;
/// Storm-Warden: parries needed during one Acid Rain event.
pub const STORMWARDEN_PARRY_STREAK: u8 = 7;
/// Iron-Sapling: own boss-faction killing blows needed.
pub const IRONSAPLING_BOSS_KILLS: u8 = 3;
/// Yaga's Apprentice: distinct own strains alive simultaneously.
pub const APPRENTICE_STRAINS: u8 = 3;
/// Blight-Root: distinct poisoned victims in one window.
pub const BLIGHTROOT_POISON_HOPS: u8 = 5;

// ---------------------------------------------------------------------------
// BOSS_THEATRE_* — multi-phase bosses, micro-fever, catastrophe justice
// (`04` Part 2, Erratum #3)
// ---------------------------------------------------------------------------

pub const CEO_P2_HP_FRAC: f32 = 0.5;
pub const MEGA_P2_HP_FRAC: f32 = 0.4;
/// Phase transition channel: invulnerable + rooted + loud.
pub const PHASE_CHANNEL_SECS: f32 = 2.0;
/// Parried Mega cleave stagger (rooted, damage amp below).
pub const BOSS_STAGGER_SECS: f32 = 2.5;
pub const BOSS_STAGGER_AMP: f32 = 2.5;
/// Boss bark rate cap: 1 line / 1.5 s.
pub const BOSS_BARK_MIN_INTERVAL_TICKS: u64 = 45;
/// Local Micro-Fever Pockets (Erratum #3): 18-tile radius overlay, ±4°C cap.
pub const MICRO_FEVER_RADIUS_TILES: f32 = 18.0;
pub const MICRO_FEVER_MAX_DELTA: f32 = 4.0;
/// Mega phase-2 furnace local fever rate.
pub const BOSS_FURNACE_FEVER_PER_SEC: f32 = 0.8;
/// Charcoal Bonsai / Frost-Pine aura fever rates.
pub const BONSAI_FEVER_PER_SEC: f32 = 1.0;
pub const FROSTPINE_COOL_PER_SEC: f32 = 0.5;
/// Catastrophe firestorm: the top half of emitters' structures take full
/// DPS, the bottom half half-DPS (Anti-Polluter Justice, Erratum #3).
pub const JUSTICE_FULL_DAMAGE_SHARE: f64 = 0.5;

// --- Boss Theatre Three-Tell telegraphs & parry (04 §2.2, 05 §2.5) -----

/// Mega cleave wind-up: white cone decal fill time before the swing.
pub const CLEAVE_TELEGRAPH_SECS: f32 = 1.0;
/// Axe-parry window: the last 0.3 s of the cleave telegraph glows.
pub const PARRY_WINDOW_SECS: f32 = 0.3;
/// CEO mortar impact diamond decal fill time.
pub const MORTAR_DECAL_SECS: f32 = 1.2;
/// Mega directional topple kill zone (facing rectangle) + damage.
pub const MEGA_TOPPLE_RANGE_TILES: f32 = 3.5;
pub const MEGA_TOPPLE_DAMAGE: u16 = 45;
/// Mega shockwave ring radius + damage (fell half-HP trees it crosses).
pub const MEGA_SHOCKWAVE_RADIUS_TILES: f32 = 9.0;
pub const MEGA_SHOCKWAVE_DAMAGE: u16 = 35;
/// Underdog "Avenger" pip: +25% damage to the Mega (04 §2.3.5).
pub const AVENGER_BOSS_DMG_BONUS: f32 = 0.25;

// --- Catastrophe clutch hooks (04 §2.3.6) -------------------------------

/// Carbon Kill-Relay: polluter-kill carbon relief multiplier during the
/// 30 s window (boss relief doubles; non-boss polluters pay a share too).
pub const CATACLYSM_KILL_RELIEF_MULT: f32 = 2.0;
/// Non-boss polluter relief = emission rate × this window (seconds).
pub const KILL_RELIEF_EMISSION_WINDOW_SECS: f32 = 10.0;
/// The Great Planting: sequestration multiplier during Catastrophe.
pub const GREAT_PLANTING_SEQUESTER_MULT: f32 = 3.0;

// --- Cooling Ley-Nodes / Ley-Springs (04 §2.3.6) -------------------------

pub const LEY_NODE_COUNT: u8 = 5;
pub const LEY_NODE_CARBON_RELIEF: f32 = 150.0;
/// Ley-Node capture channel (rooted, loud, contested).
pub const LEY_CHANNEL_SECS: f32 = 3.0;
/// Adjacency attune time before the channel arms.
pub const LEY_ATTUNE_SECS: f32 = 1.5;
/// Capturer's Gaia-Bloom-grade personal aura duration.
pub const LEY_AURA_SECS: f32 = 10.0;
/// Ley-Spring planting: biomass cost, carbon/s, lifetime.
pub const LEY_SPRING_BIOMASS_COST: u16 = 10;
pub const LEY_SPRING_CARBON_PER_SEC: f32 = 3.0;
pub const LEY_SPRING_LIFETIME_SECS: f32 = 60.0;

// --- Fever micro-objectives (04 §2.3.1–§2.3.4) ---------------------------

/// Pollen Clouds (Gaia Bloom).
pub const POLLEN_CLOUD_COUNT: u8 = 5;
pub const POLLEN_CLOUD_RADIUS_TILES: f32 = 3.0;
pub const POLLEN_CLOUD_LIFETIME_SECS: f32 = 20.0;
pub const POLLEN_ATTUNE_SECS: f32 = 2.0;
pub const POLLEN_WOOD: u16 = 15;
pub const POLLEN_CREDITS: f32 = 20.0;
pub const POLLEN_SPEED_BONUS: f32 = 0.15;
pub const POLLEN_SPEED_SECS: f32 = 10.0;
/// Temperate Lucky Stump nodes.
pub const TEMPERATE_STUMP_NODES: u8 = 3;
/// Guild Smog Bellows Towers.
pub const SMOG_TOWER_COUNT: u8 = 3;
pub const SMOG_TOWER_HP: u16 = 350;
pub const SMOG_TOWER_EMISSION_PER_SEC: f32 = 1.5;
pub const SMOG_TOWER_CARBON_RELIEF: f32 = 60.0;
pub const SMOG_TOWER_CREDIT_REWARD: f32 = 40.0;
pub const SMOG_TOWER_REWARD_RADIUS_TILES: f32 = 6.0;
/// Rainshield Constellation crystals (Acid Rain).
pub const RAINSHIELD_CRYSTAL_COUNT: u8 = 5;
pub const RAINSHIELD_CRYSTAL_HP: u16 = 200;
pub const RAINSHIELD_DURATION_SECS: f32 = 60.0;
pub const RAINSHIELD_UMBRELLA_TILES: f32 = 4.0;

// --- Cryptid reactive behaviors (03 §3.2 speeds) -------------------------

/// Zhar-Ptitsa flee speed (uncatchable by sprint).
pub const FIREBIRD_FLEE_SPEED: f32 = 400.0;
/// Albino Stag flee-from-noise speed.
pub const STAG_FLEE_SPEED: f32 = 360.0;
/// Baba Yaga's hut stroll speed toward the map center.
pub const YAGA_HUT_STROLL_SPEED: f32 = 60.0;
/// Koschei's Duck waddle speed.
pub const KOSCHEI_DUCK_WADDLE_SPEED: f32 = 90.0;
/// Golden Beetle Swarm grazing speed.
pub const BEETLE_SWARM_SPEED: f32 = 120.0;
/// Rusalka song-ring drag (u/s toward her).
pub const RUSALKA_PULL_SPEED: f32 = 30.0;
/// Rusalka song ring radius (tiles).
pub const RUSALKA_RING_TILES: f32 = 10.0;
/// Vodyanoy whirlpool drag (u/s toward the eye).
pub const VODYANOY_PULL_SPEED: f32 = 40.0;
/// Vodyanoy drown zone (non-boss Lumberjacks drown inside).
pub const VODYANOY_DROWN_TILES: f32 = 2.5;
/// Meteor Crater residual fire DPS + radius.
pub const METEOR_CRATER_DPS: u16 = 20;
pub const METEOR_CRATER_RADIUS_TILES: f32 = 4.0;
/// Sirin's Sorrow: energy-regen halved inside her 10-tile song.
pub const SIRIN_ENERGY_DRAIN_PER_SEC: f32 = 1.5;
pub const SIRIN_SONG_TILES: f32 = 10.0;
/// Leshy's Shadow mirrors the host at a 2 s delay.
pub const LESHY_SHADOW_DELAY_TICKS: usize = 60;

/// Sapling stage duration given GROVE pips and Gaia Bloom.
pub fn sapling_growth_secs(grove_pips: u8, gaia_bloom: bool) -> f32 {
    let base = if grove_pips >= 1 {
        TreeStage::GROVE_PIP1_GROWTH_SECS
    } else {
        TreeStage::SAPLING_GROWTH_SECS
    };
    if gaia_bloom {
        base / GAIA_GROWTH_FACTOR
    } else {
        base
    }
}
