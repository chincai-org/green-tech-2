//! All numeric tunables for the simulation core, transcribed from
//! `DESIGN.md` §2–§5 and `SPEC.md` §4. One place to read (and, if ever
//! needed, re-balance) every gameplay constant.

use green_tech_protocol::{
    HotbarSlot, SproutClass, TreeStage, CARBON_MAX, CARBON_START, GRID_WIDTH, TICK_RATE, TILE_SIZE,
};

/// Simulation timestep in seconds (`30 TPS`, `SPEC.md` §4.1).
pub const DT: f32 = 1.0 / (TICK_RATE as f32);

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
pub const SHRINE_HEAL_PER_SEC: f32 = 8.0;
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
/// Bio-Architect structure caps: turret `2 -> 4`, station `3 -> 5`.
pub const TURRET_CAP_BASE: u8 = 2;
pub const TURRET_CAP_ARCHITECT: u8 = 4;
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
/// Bio-Engineer EMP Vine-Net: stun radius / duration.
pub const EMP_NET_RADIUS_TILES: f32 = 5.0;
pub const EMP_NET_STUN_SECS: f32 = 2.5;
/// Bulldozer Mech is stunned 3s by EMP (`DESIGN.md` §5.2).
pub const EMP_BULLDOZER_STUN_SECS: f32 = 3.0;
/// Eco-Mogul EMP overcharge (+50% friendly turret fire rate).
pub const EMP_OVERCHARGE_FACTOR: f32 = 0.5;
/// Warden Overgrowth: instantly matures Saplings in 5-tile radius + 35 HP heal.
pub const OVERGROWTH_RADIUS_TILES: f32 = 5.0;
pub const OVERGROWTH_HEAL: u16 = 35;
/// Dash / Razor Dash speed multiplier and duration; dash i-frames.
pub const DASH_SPEED_MULTIPLIER: f32 = 3.0;
pub const RAZOR_DASH_DAMAGE: u16 = 45;
pub const DASH_DURATION_SECS: f32 = 0.35;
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
/// Base carbon emission rate (`1.5/s`, `DESIGN.md` §2.4).
pub const BASE_CARBON_EMISSION_PER_SEC: f32 = 1.5;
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

/// Lumberjack body collision radius.
pub const LUMBERJACK_RADIUS: f32 = TILE_SIZE * 0.45;
/// A* search range (tiles) for the Lumberjack faction.
pub const LUMBERJACK_PATHFIND_RANGE_TILES: i32 = 50;
/// Minimum simultaneous regular Lumberjacks ("always" present; DESIGN.md
/// caps the escalation at 16 via `MAX_REGULAR_LUMBERJACKS`).
/// Minimum simultaneous regular Lumberjacks (time & carbon baseline).
pub const MIN_REGULAR_LUMBERJACKS: u32 = 4;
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
/// 100×100 grid to 200×200).
pub const INITIAL_ROCK_COUNT: u32 = 220;
/// Initial neutral tree clusters seed the carbon economy.
pub const INITIAL_WILD_TREE_COUNT: u32 = 750;
/// Overgrowth patches that grant biomass to the first harvester.
pub const INITIAL_OVERGROWTH_COUNT: u32 = 200;
/// Overgrowth biomass yield.
pub const OVERGROWTH_BIOMASS_YIELD: u16 = 15;
/// Overgrowth XP.
pub const OVERGROWTH_XP: u32 = 15;

// ---------------------------------------------------------------------------
// XP rewards (DESIGN.md §2.2)
// ---------------------------------------------------------------------------

pub const XP_PLANT: u32 = 18;
pub const XP_HARVEST: u32 = 35;
pub const XP_BUILD: u32 = 35;
pub const XP_KILL_LUMBERJACK: u32 = 65;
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
        _ => 0.0,
    }
}

/// Structure cap per class for stations and turrets.
pub fn structure_cap(player_class: SproutClass, slot: HotbarSlot) -> u8 {
    match (player_class, slot) {
        (SproutClass::BioArchitect, HotbarSlot::Slot2PoliceStation) => STATION_CAP_ARCHITECT,
        (_, HotbarSlot::Slot2PoliceStation) => STATION_CAP_BASE,
        (SproutClass::BioArchitect, HotbarSlot::Slot5Turret) => TURRET_CAP_ARCHITECT,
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
