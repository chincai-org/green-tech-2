//! Green Tech 2: Eco-Wars — shared wire protocol, DTOs, enums, and the persistent
//! store SKU catalog. Every message crossing the `/ws` WebSocket boundary, the
//! `/api/*` REST surface, or the SQLite persistence layer is strongly typed here
//! (see `SPEC.md` §3 and `DESIGN.md`).
//!
//! Wire format: WebSocket frames serialize as JSON (`serde_json`) with
//! `snake_case` internally-tagged enums, or as compact MessagePack (`rmp_serde`).

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Core identifiers
// ---------------------------------------------------------------------------

pub type EntityId = u64;
pub type PlayerId = u64;

/// Grid dimensions from `SPEC.md` §4.1 / `09` §1.1 (320×320 tiles, 64 units/tile,
/// 30 TPS): the legacy 200×200 Heartland embedded at tile offset `(+56, +56)`.
pub const GRID_WIDTH: u16 = 320;
pub const GRID_HEIGHT: u16 = 320;
pub const TILE_SIZE: f32 = 64.0;
pub const TICK_RATE: u16 = 30;

/// Maximum playable level (XP curve extended to level 30 for longer match
/// pacing; evolution gates top out at 15, `DESIGN.md` §2.2/§4).
pub const MAX_LEVEL: u8 = 30;

/// Evolution gates at levels 5, 10, 15 (`DESIGN.md` §4).
pub const EVOLUTION_LEVELS: [u8; 3] = [5, 10, 15];

// ---------------------------------------------------------------------------
// Hotbar (5-slot) — DESIGN.md §3.1
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HotbarSlot {
    Slot1Sapling = 0,       // Key 1 or T
    Slot2PoliceStation = 1, // Key 2 or P
    Slot3SolarPanel = 2,    // Key 3
    Slot4Wall = 3,          // Key 4 or R (Spike Wall / Vine Wall / Poison Thorn)
    Slot5Turret = 4,        // Key 5 (Eco-Turret / Seed Mortar)
}

impl HotbarSlot {
    pub const ALL: [HotbarSlot; 5] = [
        HotbarSlot::Slot1Sapling,
        HotbarSlot::Slot2PoliceStation,
        HotbarSlot::Slot3SolarPanel,
        HotbarSlot::Slot4Wall,
        HotbarSlot::Slot5Turret,
    ];

    /// Zero-based slot index (matches the wire discriminant).
    pub fn index(self) -> u8 {
        self as u8
    }

    /// Base wood cost (`DESIGN.md` §3.1). Returns `None` for the Sapling upgrade
    /// path, whose costs depend on target tree stage; see [`TreeStage::upgrade_cost`].
    pub fn wood_cost(self) -> Option<u16> {
        match self {
            HotbarSlot::Slot1Sapling => Some(2),
            HotbarSlot::Slot2PoliceStation => Some(50),
            HotbarSlot::Slot3SolarPanel => Some(25),
            HotbarSlot::Slot4Wall => Some(12),
            HotbarSlot::Slot5Turret => Some(70),
        }
    }

    /// Base biomass cost (`DESIGN.md` §3.1).
    pub fn biomass_cost(self) -> Option<u16> {
        match self {
            HotbarSlot::Slot1Sapling => Some(0),
            HotbarSlot::Slot2PoliceStation => Some(0),
            HotbarSlot::Slot3SolarPanel => Some(10),
            HotbarSlot::Slot4Wall => Some(4),
            HotbarSlot::Slot5Turret => Some(30),
        }
    }

    /// Placement cooldown in seconds (`DESIGN.md` §3.1).
    pub fn cooldown_secs(self) -> f32 {
        match self {
            HotbarSlot::Slot1Sapling => 0.15,
            HotbarSlot::Slot2PoliceStation => 0.4,
            HotbarSlot::Slot3SolarPanel => 0.3,
            HotbarSlot::Slot4Wall => 0.15,
            HotbarSlot::Slot5Turret => 0.4,
        }
    }

    /// Structure HP for placed buildings; Saplings use [`TreeStage`] HP.
    pub fn structure_hp(self) -> Option<u16> {
        match self {
            HotbarSlot::Slot1Sapling => None,
            HotbarSlot::Slot2PoliceStation => Some(400), // SWAT 650 / Outpost per LAW pips
            HotbarSlot::Slot3SolarPanel => Some(220),
            HotbarSlot::Slot4Wall => Some(450), // 700 with TECH pip 2
            HotbarSlot::Slot5Turret => Some(350),
        }
    }

    /// Human-readable item name (used for HUD cost tags and validation errors).
    pub fn name(self) -> &'static str {
        match self {
            HotbarSlot::Slot1Sapling => "Sapling / Tree",
            HotbarSlot::Slot2PoliceStation => "Police Station",
            HotbarSlot::Slot3SolarPanel => "Solar Capacitor",
            HotbarSlot::Slot4Wall => "Vine / Spike Wall",
            HotbarSlot::Slot5Turret => "Eco-Turret / Mortar",
        }
    }
}

// ---------------------------------------------------------------------------
// Side-box tech tree — DESIGN.md §3.2
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TechBranch {
    Grove = 0, // Row 1 in side-box (3 pips)
    Law = 1,   // Row 2 in side-box (3 pips)
    Tech = 2,  // Row 3 in side-box (3 pips)
}

impl TechBranch {
    pub const ALL: [TechBranch; 3] = [TechBranch::Grove, TechBranch::Law, TechBranch::Tech];

    /// Carbon Credit cost of buying pip `pip` (1..=3) in this branch.
    /// Pip 1 = 40, Pip 2 = 80, Pip 3 = 140 (`DESIGN.md` §3.2).
    pub fn pip_cost(pip: u8) -> Option<u32> {
        match pip {
            1 => Some(40),
            2 => Some(80),
            3 => Some(140),
            _ => None,
        }
    }

    /// Cost of the next pip given how many pips are already unlocked (0..=2).
    /// Returns `None` when the branch is fully unlocked (3 pips).
    pub fn next_pip_cost(unlocked: u8) -> Option<u32> {
        Self::pip_cost(unlocked + 1)
    }

    pub fn name(self) -> &'static str {
        match self {
            TechBranch::Grove => "GROVE",
            TechBranch::Law => "LAW",
            TechBranch::Tech => "TECH",
        }
    }
}

// ---------------------------------------------------------------------------
// Sprout classes — DESIGN.md §4
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SproutClass {
    Sproutling, // Levels 1-4
    // Level 5 Evolution Gate
    Warden,
    BioEngineer,
    Raider,
    // Level 10 Evolution Gate
    GroveWarden,
    BioArchitect,
    Stalker,
    // Level 15 Evolution Gate
    GaiaTitan,
    EcoMogul,
    ApexStalker,
}

impl SproutClass {
    /// Evolution tier: 0 = base, 1 = level-5 classes, 2 = level-10, 3 = level-15.
    pub fn tier(self) -> u8 {
        match self {
            SproutClass::Sproutling => 0,
            SproutClass::Warden | SproutClass::BioEngineer | SproutClass::Raider => 1,
            SproutClass::GroveWarden | SproutClass::BioArchitect | SproutClass::Stalker => 2,
            SproutClass::GaiaTitan | SproutClass::EcoMogul | SproutClass::ApexStalker => 3,
        }
    }

    /// Minimum level required for this class (`DESIGN.md` §4 evolution gates).
    pub fn min_level(self) -> u8 {
        match self.tier() {
            0 => 1,
            1 => 5,
            2 => 10,
            _ => 15,
        }
    }

    /// Classes the player may evolve into when reaching the given evolution level
    /// (5, 10, or 15). Empty for all other levels.
    pub fn evolution_options(level: u8) -> &'static [SproutClass] {
        match level {
            5 => &[
                SproutClass::Warden,
                SproutClass::BioEngineer,
                SproutClass::Raider,
            ],
            10 => &[
                SproutClass::GroveWarden,
                SproutClass::BioArchitect,
                SproutClass::Stalker,
            ],
            15 => &[
                SproutClass::GaiaTitan,
                SproutClass::EcoMogul,
                SproutClass::ApexStalker,
            ],
            _ => &[],
        }
    }

    /// Validates an evolution choice: `current` must live in the tier directly
    /// below `target`, i.e. the standard Guardian / Bio / Stalker lineage of
    /// `DESIGN.md` §4. `Sproutling` may evolve into any tier-1 class.
    pub fn is_valid_evolution(current: SproutClass, target: SproutClass) -> bool {
        match current {
            SproutClass::Sproutling => target.tier() == 1,
            SproutClass::Warden => target == SproutClass::GroveWarden,
            SproutClass::BioEngineer => target == SproutClass::BioArchitect,
            SproutClass::Raider => target == SproutClass::Stalker,
            SproutClass::GroveWarden => target == SproutClass::GaiaTitan,
            SproutClass::BioArchitect => target == SproutClass::EcoMogul,
            SproutClass::Stalker => target == SproutClass::ApexStalker,
            // Tier-3 classes are terminal.
            SproutClass::GaiaTitan | SproutClass::EcoMogul | SproutClass::ApexStalker => false,
        }
    }

    /// Class display name for HUD / evolution banners.
    pub fn name(self) -> &'static str {
        match self {
            SproutClass::Sproutling => "Sproutling",
            SproutClass::Warden => "Warden",
            SproutClass::BioEngineer => "Bio-Engineer",
            SproutClass::Raider => "Raider",
            SproutClass::GroveWarden => "Grove Warden",
            SproutClass::BioArchitect => "Bio-Architect",
            SproutClass::Stalker => "Woodland Stalker",
            SproutClass::GaiaTitan => "Gaia Titan",
            SproutClass::EcoMogul => "Eco-Mogul",
            SproutClass::ApexStalker => "Apex Stalker",
        }
    }

    /// Combat stats `(max_hp, melee_damage)` (300 base HP for Sproutling).
    pub fn base_stats(self) -> (u16, u16) {
        match self {
            SproutClass::Sproutling => (300, 40),
            SproutClass::Warden => (420, 45),
            SproutClass::BioEngineer => (370, 40),
            SproutClass::Raider => (350, 55),
            SproutClass::GroveWarden => (560, 55),
            SproutClass::BioArchitect => (480, 45),
            SproutClass::Stalker => (440, 65),
            SproutClass::GaiaTitan => (800, 75),
            SproutClass::EcoMogul => (640, 55),
            SproutClass::ApexStalker => (560, 80),
        }
    }

    /// Legacy melee/chop base power (kept separate from `base_stats().0` max HP
    /// so raising player base HP to 300 doesn't triple melee/chop damage).
    pub const fn melee_power(self) -> u16 {
        match self {
            SproutClass::Sproutling => 100,
            SproutClass::Warden => 160,
            SproutClass::BioEngineer => 135,
            SproutClass::Raider => 125,
            SproutClass::GroveWarden => 240,
            SproutClass::BioArchitect => 200,
            SproutClass::Stalker => 180,
            SproutClass::GaiaTitan => 380,
            SproutClass::EcoMogul => 300,
            SproutClass::ApexStalker => 250,
        }
    }

    /// Ability cooldown in seconds for the class's Space ability (`DESIGN.md` §4).
    pub fn ability_cooldown_secs(self) -> f32 {
        match self {
            SproutClass::Sproutling => 6.0,   // Dash
            SproutClass::Warden => 14.0,      // Overgrowth
            SproutClass::BioEngineer => 15.0, // EMP Vine-Net
            SproutClass::Raider => 8.0,       // Razor Dash
            // Tier-2/3 upgrade the inherited ability; cooldown preserved.
            SproutClass::GroveWarden => 14.0,
            SproutClass::BioArchitect => 15.0,
            SproutClass::Stalker => 8.0,
            SproutClass::GaiaTitan => 14.0, // Titan Stomp
            SproutClass::EcoMogul => 15.0,
            SproutClass::ApexStalker => 8.0,
        }
    }

    /// Gaia Titan is the only knockback-immune class (`SPEC.md` §4.2).
    pub fn knockback_immune(self) -> bool {
        matches!(self, SproutClass::GaiaTitan)
    }
}

// ---------------------------------------------------------------------------
// Climate — DESIGN.md §2.4 / §2.5
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClimateEvent {
    GaiaBloom,          // <= 16.5 C
    Cool,               // 16.5 C - 20.5 C
    SmogHaze,           // >= 20.5 C
    AcidRain,           // >= 23.5 C
    MegaLumberjackBoss, // >= 26.0 C (spawns Mega-Lumberjack)
    ClimateCatastrophe, // >= 28.5 C (30s evacuation countdown)
}

impl ClimateEvent {
    /// Temperature threshold above which this event activates (`DESIGN.md` §2.5).
    /// Gaia Bloom is the only sub-threshold event (`<= 16.5 C`).
    pub fn temperature_threshold(self) -> f32 {
        match self {
            ClimateEvent::GaiaBloom => 16.5,
            ClimateEvent::Cool => 16.5,
            ClimateEvent::SmogHaze => 20.5,
            ClimateEvent::AcidRain => 23.5,
            ClimateEvent::MegaLumberjackBoss => 26.0,
            ClimateEvent::ClimateCatastrophe => 28.5,
        }
    }

    /// Resolves the active climate event for a global temperature
    /// (`DESIGN.md` §2.5 table; thresholds are inclusive at the boundary).
    pub fn for_temperature(temp_c: f32) -> ClimateEvent {
        if temp_c <= 16.5 {
            ClimateEvent::GaiaBloom
        } else if temp_c < 20.5 {
            ClimateEvent::Cool
        } else if temp_c < 23.5 {
            ClimateEvent::SmogHaze
        } else if temp_c < 26.0 {
            ClimateEvent::AcidRain
        } else if temp_c < 28.5 {
            ClimateEvent::MegaLumberjackBoss
        } else {
            ClimateEvent::ClimateCatastrophe
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ClimateEvent::GaiaBloom => "Gaia Bloom",
            ClimateEvent::Cool => "Temperate",
            ClimateEvent::SmogHaze => "Smog Haze",
            ClimateEvent::AcidRain => "Acid Rain",
            ClimateEvent::MegaLumberjackBoss => "Mega-Lumberjack Alert",
            ClimateEvent::ClimateCatastrophe => "Climate Catastrophe",
        }
    }
}

/// Global carbon meter bounds (`0..=1000`, starts at 500, `DESIGN.md` §2.4).
pub const CARBON_MIN: f32 = 0.0;
pub const CARBON_MAX: f32 = 1000.0;
pub const CARBON_START: f32 = 500.0;
/// Temperature display range on the `#temp` bar (`14.0°C..=30.0°C`).
pub const TEMP_MIN_C: f32 = 14.0;
pub const TEMP_MAX_C: f32 = 30.0;
/// Temperature lerp toward target: `TempTarget = 14 + 16 * Carbon/1000`.
pub const TEMP_CARBON_SPAN: f32 = 16.0;
/// Smooth temperature lag factor (`0.04 * dt` per second, `DESIGN.md` §2.4).
pub const TEMP_LAG_ALPHA: f32 = 0.04;

// ---------------------------------------------------------------------------
// Tree lifecycle — DESIGN.md §2.3
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreeStage {
    Sapling,
    Young,
    Mature,
    AncientWorldTree,
    GoldenEcoShrine,
}

impl TreeStage {
    /// Seconds a newly planted Sapling spends in the Sapling stage
    /// (6.0s legacy; 3.5s with GROVE pip 1, `DESIGN.md` §3.2).
    pub const SAPLING_GROWTH_SECS: f32 = 6.0;
    pub const GROVE_PIP1_GROWTH_SECS: f32 = 3.5;
    /// Age (seconds since planting) at which a tree reaches Mature stage.
    pub const MATURE_AGE_SECS: f32 = 14.0;

    /// Stage HP (`DESIGN.md` §2.3).
    pub fn hp(self) -> u16 {
        match self {
            TreeStage::Sapling => 100,
            TreeStage::Young => 160,
            TreeStage::Mature => 250,
            TreeStage::AncientWorldTree => 1000,
            TreeStage::GoldenEcoShrine => 850,
        }
    }

    /// Carbon sequestration rate (negative = emissions offset, per second).
    pub fn carbon_offset(self) -> f32 {
        match self {
            TreeStage::Sapling => 0.0,
            TreeStage::Young => -0.5,
            TreeStage::Mature => -1.2,
            TreeStage::AncientWorldTree => -4.0,
            TreeStage::GoldenEcoShrine => -6.5,
        }
    }

    /// Chop yield `(wood, biomass)` (`DESIGN.md` §2.3).
    pub fn chop_yield(self) -> (u16, u16) {
        match self {
            TreeStage::Sapling => (2, 0),
            TreeStage::Young => (6, 1),
            TreeStage::Mature => (12, 4),
            TreeStage::AncientWorldTree => (35, 12),
            // Shrines generate credits instead of being chopped for yield.
            TreeStage::GoldenEcoShrine => (0, 0),
        }
    }

    /// Upgrade cost `(wood, biomass)` from a Mature Tree into this terminal
    /// stage via hotbar Slot 1 with GROVE pips unlocked (`DESIGN.md` §3.1).
    /// Returns `None` for non-upgrade stages.
    pub fn upgrade_cost(self) -> Option<(u16, u16)> {
        match self {
            TreeStage::AncientWorldTree => Some((60, 25)),
            TreeStage::GoldenEcoShrine => Some((120, 60)),
            _ => None,
        }
    }

    /// GROVE pip (1..=3) required to upgrade into this stage.
    pub fn grove_pip_required(self) -> Option<u8> {
        match self {
            TreeStage::AncientWorldTree => Some(2),
            TreeStage::GoldenEcoShrine => Some(3),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Leshy's Curiosities — the 16 one-slot relics (03-COLLECTIBLES-AND-ASSETS.md
// §1; 05-INTEGRATION-AND-RUBRIC.md §1.1)
// ---------------------------------------------------------------------------

/// Relic rarity class (`03` §1.1: ground-drop weights Rare 60% / Epic 30% /
/// Legendary 10%; badge glow silver / gold-violet / ember).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelicRarity {
    Rare,
    Epic,
    Legendary,
}

impl RelicRarity {
    /// Ground-drop weight on any relic roll (`03` §1.1).
    pub const fn drop_weight(self) -> f32 {
        match self {
            RelicRarity::Rare => 0.60,
            RelicRarity::Epic => 0.30,
            RelicRarity::Legendary => 0.10,
        }
    }
}

/// The 16 Curiosities (`03` §1.3 quick-reference). Canonical order = display
/// order = Almanac `relic_01..relic_16` slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelicId {
    HollowNeedle,     // relic_01 Koschei's Hollow Needle (Legendary, Cursed)
    FirebirdFeather,  // relic_02 (Legendary, Cursed)
    LeshyCompass,     // relic_03 (Epic, Writer)
    EchoingAcorn,     // relic_04 (Rare, Toy)
    WitchToll,        // relic_05 (Epic, Cursed)
    HourglassBark,    // relic_06 (Rare, Writer)
    BottledAcidCloud, // relic_07 (Rare, Toy)
    ChainsawTooth,    // relic_08 (Epic, Cursed) Overclocked Chainsaw Tooth
    SingingBirchBark, // relic_09 (Rare, Toy)
    UpsideDownAcorn,  // relic_10 (Epic, Writer)
    LightningJar,     // relic_11 (see `rarity` doc below)
    VodyanoyMirror,   // relic_12 (Epic, Cursed)
    YagaStupa,        // relic_13 (Epic, Toy)
    HearthDebt,       // relic_14 (Epic, Cursed) Domovoi's Hearth-Debt
    SilkRibbon,       // relic_15 (Epic, Cursed) Rusalka's Silk Ribbon
    MidnightFern,     // relic_16 (Legendary, Cursed) Kupala's Midnight Fern
}

impl RelicId {
    /// Almanac entry id (`relic_01`..`relic_16`).
    pub const fn entry_id(self) -> &'static str {
        match self {
            RelicId::HollowNeedle => "relic_01",
            RelicId::FirebirdFeather => "relic_02",
            RelicId::LeshyCompass => "relic_03",
            RelicId::EchoingAcorn => "relic_04",
            RelicId::WitchToll => "relic_05",
            RelicId::HourglassBark => "relic_06",
            RelicId::BottledAcidCloud => "relic_07",
            RelicId::ChainsawTooth => "relic_08",
            RelicId::SingingBirchBark => "relic_09",
            RelicId::UpsideDownAcorn => "relic_10",
            RelicId::LightningJar => "relic_11",
            RelicId::VodyanoyMirror => "relic_12",
            RelicId::YagaStupa => "relic_13",
            RelicId::HearthDebt => "relic_14",
            RelicId::SilkRibbon => "relic_15",
            RelicId::MidnightFern => "relic_16",
        }
    }

    /// Display name (HUD, kill feed, Almanac).
    pub const fn name(self) -> &'static str {
        match self {
            RelicId::HollowNeedle => "Koschei's Hollow Needle",
            RelicId::FirebirdFeather => "Firebird Feather",
            RelicId::LeshyCompass => "Leshy's Compass",
            RelicId::EchoingAcorn => "Echoing Acorn",
            RelicId::WitchToll => "Witch's Toll",
            RelicId::HourglassBark => "Hourglass Bark",
            RelicId::BottledAcidCloud => "Bottled Acid Cloud",
            RelicId::ChainsawTooth => "Overclocked Chainsaw Tooth",
            RelicId::SingingBirchBark => "Singing Birch Bark",
            RelicId::UpsideDownAcorn => "Upside-Down Acorn",
            RelicId::LightningJar => "Perun's Lightning Jar",
            RelicId::VodyanoyMirror => "Mirror of Vodyanoy",
            RelicId::YagaStupa => "Yaga's Stupa",
            RelicId::HearthDebt => "Domovoi's Hearth-Debt",
            RelicId::SilkRibbon => "Rusalka's Silk Ribbon",
            RelicId::MidnightFern => "Kupala's Midnight Fern",
        }
    }

    /// Rarity class (drives drop weight + badge glow).
    ///
    /// Binding reconciliation (`05` §1.1.1): `03` §1.2.11 (the detailed entry)
    /// is authoritative over its §1.3 quick-reference row, so Perun's
    /// Lightning Jar is **Legendary** ("Weird Toy" class, not cursed).
    pub const fn rarity(self) -> RelicRarity {
        match self {
            RelicId::HollowNeedle
            | RelicId::FirebirdFeather
            | RelicId::LightningJar
            | RelicId::MidnightFern => RelicRarity::Legendary,
            RelicId::EchoingAcorn
            | RelicId::HourglassBark
            | RelicId::BottledAcidCloud
            | RelicId::SingingBirchBark => RelicRarity::Rare,
            RelicId::LeshyCompass
            | RelicId::WitchToll
            | RelicId::ChainsawTooth
            | RelicId::UpsideDownAcorn
            | RelicId::VodyanoyMirror
            | RelicId::YagaStupa
            | RelicId::HearthDebt
            | RelicId::SilkRibbon => RelicRarity::Epic,
        }
    }

    /// Ground-drop weight class (`03` §1.1: Rare .60 / Epic .30 / Legendary
    /// .10; CEO 40% roll / stump 20% jackpot share).
    pub const fn rarity_weight(self) -> f32 {
        self.rarity().drop_weight()
    }

    /// Cursed bargain flag (`03` §1.3): cursed relics cannot be hot-potato'd
    /// away (2 s rooted "Break the Bargain" channel) and emit bounty heat
    /// while carried.
    pub const fn cursed(self) -> bool {
        matches!(
            self,
            RelicId::HollowNeedle
                | RelicId::FirebirdFeather
                | RelicId::WitchToll
                | RelicId::ChainsawTooth
                | RelicId::VodyanoyMirror
                | RelicId::HearthDebt
                | RelicId::SilkRibbon
                | RelicId::MidnightFern
        )
    }

    /// Bounty heat added per second while carried (`03` §1.3 heat column;
    /// Lightning Jar leaks only at full charge, Stupa only while airborne —
    /// the table value is the peak).
    pub const fn heat_per_sec(self) -> f32 {
        match self {
            RelicId::HollowNeedle => 4.0,
            RelicId::FirebirdFeather => 3.0,
            RelicId::LeshyCompass => 1.0,
            RelicId::EchoingAcorn => 0.0,
            RelicId::WitchToll => 2.0,
            RelicId::HourglassBark => 0.0,
            RelicId::BottledAcidCloud => 1.0,
            RelicId::ChainsawTooth => 3.0,
            RelicId::SingingBirchBark => 0.0,
            RelicId::UpsideDownAcorn => 1.0,
            RelicId::LightningJar => 2.0,
            RelicId::VodyanoyMirror => 1.0,
            RelicId::YagaStupa => 1.0,
            RelicId::HearthDebt => 0.0,
            RelicId::SilkRibbon => 2.0,
            RelicId::MidnightFern => 3.0,
        }
    }

    /// One-line rule-bend summary (kill feed, Almanac teasers, HUD tooltips).
    pub const fn short_desc(self) -> &'static str {
        match self {
            RelicId::HollowNeedle => "death → bankruptcy: refuse death, lose your fortune",
            RelicId::FirebirdFeather => "you are a walking torch",
            RelicId::LeshyCompass => "minimap becomes a golden needle; on-path speed rider",
            RelicId::EchoingAcorn => "every ability echoes 1 s later at 0.6×",
            RelicId::WitchToll => "tollgate rune ring taxes enemy crossers",
            RelicId::HourglassBark => "your time runs fast; your grove's runs slow",
            RelicId::BottledAcidCloud => "weather you can carry and throw",
            RelicId::ChainsawTooth => "chops cleave; the Guild files a repossession",
            RelicId::SingingBirchBark => "knockbacks build chords",
            RelicId::UpsideDownAcorn => "your knockback polarity is inverted",
            RelicId::LightningJar => "damage taken becomes ammunition",
            RelicId::VodyanoyMirror => "the reflection takes the bullet",
            RelicId::YagaStupa => "mortar shells are rideable transport",
            RelicId::HearthDebt => "structures self-repair; the Domovoi sulks if they fall",
            RelicId::SilkRibbon => "melee attackers are tangled and dragged",
            RelicId::MidnightFern => "plants may bloom into strains, at a price",
        }
    }
}

// ---------------------------------------------------------------------------
// Cryptid reward charms — match-scoped, no relic slot, never death-dropped
// (`03` §3.4; `charm_01..charm_11`)
// ---------------------------------------------------------------------------

/// Cryptid reward items (`03` §3.4 table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharmId {
    WaterSilk,       // charm_01 Rusalka's Water-Silk
    Comb,            // charm_02 Rusalka's Comb
    IronNeedle,      // charm_03 The Iron Needle
    HearthCharm,     // charm_04 Domovoi's Hearth-Charm
    StagGrace,       // charm_05 Stag's Grace
    BeetleHusk,      // charm_06 Beetle Husk
    LeshyWhistle,    // charm_07 Leshy's Whistle
    DarkFeather,     // charm_08 Sirin's Dark Feather
    VodyanoyScale,   // charm_09 Vodyanoy's Scale
    GhostRoot,       // charm_10 Ghost Root
    MeteoriteSprout, // charm_11 Meteorite Sprout
}

impl CharmId {
    /// Canonical id (`charm_01`..`charm_11`).
    pub const fn entry_id(self) -> &'static str {
        match self {
            CharmId::WaterSilk => "charm_01",
            CharmId::Comb => "charm_02",
            CharmId::IronNeedle => "charm_03",
            CharmId::HearthCharm => "charm_04",
            CharmId::StagGrace => "charm_05",
            CharmId::BeetleHusk => "charm_06",
            CharmId::LeshyWhistle => "charm_07",
            CharmId::DarkFeather => "charm_08",
            CharmId::VodyanoyScale => "charm_09",
            CharmId::GhostRoot => "charm_10",
            CharmId::MeteoriteSprout => "charm_11",
        }
    }

    /// Display name.
    pub const fn name(self) -> &'static str {
        match self {
            CharmId::WaterSilk => "Rusalka's Water-Silk",
            CharmId::Comb => "Rusalka's Comb",
            CharmId::IronNeedle => "The Iron Needle",
            CharmId::HearthCharm => "Domovoi's Hearth-Charm",
            CharmId::StagGrace => "Stag's Grace",
            CharmId::BeetleHusk => "Beetle Husk",
            CharmId::LeshyWhistle => "Leshy's Whistle",
            CharmId::DarkFeather => "Sirin's Dark Feather",
            CharmId::VodyanoyScale => "Vodyanoy's Scale",
            CharmId::GhostRoot => "Ghost Root",
            CharmId::MeteoriteSprout => "Meteorite Sprout",
        }
    }

    /// One-line effect summary (`03` §3.4).
    pub const fn short_desc(self) -> &'static str {
        match self {
            CharmId::WaterSilk => "Wet-priming immunity (90 s)",
            CharmId::Comb => "water-silk kill FX; bramble slow +0.5 s",
            CharmId::IronNeedle => "your hits on boss-tiers +15% (120 s)",
            CharmId::HearthCharm => "cluster regen 2 HP/s and −1 noise node (90 s)",
            CharmId::StagGrace => "silent movement, walk +20%, one perfect Gaia harvest (60 s)",
            CharmId::BeetleHusk => "blessed-sapling chance 0.08 → 0.16 (match)",
            CharmId::LeshyWhistle => "redirect any boss or cryptid for 6 s (one use)",
            CharmId::DarkFeather => "ally Wet/Poison tick-down ×2 within 4 tiles (match)",
            CharmId::VodyanoyScale => "Wet-immunity + marsh-walk (90 s)",
            CharmId::GhostRoot => "reveals Overgrowth Patches within 20 tiles (60 s)",
            CharmId::MeteoriteSprout => "instant-growth strain seed (one use)",
        }
    }
}

// ---------------------------------------------------------------------------
// Grove Genetics — the 10 mutated strains (03 §2; 05 §1.1)
// ---------------------------------------------------------------------------

/// Mutated botanical strains (`03` §2.2; `strain_01..strain_10`).
/// (Naming note: `03`'s scratch drafts called this `StrainId`; the protocol
/// type is `TreeStrain` — one spelling per concept, `TreeStrain` wins.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreeStrain {
    IronbarkOak,    // strain_01
    GaiaCherry,     // strain_02 Gaia Blossom Cherry
    GoldenGinkgo,   // strain_03
    BrambleThorn,   // strain_04 Bramble-Thorn Sapling
    VoltBirch,      // strain_05
    SporeCapAsh,    // strain_06
    FrostPine,      // strain_07
    BloodAlder,     // strain_08
    CharcoalBonsai, // strain_09 Koschei's Charcoal Bonsai
    WeepingWillow,  // strain_10 Weeping Willow of Rusalka
}

impl TreeStrain {
    /// Almanac entry id (`strain_01`..`strain_10`).
    pub const fn entry_id(self) -> &'static str {
        match self {
            TreeStrain::IronbarkOak => "strain_01",
            TreeStrain::GaiaCherry => "strain_02",
            TreeStrain::GoldenGinkgo => "strain_03",
            TreeStrain::BrambleThorn => "strain_04",
            TreeStrain::VoltBirch => "strain_05",
            TreeStrain::SporeCapAsh => "strain_06",
            TreeStrain::FrostPine => "strain_07",
            TreeStrain::BloodAlder => "strain_08",
            TreeStrain::CharcoalBonsai => "strain_09",
            TreeStrain::WeepingWillow => "strain_10",
        }
    }

    /// Display name.
    pub const fn name(self) -> &'static str {
        match self {
            TreeStrain::IronbarkOak => "Ironbark Oak",
            TreeStrain::GaiaCherry => "Gaia Blossom Cherry",
            TreeStrain::GoldenGinkgo => "Golden Ginkgo",
            TreeStrain::BrambleThorn => "Bramble-Thorn Sapling",
            TreeStrain::VoltBirch => "Volt-Birch",
            TreeStrain::SporeCapAsh => "Spore-Cap Ash",
            TreeStrain::FrostPine => "Frost-Pine",
            TreeStrain::BloodAlder => "Blood-Alder",
            TreeStrain::CharcoalBonsai => "Koschei's Charcoal Bonsai",
            TreeStrain::WeepingWillow => "Weeping Willow of Rusalka",
        }
    }

    /// Building-mutation aura radius in tiles (`03` §2.2 table: 1.5..=8;
    /// the Willow matches `SHRINE_AURA_TILES`).
    pub const fn aura_tiles(self) -> f32 {
        match self {
            TreeStrain::IronbarkOak => 4.0,
            TreeStrain::GaiaCherry => 6.0,
            TreeStrain::GoldenGinkgo => 5.0,
            TreeStrain::BrambleThorn => 1.5,
            TreeStrain::VoltBirch => 6.0,
            TreeStrain::SporeCapAsh => 5.0,
            TreeStrain::FrostPine => 5.0,
            TreeStrain::BloodAlder => 4.0,
            TreeStrain::CharcoalBonsai => 3.0,
            TreeStrain::WeepingWillow => 8.0,
        }
    }

    /// Multiplier on the base-tree carbon sequestration rate
    /// (`03` §2.2: 0.5×..=3×; Spore-Cap 0.5×, Charcoal Bonsai is the sole
    /// net-emitter at −1.0×).
    pub const fn sequester_mult(self) -> f32 {
        match self {
            TreeStrain::IronbarkOak => 2.0,
            TreeStrain::GaiaCherry => 3.0,
            TreeStrain::GoldenGinkgo => 2.0,
            TreeStrain::BrambleThorn => 0.5,
            TreeStrain::VoltBirch => 1.0,
            TreeStrain::SporeCapAsh => -0.5,
            TreeStrain::FrostPine => 1.5,
            TreeStrain::BloodAlder => 1.0,
            TreeStrain::CharcoalBonsai => -1.0,
            TreeStrain::WeepingWillow => 2.0,
        }
    }

    /// Relative burn-rate multiplier (fire counter-language, `03` §2.2:
    /// baseline 2×, Volt-Birch 3×, Frost-Pine 1×, Willow 1.5×, and the
    /// fire-immune Bonsai at 0×).
    pub const fn burn_rate_mult(self) -> f32 {
        match self {
            TreeStrain::IronbarkOak => 2.0,
            TreeStrain::GaiaCherry => 2.0,
            TreeStrain::GoldenGinkgo => 2.0,
            TreeStrain::BrambleThorn => 2.0,
            TreeStrain::VoltBirch => 3.0,
            TreeStrain::SporeCapAsh => 2.0,
            TreeStrain::FrostPine => 1.0,
            TreeStrain::BloodAlder => 2.0,
            TreeStrain::CharcoalBonsai => 0.0,
            TreeStrain::WeepingWillow => 1.5,
        }
    }

    /// One-line building-mutation summary (`03` §2.2).
    pub const fn short_desc(self) -> &'static str {
        match self {
            TreeStrain::IronbarkOak => "structures in aura gain +40% HP",
            TreeStrain::GaiaCherry => "heals all buildings 1 HP/s",
            TreeStrain::GoldenGinkgo => "Solar Capacitors +50% Energy/s",
            TreeStrain::BrambleThorn => "adjacent thorn walls +50% HP, +0.4 s root",
            TreeStrain::VoltBirch => "buildings become ley-line relay nodes",
            TreeStrain::SporeCapAsh => "walls grow spore-pods; demolition becomes a trap",
            TreeStrain::FrostPine => "buildings drag local Fever −0.5°C/s each",
            TreeStrain::BloodAlder => "police drones gain lifesteal",
            TreeStrain::CharcoalBonsai => "turrets fire faster but overheat; char rot",
            TreeStrain::WeepingWillow => "buildings gain water-film (Wet) for arc forks",
        }
    }
}

// ---------------------------------------------------------------------------
// Living cryptids — the 12 kinds (03 §3; 05 §1.1)
// ---------------------------------------------------------------------------

/// The twelve cryptids (`03` §3.2; `cryptid_01..cryptid_12`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CryptidKind {
    ZharPtitsa,   // cryptid_01 the Firebird
    BabaYagaHut,  // cryptid_02
    Rusalka,      // cryptid_03
    KoscheiDuck,  // cryptid_04
    Domovoi,      // cryptid_05
    AlbinoStag,   // cryptid_06
    BeetleSwarm,  // cryptid_07
    MeteorCrater, // cryptid_08 Meteorite Crater Seed
    GhostSapling, // cryptid_09
    LeshyShadow,  // cryptid_10
    Sirin,        // cryptid_11
    Vodyanoy,     // cryptid_12 the Whirlpool
}

impl CryptidKind {
    /// Almanac entry id (`cryptid_01`..`cryptid_12`).
    pub const fn entry_id(self) -> &'static str {
        match self {
            CryptidKind::ZharPtitsa => "cryptid_01",
            CryptidKind::BabaYagaHut => "cryptid_02",
            CryptidKind::Rusalka => "cryptid_03",
            CryptidKind::KoscheiDuck => "cryptid_04",
            CryptidKind::Domovoi => "cryptid_05",
            CryptidKind::AlbinoStag => "cryptid_06",
            CryptidKind::BeetleSwarm => "cryptid_07",
            CryptidKind::MeteorCrater => "cryptid_08",
            CryptidKind::GhostSapling => "cryptid_09",
            CryptidKind::LeshyShadow => "cryptid_10",
            CryptidKind::Sirin => "cryptid_11",
            CryptidKind::Vodyanoy => "cryptid_12",
        }
    }

    /// Display name.
    pub const fn name(self) -> &'static str {
        match self {
            CryptidKind::ZharPtitsa => "Zhar-Ptitsa (Firebird)",
            CryptidKind::BabaYagaHut => "Baba Yaga's Walking Hut",
            CryptidKind::Rusalka => "The Rusalka",
            CryptidKind::KoscheiDuck => "Koschei's Duck",
            CryptidKind::Domovoi => "The Domovoi",
            CryptidKind::AlbinoStag => "Albino Stag of Lukomorye",
            CryptidKind::BeetleSwarm => "Golden Beetle Swarm",
            CryptidKind::MeteorCrater => "Meteorite Crater Seed",
            CryptidKind::GhostSapling => "Ghost Sapling",
            CryptidKind::LeshyShadow => "Leshy's Shadow",
            CryptidKind::Sirin => "Sirin, Songbird of Sorrow",
            CryptidKind::Vodyanoy => "Vodyanoy's Whirlpool",
        }
    }

    /// One-line behavior summary (Almanac teasers; full rules live in sim).
    pub const fn short_desc(self) -> &'static str {
        match self {
            CryptidKind::ZharPtitsa => "flees the sprinter; stops only where something burned",
            CryptidKind::BabaYagaHut => "her door opens once per player, for the lightly cursed",
            CryptidKind::Rusalka => "her song drags; cover breaks the pull",
            CryptidKind::KoscheiDuck => "it eats ley-line arcs; it cannot resist golden bait",
            CryptidKind::Domovoi => "a tenant who grades your housekeeping",
            CryptidKind::AlbinoStag => "she hears everything but the patient",
            CryptidKind::BeetleSwarm => "herded by felled timber, crushed by touch",
            CryptidKind::MeteorCrater => "the seed waits at the crater's heart",
            CryptidKind::GhostSapling => "visible only to the standing still",
            CryptidKind::LeshyShadow => "your own inputs, two seconds late",
            CryptidKind::Sirin => "two emotes break the song of sorrow",
            CryptidKind::Vodyanoy => "the vortex pulls everything — feed it wisely",
        }
    }
}

// ---------------------------------------------------------------------------
// Secret quest shrines — the 5 kinds (06 §1; 05 §1.1)
// ---------------------------------------------------------------------------

/// The five fixed secret quest shrines (`06` §1.1). Positions are pure
/// functions of the world seed; each carries a 3-stage riddle dialogue.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum QuestShrineKind {
    /// Q-1: The Drowned Bell of Sadko (north coastal rim).
    DrownedBell,
    /// Q-2: Leshy's Antler Gate (DeepGrove mid-north).
    AntlerGate,
    /// Q-3: Koschei's Ash Kiln (SW interior block).
    AshKiln,
    /// Q-4: Perun's Storm Stone (DeepGrove high-north).
    StormStone,
    /// Q-5: The Weeping Font (SE interior block, MarshHollows).
    WeepingFont,
}

impl QuestShrineKind {
    /// The full shrine roster in quest order (Q-1..Q-5).
    pub const ALL: [QuestShrineKind; 5] = [
        QuestShrineKind::DrownedBell,
        QuestShrineKind::AntlerGate,
        QuestShrineKind::AshKiln,
        QuestShrineKind::StormStone,
        QuestShrineKind::WeepingFont,
    ];

    /// Secret trophy slug (`06` §2.2; lives in the open-TEXT id space of
    /// `almanac_trophies`, separate from the 16 `TROPHY_IDS`).
    pub const fn entry_trophy(self) -> &'static str {
        match self {
            QuestShrineKind::DrownedBell => "trophy_secret_drowned_bell",
            QuestShrineKind::AntlerGate => "trophy_secret_antler_gate",
            QuestShrineKind::AshKiln => "trophy_secret_ash_kiln",
            QuestShrineKind::StormStone => "trophy_secret_storm_stone",
            QuestShrineKind::WeepingFont => "trophy_secret_weeping_font",
        }
    }

    /// Display name (also the shrine entity label, `06` §3 item 8).
    pub const fn name(self) -> &'static str {
        match self {
            QuestShrineKind::DrownedBell => "The Drowned Bell of Sadko",
            QuestShrineKind::AntlerGate => "Leshy's Antler Gate",
            QuestShrineKind::AshKiln => "Koschei's Ash Kiln",
            QuestShrineKind::StormStone => "Perun's Storm Stone",
            QuestShrineKind::WeepingFont => "The Weeping Font",
        }
    }

    /// Procedural-canvas accent color (`06` §1.1).
    pub const fn accent(self) -> &'static str {
        match self {
            QuestShrineKind::DrownedBell => "#7fd4d9",
            QuestShrineKind::AntlerGate => "#4a7c2f",
            QuestShrineKind::AshKiln => "#808080",
            QuestShrineKind::StormStone => "#cfe8ff",
            QuestShrineKind::WeepingFont => "#9acd32",
        }
    }

    /// Blessing bitmask bit (`06` §2.1; distinct powers of two, 1..16).
    pub const fn blessing_bit(self) -> u16 {
        match self {
            QuestShrineKind::DrownedBell => 1 << 0,
            QuestShrineKind::AntlerGate => 1 << 1,
            QuestShrineKind::AshKiln => 1 << 2,
            QuestShrineKind::StormStone => 1 << 3,
            QuestShrineKind::WeepingFont => 1 << 4,
        }
    }

    /// Blessing display name for the HUD glyph tooltip (`06` §2.1).
    pub const fn blessing_name(self) -> &'static str {
        match self {
            QuestShrineKind::DrownedBell => "Tidebinder's Toll",
            QuestShrineKind::AntlerGate => "Leshy's Patience",
            QuestShrineKind::AshKiln => "Kiln-Forged Bark",
            QuestShrineKind::StormStone => "Storm-Touched",
            QuestShrineKind::WeepingFont => "Font's Purity",
        }
    }
}

// ---------------------------------------------------------------------------
// Eight Towns, Five Landmarks & TownMood (09 §1.3, 09-LOOP-WORKFLOW Loop 2)
// ---------------------------------------------------------------------------

/// The eight fixed regional towns (`09` §1.3). Coordinates live inside the
/// exact tile bands specified in `09` §1.3 across the 320×320 world.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum TownId {
    KorenRootMarket,
    MokrayaZvonnitsa,
    RzhavayaVetka,
    GromovoyOutpost,
    BanyaBeloyBerezy,
    KuryachyaKhromushka,
    SolyanoyDvor,
    UgolnoyePrilogie,
}

impl TownId {
    pub const ALL: [TownId; 8] = [
        TownId::KorenRootMarket,
        TownId::MokrayaZvonnitsa,
        TownId::RzhavayaVetka,
        TownId::GromovoyOutpost,
        TownId::BanyaBeloyBerezy,
        TownId::KuryachyaKhromushka,
        TownId::SolyanoyDvor,
        TownId::UgolnoyePrilogie,
    ];

    pub const fn index(self) -> usize {
        match self {
            TownId::KorenRootMarket => 0,
            TownId::MokrayaZvonnitsa => 1,
            TownId::RzhavayaVetka => 2,
            TownId::GromovoyOutpost => 3,
            TownId::BanyaBeloyBerezy => 4,
            TownId::KuryachyaKhromushka => 5,
            TownId::SolyanoyDvor => 6,
            TownId::UgolnoyePrilogie => 7,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            TownId::KorenRootMarket => "Koren' Root-Market",
            TownId::MokrayaZvonnitsa => "Mokraya Zvonnitsa",
            TownId::RzhavayaVetka => "Rzhavaya Vetka",
            TownId::GromovoyOutpost => "Gromovoy Outpost",
            TownId::BanyaBeloyBerezy => "Banya Beloy Berezy",
            TownId::KuryachyaKhromushka => "Kuryach'ya Khromushka",
            TownId::SolyanoyDvor => "Solyanoy Dvor",
            TownId::UgolnoyePrilogie => "Ugol'noye Prilogie",
        }
    }

    /// Inclusive `(tx_min, tx_max, ty_min, ty_max)` tile band (`09` §1.3).
    pub const fn tile_band(self) -> (u16, u16, u16, u16) {
        match self {
            TownId::KorenRootMarket => (128, 142, 88, 100),
            TownId::MokrayaZvonnitsa => (262, 276, 70, 84),
            TownId::RzhavayaVetka => (96, 110, 282, 294),
            TownId::GromovoyOutpost => (28, 42, 84, 98),
            TownId::BanyaBeloyBerezy => (64, 76, 64, 76),
            TownId::KuryachyaKhromushka => (132, 144, 168, 180),
            TownId::SolyanoyDvor => (270, 282, 116, 128),
            TownId::UgolnoyePrilogie => (96, 108, 140, 152),
        }
    }
}

/// The five named world landmarks (`09` §1.3).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum LandmarkId {
    LanternCape,
    QuietCommons,
    OakChainStump,
    DucksSecondPond,
    MileZero,
}

impl LandmarkId {
    pub const ALL: [LandmarkId; 5] = [
        LandmarkId::LanternCape,
        LandmarkId::QuietCommons,
        LandmarkId::OakChainStump,
        LandmarkId::DucksSecondPond,
        LandmarkId::MileZero,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            LandmarkId::LanternCape => "The Lantern Cape",
            LandmarkId::QuietCommons => "The Quiet Commons",
            LandmarkId::OakChainStump => "The Oak-Chain Stump",
            LandmarkId::DucksSecondPond => "The Duck's Second Pond",
            LandmarkId::MileZero => "Mile-Zero",
        }
    }

    /// Canonical `(tx, ty)` anchor tile (`09` §1.3).
    pub const fn anchor_tile(self) -> (u16, u16) {
        match self {
            LandmarkId::LanternCape => (19, 19),
            LandmarkId::QuietCommons => (176, 114),
            LandmarkId::OakChainStump => (300, 160),
            LandmarkId::DucksSecondPond => (150, 270),
            LandmarkId::MileZero => (14, 300),
        }
    }
}

/// Dynamic regional mood per town (`09` §1.3), evaluated at 1 Hz.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize,
)]
pub enum TownMood {
    #[default]
    Bloom,
    Weary,
    Bracing,
    Grieving,
    Silent,
}

/// The 18 named ambient town NPCs (`09` §1.3, `09-LOOP-WORKFLOW` Loop 3).
/// Neutral, non-blocking, non-targetable (`[F]` = Listen).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum AmbientNpcKind {
    // 1. Koren' Root-Market
    GrandmotherTurnip,
    TollClerkOfNothing,
    YagushaErrandGirl,
    // 2. Mokraya Zvonnitsa
    DeaconRzhanoy,
    SaltKeepersChild,
    // 3. Rzhavaya Vetka
    MironDefectorBrute,
    WidowOfTheLine,
    SleepingPayrollClerk,
    // 4. Gromovoy Outpost
    SestraGroma,
    RodKeeper,
    // 5. Banya Beloy Berezy
    BanyaGrandmother,
    QuietBather,
    // 6. Kuryach'ya Khromushka
    KabatchikhaUlyana,
    TurncoatGardener,
    DrownedFiddler,
    // 7. Solyanoy Dvor
    KhanRibaSaltMother,
    WellsWatchman,
    // 8. Ugol'noye Prilogie
    SestraUgol,
}

impl AmbientNpcKind {
    pub const ALL: [AmbientNpcKind; 18] = [
        AmbientNpcKind::GrandmotherTurnip,
        AmbientNpcKind::TollClerkOfNothing,
        AmbientNpcKind::YagushaErrandGirl,
        AmbientNpcKind::DeaconRzhanoy,
        AmbientNpcKind::SaltKeepersChild,
        AmbientNpcKind::MironDefectorBrute,
        AmbientNpcKind::WidowOfTheLine,
        AmbientNpcKind::SleepingPayrollClerk,
        AmbientNpcKind::SestraGroma,
        AmbientNpcKind::RodKeeper,
        AmbientNpcKind::BanyaGrandmother,
        AmbientNpcKind::QuietBather,
        AmbientNpcKind::KabatchikhaUlyana,
        AmbientNpcKind::TurncoatGardener,
        AmbientNpcKind::DrownedFiddler,
        AmbientNpcKind::KhanRibaSaltMother,
        AmbientNpcKind::WellsWatchman,
        AmbientNpcKind::SestraUgol,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            AmbientNpcKind::GrandmotherTurnip => "Grandmother Turnip",
            AmbientNpcKind::TollClerkOfNothing => "Toll-Clerk of Nothing",
            AmbientNpcKind::YagushaErrandGirl => "Yagusha's Errand-Girl",
            AmbientNpcKind::DeaconRzhanoy => "Deacon Rzhanoy",
            AmbientNpcKind::SaltKeepersChild => "The Salt-Keeper's Child",
            AmbientNpcKind::MironDefectorBrute => "Miron, Defector Brute",
            AmbientNpcKind::WidowOfTheLine => "Widow of the Line",
            AmbientNpcKind::SleepingPayrollClerk => "Sleeping Payroll Clerk",
            AmbientNpcKind::SestraGroma => "Sestra Groma",
            AmbientNpcKind::RodKeeper => "The Rod-Keeper",
            AmbientNpcKind::BanyaGrandmother => "Banya-Grandmother",
            AmbientNpcKind::QuietBather => "The Quiet Bather",
            AmbientNpcKind::KabatchikhaUlyana => "Kabatchikha Ulyana",
            AmbientNpcKind::TurncoatGardener => "The Turncoat Gardener",
            AmbientNpcKind::DrownedFiddler => "A Drowned Fiddler",
            AmbientNpcKind::KhanRibaSaltMother => "Khan-riba Salt-Mother",
            AmbientNpcKind::WellsWatchman => "The Wells' Watchman",
            AmbientNpcKind::SestraUgol => "Sestra Ugol'",
        }
    }

    pub const fn town(self) -> TownId {
        match self {
            AmbientNpcKind::GrandmotherTurnip
            | AmbientNpcKind::TollClerkOfNothing
            | AmbientNpcKind::YagushaErrandGirl => TownId::KorenRootMarket,
            AmbientNpcKind::DeaconRzhanoy | AmbientNpcKind::SaltKeepersChild => {
                TownId::MokrayaZvonnitsa
            }
            AmbientNpcKind::MironDefectorBrute
            | AmbientNpcKind::WidowOfTheLine
            | AmbientNpcKind::SleepingPayrollClerk => TownId::RzhavayaVetka,
            AmbientNpcKind::SestraGroma | AmbientNpcKind::RodKeeper => TownId::GromovoyOutpost,
            AmbientNpcKind::BanyaGrandmother | AmbientNpcKind::QuietBather => {
                TownId::BanyaBeloyBerezy
            }
            AmbientNpcKind::KabatchikhaUlyana
            | AmbientNpcKind::TurncoatGardener
            | AmbientNpcKind::DrownedFiddler => TownId::KuryachyaKhromushka,
            AmbientNpcKind::KhanRibaSaltMother | AmbientNpcKind::WellsWatchman => {
                TownId::SolyanoyDvor
            }
            AmbientNpcKind::SestraUgol => TownId::UgolnoyePrilogie,
        }
    }

    /// Primary conspiracy thread index (`0..6`) for this NPC (`09` Part II).
    pub const fn thread_idx(self) -> usize {
        match self {
            AmbientNpcKind::SestraUgol | AmbientNpcKind::BanyaGrandmother => 0, // Debt of Warmth
            AmbientNpcKind::DeaconRzhanoy
            | AmbientNpcKind::SaltKeepersChild
            | AmbientNpcKind::KhanRibaSaltMother => 1, // Salt & Bell
            AmbientNpcKind::SestraGroma
            | AmbientNpcKind::RodKeeper
            | AmbientNpcKind::WellsWatchman => 2, // Stolen Lightning
            AmbientNpcKind::GrandmotherTurnip
            | AmbientNpcKind::TurncoatGardener
            | AmbientNpcKind::YagushaErrandGirl => 3, // Turncoat Seed
            AmbientNpcKind::DrownedFiddler
            | AmbientNpcKind::QuietBather
            | AmbientNpcKind::KabatchikhaUlyana => 4, // Silent Choir
            AmbientNpcKind::TollClerkOfNothing
            | AmbientNpcKind::MironDefectorBrute
            | AmbientNpcKind::WidowOfTheLine
            | AmbientNpcKind::SleepingPayrollClerk => 5, // Koschei's Accounting
        }
    }

    /// Tile offset from town center `(dx, dy)` so villagers stand around the plaza.
    pub const fn offset_tiles(self) -> (i16, i16) {
        match self {
            AmbientNpcKind::GrandmotherTurnip => (-3, -2),
            AmbientNpcKind::TollClerkOfNothing => (3, -1),
            AmbientNpcKind::YagushaErrandGirl => (0, 3),
            AmbientNpcKind::DeaconRzhanoy => (-2, -2),
            AmbientNpcKind::SaltKeepersChild => (3, 2),
            AmbientNpcKind::MironDefectorBrute => (-3, 1),
            AmbientNpcKind::WidowOfTheLine => (2, -3),
            AmbientNpcKind::SleepingPayrollClerk => (4, 1),
            AmbientNpcKind::SestraGroma => (-2, 2),
            AmbientNpcKind::RodKeeper => (2, -2),
            AmbientNpcKind::BanyaGrandmother => (-2, -1),
            AmbientNpcKind::QuietBather => (2, 2),
            AmbientNpcKind::KabatchikhaUlyana => (-3, 0),
            AmbientNpcKind::TurncoatGardener => (2, -2),
            AmbientNpcKind::DrownedFiddler => (1, 3),
            AmbientNpcKind::KhanRibaSaltMother => (-2, 2),
            AmbientNpcKind::WellsWatchman => (3, -1),
            AmbientNpcKind::SestraUgol => (-2, -2),
        }
    }
}

// ---------------------------------------------------------------------------
// Wandering world NPCs — the 2 kinds (07 §1.1)
// ---------------------------------------------------------------------------

/// The two neutral wandering/fixed World NPCs (`07` §1.1): the Mossbound
/// Pilgrim (shrine-circuit wanderer offering the Pilgrim's Tithe) and the
/// Hollowed Watchman (fixed border watchpost, optional duel boss).
/// Neutral by omission: no faction, no structure, no boss flag (W3).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum WorldNpcKind {
    MossboundPilgrim,
    HollowedWatchman,
}

impl WorldNpcKind {
    /// The full NPC roster (exactly 2, `07` §1.2 item 1).
    pub const ALL: [WorldNpcKind; 2] = [
        WorldNpcKind::MossboundPilgrim,
        WorldNpcKind::HollowedWatchman,
    ];

    /// Secret trophy slug in the open-TEXT `almanac_trophies` id space (`07`
    /// §2.5, W8 — joins `SECRET_TROPHY_IDS` as the 6th secret deed).
    pub const fn entry_trophy(self) -> &'static str {
        match self {
            WorldNpcKind::MossboundPilgrim => "trophy_secret_pilgrims_tithe",
            WorldNpcKind::HollowedWatchman => "trophy_secret_hollow_duel",
        }
    }

    /// Display name (also the NPC entity label, `07` §1.1 item 2).
    pub const fn name(self) -> &'static str {
        match self {
            WorldNpcKind::MossboundPilgrim => "Mossbound Pilgrim",
            WorldNpcKind::HollowedWatchman => "Hollowed Watchman",
        }
    }
}

// ---------------------------------------------------------------------------
// Secret hybrid evolutions — the 6 kinds (03 §4.3; 05 §1.1)
// ---------------------------------------------------------------------------

/// The six secret crossbreeds (`03` §4.3; `hybrid_01..hybrid_06`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HybridKind {
    VodyanoyConductor, // hybrid_01
    IronSapling,       // hybrid_02 Koschei's Turncoat
    ZharPtitsaHerald,  // hybrid_03
    YagaApprentice,    // hybrid_04 Baba Yaga's Apprentice
    StormWarden,       // hybrid_05 Perun's Storm-Warden
    BlightRoot,        // hybrid_06 Chernobog's Blight-Root
}

impl HybridKind {
    /// Almanac entry id (`hybrid_01`..`hybrid_06`).
    pub const fn entry_id(self) -> &'static str {
        match self {
            HybridKind::VodyanoyConductor => "hybrid_01",
            HybridKind::IronSapling => "hybrid_02",
            HybridKind::ZharPtitsaHerald => "hybrid_03",
            HybridKind::YagaApprentice => "hybrid_04",
            HybridKind::StormWarden => "hybrid_05",
            HybridKind::BlightRoot => "hybrid_06",
        }
    }

    /// Display name.
    pub const fn name(self) -> &'static str {
        match self {
            HybridKind::VodyanoyConductor => "Vodyanoy Conductor",
            HybridKind::IronSapling => "Koschei's Turncoat (Iron-Sapling)",
            HybridKind::ZharPtitsaHerald => "Zhar-Ptitsa Herald",
            HybridKind::YagaApprentice => "Baba Yaga's Apprentice",
            HybridKind::StormWarden => "Perun's Storm-Warden",
            HybridKind::BlightRoot => "Chernobog's Blight-Root",
        }
    }

    /// Trigger prerequisites (`03` §4.3) — evaluated server-side only.
    pub const fn prerequisites(self) -> &'static str {
        match self {
            HybridKind::VodyanoyConductor => {
                "Bio-line Lv 10+ holding Perun's Lightning Jar \
terminating a 3-fork Chain Lightning cascade as Walking Node"
            }
            HybridKind::IronSapling => {
                "Guardian-line Lv 10+ holding Koschei's Hollow Needle \
landing the killing blow on 3 boss-faction entities"
            }
            HybridKind::ZharPtitsaHerald => {
                "Stalker-line Lv 10+ holding the Firebird Feather \
reaching SSS with a live chain"
            }
            HybridKind::YagaApprentice => {
                "Bio-line Lv 10+ holding Witch's Toll while 3 \
distinct strains they caused are alive simultaneously"
            }
            HybridKind::StormWarden => {
                "Guardian-line Lv 10+ parrying 7 projectiles during \
one Acid Rain event (the only pure-skill hybrid)"
            }
            HybridKind::BlightRoot => {
                "Any Lv 15 class completing a 5-hop Poison Thorn Chain \
during the World Fever Catastrophe"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Eco-Combo rank & momentum channel (02-CHAIN-MECHANICS-AND-MASTERY.md
// §4.1 / §1.2; 05 §1.2)
// ---------------------------------------------------------------------------

/// Eco-Combo style rank (`02` §4.1.2). `D`/`C` render nothing client-side
/// (casual invisibility, G7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ComboRank {
    #[default]
    D, // N=1, x1.00 — never shown
    C,   // N=2, x1.15 — never shown
    B,   // N=3, x1.30 — corner badge fades in
    A,   // N=4, x1.60 — badge + soft chime
    S,   // N=5, x2.20 — badge + emerald feet-ring
    Sss, // N=6, x3.00 — map-wide broadcast, bounty x2
}

impl ComboRank {
    /// XP/credit multiplier while live (`02` §4.1.3: `1.0 + 0.15*N`,
    /// hard-capped at 3.0).
    pub const fn multiplier(self) -> f32 {
        match self {
            ComboRank::D => 1.00,
            ComboRank::C => 1.15,
            ComboRank::B => 1.30,
            ComboRank::A => 1.60,
            ComboRank::S => 2.20,
            ComboRank::Sss => 3.00,
        }
    }

    /// Distinct-verb count N that maps to this rank (`02` §4.1.2).
    pub const fn chain_count(self) -> u8 {
        match self {
            ComboRank::D => 1,
            ComboRank::C => 2,
            ComboRank::B => 3,
            ComboRank::A => 4,
            ComboRank::S => 5,
            ComboRank::Sss => 6,
        }
    }

    /// Rank from a live distinct-verb count N (values above 6 clamp to SSS;
    /// the multiplier mechanics run unbounded, the badge does not).
    pub const fn for_chain_count(n: u8) -> ComboRank {
        match n {
            0 | 1 => ComboRank::D,
            2 => ComboRank::C,
            3 => ComboRank::B,
            4 => ComboRank::A,
            5 => ComboRank::S,
            _ => ComboRank::Sss,
        }
    }
}

/// Snapshot projection of the per-Sprout additive momentum channel
/// (`02` §1.2). Server-authoritative; the client only renders from it.
/// Full authoritative state (impulse bookkeeping, surf windows, flow meter)
/// lives in `crates/sim/src/momentum.rs` and is NOT serialized.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct MomentumState {
    /// Additive momentum velocity, u/s (channel hard cap 480.0).
    pub vx: f32,
    pub vy: f32,
    /// Distinct impulse grants in the last 90 ticks — the Flow meter.
    pub impulse_events: u32,
    /// Flow State active (`02` §1.9) — renders the emerald wind ribbon.
    #[serde(default)]
    pub flow: bool,
}

// ---------------------------------------------------------------------------
// Almanac, trophies & boss theatre DTOs (03 §5; 04 Part 2/§3; 05 §1.5)
// ---------------------------------------------------------------------------

/// Telegraph decal kind codes for `GameEventDto::TelegraphPainted`
/// (05 §1.5: 0 = cleave cone, 1 = radial ring, 2 = mortar diamond,
/// 3 = surge charge ring). Shared client/server spelling.
pub const TELEGRAPH_CONE: u8 = 0;
pub const TELEGRAPH_RING: u8 = 1;
pub const TELEGRAPH_DIAMOND: u8 = 2;
pub const TELEGRAPH_CHARGE: u8 = 3;

/// Comeback highlight kind codes for `GameEventDto::ComebackHighlight`
/// (05 §1.5: 0 = last-second ley-capture, 1 = parry chain, 2 = boss
/// delivery, 3 = bankrupt rebuild, 4 = CEO's own barrage).
pub const COMEBACK_LAST_SECOND_LEY: u8 = 0;
pub const COMEBACK_PARRY_CHAIN: u8 = 1;
pub const COMEBACK_BOSS_DELIVERY: u8 = 2;
pub const COMEBACK_BANKRUPT_REBUILD: u8 = 3;
pub const COMEBACK_CEO_BARRAGE: u8 = 4;

/// Almanac entry category (`03` §5.2: 16+10+12+6+6+10 = 60 entries;
/// matches the SQLite `almanac_entries.category` CHECK values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlmanacCategory {
    Relic,
    Strain,
    Cryptid,
    Fever,
    Hybrid,
    Combo,
}

impl AlmanacCategory {
    /// SQLite `almanac_entries.category` value (002_almanac.sql CHECK).
    pub const fn as_str(self) -> &'static str {
        match self {
            AlmanacCategory::Relic => "relic",
            AlmanacCategory::Strain => "strain",
            AlmanacCategory::Cryptid => "cryptid",
            AlmanacCategory::Fever => "fever",
            AlmanacCategory::Hybrid => "hybrid",
            AlmanacCategory::Combo => "combo",
        }
    }

    /// Entry count within this category (`03` §5.2).
    pub const fn entry_count(self) -> u8 {
        match self {
            AlmanacCategory::Relic => 16,
            AlmanacCategory::Strain => 10,
            AlmanacCategory::Cryptid => 12,
            AlmanacCategory::Fever => 6,
            AlmanacCategory::Hybrid => 6,
            AlmanacCategory::Combo => 10,
        }
    }
}

/// One row of the `GET /api/almanac` response (05 §3.3): cosmetic flags
/// only — no mechanics, no riddles server-side (riddle text is client data,
/// `03` §5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlmanacEntryDto {
    /// Canonical entry id (`relic_01`..`combo_10`).
    pub entry_id: String,
    pub category: AlmanacCategory,
    /// Display order within the category (1-based).
    pub slot: u8,
    /// Whether this account has discovered the entry.
    pub discovered: bool,
    /// Unix milliseconds of first discovery; `None` while veiled.
    pub discovered_at: Option<i64>,
    /// Near-miss "teased" state (silhouette detail + one-line riddle;
    /// capped one tease per entry per match, `03` §5.4).
    pub teaser: bool,
}

/// One earned trophy of the 16 feat trophies (`03` §5.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrophyDto {
    /// Trophy slug (`trophy_ember_wing`..`trophy_fortunes_favorite`).
    pub trophy_id: String,
    /// Whether the account has earned it.
    pub earned: bool,
    /// Unix milliseconds of the grant; `None` while unearned.
    pub earned_at: Option<i64>,
}

/// Boss-theatre projection for a phased boss (`04` Part 2 §2 Three-Tell
/// Rule): current phase, the tell being painted, and its bark line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossTheatreDto {
    pub boss: EntityId,
    /// Phase machine stage (0 = phase 1 baseline, 1 = phase 2, ...).
    pub phase: u8,
    /// Telegraph decal kind (`TELEGRAPH_*` code).
    pub tell_type: u8,
    /// Tell windup length in whole ticks (integer windows, M5).
    pub tell_ticks: u32,
    /// Deterministic bark line id (`04` §3.2 B-series); `None` = silent.
    pub bark: Option<u8>,
}

// ---------------------------------------------------------------------------
// Entities — SPEC.md §3 / DESIGN.md §5
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityKind {
    // Friendly / player faction
    Sprout,
    Tree,
    PoliceStation,
    SwatBarracks,
    EcoRangerOutpost,
    PoliceOfficer,
    SolarPanel,
    VineWall,
    PoisonThornWall,
    EcoTurret,
    SeedMortar,
    // Lumberjack faction
    RegularLumberjack,
    ChainsawBrute,
    BulldozerMech,
    CeoPolluterBoss,
    MegaLumberjack,
    PyroSawyer,
    ShieldHarvester,
    // Neutral / environment
    Rock,
    OvergrowthPatch,
    /// Dropped power-up core pickup (one of the 3 kinds).
    PowerCore(PowerCoreKind),
    /// Roaming neutral cryptid (`03` §3). Non-blocking, non-Lumberjack,
    /// non-boss; ownership-free; not a valid structure target.
    Cryptid(CryptidKind),
    /// Fixed secret quest shrine (`06` §1). Neutral, non-blocking,
    /// non-targetable: rides the exact same occupancy semantics as
    /// `EntityKind::Cryptid` (Q3).
    QuestShrine(QuestShrineKind),
    /// Wandering/fixed neutral World NPC (`07` §1.1). Neutral by omission:
    /// not Lumberjack-faction, not a structure, not a boss (W3); only the
    /// Awakened Watchman becomes targetable (and only by its challenger).
    WorldNpc(WorldNpcKind),
    /// Ambient town villager (`09` §1.3, Loop 3). Neutral, non-blocking,
    /// non-targetable (`[F]` = Listen).
    AmbientNpc(AmbientNpcKind),
    /// Town Offering Bowl (`09` §1.4, Loop 3). Neutral, non-blocking (`[F]` = Offer).
    OfferingBowl(TownId),
    /// Town Whispering Signpost (`09` §1.4, Loop 3). Neutral, non-blocking (`[F]` = Read).
    WhisperingSignpost(TownId),
}

impl EntityKind {
    /// Returns true for the Lumberjack AI faction (targets of Police, turrets,
    /// Eco-Guardian bots, and the LAW upgrade path).
    pub fn is_lumberjack_faction(self) -> bool {
        matches!(
            self,
            EntityKind::RegularLumberjack
                | EntityKind::ChainsawBrute
                | EntityKind::BulldozerMech
                | EntityKind::CeoPolluterBoss
                | EntityKind::MegaLumberjack
                | EntityKind::PyroSawyer
                | EntityKind::ShieldHarvester
        )
    }

    /// Returns true for player-owned placeable structures (hotbar Slot 2..=5).
    pub fn is_structure(self) -> bool {
        matches!(
            self,
            EntityKind::PoliceStation
                | EntityKind::SwatBarracks
                | EntityKind::EcoRangerOutpost
                | EntityKind::SolarPanel
                | EntityKind::VineWall
                | EntityKind::PoisonThornWall
                | EntityKind::EcoTurret
                | EntityKind::SeedMortar
        )
    }

    /// Returns true for boss-tier entities rendered with a top-center HP bar.
    pub fn is_boss(self) -> bool {
        matches!(
            self,
            EntityKind::CeoPolluterBoss | EntityKind::MegaLumberjack
        )
    }

    /// The cryptid kind, if this is [`EntityKind::Cryptid`].
    pub const fn cryptid_kind(self) -> Option<CryptidKind> {
        match self {
            EntityKind::Cryptid(kind) => Some(kind),
            _ => None,
        }
    }

    /// The quest shrine kind, if this is [`EntityKind::QuestShrine`].
    pub const fn quest_shrine_kind(self) -> Option<QuestShrineKind> {
        match self {
            EntityKind::QuestShrine(kind) => Some(kind),
            _ => None,
        }
    }

    /// The world NPC kind, if this is [`EntityKind::WorldNpc`] (`07` §1.1
    /// item 2, mirroring `cryptid_kind()`/`quest_shrine_kind()`).
    pub const fn world_npc_kind(self) -> Option<WorldNpcKind> {
        match self {
            EntityKind::WorldNpc(kind) => Some(kind),
            _ => None,
        }
    }
}

/// Power Core pickup kinds dropped by the boss-faction harvesters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerCoreKind {
    Overdrive,
    ShieldCell,
    TeslaCharge,
}

/// Rival Sprout AI bot personalities (`DESIGN.md` §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BotPersonality {
    Farmer,
    Raider,
    EcoGuardian,
}

impl BotPersonality {
    /// Target lobby composition mix: Farmer 40% / Raider 35% / Eco-Guardian 25%.
    pub fn spawn_weight(self) -> f32 {
        match self {
            BotPersonality::Farmer => 0.40,
            BotPersonality::Raider => 0.35,
            BotPersonality::EcoGuardian => 0.25,
        }
    }
}

/// Sprite facing direction matching `sproutFront/Back/Left/Right.png`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Front,
    Back,
    Left,
    Right,
}

impl Direction {
    /// Maps a movement/aim vector to the closest cardinal sprite facing.
    pub fn from_vector(dx: f32, dy: f32) -> Direction {
        if dx == 0.0 && dy == 0.0 {
            // Zero vector (idle): default to the front-facing sprite.
            Direction::Front
        } else if dx.abs() >= dy.abs() {
            if dx >= 0.0 {
                Direction::Right
            } else {
                Direction::Left
            }
        } else if dy >= 0.0 {
            Direction::Front
        } else {
            Direction::Back
        }
    }
}

// ---------------------------------------------------------------------------
// Player-input DTOs
// ---------------------------------------------------------------------------

/// Per-player tick input consumed by `World::step` (SPEC.md §3.2 `Input`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InputCmd {
    pub player_id: PlayerId,
    pub seq: u32,
    pub move_x: f32, // -1.0..=1.0
    pub move_y: f32, // -1.0..=1.0
    pub sprint: bool,
    pub aim_angle: f32, // radians
}

// ---------------------------------------------------------------------------
// Snapshot DTOs — SPEC.md §3.3
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnlockedPipsDto {
    pub grove: u8,
    pub law: u8,
    pub tech: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquippedCosmeticsDto {
    pub skin: String,
    pub tree: String,
    pub drone: String,
    pub kill: String,
    pub emote: String,
}

impl Default for EquippedCosmeticsDto {
    fn default() -> Self {
        EquippedCosmeticsDto {
            skin: "skin_default".to_string(),
            tree: "tree_default".to_string(),
            drone: "drone_default".to_string(),
            kill: "kill_default".to_string(),
            emote: "emote_wave".to_string(),
        }
    }
}

/// Full HUD state for the snapshot-receiving player (bottom-left bars, hotbar
/// cooldowns, side-box pips, active bounty, supporter flag).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelfHudState {
    pub player_id: PlayerId,
    pub entity_id: EntityId,
    pub display_name: String,
    pub hp: u16,
    pub max_hp: u16,
    pub energy: u8,
    pub max_energy: u8,
    pub wood: u16,
    pub biomass: u16,
    pub carbon_credits: u32,
    pub xp: u32,
    pub level: u8,
    pub next_level_xp: u32,
    pub sprout_class: SproutClass,
    pub unlocked_pips: UnlockedPipsDto,
    pub ability_cooldown_remaining: f32,
    pub ability_max_cooldown: f32,
    /// Remaining cooldown (seconds) per hotbar slot, indexed 0..=4.
    pub hotbar_cooldowns: [f32; 5],
    pub equipped_cosmetics: EquippedCosmeticsDto,
    pub active_bounty: Option<BountyDto>,
    pub supporter_badge: bool,
    /// Firebird Frenzy buff seconds remaining (LORE.md §3.2; 0 = inactive).
    #[serde(default)]
    pub firebird_secs_remaining: f32,
    /// Rooted (Vine Wall / Titan Stomp) status flag for HUD tinting.
    #[serde(default)]
    pub rooted: bool,
    /// Slowed (Poison Wall / seed slow) status flag for HUD tinting.
    #[serde(default)]
    pub slowed: bool,
    /// Local player's live Eco-Combo rank (`02` §4.1.6; `None` = sub-B,
    /// badge hidden).
    #[serde(default)]
    pub combo_rank: Option<ComboRank>,
    /// Live XP/credit multiplier (`1.0` when no live chain; `02` §4.1.3).
    #[serde(default)]
    pub combo_multiplier: f32,
    /// Chain-window seconds remaining (`0.0..=6.0`), badge drain bar.
    #[serde(default)]
    pub combo_window_secs: f32,
    /// Pending secret hybrid offer awaiting `Space`/`E` (`03` §4.2 rule 1).
    #[serde(default)]
    pub hybrid_offer: Option<HybridKind>,
    /// Stored charges, `1..=3` (Perun's Lightning Jar HUD pips; else 0).
    #[serde(default)]
    pub relic_charges: u8,
    /// Secondary power (right-click) cooldown seconds remaining.
    #[serde(default)]
    pub secondary_cooldown_remaining: f32,
    /// Secondary power full cooldown in seconds.
    #[serde(default)]
    pub secondary_max_cooldown: f32,
    /// Overdrive buff seconds remaining (0 = inactive).
    #[serde(default)]
    pub overdrive_secs_remaining: f32,
    /// Active quest-blessing bitmask (5 low bits, one per shrine; `06` §2.1).
    #[serde(default)]
    pub blessings: u16,
    /// Which shrines still offer a free Talisman Echo attunement this match
    /// (bitmask over `QuestShrineKind::ALL`; `06` §2.3).
    #[serde(default)]
    pub echo_ready: u16,
    /// Bitmask of discovered quest shrines (bit i =
    /// `QuestShrineKind::ALL[i]`; `07` §3).
    #[serde(default)]
    pub discovered_shrines: u8,
    /// Grove Resonance active (2+ full-blessing bits set; `07` §4).
    #[serde(default)]
    pub grove_resonance: bool,
}

impl Default for SelfHudState {
    fn default() -> Self {
        SelfHudState {
            player_id: 0,
            entity_id: 0,
            display_name: String::new(),
            hp: 0,
            max_hp: 0,
            energy: 0,
            max_energy: 0,
            wood: 0,
            biomass: 0,
            carbon_credits: 0,
            xp: 0,
            level: 0,
            next_level_xp: 0,
            sprout_class: SproutClass::Sproutling,
            unlocked_pips: UnlockedPipsDto::default(),
            ability_cooldown_remaining: 0.0,
            ability_max_cooldown: 0.0,
            hotbar_cooldowns: [0.0; 5],
            equipped_cosmetics: EquippedCosmeticsDto::default(),
            active_bounty: None,
            supporter_badge: false,
            firebird_secs_remaining: 0.0,
            rooted: false,
            slowed: false,
            combo_rank: None,
            combo_multiplier: 0.0,
            combo_window_secs: 0.0,
            hybrid_offer: None,
            relic_charges: 0,
            secondary_cooldown_remaining: 0.0,
            secondary_max_cooldown: 0.0,
            overdrive_secs_remaining: 0.0,
            blessings: 0,
            echo_ready: 0,
            discovered_shrines: 0,
            grove_resonance: false,
        }
    }
}

/// Global climate telemetry rendered into the `#temp` / `#carbon-emmision` bars.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClimateStateDto {
    /// Global carbon emission meter, 0.0..=1000.0.
    pub carbon: f32,
    /// Global temperature, 14.0..=30.0 degrees Celsius.
    pub temperature: f32,
    pub active_event: ClimateEvent,
    /// Seconds remaining on the Climate Catastrophe evacuation countdown.
    pub catastrophe_timer: Option<f32>,
    /// Net carbon rate (emissions minus sequestration) per second.
    pub net_carbon_rate: f32,
    /// Dynamic regional mood of each of the 8 towns (`09` §1.3), evaluated at 1 Hz.
    #[serde(default)]
    pub town_moods: [TownMood; 8],
    /// Live match-wide resonance (`0..=6`) for each of the 6 interlocking threads (`09` Part II).
    #[serde(default)]
    pub thread_resonance: [u8; 6],
}

/// One viewport-culled entity in a 30 TPS `Snapshot`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntitySnapshotDto {
    pub id: EntityId,
    pub kind: EntityKind,
    /// Owning player for structures/trees/Sprouts; `None` for neutral entities.
    pub owner_id: Option<PlayerId>,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: u16,
    pub max_hp: u16,
    pub facing: Direction,
    /// Rotation for turrets, walls, and directional effects (radians).
    pub angle: f32,
    /// Floating name/boss label; `None` hides the label.
    pub label: Option<String>,
    pub sprout_class: Option<SproutClass>,
    pub tree_stage: Option<TreeStage>,
    /// Sapling growth countdown in whole seconds (60..0), Saplings only.
    pub sapling_countdown: Option<u8>,
    /// Cosmetic skin id overriding the default sprite overlay.
    pub cosmetic_skin: Option<String>,
    pub level: Option<u8>,
    pub is_bot: bool,
    pub stunned: bool,
    pub poisoned: bool,
    pub slowed: bool,
    /// Energy shield HP (LAW pip 3 Eco-Rangers, Gaia-tier effects).
    pub shield_hp: u16,
    /// Blessed Golden Sapling flag on trees (LORE.md §3.4).
    #[serde(default)]
    pub blessed: bool,
    /// Firebird Frenzy active flag on Sprouts (LORE.md §3.2).
    #[serde(default)]
    pub firebird_active: bool,
    /// Dash i-frames active flag on Sprouts (Sproutling / Raider lineage).
    #[serde(default)]
    pub dashing: bool,
    /// Apex Stalker camouflage active flag on Sprouts.
    #[serde(default)]
    pub invisible: bool,
    /// Rooted (Vine Wall / Titan Stomp) status flag.
    #[serde(default)]
    pub rooted: bool,
    /// Active relic held by this Sprout (`03` §1.0; 1-slot).
    #[serde(default)]
    pub relic: Option<RelicId>,
    /// Active match-scoped charm (`03` §3.4).
    #[serde(default)]
    pub charm: Option<CharmId>,
    /// Active secret hybrid evolution (`03` §4.2).
    #[serde(default)]
    pub hybrid: Option<HybridKind>,
    /// Mutated strain overlay for tree entities (`03` §2).
    #[serde(default)]
    pub strain: Option<TreeStrain>,
    /// Eco-Combo rank (server-authoritative; `02` §4.1.6). `None` =
    /// sub-B/invisible.
    #[serde(default)]
    pub combo_rank: Option<ComboRank>,
    /// Chain-window seconds remaining (`0.0..=6.0`), badge drain bar.
    #[serde(default)]
    pub combo_window_secs: f32,
    /// Additive momentum channel projection (`02` §1.2).
    #[serde(default)]
    pub momentum: MomentumState,
    /// Cryptid lifecycle phase (`0` = spawning, `1` = active, `2` = fading).
    #[serde(default)]
    pub cryptid_phase: Option<u8>,
}

/// One live projectile in a `Snapshot`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectileDto {
    pub id: EntityId,
    pub owner_id: PlayerId,
    pub kind: ProjectileKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Renderer tint (hex or CSS color string, e.g. `"#40E0D0"` police tracers).
    pub color: String,
    pub radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectileKind {
    PoliceLaser, // Yellow tracer bullet, 30 dmg, 10 tile range
    CryoRound,   // SWAT cryo-net round: 40% slow for 1.5s, 42 dmg
    TwinLaser,   // Eco-Ranger twin laser, 55 dmg
    SeedShot,    // Eco-Turret high-velocity seed, 25 dmg
    MortarShell, // Seed Mortar 45 AoE shell, sprouting Saplings
    SeedDart,    // Raider/Stalker ranged primary attack
    SmogGlob,    // CEO Polluter 55 ranged smog attack
    FlameWave,   // Mega-Lumberjack flame trail
    ScorchBolt,  // Pyro-Sawyer fiery bolt
    BossSawblade, // Boss-faction spinning sawblade
    ThornLance,  // Bramble-thorn lance
    ArcBolt,     // Chain-lightning arc bolt
    GaleChakram, // Gale chakram disc
}

/// Juice events emitted alongside a `Snapshot` (floating text, particles, cues).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GameEventDto {
    /// Floating damage/resource number at a world position.
    FloatingText {
        x: f32,
        y: f32,
        text: String,
        color: String,
    },
    /// Particle burst (wood chips, leaves, petals, acid drops).
    ParticleBurst {
        x: f32,
        y: f32,
        particle: String,
        count: u16,
        color: String,
    },
    /// WebAudio synthesis cue id (chop, plant, laser, upgrade, bounty, thunder).
    SoundCue {
        cue: String,
        /// Optional world position for spatialized/panned playback.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y: Option<f32>,
    },
    /// Kill feed line: `killer` eliminated `victim` (victim -> killer bounty).
    /// `killer_id` attributes the kill for lifetime counters / quests
    /// (`06` §3 item 6); `None` in legacy/env deaths.
    KillFeed {
        killer: String,
        victim: String,
        cause: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        killer_id: Option<PlayerId>,
    },
    /// Climate event banner with the event name and description.
    ClimateBanner {
        event: ClimateEvent,
        message: String,
    },
    /// Boss spawn alert with boss kind and world position.
    BossAlert {
        kind: EntityKind,
        x: f32,
        y: f32,
    },
    /// Player emote bubble.
    EmoteBubble {
        player_id: PlayerId,
        emote_id: String,
    },

    // --- Loop 2: kinetic & mastery layer (02) ------------------------------
    /// Combo rank crossed the visibility threshold (B+) or SSS broadcast.
    ComboRankUp {
        player_id: PlayerId,
        rank: ComboRank,
    },
    /// Flow State entered/exited (local-player feed only).
    FlowState {
        player_id: PlayerId,
        active: bool,
    },
    /// Successful Axe-Parry (deflection resolved server-side; 02 §2.2).
    ParryLanded {
        player_id: PlayerId,
        x: f32,
        y: f32,
    },
    /// Wall-Slam crit credited (02 §2.3) — kill-feed witty line source.
    WallSlam {
        slammer: String,
        victim: String,
        damage: u16,
    },
    /// Domino Timber telegraph started (36-tick fall line, 02 §2.4).
    DominoTelegraph {
        x: f32,
        y: f32,
        dir_x: f32,
        dir_y: f32,
        stage: TreeStage,
    },
    /// Domino crush resolution hop (damage + 300 u/s knock impulse).
    DominoCrush {
        x: f32,
        y: f32,
        hop: u8,
    },
    /// Map-wide SSS broadcast: "{player} became Leshy's Avatar" (max 3/match).
    SssBroadcast {
        player_id: PlayerId,
        name: String,
    },

    // --- Loop 3: living world (03) -----------------------------------------
    RelicPickedUp {
        player_id: PlayerId,
        relic: RelicId,
        x: f32,
        y: f32,
    },
    RelicDropped {
        player_id: PlayerId,
        relic: RelicId,
        x: f32,
        y: f32,
    },
    /// A relic rule-bend fired (gold floating text; LORE.md §3 juice).
    RelicProc {
        player_id: PlayerId,
        relic: RelicId,
        text: String,
    },
    BargainBroken {
        player_id: PlayerId,
        relic: RelicId,
    },
    StrainCrossBred {
        x: f32,
        y: f32,
        strain: TreeStrain,
    },
    /// Cryptid lifecycle: spawn / contact / flee / despawn / reward phases.
    /// `player` attributes the reward resolution to the counter ledger
    /// (`06` §3 item 5); `None` on non-attributed phases.
    CryptidEvent {
        kind: CryptidKind,
        phase: u8,
        x: f32,
        y: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<PlayerId>,
    },
    /// Server-detected Almanac discovery (03 §5; routed to the local player
    /// only — the server accumulates the same event into match telemetry).
    AlmanacDiscovery {
        player_id: PlayerId,
        entry_id: String,
    },
    /// Hybrid transformation (03 §4.2 rule 4 broadcast rule).
    HybridTransformed {
        player_id: PlayerId,
        kind: HybridKind,
        public: bool,
    },

    // --- Loop 4: boss theatre & interactive events (04) --------------------
    BossPhaseChange {
        boss: EntityId,
        new_phase: u8,
        x: f32,
        y: f32,
    },
    /// Deterministic boss/bark line id (04 §3.2 B-series; feed rate-capped).
    BossBark {
        id: u8,
    },
    /// Client decal paint (cone/ring/diamond; zero sim-side ground objects).
    TelegraphPainted {
        kind: u8,
        x: f32,
        y: f32,
        radius: f32,
        fill_secs: f32,
    },
    LeyNodeCaptured {
        player_id: PlayerId,
        x: f32,
        y: f32,
    },
    LeySpringPlanted {
        player_id: PlayerId,
        x: f32,
        y: f32,
    },
    EraAverted {
        tick: u64,
    },
    /// Curated comeback highlight (04 §3.5) for the highlight reel.
    ComebackHighlight {
        kind: u8,
        player_id: PlayerId,
    },

    // --- Loop 6: secret quest shrines (06) ---------------------------------
    /// Reply to every commune: the next riddle line for the owning player
    /// only (`06` §3 item 4).
    QuestDialogue {
        player_id: PlayerId,
        quest: QuestShrineKind,
        stage: u8,
    },
    /// A quest stage condition was resolved (stage advance confirmation).
    QuestStageCleared {
        player_id: PlayerId,
        quest: QuestShrineKind,
        stage: u8,
    },
    /// Quest fully completed (client toast + badge telemetry).
    QuestCompleted {
        player_id: PlayerId,
        quest: QuestShrineKind,
    },
    /// Lucky Stump jackpot proc (lifetime jackpot counter, `06` §6.2).
    LuckyStump {
        player_id: PlayerId,
    },

    // --- Loop 7: wandering NPCs & world secrets (07) -----------------------
    /// The Pilgrim answered a commune (dialogue, owning player only; `offered_tithe`
    /// marks the Tithe resolution — granted or refused).
    PilgrimDialogue {
        player_id: PlayerId,
        offered_tithe: bool,
    },
    /// The Watchman received a challenge / finished rousing (owning player;
    /// `awakened` distinguishes challenge accepted from the rouse start).
    WatchmanChallenge {
        player_id: PlayerId,
        awakened: bool,
    },
    /// The Watchman duel was won (broadcast; badge telemetry, `07` §2.5).
    WatchmanDefeated {
        player_id: PlayerId,
    },
    /// First discovery of a quest shrine (owning player; pin paint + almanac
    /// ledger, `07` §3).
    ShrineDiscovered {
        player_id: PlayerId,
        quest: QuestShrineKind,
    },

    // --- Loop 3 of 09: ambient town NPCs & props ---------------------------
    /// Folkloric murmur or signpost riddle from `[F]` near a town NPC/signpost
    /// (owning player only; client maps `(speaker_idx / town, pool_idx, mood, echo_level)`
    /// to pure client text).
    TownDialogue {
        player_id: PlayerId,
        town: TownId,
        speaker: String,
        pool_idx: u8,
        mood: TownMood,
        echo_level: u8,
        is_signpost: bool,
    },
    /// Offering Bowl accepted an offering (`5 wood` or `10 energy`) and pulsed
    /// the town's thread echo (`09` §1.4).
    OfferingAccepted {
        player_id: PlayerId,
        town: TownId,
        reward_kind: u8,
    },

    // --- Loop 4 of 09: six interlocking threads ----------------------------
    /// A conspiracy thread's match-wide `QuestEcho` resonance crossed a tier
    /// (`>= 3` deepening murmurs, `6` capstone armed).
    ThreadResonanceRaised {
        thread: u8,
        new_level: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeaderboardEntryDto {
    pub rank: u8,
    pub player_id: PlayerId,
    pub display_name: String,
    pub eco_score: u32,
    pub level: u8,
    pub sprout_class: SproutClass,
    pub is_bot: bool,
    pub supporter_badge: bool,
}

/// One point on the 200×200 minimap (players, trees, polluters, pollution heat).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MinimapPointDto {
    /// Tile coordinate, 0..=199.
    pub tile_x: u16,
    pub tile_y: u16,
    pub kind: EntityKind,
    pub team: u8, // 0 = neutral, 1 = player faction, 2 = lumberjack faction
}

/// An active Carbon Credit bounty placed on a rival Sprout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BountyDto {
    pub target_player_id: PlayerId,
    pub target_name: String,
    pub placer_player_id: PlayerId,
    pub amount: u32,
}

// ---------------------------------------------------------------------------
// Client -> Server WebSocket messages (SPEC.md §3.2)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Authenticate / join arena with optional session token & chosen display name
    Join {
        display_name: String,
        session_token: Option<String>,
        /// Capability flags (05 §0.2 C10). Old clients omit → empty vec; the
        /// server gates new event emission + new input verbs on
        /// `features.contains("living_world")`.
        #[serde(default)]
        features: Vec<String>,
    },
    /// Continuous movement & facing input (sent at up to 30Hz)
    Input {
        seq: u32,
        move_x: f32,    // -1.0..=1.0
        move_y: f32,    // -1.0..=1.0
        sprint: bool,   // Shift key
        aim_angle: f32, // Radians from player center to mouse cursor
    },
    /// Action command: chop/melee (E or left-click with no build slot selected)
    PrimaryAction { world_x: f32, world_y: f32 },
    /// Place or upgrade structure on tile (Click with hotbar slot 0..=4 selected)
    PlaceStructure {
        slot: HotbarSlot,
        tile_x: u16,
        tile_y: u16,
    },
    /// Activate class ability (Spacebar)
    UseAbility { world_x: f32, world_y: f32 },
    /// Purchase a pip in the right-hand side-box (GROVE / LAW / TECH, pip 1..=3)
    BuyTechPip { branch: TechBranch },
    /// Choose class evolution at Level 5, 10, or 15
    SelectEvolution { target_class: SproutClass },
    /// Place a Carbon Credit bounty on a rival Sprout
    PlaceBounty { target_player_id: PlayerId },
    /// Trigger in-game emote (Key C wheel)
    SendEmote { emote_id: String },
    /// Update viewport dimensions for server-side spatial culling
    Viewport { width: f32, height: f32 },
    /// Ping for latency indicator
    Ping { client_ts: u64 },

    // --- Living-world input verbs (03; gated on "living_world" feature) ---
    /// Q tap: instantly drop the active *non-cursed* relic at the player's
    /// feet (`03` §1.0). Cursed relics reject with a `Notice` (see
    /// [`ClientMsg::BreakBargain`]).
    DropRelic,
    /// Q hold: begin the 2 s rooted, interruptible "Break the Bargain"
    /// channel on a cursed relic (`03` §1.0). Server-authoritative rooting.
    BreakBargain,
    /// Respond to a pending secret hybrid offer (`03` §4.2 rule 1):
    /// accept = transform, decline = final for the match.
    AcceptHybridEvo { accept: bool },
    /// Secondary power (right-click) aimed at a world position.
    UseSecondaryPower { world_x: f32, world_y: f32 },
    /// [F] commune with a secret quest shrine (`06` §1): advances the
    /// player's stage when the server-authoritative condition holds.
    /// Rate-limited to 1 per 30 ticks; gated on "living_world".
    Commune { shrine_id: EntityId },
}

// ---------------------------------------------------------------------------
// Server -> Client WebSocket messages (SPEC.md §3.3)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum ServerMsg {
    /// Initial handshake response with world dimensions & player entity assignment
    Welcome {
        player_id: PlayerId,
        entity_id: EntityId,
        grid_width: u16,
        grid_height: u16,
        tile_size: f32,
        tick_rate: u16,
    },
    /// Authoritative tick snapshot (30 Hz) containing viewport-culled entities + player HUD state
    Snapshot {
        tick: u64,
        last_input_seq: u32,
        self_state: SelfHudState,
        climate: ClimateStateDto,
        entities: Vec<EntitySnapshotDto>,
        projectiles: Vec<ProjectileDto>,
        events: Vec<GameEventDto>,
    },
    /// Periodic low-frequency broadcast (every 15 ticks / 0.5s): Leaderboard, Minimap, Bounties
    RadarAndLeaderboard {
        leaderboard: Vec<LeaderboardEntryDto>,
        minimap_points: Vec<MinimapPointDto>,
        active_bounties: Vec<BountyDto>,
    },
    /// Prompt client to pick an evolution at Level 5, 10, or 15
    EvolutionAvailable {
        level: u8,
        options: Vec<SproutClass>,
    },
    /// Pong response
    Pong { client_ts: u64, server_tick: u64 },
    /// Error / notification toast
    Notice { kind: String, message: String },
    /// A secret hybrid trigger completed; whisper banner (dark vignette,
    /// "The forest kept a seed for you.", `Space`/`E` to answer; `03` §4.2).
    /// `SelfHudState.hybrid_offer` mirrors it for reconnect safety.
    HybridOffer { kind: HybridKind, expires_secs: f32 },
}

// ---------------------------------------------------------------------------
// XP / level curve (DESIGN.md §2.2)
// ---------------------------------------------------------------------------

/// Cumulative XP required to *reach* level `n` from level 1:
/// `XP(N) = round(120 * (N - 1)^1.65)`.
/// Level 1 requires 0 XP; values above [`MAX_LEVEL`] return `None`.
pub fn xp_for_level(level: u8) -> Option<u32> {
    if (1..=MAX_LEVEL).contains(&level) {
        let n = (level - 1) as f64;
        Some((120.0 * n.powf(1.65)).round() as u32)
    } else {
        None
    }
}

/// Level reached with a given cumulative XP total (1..=MAX_LEVEL).
pub fn level_for_xp(xp: u32) -> u8 {
    for level in (1..=MAX_LEVEL).rev() {
        if xp >= xp_for_level(level).expect("level in range") {
            return level;
        }
    }
    1
}

/// XP still needed to advance from `level` to `level + 1`
/// (`None` at the level cap).
pub fn xp_to_next_level(level: u8) -> Option<u32> {
    if level >= MAX_LEVEL {
        None
    } else {
        Some(
            xp_for_level(level + 1).expect("level in range")
                - xp_for_level(level).expect("level in range"),
        )
    }
}

// ---------------------------------------------------------------------------
// Store & Auth REST DTOs (SPEC.md §5.2 / §5.3) + SKU catalog (DESIGN.md §6)
// ---------------------------------------------------------------------------

/// Cosmetic / entitlement category used by `/api/shop/equip` and the locker UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CosmeticCategory {
    Skin,
    Tree,
    Drone,
    Kill,
    Emote,
    AccountPass,
    BattlePass,
    CurrencyPack,
}

/// One purchasable item in the persistent account store (`DESIGN.md` §6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkuDto {
    pub sku: String,
    pub display_name: String,
    pub category: CosmeticCategory,
    /// Price in USD cents; `None` for Credit-only items.
    pub price_usd_cents: Option<u32>,
    /// Price in Carbon Credits; `None` for USD / Sandbox-only items.
    pub price_credits: Option<u32>,
    /// Cosmetic visuals / entitlement description shown in the store modal.
    pub description: String,
}

/// Season 1 Battle Pass reward track tier (`battle_pass_s1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattlePassTierDto {
    pub tier: u8,
    pub reward_name: String,
    pub reward_kind: String,
}

/// Response of `GET /api/auth/config` (SPEC.md §5.2.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthConfigDto {
    pub google_client_id: Option<String>,
    pub mock_google_enabled: bool,
}

/// `POST /api/auth/google` — real Google mode (ID token) request body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleLoginRequest {
    pub credential: String,
}

/// `POST /api/auth/google` — Dev/Sandbox mode request body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockGoogleLoginRequest {
    pub mock_email: String,
    pub mock_name: String,
    pub link_session_token: Option<String>,
}

/// `POST /api/auth/guest` response body (also used for Google login).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSessionDto {
    pub session_token: String,
    pub user: UserDto,
    pub profile: ProfileDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserDto {
    pub id: i64,
    pub google_sub: Option<String>,
    pub is_guest: bool,
    pub email: Option<String>,
    pub display_name: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileDto {
    pub carbon_credits: u32,
    pub lifetime_xp: u32,
    pub matches_played: u32,
    pub high_eco_score: u32,
    pub supporter_pass: bool,
    pub battle_pass_premium: bool,
    pub battle_pass_xp: u32,
    pub unlocked_pips: UnlockedPipsDto,
    pub owned_cosmetics: Vec<String>,
    pub equipped_cosmetics: EquippedCosmeticsDto,
}

/// `GET /api/profile` adds recent ledger entries on top of the auth session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileResponseDto {
    pub user: UserDto,
    pub profile: ProfileDto,
    pub recent_transactions: Vec<LedgerEntryDto>,
}

/// One idempotent ledger row (`SPEC.md` §5.3.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntryDto {
    pub id: i64,
    pub idem_key: String,
    pub tx_type: String,
    pub sku: Option<String>,
    pub amount_cents: i64,
    pub credits_delta: i64,
    pub status: String,
    pub created_at: i64,
}

/// `POST /api/shop/checkout` request body (SPEC.md §5.3.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Stripe,
    SandboxCard,
    Credits,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutRequest {
    pub sku: String,
    /// Client-generated UUID guaranteeing single fulfillment on replay.
    pub idem_key: String,
    pub payment_method: PaymentMethod,
    pub card_number: Option<String>,
}

/// `POST /api/shop/checkout` response body (success, idempotent replay,
/// or Stripe redirect).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CheckoutResponse {
    /// Sandbox / Credits purchase completed (or idempotent replay hit).
    Completed {
        sku: String,
        credits_granted: u32,
        receipt: LedgerEntryDto,
    },
    /// Real Stripe mode: client should redirect to this Checkout URL.
    CheckoutUrl { sku: String, checkout_url: String },
}

/// `POST /api/shop/equip` request body (SPEC.md §5.3.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipRequest {
    /// Cosmetic slot to change.
    pub category: CosmeticCategory,
    /// Owned cosmetic item id, e.g. `"skin_solar_knight"`.
    pub item_id: String,
}

/// `GET /api/shop/catalog` response body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShopCatalogDto {
    pub skus: Vec<SkuDto>,
    pub battle_pass_season: String,
    pub battle_pass_tiers: Vec<BattlePassTierDto>,
}

/// Structured decline error returned with HTTP 402 (`SPEC.md` §5.3.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclineErrorDto {
    pub error: String, // "card_declined"
    pub message: String,
}

// ---------------------------------------------------------------------------
// SKU catalog — DESIGN.md §6
// ---------------------------------------------------------------------------

/// Season name shown on the battle pass track.
pub const BATTLE_PASS_SEASON: &str = "Season 1: Gaia Rising";

/// The 10-tier Season 1 reward track unlocked by `battle_pass_s1`.
pub fn battle_pass_s1_tiers() -> Vec<BattlePassTierDto> {
    vec![
        BattlePassTierDto {
            tier: 1,
            reward_name: "100 Carbon Credits".to_string(),
            reward_kind: "credits".to_string(),
        },
        BattlePassTierDto {
            tier: 2,
            reward_name: "Emote: Nature Salute".to_string(),
            reward_kind: "emote".to_string(),
        },
        BattlePassTierDto {
            tier: 3,
            reward_name: "300 Carbon Credits".to_string(),
            reward_kind: "credits".to_string(),
        },
        BattlePassTierDto {
            tier: 4,
            reward_name: "Daisy Sprout Skin".to_string(),
            reward_kind: "skin".to_string(),
        },
        BattlePassTierDto {
            tier: 5,
            reward_name: "500 Carbon Credits".to_string(),
            reward_kind: "credits".to_string(),
        },
        BattlePassTierDto {
            tier: 6,
            reward_name: "Kill Effect: Leaf Storm".to_string(),
            reward_kind: "kill_effect".to_string(),
        },
        BattlePassTierDto {
            tier: 7,
            reward_name: "800 Carbon Credits".to_string(),
            reward_kind: "credits".to_string(),
        },
        BattlePassTierDto {
            tier: 8,
            reward_name: "Bumblebee Patrol Pack".to_string(),
            reward_kind: "drone".to_string(),
        },
        BattlePassTierDto {
            tier: 9,
            reward_name: "1,000 Carbon Credits".to_string(),
            reward_kind: "credits".to_string(),
        },
        BattlePassTierDto {
            tier: 10,
            reward_name: "Gaia Avatar Skin (Legendary)".to_string().to_string(),
            reward_kind: "skin".to_string().to_string(),
        },
    ]
}

/// Full static SKU catalog from `DESIGN.md` §6, indexed for O(1) lookup.
pub fn sku_catalog() -> Vec<SkuDto> {
    vec![
    SkuDto {
        sku: "skin_daisy".to_string(),
        display_name: "Daisy Sprout".to_string(),
        category: CosmeticCategory::Skin,
        price_usd_cents: Some(99),
        price_credits: Some(300),
        description: "Golden-white daisy petal halo around your Sprout sprite.".to_string(),
    },
    SkuDto {
        sku: "skin_solar_knight".to_string(),
        display_name: "Solar Knight".to_string(),
        category: CosmeticCategory::Skin,
        price_usd_cents: Some(299),
        price_credits: Some(800),
        description: "Glowing cyan/gold visor and a flowing solar cape trail.".to_string(),
    },
    SkuDto {
        sku: "skin_gaia_avatar".to_string(),
        display_name: "Gaia Avatar (Legendary)".to_string(),
        category: CosmeticCategory::Skin,
        price_usd_cents: Some(599),
        price_credits: Some(1800),
        description: "Orbiting emerald leaves and a rainbow bioluminescent aura.".to_string(),
    },
    SkuDto {
        sku: "tree_cherry_blossom".to_string(),
        display_name: "Sakura Cherry Blossom".to_string(),
        category: CosmeticCategory::Tree,
        price_usd_cents: Some(199),
        price_credits: Some(500),
        description: "Your planted trees bloom pink Sakura canopies with falling petals.".to_string(),
    },
    SkuDto {
        sku: "tree_cyber_pine".to_string(),
        display_name: "Neon Cyber-Pine".to_string(),
        category: CosmeticCategory::Tree,
        price_usd_cents: Some(199),
        price_credits: Some(500),
        description: "Synthwave neon-cyan wireframe holographic pine canopy.".to_string(),
    },
    SkuDto {
        sku: "drone_bumblebee".to_string(),
        display_name: "Bumblebee Patrol Pack".to_string(),
        category: CosmeticCategory::Drone,
        price_usd_cents: Some(149),
        price_credits: Some(400),
        description: "Your Police Stations spawn striped Bee Drones firing honey-lasers.".to_string(),
    },
    SkuDto {
        sku: "kill_petal_burst".to_string(),
        display_name: "Petal Supernova".to_string(),
        category: CosmeticCategory::Kill,
        price_usd_cents: Some(149),
        price_credits: Some(400),
        description: "Eliminated enemies explode into a 36-particle flower shockwave.".to_string(),
    },
    SkuDto {
        sku: "supporter_pass".to_string(),
        display_name: "Founder Supporter Pass".to_string(),
        category: CosmeticCategory::AccountPass,
        price_usd_cents: Some(999),
        price_credits: None,
        description: "[FROUNDER] gold leaderboard badge, +1,000 instant Credits, and unlocks the Sakura Tree & Solar Knight skins.".to_string(),
    },
    SkuDto {
        sku: "battle_pass_s1".to_string(),
        display_name: "Season 1: Gaia Rising Pass".to_string(),
        category: CosmeticCategory::BattlePass,
        price_usd_cents: Some(499),
        price_credits: Some(1200),
        description: "Unlocks the 10-tier Season 1 reward track with instant tier-claim buttons.".to_string(),
    },
    SkuDto {
        sku: "credits_pack_1000".to_string(),
        display_name: "1,000 Carbon Credits Pouch".to_string(),
        category: CosmeticCategory::CurrencyPack,
        price_usd_cents: Some(199),
        price_credits: None,
        description: "Instantly credits +1,000 to your persistent Carbon Credit wallet.".to_string(),
    },
    SkuDto {
        sku: "credits_pack_5000".to_string(),
        display_name: "5,000 Carbon Credits Vault".to_string(),
        category: CosmeticCategory::CurrencyPack,
        price_usd_cents: Some(799),
        price_credits: None,
        description: "Instantly credits +5,000 to your persistent Carbon Credit wallet.".to_string(),
    },
]
}

/// O(1) catalog lookup by SKU id.
pub fn get_sku(sku: &str) -> Option<SkuDto> {
    sku_catalog().into_iter().find(|s| s.sku == sku)
}

/// Full catalog response for `GET /api/shop/catalog`.
pub fn get_sku_catalog() -> ShopCatalogDto {
    ShopCatalogDto {
        skus: sku_catalog(),
        battle_pass_season: BATTLE_PASS_SEASON.to_string(),
        battle_pass_tiers: battle_pass_s1_tiers(),
    }
}

// ---------------------------------------------------------------------------
// Tests: JSON + MessagePack round-trips for every message variant, catalog,
// and the XP/level curve.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Round-trips a value through JSON and MessagePack, asserting equality.
    fn roundtrip_json<T: PartialEq + std::fmt::Debug + Serialize + serde::de::DeserializeOwned>(
        value: &T,
    ) {
        let json = serde_json::to_string(value).expect("json serialize");
        let back: T = serde_json::from_str(&json).expect("json deserialize");
        assert_eq!(&back, value, "JSON round-trip mismatch for: {json}");
    }

    fn roundtrip_msgpack<
        T: PartialEq + std::fmt::Debug + Serialize + serde::de::DeserializeOwned,
    >(
        value: &T,
    ) {
        let bytes = rmp_serde::to_vec(value).expect("msgpack serialize");
        let back: T = rmp_serde::from_slice(&bytes).expect("msgpack deserialize");
        assert_eq!(&back, value, "MessagePack round-trip mismatch");
    }

    fn roundtrip_both<T: PartialEq + std::fmt::Debug + Serialize + serde::de::DeserializeOwned>(
        value: &T,
    ) {
        roundtrip_json(value);
        roundtrip_msgpack(value);
    }

    // -- Fixture builders ---------------------------------------------------

    fn sample_self_hud() -> SelfHudState {
        SelfHudState {
            player_id: 7,
            entity_id: 42,
            display_name: "Eco Hero".to_string(),
            hp: 120,
            max_hp: 160,
            energy: 88,
            max_energy: 100,
            wood: 50,
            biomass: 20,
            carbon_credits: 250,
            xp: 1180,
            level: 5,
            next_level_xp: 4500,
            sprout_class: SproutClass::Warden,
            unlocked_pips: UnlockedPipsDto {
                grove: 1,
                law: 0,
                tech: 2,
            },
            ability_cooldown_remaining: 3.5,
            ability_max_cooldown: 14.0,
            hotbar_cooldowns: [0.0, 0.5, 0.0, 0.25, 1.2],
            equipped_cosmetics: EquippedCosmeticsDto {
                skin: "skin_solar_knight".to_string(),
                tree: "tree_cherry_blossom".to_string(),
                drone: "drone_bumblebee".to_string(),
                kill: "kill_petal_burst".to_string(),
                emote: "emote_wave".to_string(),
            },
            active_bounty: Some(BountyDto {
                target_player_id: 9,
                target_name: "Chainsaw Carl".to_string(),
                placer_player_id: 7,
                amount: 120,
            }),
            supporter_badge: true,
            firebird_secs_remaining: 4.2,
            rooted: false,
            slowed: true,
            combo_rank: Some(ComboRank::A),
            combo_multiplier: 1.6,
            combo_window_secs: 3.4,
            hybrid_offer: None,
            relic_charges: 2,
            secondary_cooldown_remaining: 1.25,
            secondary_max_cooldown: 8.0,
            overdrive_secs_remaining: 6.5,
            blessings: 0,
            echo_ready: 0,
            discovered_shrines: 0,
            grove_resonance: false,
        }
    }

    fn sample_climate() -> ClimateStateDto {
        ClimateStateDto {
            carbon: 620.5,
            temperature: 23.9,
            active_event: ClimateEvent::AcidRain,
            catastrophe_timer: None,
            net_carbon_rate: -1.25,
            town_moods: [TownMood::Bloom; 8],
            thread_resonance: [0; 6],
        }
    }

    fn sample_entity(id: EntityId) -> EntitySnapshotDto {
        EntitySnapshotDto {
            id,
            kind: EntityKind::Sprout,
            owner_id: Some(7),
            x: 4096.5,
            y: 8192.25,
            vx: -12.0,
            vy: 8.0,
            hp: 120,
            max_hp: 160,
            facing: Direction::Left,
            angle: 2.5,
            label: Some("Eco Hero".into()),
            sprout_class: Some(SproutClass::Warden),
            tree_stage: None,
            sapling_countdown: None,
            cosmetic_skin: Some("skin_solar_knight".into()),
            level: Some(5),
            is_bot: false,
            stunned: false,
            poisoned: true,
            slowed: false,
            shield_hp: 220,
            blessed: false,
            firebird_active: true,
            dashing: true,
            invisible: false,
            rooted: true,
            relic: Some(RelicId::FirebirdFeather),
            charm: Some(CharmId::WaterSilk),
            hybrid: None,
            strain: None,
            combo_rank: Some(ComboRank::B),
            combo_window_secs: 2.5,
            momentum: MomentumState {
                vx: 120.0,
                vy: -60.0,
                impulse_events: 3,
                flow: true,
            },
            cryptid_phase: None,
        }
    }

    fn sample_snapshot() -> ServerMsg {
        ServerMsg::Snapshot {
            tick: 9_000,
            last_input_seq: 8_950,
            self_state: sample_self_hud(),
            climate: sample_climate(),
            entities: vec![
                sample_entity(1),
                EntitySnapshotDto {
                    id: 2,
                    kind: EntityKind::MegaLumberjack,
                    owner_id: None,
                    x: 100.0,
                    y: 200.0,
                    vx: 0.0,
                    vy: 0.0,
                    hp: 4800,
                    max_hp: 4800,
                    facing: Direction::Front,
                    angle: 0.0,
                    label: Some("MEGA-LUMBERJACK".into()),
                    sprout_class: None,
                    tree_stage: None,
                    sapling_countdown: None,
                    cosmetic_skin: None,
                    level: None,
                    is_bot: true,
                    stunned: false,
                    poisoned: false,
                    slowed: false,
                    shield_hp: 0,
                    blessed: false,
                    firebird_active: false,
                    dashing: false,
                    invisible: false,
                    rooted: false,
                    relic: None,
                    charm: None,
                    hybrid: None,
                    strain: None,
                    combo_rank: None,
                    combo_window_secs: 0.0,
                    momentum: MomentumState::default(),
                    cryptid_phase: None,
                },
                EntitySnapshotDto {
                    id: 3,
                    kind: EntityKind::Tree,
                    owner_id: Some(7),
                    x: 6400.0,
                    y: 6400.0,
                    vx: 0.0,
                    vy: 0.0,
                    hp: 100,
                    max_hp: 100,
                    facing: Direction::Front,
                    angle: 0.0,
                    label: None,
                    sprout_class: None,
                    tree_stage: Some(TreeStage::Sapling),
                    sapling_countdown: Some(60),
                    cosmetic_skin: None,
                    level: None,
                    is_bot: false,
                    stunned: false,
                    poisoned: false,
                    slowed: false,
                    shield_hp: 0,
                    blessed: true,
                    firebird_active: false,
                    dashing: false,
                    invisible: false,
                    rooted: false,
                    relic: None,
                    charm: None,
                    hybrid: None,
                    strain: None,
                    combo_rank: None,
                    combo_window_secs: 0.0,
                    momentum: MomentumState::default(),
                    cryptid_phase: None,
                },
            ],
            projectiles: vec![ProjectileDto {
                id: 900,
                owner_id: 7,
                kind: ProjectileKind::PoliceLaser,
                x: 512.0,
                y: 1024.0,
                vx: 900.0,
                vy: 0.0,
                color: "#ffff00".to_string(),
                radius: 3.0,
            }],
            events: vec![
                GameEventDto::FloatingText {
                    x: 6400.0,
                    y: 6400.0,
                    text: "+12 wood".to_string(),
                    color: "#7c521d".to_string(),
                },
                GameEventDto::KillFeed {
                    killer: "Eco Hero".to_string(),
                    victim: "Chainsaw Carl".to_string(),
                    cause: "seed_mortar".to_string(),
                    killer_id: Some(7),
                },
                GameEventDto::ClimateBanner {
                    event: ClimateEvent::AcidRain,
                    message: "Acid Rain corrodes unprotected structures!".to_string(),
                },
                GameEventDto::ShrineDiscovered {
                    player_id: 7,
                    quest: QuestShrineKind::DrownedBell,
                },
                GameEventDto::PilgrimDialogue {
                    player_id: 7,
                    offered_tithe: true,
                },
            ],
        }
    }

    fn all_client_msgs() -> Vec<ClientMsg> {
        vec![
            ClientMsg::Join {
                display_name: "Eco Hero".to_string(),
                session_token: Some("sess-token-123".into()),
                features: vec!["living_world".to_string()],
            },
            ClientMsg::Join {
                display_name: "Guest".to_string(),
                session_token: None,
                features: vec![],
            },
            ClientMsg::Input {
                seq: 42,
                move_x: -0.707,
                move_y: 0.707,
                sprint: true,
                aim_angle: 1.25,
            },
            ClientMsg::PrimaryAction {
                world_x: 640.5,
                world_y: 1280.25,
            },
            ClientMsg::PlaceStructure {
                slot: HotbarSlot::Slot4Wall,
                tile_x: 100,
                tile_y: 150,
            },
            ClientMsg::UseAbility {
                world_x: 3000.0,
                world_y: 4000.0,
            },
            ClientMsg::BuyTechPip {
                branch: TechBranch::Grove,
            },
            ClientMsg::SelectEvolution {
                target_class: SproutClass::Raider,
            },
            ClientMsg::PlaceBounty {
                target_player_id: 9,
            },
            ClientMsg::SendEmote {
                emote_id: "emote_wave".to_string(),
            },
            ClientMsg::Viewport {
                width: 1920.0,
                height: 1080.0,
            },
            ClientMsg::Ping {
                client_ts: 1_700_000_000_123,
            },
            ClientMsg::DropRelic,
            ClientMsg::BreakBargain,
            ClientMsg::AcceptHybridEvo { accept: true },
            ClientMsg::AcceptHybridEvo { accept: false },
            ClientMsg::UseSecondaryPower {
                world_x: 2048.0,
                world_y: -1024.5,
            },
            ClientMsg::Commune { shrine_id: 5150 },
        ]
    }

    fn all_server_msgs() -> Vec<ServerMsg> {
        vec![
            ServerMsg::Welcome {
                player_id: 7,
                entity_id: 42,
                grid_width: GRID_WIDTH,
                grid_height: GRID_HEIGHT,
                tile_size: TILE_SIZE,
                tick_rate: TICK_RATE,
            },
            sample_snapshot(),
            ServerMsg::RadarAndLeaderboard {
                leaderboard: vec![
                    LeaderboardEntryDto {
                        rank: 1,
                        player_id: 7,
                        display_name: "Eco Hero".to_string(),
                        eco_score: 9_500,
                        level: 15,
                        sprout_class: SproutClass::GaiaTitan,
                        is_bot: false,
                        supporter_badge: true,
                    },
                    LeaderboardEntryDto {
                        rank: 2,
                        player_id: 11,
                        display_name: "BotWillow".to_string(),
                        eco_score: 8_000,
                        level: 10,
                        sprout_class: SproutClass::Stalker,
                        is_bot: true,
                        supporter_badge: false,
                    },
                ],
                minimap_points: vec![
                    MinimapPointDto {
                        tile_x: 100,
                        tile_y: 100,
                        kind: EntityKind::Sprout,
                        team: 1,
                    },
                    MinimapPointDto {
                        tile_x: 150,
                        tile_y: 120,
                        kind: EntityKind::CeoPolluterBoss,
                        team: 2,
                    },
                    MinimapPointDto {
                        tile_x: 10,
                        tile_y: 10,
                        kind: EntityKind::Rock,
                        team: 0,
                    },
                    MinimapPointDto {
                        tile_x: 105,
                        tile_y: 145,
                        kind: EntityKind::WorldNpc(WorldNpcKind::HollowedWatchman),
                        team: 0,
                    },
                ],
                active_bounties: vec![BountyDto {
                    target_player_id: 9,
                    target_name: "Chainsaw Carl".to_string(),
                    placer_player_id: 7,
                    amount: 120,
                }],
            },
            ServerMsg::EvolutionAvailable {
                level: 5,
                options: SproutClass::evolution_options(5).to_vec(),
            },
            ServerMsg::Pong {
                client_ts: 1_700_000_000_123,
                server_tick: 9_001,
            },
            ServerMsg::Notice {
                kind: "error".to_string(),
                message: "Insufficient wood".to_string(),
            },
            ServerMsg::HybridOffer {
                kind: HybridKind::YagaApprentice,
                expires_secs: 12.0,
            },
        ]
    }

    // -- Round-trip tests ---------------------------------------------------

    #[test]
    fn test_client_msg_json_roundtrip_all_variants() {
        for msg in all_client_msgs() {
            roundtrip_json(&msg);
        }
    }

    #[test]
    fn test_client_msg_msgpack_roundtrip_all_variants() {
        for msg in all_client_msgs() {
            roundtrip_msgpack(&msg);
        }
    }

    #[test]
    fn test_server_msg_json_roundtrip_all_variants() {
        for msg in all_server_msgs() {
            roundtrip_json(&msg);
        }
    }

    #[test]
    fn test_server_msg_msgpack_roundtrip_all_variants() {
        for msg in all_server_msgs() {
            roundtrip_msgpack(&msg);
        }
    }

    #[test]
    fn test_client_msg_json_tag_names() {
        // Wire compatibility: internally-tagged, snake_case "type" field.
        let json = serde_json::to_value(ClientMsg::Ping { client_ts: 5 }).unwrap();
        assert_eq!(json["type"], "ping");
        let json = serde_json::to_value(ClientMsg::Join {
            display_name: "x".to_string(),
            session_token: None,
            features: vec![],
        })
        .unwrap();
        assert_eq!(json["type"], "join");
        let json = serde_json::to_value(ClientMsg::PlaceStructure {
            slot: HotbarSlot::Slot1Sapling,
            tile_x: 1,
            tile_y: 2,
        })
        .unwrap();
        assert_eq!(json["type"], "place_structure");
        assert_eq!(json["slot"], "Slot1Sapling");
    }

    #[test]
    fn test_server_msg_json_tag_names() {
        let json = serde_json::to_value(ServerMsg::Pong {
            client_ts: 5,
            server_tick: 9,
        })
        .unwrap();
        assert_eq!(json["type"], "pong");
        let json = serde_json::to_value(ServerMsg::Notice {
            kind: "info".to_string(),
            message: "hi".to_string(),
        })
        .unwrap();
        assert_eq!(json["type"], "notice");
        let json = serde_json::to_value(ServerMsg::RadarAndLeaderboard {
            leaderboard: vec![],
            minimap_points: vec![],
            active_bounties: vec![],
        })
        .unwrap();
        assert_eq!(json["type"], "radar_and_leaderboard");
    }

    #[test]
    fn test_game_event_dto_roundtrip_all_variants() {
        let events = vec![
            GameEventDto::FloatingText {
                x: 1.0,
                y: 2.0,
                text: "+5 XP".to_string(),
                color: "#00ff00".to_string(),
            },
            GameEventDto::ParticleBurst {
                x: 1.0,
                y: 2.0,
                particle: "wood_chips".to_string(),
                count: 12,
                color: "#8B4513".to_string(),
            },
            GameEventDto::SoundCue {
                cue: "chop".into(),
                x: None,
                y: None,
            },
            GameEventDto::KillFeed {
                killer: "A".to_string(),
                victim: "B".to_string(),
                cause: "melee".to_string(),
                killer_id: None,
            },
            GameEventDto::ClimateBanner {
                event: ClimateEvent::GaiaBloom,
                message: "Gaia Bloom!".to_string(),
            },
            GameEventDto::BossAlert {
                kind: EntityKind::MegaLumberjack,
                x: 10.0,
                y: 20.0,
            },
            GameEventDto::EmoteBubble {
                player_id: 7,
                emote_id: "emote_wave".to_string(),
            },
        ];
        for event in events {
            roundtrip_both(&event);
        }
    }

    #[test]
    fn test_dto_roundtrips() {
        roundtrip_both(&sample_self_hud());
        roundtrip_both(&sample_climate());
        roundtrip_both(&sample_entity(99));
        roundtrip_both(&InputCmd {
            player_id: 7,
            seq: 1,
            move_x: 0.5,
            move_y: -0.5,
            sprint: false,
            aim_angle: 0.0,
        });
        roundtrip_both(&UnlockedPipsDto {
            grove: 3,
            law: 3,
            tech: 3,
        });
        roundtrip_both(&EquippedCosmeticsDto::default());
        roundtrip_both(&BountyDto {
            target_player_id: 2,
            target_name: "t".to_string(),
            placer_player_id: 1,
            amount: 50,
        });
        roundtrip_both(&LeaderboardEntryDto {
            rank: 1,
            player_id: 1,
            display_name: "n".to_string(),
            eco_score: 10,
            level: 2,
            sprout_class: SproutClass::Sproutling,
            is_bot: false,
            supporter_badge: false,
        });
        roundtrip_both(&MinimapPointDto {
            tile_x: 199,
            tile_y: 0,
            kind: EntityKind::OvergrowthPatch,
            team: 1,
        });
        roundtrip_both(&ProjectileDto {
            id: 1,
            owner_id: 2,
            kind: ProjectileKind::MortarShell,
            x: 0.0,
            y: 0.0,
            vx: 1.0,
            vy: 1.0,
            color: "#40E0D0".to_string(),
            radius: 5.5,
        });
    }

    // -- Store / Auth DTO tests ---------------------------------------------

    #[test]
    fn test_store_and_auth_dto_roundtrips() {
        roundtrip_both(&AuthConfigDto {
            google_client_id: None,
            mock_google_enabled: true,
        });
        roundtrip_both(&GoogleLoginRequest {
            credential: "jwt".to_string(),
        });
        roundtrip_both(&MockGoogleLoginRequest {
            mock_email: "eco.hero@gmail.com".to_string(),
            mock_name: "Eco Hero".to_string(),
            link_session_token: Some("tok".into()),
        });
        roundtrip_both(&AuthSessionDto {
            session_token: "tok".to_string(),
            user: UserDto {
                id: 1,
                google_sub: Some("google-mock:eco.hero@gmail.com".into()),
                is_guest: false,
                email: Some("eco.hero@gmail.com".into()),
                display_name: "Eco Hero".to_string(),
                avatar_url: None,
            },
            profile: ProfileDto {
                carbon_credits: 150,
                lifetime_xp: 0,
                matches_played: 0,
                high_eco_score: 0,
                supporter_pass: false,
                battle_pass_premium: false,
                battle_pass_xp: 0,
                unlocked_pips: UnlockedPipsDto::default(),
                owned_cosmetics: vec![
                    "skin_default".to_string(),
                    "tree_default".to_string(),
                    "drone_default".to_string(),
                    "kill_default".to_string(),
                ],
                equipped_cosmetics: EquippedCosmeticsDto::default(),
            },
        });
        roundtrip_both(&CheckoutRequest {
            sku: "supporter_pass".to_string(),
            idem_key: "uuid-123".to_string(),
            payment_method: PaymentMethod::SandboxCard,
            card_number: Some("4242424242424242".into()),
        });
        roundtrip_both(&CheckoutResponse::Completed {
            sku: "supporter_pass".to_string(),
            credits_granted: 1000,
            receipt: LedgerEntryDto {
                id: 1,
                idem_key: "uuid-123".to_string(),
                tx_type: "sandbox_checkout".to_string(),
                sku: Some("supporter_pass".into()),
                amount_cents: 999,
                credits_delta: 1000,
                status: "completed".to_string(),
                created_at: 1_700_000_000,
            },
        });
        roundtrip_both(&CheckoutResponse::CheckoutUrl {
            sku: "supporter_pass".to_string(),
            checkout_url: "https://checkout.stripe.com/pay/cs_test".to_string(),
        });
        roundtrip_both(&EquipRequest {
            category: CosmeticCategory::Skin,
            item_id: "skin_solar_knight".to_string(),
        });
        roundtrip_both(&DeclineErrorDto {
            error: "card_declined".to_string(),
            message: "Your card was declined.".to_string(),
        });
    }

    #[test]
    fn test_sku_catalog_contents() {
        let expected: &[&str] = &[
            "skin_daisy",
            "skin_solar_knight",
            "skin_gaia_avatar",
            "tree_cherry_blossom",
            "tree_cyber_pine",
            "drone_bumblebee",
            "kill_petal_burst",
            "supporter_pass",
            "battle_pass_s1",
            "credits_pack_1000",
            "credits_pack_5000",
        ];
        assert_eq!(sku_catalog().len(), expected.len());
        for sku in expected {
            let item = get_sku(sku).unwrap_or_else(|| panic!("missing SKU {sku}"));
            assert!(
                item.price_usd_cents.is_some() || item.price_credits.is_some(),
                "SKU {sku} must have at least one price"
            );
        }
        assert!(get_sku("nonexistent_sku").is_none());
    }

    #[test]
    fn test_sku_catalog_roundtrip() {
        roundtrip_both(&get_sku_catalog());
        roundtrip_both(&sku_catalog());
        roundtrip_both(&battle_pass_s1_tiers());
    }

    #[test]
    fn test_sku_prices_match_design() {
        let price = |sku: &str, usd: Option<u32>, credits: Option<u32>| {
            let item = get_sku(sku).unwrap();
            assert_eq!(item.price_usd_cents, usd, "USD price mismatch for {sku}");
            assert_eq!(
                item.price_credits, credits,
                "credit price mismatch for {sku}"
            );
        };
        price("skin_daisy", Some(99), Some(300));
        price("skin_solar_knight", Some(299), Some(800));
        price("skin_gaia_avatar", Some(599), Some(1800));
        price("tree_cherry_blossom", Some(199), Some(500));
        price("tree_cyber_pine", Some(199), Some(500));
        price("drone_bumblebee", Some(149), Some(400));
        price("kill_petal_burst", Some(149), Some(400));
        price("supporter_pass", Some(999), None);
        price("battle_pass_s1", Some(499), Some(1200));
        price("credits_pack_1000", Some(199), None);
        price("credits_pack_5000", Some(799), None);
    }

    #[test]
    fn test_battle_pass_has_ten_tiers() {
        let catalog = get_sku_catalog();
        assert_eq!(catalog.battle_pass_tiers.len(), 10);
        for (i, tier) in catalog.battle_pass_tiers.iter().enumerate() {
            assert_eq!(tier.tier, (i + 1) as u8);
            assert!(!tier.reward_name.is_empty());
        }
        assert_eq!(catalog.battle_pass_season, "Season 1: Gaia Rising");
    }

    // -- XP / level curve tests ----------------------------------------------

    #[test]
    fn test_xp_curve_design_anchors() {
        // DESIGN.md §2.2 defines the curve as XP(N) = round(120 * (N-1)^1.65).
        // The prose anchors (1,180 / 4,500 / 10,400) are rounded examples; the
        // formula is the authoritative definition, so we assert exact values.
        assert_eq!(xp_for_level(1), Some(0));
        assert_eq!(xp_for_level(2), Some(120));
        assert_eq!(xp_for_level(5), Some(1182));
        assert_eq!(xp_for_level(10), Some(4505));
        assert_eq!(xp_for_level(15), Some(9339));
    }

    #[test]
    fn test_xp_curve_bounds_and_monotonicity() {
        assert_eq!(xp_for_level(0), None);
        assert_eq!(xp_for_level(MAX_LEVEL + 1), None);
        // Levels beyond the DESIGN.md §2.2 prose anchors keep the curve
        // strictly monotonic up to the extended cap of 30 (levels 20..=30
        // widen the match pacing after the tier-3 evolutions at 15).
        let mut prev = 0;
        for level in 1..=MAX_LEVEL {
            let xp = xp_for_level(level).unwrap();
            assert!(xp >= prev, "XP must be non-decreasing at level {level}");
            prev = xp;
        }
    }

    #[test]
    fn test_level_for_xp_roundtrip() {
        for level in 1..=MAX_LEVEL {
            let xp = xp_for_level(level).unwrap();
            assert_eq!(level_for_xp(xp), level, "level boundary for {xp} XP");
            if level > 1 {
                // One XP below the boundary is still the previous level.
                assert_eq!(level_for_xp(xp - 1), level - 1);
            }
        }
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(u32::MAX / 2), MAX_LEVEL);
    }

    #[test]
    fn test_xp_to_next_level() {
        // XP needed to advance from level N to N+1: XP(N+1) - XP(N).
        // Level 2 -> 3 = 377 - 120 = 257; level 4 -> 5 = 1182 - 735 = 447.
        assert_eq!(xp_to_next_level(1), Some(120));
        assert_eq!(xp_to_next_level(2), Some(257));
        assert_eq!(xp_to_next_level(4), Some(447));
        assert_eq!(xp_to_next_level(MAX_LEVEL), None);
    }

    // -- Enum helper tests ----------------------------------------------------

    #[test]
    fn test_hotbar_slot_costs_and_cooldowns() {
        for slot in HotbarSlot::ALL {
            assert_eq!(slot.index(), slot as u8);
            let wood = slot.wood_cost().expect("wood cost");
            let _biomass = slot.biomass_cost().expect("biomass cost");
            assert!(wood > 0 || slot == HotbarSlot::Slot1Sapling);
            assert!(slot.cooldown_secs() > 0.0);
            assert!(slot.structure_hp().is_some() || slot == HotbarSlot::Slot1Sapling);
            assert!(!slot.name().is_empty());
        }
        assert_eq!(HotbarSlot::Slot1Sapling.wood_cost(), Some(2));
        assert_eq!(HotbarSlot::Slot2PoliceStation.wood_cost(), Some(50));
        assert_eq!(HotbarSlot::Slot3SolarPanel.biomass_cost(), Some(10));
        assert_eq!(HotbarSlot::Slot4Wall.wood_cost(), Some(12));
        assert_eq!(HotbarSlot::Slot4Wall.biomass_cost(), Some(4));
        assert_eq!(HotbarSlot::Slot5Turret.wood_cost(), Some(70));
        assert_eq!(HotbarSlot::Slot5Turret.biomass_cost(), Some(30));
        assert_eq!(HotbarSlot::Slot1Sapling.cooldown_secs(), 0.15);
        assert_eq!(HotbarSlot::Slot4Wall.cooldown_secs(), 0.15);
        assert_eq!(HotbarSlot::Slot2PoliceStation.cooldown_secs(), 0.4);
        assert_eq!(HotbarSlot::Slot3SolarPanel.cooldown_secs(), 0.3);
        assert_eq!(HotbarSlot::Slot5Turret.cooldown_secs(), 0.4);
        assert_eq!(HotbarSlot::Slot2PoliceStation.structure_hp(), Some(400));
    }

    #[test]
    fn test_tech_branch_pip_costs() {
        assert_eq!(TechBranch::pip_cost(1), Some(40));
        assert_eq!(TechBranch::pip_cost(2), Some(80));
        assert_eq!(TechBranch::pip_cost(3), Some(140));
        assert_eq!(TechBranch::pip_cost(0), None);
        assert_eq!(TechBranch::pip_cost(4), None);
        assert_eq!(TechBranch::next_pip_cost(0), Some(40));
        assert_eq!(TechBranch::next_pip_cost(1), Some(80));
        assert_eq!(TechBranch::next_pip_cost(2), Some(140));
        assert_eq!(TechBranch::next_pip_cost(3), None);
        assert!(TechBranch::ALL.len() == 3);
    }

    #[test]
    fn test_sprout_class_stats_and_evolution_tree() {
        assert_eq!(SproutClass::Sproutling.base_stats(), (300, 40));
        assert_eq!(SproutClass::Warden.base_stats(), (420, 45));
        assert_eq!(SproutClass::BioEngineer.base_stats(), (370, 40));
        assert_eq!(SproutClass::Raider.base_stats(), (350, 55));
        assert_eq!(SproutClass::GroveWarden.base_stats(), (560, 55));
        assert_eq!(SproutClass::BioArchitect.base_stats(), (480, 45));
        assert_eq!(SproutClass::Stalker.base_stats(), (440, 65));
        assert_eq!(SproutClass::GaiaTitan.base_stats(), (800, 75));
        assert_eq!(SproutClass::EcoMogul.base_stats(), (640, 55));
        assert_eq!(SproutClass::ApexStalker.base_stats(), (560, 80));
        assert!(SproutClass::GaiaTitan.knockback_immune());
        assert!(!SproutClass::Sproutling.knockback_immune());
        assert_eq!(SproutClass::Warden.ability_cooldown_secs(), 14.0);
        assert_eq!(SproutClass::Raider.ability_cooldown_secs(), 8.0);

        // Evolution lineage from DESIGN.md §4.
        assert!(SproutClass::is_valid_evolution(
            SproutClass::Sproutling,
            SproutClass::Warden
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::Sproutling,
            SproutClass::Raider
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::Warden,
            SproutClass::GroveWarden
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::BioEngineer,
            SproutClass::BioArchitect
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::Raider,
            SproutClass::Stalker
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::GroveWarden,
            SproutClass::GaiaTitan
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::BioArchitect,
            SproutClass::EcoMogul
        ));
        assert!(SproutClass::is_valid_evolution(
            SproutClass::Stalker,
            SproutClass::ApexStalker
        ));
        // Cross-lineage and skip-tier evolutions are invalid.
        assert!(!SproutClass::is_valid_evolution(
            SproutClass::Sproutling,
            SproutClass::GaiaTitan
        ));
        assert!(!SproutClass::is_valid_evolution(
            SproutClass::Warden,
            SproutClass::EcoMogul
        ));
        assert!(!SproutClass::is_valid_evolution(
            SproutClass::GaiaTitan,
            SproutClass::Sproutling
        ));
        // Min levels match the 5/10/15 gates.
        assert_eq!(SproutClass::Sproutling.min_level(), 1);
        assert_eq!(SproutClass::Warden.min_level(), 5);
        assert_eq!(SproutClass::GroveWarden.min_level(), 10);
        assert_eq!(SproutClass::GaiaTitan.min_level(), 15);
    }

    #[test]
    fn test_evolution_options() {
        assert_eq!(SproutClass::evolution_options(5).len(), 3);
        assert_eq!(SproutClass::evolution_options(10).len(), 3);
        assert_eq!(SproutClass::evolution_options(15).len(), 3);
        assert!(SproutClass::evolution_options(4).is_empty());
        assert!(SproutClass::evolution_options(20).is_empty());
        // Every option's min level equals the gate level.
        for &level in &EVOLUTION_LEVELS {
            for &class in SproutClass::evolution_options(level) {
                assert_eq!(class.min_level(), level);
            }
        }
    }

    #[test]
    fn test_climate_event_thresholds() {
        assert_eq!(ClimateEvent::for_temperature(14.0), ClimateEvent::GaiaBloom);
        assert_eq!(ClimateEvent::for_temperature(16.5), ClimateEvent::GaiaBloom);
        assert_eq!(ClimateEvent::for_temperature(16.6), ClimateEvent::Cool);
        assert_eq!(ClimateEvent::for_temperature(20.4), ClimateEvent::Cool);
        assert_eq!(ClimateEvent::for_temperature(20.5), ClimateEvent::SmogHaze);
        assert_eq!(ClimateEvent::for_temperature(23.4), ClimateEvent::SmogHaze);
        assert_eq!(ClimateEvent::for_temperature(23.5), ClimateEvent::AcidRain);
        assert_eq!(ClimateEvent::for_temperature(25.9), ClimateEvent::AcidRain);
        assert_eq!(
            ClimateEvent::for_temperature(26.0),
            ClimateEvent::MegaLumberjackBoss
        );
        assert_eq!(
            ClimateEvent::for_temperature(28.4),
            ClimateEvent::MegaLumberjackBoss
        );
        assert_eq!(
            ClimateEvent::for_temperature(28.5),
            ClimateEvent::ClimateCatastrophe
        );
        assert_eq!(
            ClimateEvent::for_temperature(30.0),
            ClimateEvent::ClimateCatastrophe
        );
        assert_eq!(
            ClimateEvent::ClimateCatastrophe.temperature_threshold(),
            28.5
        );
    }

    #[test]
    fn test_tree_stage_table() {
        assert_eq!(TreeStage::Sapling.hp(), 100);
        assert_eq!(TreeStage::Young.hp(), 160);
        assert_eq!(TreeStage::Mature.hp(), 250);
        assert_eq!(TreeStage::AncientWorldTree.hp(), 1000);
        assert_eq!(TreeStage::GoldenEcoShrine.hp(), 850);
        assert_eq!(TreeStage::Sapling.carbon_offset(), 0.0);
        assert_eq!(TreeStage::Young.carbon_offset(), -0.5);
        assert_eq!(TreeStage::Mature.carbon_offset(), -1.2);
        assert_eq!(TreeStage::AncientWorldTree.carbon_offset(), -4.0);
        assert_eq!(TreeStage::GoldenEcoShrine.carbon_offset(), -6.5);
        assert_eq!(TreeStage::Sapling.chop_yield(), (2, 0));
        assert_eq!(TreeStage::Young.chop_yield(), (6, 1));
        assert_eq!(TreeStage::Mature.chop_yield(), (12, 4));
        assert_eq!(TreeStage::AncientWorldTree.chop_yield(), (35, 12));
        assert_eq!(TreeStage::AncientWorldTree.upgrade_cost(), Some((60, 25)));
        assert_eq!(TreeStage::GoldenEcoShrine.upgrade_cost(), Some((120, 60)));
        assert_eq!(TreeStage::Mature.upgrade_cost(), None);
        assert_eq!(TreeStage::AncientWorldTree.grove_pip_required(), Some(2));
        assert_eq!(TreeStage::GoldenEcoShrine.grove_pip_required(), Some(3));
    }

    #[test]
    fn test_entity_kind_factions() {
        assert!(EntityKind::RegularLumberjack.is_lumberjack_faction());
        assert!(EntityKind::ChainsawBrute.is_lumberjack_faction());
        assert!(EntityKind::BulldozerMech.is_lumberjack_faction());
        assert!(EntityKind::CeoPolluterBoss.is_lumberjack_faction());
        assert!(EntityKind::MegaLumberjack.is_lumberjack_faction());
        assert!(!EntityKind::Sprout.is_lumberjack_faction());
        assert!(!EntityKind::PoliceOfficer.is_lumberjack_faction());
        assert!(EntityKind::PoliceStation.is_structure());
        assert!(EntityKind::SwatBarracks.is_structure());
        assert!(EntityKind::EcoRangerOutpost.is_structure());
        assert!(EntityKind::SolarPanel.is_structure());
        assert!(EntityKind::VineWall.is_structure());
        assert!(EntityKind::PoisonThornWall.is_structure());
        assert!(EntityKind::EcoTurret.is_structure());
        assert!(EntityKind::SeedMortar.is_structure());
        assert!(!EntityKind::Tree.is_structure());
        assert!(EntityKind::CeoPolluterBoss.is_boss());
        assert!(EntityKind::MegaLumberjack.is_boss());
        assert!(!EntityKind::ChainsawBrute.is_boss());
    }

    #[test]
    fn test_bot_personality_mix() {
        let total: f32 = [
            BotPersonality::Farmer,
            BotPersonality::Raider,
            BotPersonality::EcoGuardian,
        ]
        .iter()
        .map(|p| p.spawn_weight())
        .sum();
        assert!((total - 1.0).abs() < 1e-6, "bot mix must sum to 1.0");
        assert!(BotPersonality::Farmer.spawn_weight() > BotPersonality::Raider.spawn_weight());
        assert!(BotPersonality::Raider.spawn_weight() > BotPersonality::EcoGuardian.spawn_weight());
    }

    #[test]
    fn test_direction_from_vector() {
        assert_eq!(Direction::from_vector(1.0, 0.0), Direction::Right);
        assert_eq!(Direction::from_vector(-1.0, 0.0), Direction::Left);
        assert_eq!(Direction::from_vector(0.0, 1.0), Direction::Front);
        assert_eq!(Direction::from_vector(0.0, -1.0), Direction::Back);
        assert_eq!(Direction::from_vector(0.7, 0.7), Direction::Right);
        assert_eq!(Direction::from_vector(0.0, 0.0), Direction::Front);
    }

    #[test]
    fn test_default_dtos() {
        assert_eq!(
            UnlockedPipsDto::default(),
            UnlockedPipsDto {
                grove: 0,
                law: 0,
                tech: 0
            }
        );
        let cosmetics = EquippedCosmeticsDto::default();
        assert_eq!(cosmetics.skin, "skin_default");
        assert_eq!(cosmetics.tree, "tree_default");
        assert_eq!(cosmetics.drone, "drone_default");
        assert_eq!(cosmetics.kill, "kill_default");
        assert_eq!(cosmetics.emote, "emote_wave");
    }

    // -- Living-world protocol extension tests (05 §1.8) --------------------

    /// Every `RelicId` / `TreeStrain` / `CryptidKind` / `CharmId` /
    /// `HybridKind` value JSON + MessagePack round-trips, and the enum
    /// lengths match the canonical 16/10/12/11/6 rosters (`03` Appendix A).
    #[test]
    fn test_relic_strain_cryptid_hybrid_roundtrip() {
        let relics: Vec<RelicId> = vec![
            RelicId::HollowNeedle,
            RelicId::FirebirdFeather,
            RelicId::LeshyCompass,
            RelicId::EchoingAcorn,
            RelicId::WitchToll,
            RelicId::HourglassBark,
            RelicId::BottledAcidCloud,
            RelicId::ChainsawTooth,
            RelicId::SingingBirchBark,
            RelicId::UpsideDownAcorn,
            RelicId::LightningJar,
            RelicId::VodyanoyMirror,
            RelicId::YagaStupa,
            RelicId::HearthDebt,
            RelicId::SilkRibbon,
            RelicId::MidnightFern,
        ];
        assert_eq!(relics.len(), 16);
        for relic in relics {
            roundtrip_both(&relic);
            // entry_id is unique and well-formed relic_01..relic_16.
            let id = relic.entry_id();
            assert!(id.starts_with("relic_"), "bad entry id {id}");
        }

        let strains: Vec<TreeStrain> = vec![
            TreeStrain::IronbarkOak,
            TreeStrain::GaiaCherry,
            TreeStrain::GoldenGinkgo,
            TreeStrain::BrambleThorn,
            TreeStrain::VoltBirch,
            TreeStrain::SporeCapAsh,
            TreeStrain::FrostPine,
            TreeStrain::BloodAlder,
            TreeStrain::CharcoalBonsai,
            TreeStrain::WeepingWillow,
        ];
        assert_eq!(strains.len(), 10);
        for strain in strains {
            roundtrip_both(&strain);
        }

        let cryptids: Vec<CryptidKind> = vec![
            CryptidKind::ZharPtitsa,
            CryptidKind::BabaYagaHut,
            CryptidKind::Rusalka,
            CryptidKind::KoscheiDuck,
            CryptidKind::Domovoi,
            CryptidKind::AlbinoStag,
            CryptidKind::BeetleSwarm,
            CryptidKind::MeteorCrater,
            CryptidKind::GhostSapling,
            CryptidKind::LeshyShadow,
            CryptidKind::Sirin,
            CryptidKind::Vodyanoy,
        ];
        assert_eq!(cryptids.len(), 12);
        for cryptid in cryptids {
            roundtrip_both(&cryptid);
        }

        let charms: Vec<CharmId> = vec![
            CharmId::WaterSilk,
            CharmId::Comb,
            CharmId::IronNeedle,
            CharmId::HearthCharm,
            CharmId::StagGrace,
            CharmId::BeetleHusk,
            CharmId::LeshyWhistle,
            CharmId::DarkFeather,
            CharmId::VodyanoyScale,
            CharmId::GhostRoot,
            CharmId::MeteoriteSprout,
        ];
        assert_eq!(charms.len(), 11);
        for charm in charms {
            roundtrip_both(&charm);
        }

        let hybrids: Vec<HybridKind> = vec![
            HybridKind::VodyanoyConductor,
            HybridKind::IronSapling,
            HybridKind::ZharPtitsaHerald,
            HybridKind::YagaApprentice,
            HybridKind::StormWarden,
            HybridKind::BlightRoot,
        ];
        assert_eq!(hybrids.len(), 6);
        for hybrid in hybrids {
            roundtrip_both(&hybrid);
        }

        // Metadata helpers are total and non-empty for every value.
        for relic in [
            RelicId::HollowNeedle,
            RelicId::MidnightFern,
            RelicId::LightningJar,
        ] {
            assert!(!relic.name().is_empty());
            assert!(!relic.short_desc().is_empty());
        }
        // Binding reconciliation (05 §1.1.1): Lightning Jar is Legendary.
        assert_eq!(RelicId::LightningJar.rarity(), RelicRarity::Legendary);
        assert_eq!(RelicId::LightningJar.rarity_weight(), 0.10);
        // Rarity weights sum to 1.0 across the class.
        assert_eq!(RelicRarity::Rare.drop_weight(), 0.60);
        assert_eq!(RelicRarity::Epic.drop_weight(), 0.30);
        assert_eq!(RelicRarity::Legendary.drop_weight(), 0.10);
    }

    /// One instance of each new `GameEventDto` variant round-trips through
    /// both serializations, with the snake_case tag the client switch
    /// statements key on.
    #[test]
    fn test_step_event_variants_roundtrip() {
        let events: Vec<GameEventDto> = vec![
            GameEventDto::ComboRankUp {
                player_id: 7,
                rank: ComboRank::S,
            },
            GameEventDto::FlowState {
                player_id: 7,
                active: true,
            },
            GameEventDto::ParryLanded {
                player_id: 7,
                x: 512.0,
                y: 1024.0,
            },
            GameEventDto::WallSlam {
                slammer: "Eco Hero".to_string(),
                victim: "Chainsaw Brute".to_string(),
                damage: 55,
            },
            GameEventDto::DominoTelegraph {
                x: 640.0,
                y: 640.0,
                dir_x: 1.0,
                dir_y: 0.0,
                stage: TreeStage::Mature,
            },
            GameEventDto::DominoCrush {
                x: 704.0,
                y: 640.0,
                hop: 2,
            },
            GameEventDto::SssBroadcast {
                player_id: 7,
                name: "Eco Hero".to_string(),
            },
            GameEventDto::RelicPickedUp {
                player_id: 7,
                relic: RelicId::HollowNeedle,
                x: 100.0,
                y: 200.0,
            },
            GameEventDto::RelicDropped {
                player_id: 7,
                relic: RelicId::YagaStupa,
                x: 100.0,
                y: 200.0,
            },
            GameEventDto::RelicProc {
                player_id: 7,
                relic: RelicId::WitchToll,
                text: "The witch collects.".to_string(),
            },
            GameEventDto::BargainBroken {
                player_id: 7,
                relic: RelicId::MidnightFern,
            },
            GameEventDto::StrainCrossBred {
                x: 1280.0,
                y: 2560.0,
                strain: TreeStrain::VoltBirch,
            },
            GameEventDto::CryptidEvent {
                kind: CryptidKind::AlbinoStag,
                phase: 1,
                x: 6400.0,
                y: 6400.0,
                player: None,
            },
            GameEventDto::AlmanacDiscovery {
                player_id: 7,
                entry_id: "cryptid_06".to_string(),
            },
            GameEventDto::HybridTransformed {
                player_id: 7,
                kind: HybridKind::StormWarden,
                public: true,
            },
            GameEventDto::BossPhaseChange {
                boss: 42,
                new_phase: 2,
                x: 3000.0,
                y: 4000.0,
            },
            GameEventDto::BossBark { id: 3 },
            GameEventDto::TelegraphPainted {
                kind: TELEGRAPH_RING,
                x: 3000.0,
                y: 4000.0,
                radius: 128.0,
                fill_secs: 2.0,
            },
            GameEventDto::LeyNodeCaptured {
                player_id: 7,
                x: 512.0,
                y: 512.0,
            },
            GameEventDto::LeySpringPlanted {
                player_id: 7,
                x: 512.0,
                y: 576.0,
            },
            GameEventDto::EraAverted { tick: 9_000 },
            GameEventDto::ComebackHighlight {
                kind: COMEBACK_PARRY_CHAIN,
                player_id: 7,
            },
        ];
        for event in events {
            roundtrip_json(&event);
            roundtrip_msgpack(&event);
        }

        // Wire tags (snake_case, internally tagged on "type") — the client
        // switch statements key on exactly these strings.
        let tag = |e: &GameEventDto| -> String {
            serde_json::to_value(e)
                .unwrap()
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap()
                .to_string()
        };
        assert_eq!(
            tag(&GameEventDto::ComboRankUp {
                player_id: 1,
                rank: ComboRank::D
            }),
            "combo_rank_up"
        );
        assert_eq!(
            tag(&GameEventDto::RelicPickedUp {
                player_id: 1,
                relic: RelicId::HollowNeedle,
                x: 0.0,
                y: 0.0
            }),
            "relic_picked_up"
        );
        assert_eq!(
            tag(&GameEventDto::StrainCrossBred {
                x: 0.0,
                y: 0.0,
                strain: TreeStrain::IronbarkOak
            }),
            "strain_cross_bred"
        );
        assert_eq!(
            tag(&GameEventDto::CryptidEvent {
                kind: CryptidKind::Sirin,
                phase: 0,
                x: 0.0,
                y: 0.0,
                player: None,
            }),
            "cryptid_event"
        );
        assert_eq!(
            tag(&GameEventDto::AlmanacDiscovery {
                player_id: 1,
                entry_id: "combo_09".to_string()
            }),
            "almanac_discovery"
        );
        assert_eq!(tag(&GameEventDto::BossBark { id: 1 }), "boss_bark");
        assert_eq!(
            tag(&GameEventDto::TelegraphPainted {
                kind: TELEGRAPH_CONE,
                x: 0.0,
                y: 0.0,
                radius: 1.0,
                fill_secs: 1.0
            }),
            "telegraph_painted"
        );
        assert_eq!(
            tag(&GameEventDto::HybridTransformed {
                player_id: 1,
                kind: HybridKind::BlightRoot,
                public: false
            }),
            "hybrid_transformed"
        );
        assert_eq!(
            tag(&GameEventDto::ParryLanded {
                player_id: 1,
                x: 0.0,
                y: 0.0
            }),
            "parry_landed"
        );
    }

    /// A snapshot produced *with* the new fields deserializes into a struct
    /// where every new field is `Default` when absent — the old-client /
    /// old-payload path (05 §1.4, all `#[serde(default)]`).
    #[test]
    fn test_snapshot_backward_compat() {
        // 1. Entity snapshot with the new fields stripped entirely.
        let legacy_entity_json = r#"{
            "id": 1,
            "kind": "Sprout",
            "owner_id": 7,
            "x": 4096.5,
            "y": 8192.25,
            "vx": -12.0,
            "vy": 8.0,
            "hp": 120,
            "max_hp": 160,
            "facing": "Left",
            "angle": 2.5,
            "label": "Eco Hero",
            "sprout_class": "Warden",
            "tree_stage": null,
            "sapling_countdown": null,
            "cosmetic_skin": "skin_solar_knight",
            "level": 5,
            "is_bot": false,
            "stunned": false,
            "poisoned": true,
            "slowed": false,
            "shield_hp": 220
        }"#;
        let entity: EntitySnapshotDto =
            serde_json::from_str(legacy_entity_json).expect("legacy entity payload");
        assert_eq!(entity.relic, None);
        assert_eq!(entity.charm, None);
        assert_eq!(entity.hybrid, None);
        assert_eq!(entity.strain, None);
        assert_eq!(entity.combo_rank, None);
        assert_eq!(entity.combo_window_secs, 0.0);
        assert_eq!(entity.momentum, MomentumState::default());
        assert_eq!(entity.cryptid_phase, None);
        // (The blessed/firebird/dashing/invisible/rooted flags already had
        // serde defaults; the round-trip below covers them.)
        roundtrip_msgpack(&entity);

        // 2. SelfHudState with the new fields stripped.
        let legacy_hud_json = r#"{
            "player_id": 7,
            "entity_id": 42,
            "display_name": "Eco Hero",
            "hp": 120,
            "max_hp": 160,
            "energy": 88,
            "max_energy": 100,
            "wood": 50,
            "biomass": 20,
            "carbon_credits": 250,
            "xp": 1180,
            "level": 5,
            "next_level_xp": 4500,
            "sprout_class": "Warden",
            "unlocked_pips": {"grove": 1, "law": 0, "tech": 2},
            "ability_cooldown_remaining": 3.5,
            "ability_max_cooldown": 14.0,
            "hotbar_cooldowns": [0.0, 0.5, 0.0, 0.25, 1.2],
            "equipped_cosmetics": {
                "skin": "skin_default",
                "tree": "tree_default",
                "drone": "drone_default",
                "kill": "kill_default",
                "emote": "emote_wave"
            },
            "active_bounty": null,
            "supporter_badge": true
        }"#;
        let hud: SelfHudState = serde_json::from_str(legacy_hud_json).expect("legacy hud payload");
        assert_eq!(hud.combo_rank, None);
        assert_eq!(hud.combo_multiplier, 0.0);
        assert_eq!(hud.combo_window_secs, 0.0);
        assert_eq!(hud.hybrid_offer, None);
        assert_eq!(hud.relic_charges, 0);
        assert_eq!(hud.firebird_secs_remaining, 0.0);
        assert!(!hud.rooted);
        assert!(!hud.slowed);
        assert_eq!(hud.blessings, 0);
        assert_eq!(hud.echo_ready, 0);

        // MessagePack structs serialize as positional arrays (or named maps);
        // either way a legacy payload without the new fields deserializes via
        // the serde defaults. Field order must mirror EntitySnapshotDto.
        #[derive(serde::Serialize)]
        struct LegacyEntity {
            id: EntityId,
            kind: EntityKind,
            owner_id: Option<PlayerId>,
            x: f32,
            y: f32,
            vx: f32,
            vy: f32,
            hp: u16,
            max_hp: u16,
            facing: Direction,
            angle: f32,
            label: Option<String>,
            sprout_class: Option<SproutClass>,
            tree_stage: Option<TreeStage>,
            sapling_countdown: Option<u8>,
            cosmetic_skin: Option<String>,
            level: Option<u8>,
            is_bot: bool,
            stunned: bool,
            poisoned: bool,
            slowed: bool,
            shield_hp: u16,
        }
        let legacy = LegacyEntity {
            id: 5,
            kind: EntityKind::Sprout,
            owner_id: None,
            x: 1.0,
            y: 2.0,
            vx: 0.0,
            vy: 0.0,
            hp: 10,
            max_hp: 20,
            facing: Direction::Front,
            angle: 0.0,
            label: None,
            sprout_class: None,
            tree_stage: None,
            sapling_countdown: None,
            cosmetic_skin: None,
            level: None,
            is_bot: false,
            stunned: false,
            poisoned: false,
            slowed: false,
            shield_hp: 0,
        };
        let bytes = rmp_serde::to_vec(&legacy).unwrap();
        let back: EntitySnapshotDto = rmp_serde::from_slice(&bytes).expect("msgpack legacy entity");
        assert_eq!(back.id, 5);
        assert_eq!(back.momentum, MomentumState::default());
        assert_eq!(back.combo_rank, None);
    }

    /// `Join` JSON without `features` deserializes with an empty vec (old
    /// client path, 05 §0.2).
    #[test]
    fn test_join_features_default() {
        let json = r#"{"type": "join", "display_name": "Old Client", "session_token": null}"#;
        let msg: ClientMsg = serde_json::from_str(json).expect("legacy join");
        match msg {
            ClientMsg::Join {
                display_name,
                session_token,
                features,
            } => {
                assert_eq!(display_name, "Old Client");
                assert_eq!(session_token, None);
                assert_eq!(features, Vec::<String>::new());
            }
            other => panic!("expected Join, got {other:?}"),
        }

        // MessagePack: a map without the key also defaults.
        #[derive(serde::Serialize)]
        struct LegacyJoin {
            #[serde(rename = "type")]
            msg_type: &'static str,
            display_name: String,
            session_token: Option<String>,
        }
        let bytes = rmp_serde::to_vec(&LegacyJoin {
            msg_type: "join",
            display_name: "Old Client".to_string(),
            session_token: None,
        })
        .unwrap();
        let msg: ClientMsg = rmp_serde::from_slice(&bytes).expect("msgpack legacy join");
        match msg {
            ClientMsg::Join { features, .. } => assert!(features.is_empty()),
            other => panic!("expected Join, got {other:?}"),
        }
    }

    /// `EntityKind::Cryptid` is neutral: not Lumberjack-faction, not a
    /// structure, not a boss; round-trips through both serializations.
    #[test]
    fn test_entity_kind_cryptid_neutral() {
        let kind = EntityKind::Cryptid(CryptidKind::ZharPtitsa);
        assert!(!kind.is_lumberjack_faction());
        assert!(!kind.is_structure());
        assert!(!kind.is_boss());
        assert_eq!(kind.cryptid_kind(), Some(CryptidKind::ZharPtitsa));
        assert_eq!(EntityKind::Sprout.cryptid_kind(), None);
        roundtrip_both(&kind);

        // Wire form: externally the kind serializes as {"Cryptid": kind} (the
        // enum's default unit-variant style — matches the existing wire
        // format where kinds are bare strings).
        let json = serde_json::to_value(kind).unwrap();
        assert_eq!(json["Cryptid"], "ZharPtitsa");

        // A snapshot carrying a cryptid entity round-trips.
        let mut e = sample_entity(88);
        e.kind = kind;
        e.cryptid_phase = Some(1);
        roundtrip_both(&e);
        assert_eq!(e.cryptid_phase, Some(1));
    }

    /// The rank → multiplier table equals `02` §4.1.2 exactly
    /// (1.00/1.15/1.30/1.60/2.20/3.00, cap 3.0).
    #[test]
    fn test_combo_rank_multiplier_table() {
        assert_eq!(ComboRank::D.multiplier(), 1.00);
        assert_eq!(ComboRank::C.multiplier(), 1.15);
        assert_eq!(ComboRank::B.multiplier(), 1.30);
        assert_eq!(ComboRank::A.multiplier(), 1.60);
        assert_eq!(ComboRank::S.multiplier(), 2.20);
        assert_eq!(ComboRank::Sss.multiplier(), 3.00);
        // Binding: the exact table above is authoritative (05 §1.8 test
        // mandate); `02` §4.1.2's prose formula `1.0 + 0.15×N` is a rounded
        // description of the D..A ramp, not the shipped values, and the hard
        // cap is 3.0.
        assert!(ComboRank::S.multiplier() > ComboRank::A.multiplier());
        assert!(ComboRank::Sss.multiplier() <= 3.0);
        let mut prev = 0.0;
        for rank in [
            ComboRank::D,
            ComboRank::C,
            ComboRank::B,
            ComboRank::A,
            ComboRank::S,
            ComboRank::Sss,
        ] {
            assert!(rank.multiplier() > prev, "multipliers strictly increase");
            prev = rank.multiplier();
        }
        // N mapping is 1..=6 and inverts for_chain_count.
        assert_eq!(ComboRank::D.chain_count(), 1);
        assert_eq!(ComboRank::Sss.chain_count(), 6);
        for n in 1u8..=6 {
            assert_eq!(ComboRank::for_chain_count(n).chain_count(), n);
        }
        assert_eq!(ComboRank::for_chain_count(0), ComboRank::D);
        assert_eq!(ComboRank::for_chain_count(7), ComboRank::Sss);
        assert_eq!(ComboRank::default(), ComboRank::D);
        roundtrip_both(&ComboRank::Sss);
        roundtrip_both(&MomentumState {
            vx: 300.0,
            vy: -200.0,
            impulse_events: 5,
            flow: true,
        });
    }

    /// New boss-faction entities, PowerCore pickups, new projectile kinds,
    /// `UseSecondaryPower`, the extended `SoundCue`, and the new
    /// `SelfHudState` secondary-power fields all round-trip through both
    /// serializations and stay backward-compatible on the wire.
    #[test]
    fn test_power_core_and_secondary_power_variants() {
        // PowerCoreKind round-trips.
        for kind in [
            PowerCoreKind::Overdrive,
            PowerCoreKind::ShieldCell,
            PowerCoreKind::TeslaCharge,
        ] {
            roundtrip_both(&kind);
        }

        // New Lumberjack-faction entities are recognized as such; the
        // PowerCore pickup is a neutral entity, not a faction unit.
        assert!(EntityKind::PyroSawyer.is_lumberjack_faction());
        assert!(EntityKind::ShieldHarvester.is_lumberjack_faction());
        assert!(!EntityKind::PowerCore(PowerCoreKind::Overdrive).is_lumberjack_faction());
        roundtrip_both(&EntityKind::PyroSawyer);
        roundtrip_both(&EntityKind::ShieldHarvester);
        roundtrip_both(&EntityKind::PowerCore(PowerCoreKind::ShieldCell));

        // New projectile kinds round-trip (through a ProjectileDto).
        for kind in [
            ProjectileKind::ScorchBolt,
            ProjectileKind::BossSawblade,
            ProjectileKind::ThornLance,
            ProjectileKind::ArcBolt,
            ProjectileKind::GaleChakram,
        ] {
            roundtrip_both(&ProjectileDto {
                id: 901,
                owner_id: 7,
                kind,
                x: 512.0,
                y: 1024.0,
                vx: 600.0,
                vy: -120.0,
                color: "#ff6a00".to_string(),
                radius: 4.5,
            });
        }

        // SoundCue with an optional world position round-trips and omits the
        // absent coordinates on the wire (legacy payload stays parseable).
        let cue_with_pos = GameEventDto::SoundCue {
            cue: "laser".into(),
            x: Some(640.5),
            y: Some(-128.25),
        };
        roundtrip_both(&cue_with_pos);
        let json = serde_json::to_value(&cue_with_pos).unwrap();
        assert_eq!(json["x"], 640.5);
        assert_eq!(json["y"], -128.25);
        let cue_without_pos = GameEventDto::SoundCue {
            cue: "chop".into(),
            x: None,
            y: None,
        };
        roundtrip_both(&cue_without_pos);
        let json = serde_json::to_value(&cue_without_pos).unwrap();
        assert!(json.get("x").is_none());
        assert!(json.get("y").is_none());
        let legacy: GameEventDto =
            serde_json::from_str(r#"{"type": "sound_cue", "cue": "plant"}"#)
                .expect("legacy sound cue");
        assert_eq!(
            legacy,
            GameEventDto::SoundCue {
                cue: "plant".into(),
                x: None,
                y: None
            }
        );

        // UseSecondaryPower round-trips.
        roundtrip_both(&ClientMsg::UseSecondaryPower {
            world_x: 1024.0,
            world_y: 2048.0,
        });

        // A legacy HUD payload without the new secondary-power fields still
        // deserializes with zeroed defaults, and the full HUD round-trips.
        let hud_json = r#"{
            "player_id": 7,
            "entity_id": 42,
            "display_name": "Eco Hero",
            "hp": 120,
            "max_hp": 160,
            "energy": 88,
            "max_energy": 100,
            "wood": 50,
            "biomass": 20,
            "carbon_credits": 250,
            "xp": 1180,
            "level": 5,
            "next_level_xp": 4500,
            "sprout_class": "Warden",
            "unlocked_pips": {"grove": 1, "law": 0, "tech": 2},
            "ability_cooldown_remaining": 3.5,
            "ability_max_cooldown": 14.0,
            "hotbar_cooldowns": [0.0, 0.5, 0.0, 0.25, 1.2],
            "equipped_cosmetics": {
                "skin": "skin_default",
                "tree": "tree_default",
                "drone": "drone_default",
                "kill": "kill_default",
                "emote": "emote_wave"
            },
            "active_bounty": null,
            "supporter_badge": true,
            "relic_charges": 0
        }"#;
        let hud: SelfHudState = serde_json::from_str(hud_json).expect("legacy hud");
        assert_eq!(hud.secondary_cooldown_remaining, 0.0);
        assert_eq!(hud.secondary_max_cooldown, 0.0);
        assert_eq!(hud.overdrive_secs_remaining, 0.0);
        assert_eq!(hud.blessings, 0);
        assert_eq!(hud.echo_ready, 0);
        roundtrip_both(&hud);
    }

    /// Quest shrine protocol additions (`06` §3): `QuestShrineKind`,
    /// `EntityKind::QuestShrine`, `ClientMsg::Commune`, and the four new
    /// `GameEventDto` variants round-trip through JSON + MessagePack, stay
    /// wire-backward-compatible (optional fields omitted / defaulted), and
    /// the shrine entity is neutral (Q3: no blocking, no faction, no boss).
    #[test]
    fn quest_shrine_roundtrip() {
        // 1. Every QuestShrineKind value round-trips both formats.
        for quest in QuestShrineKind::ALL {
            roundtrip_both(&quest);
            roundtrip_both(&EntityKind::QuestShrine(quest));
        }
        assert_eq!(QuestShrineKind::ALL.len(), 5);

        // 2. Metadata helpers are total, unique, and match `06` §1.1/§2.1/§2.2.
        let trophies: Vec<_> = QuestShrineKind::ALL.iter().map(|q| q.entry_trophy()).collect();
        let names: Vec<_> = QuestShrineKind::ALL.iter().map(|q| q.name()).collect();
        let accents: Vec<_> = QuestShrineKind::ALL.iter().map(|q| q.accent()).collect();
        for list in [&trophies, &names, &accents] {
            let unique: std::collections::HashSet<_> = list.iter().copied().collect();
            assert_eq!(unique.len(), list.len(), "values must be unique");
            assert!(list.iter().all(|v| !v.is_empty()));
        }
        assert_eq!(
            QuestShrineKind::DrownedBell.entry_trophy(),
            "trophy_secret_drowned_bell"
        );
        assert_eq!(
            QuestShrineKind::AntlerGate.entry_trophy(),
            "trophy_secret_antler_gate"
        );
        assert_eq!(QuestShrineKind::AshKiln.entry_trophy(), "trophy_secret_ash_kiln");
        assert_eq!(
            QuestShrineKind::StormStone.entry_trophy(),
            "trophy_secret_storm_stone"
        );
        assert_eq!(
            QuestShrineKind::WeepingFont.entry_trophy(),
            "trophy_secret_weeping_font"
        );
        assert_eq!(QuestShrineKind::DrownedBell.accent(), "#7fd4d9");
        assert_eq!(QuestShrineKind::AntlerGate.accent(), "#4a7c2f");
        assert_eq!(QuestShrineKind::AshKiln.accent(), "#808080");
        assert_eq!(QuestShrineKind::StormStone.accent(), "#cfe8ff");
        assert_eq!(QuestShrineKind::WeepingFont.accent(), "#9acd32");
        // Blessing bits are distinct powers of two in 1..=16.
        let mut bits: Vec<u16> = QuestShrineKind::ALL.iter().map(|q| q.blessing_bit()).collect();
        bits.sort();
        bits.dedup();
        assert_eq!(bits, vec![1, 2, 4, 8, 16]);
        for quest in QuestShrineKind::ALL {
            assert!(!quest.blessing_name().is_empty());
        }

        // 3. The shrine entity kind is neutral (Q3).
        let kind = EntityKind::QuestShrine(QuestShrineKind::AshKiln);
        assert!(!kind.is_lumberjack_faction());
        assert!(!kind.is_structure());
        assert!(!kind.is_boss());
        assert_eq!(kind.quest_shrine_kind(), Some(QuestShrineKind::AshKiln));
        assert_eq!(EntityKind::Sprout.quest_shrine_kind(), None);

        // Wire form: data-carrying variants serialize as {"QuestShrine": k}
        // (the default unit-variant style, same as Cryptid).
        let json = serde_json::to_value(EntityKind::QuestShrine(QuestShrineKind::DrownedBell))
            .unwrap();
        assert_eq!(json["QuestShrine"], "DrownedBell");
        let json = serde_json::to_value(QuestShrineKind::StormStone).unwrap();
        assert_eq!(json, "StormStone");

        // 4. ClientMsg::Commune round-trips with the expected wire tag.
        let commune = ClientMsg::Commune { shrine_id: 5150 };
        roundtrip_both(&commune);
        let json = serde_json::to_value(&commune).unwrap();
        assert_eq!(json["type"], "commune");
        assert_eq!(json["shrine_id"], 5150);

        // 5. New GameEventDto variants round-trip with snake_case tags.
        let events: Vec<GameEventDto> = vec![
            GameEventDto::QuestDialogue {
                player_id: 7,
                quest: QuestShrineKind::DrownedBell,
                stage: 2,
            },
            GameEventDto::QuestStageCleared {
                player_id: 7,
                quest: QuestShrineKind::AntlerGate,
                stage: 1,
            },
            GameEventDto::QuestCompleted {
                player_id: 7,
                quest: QuestShrineKind::WeepingFont,
            },
            GameEventDto::LuckyStump { player_id: 7 },
        ];
        for event in &events {
            roundtrip_json(event);
            roundtrip_msgpack(event);
        }
        let tag = |e: &GameEventDto| -> String {
            serde_json::to_value(e)
                .unwrap()
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap()
                .to_string()
        };
        assert_eq!(
            tag(&GameEventDto::QuestDialogue {
                player_id: 1,
                quest: QuestShrineKind::AshKiln,
                stage: 0
            }),
            "quest_dialogue"
        );
        assert_eq!(
            tag(&GameEventDto::QuestStageCleared {
                player_id: 1,
                quest: QuestShrineKind::StormStone,
                stage: 2
            }),
            "quest_stage_cleared"
        );
        assert_eq!(
            tag(&GameEventDto::QuestCompleted {
                player_id: 1,
                quest: QuestShrineKind::DrownedBell
            }),
            "quest_completed"
        );
        assert_eq!(
            tag(&GameEventDto::LuckyStump { player_id: 1 }),
            "lucky_stump"
        );

        // 6. Backward compatibility: a legacy CryptidEvent / KillFeed payload
        // without the new optional attribution fields still deserializes
        // (`#[serde(default)]`), and the new fields are omitted from the wire
        // when `None` (byte-identical legacy emission path).
        let legacy_cryptid: GameEventDto =
            serde_json::from_str(
                r#"{"type": "cryptid_event", "kind": "Domovoi", "phase": 2, "x": 64.0, "y": 128.0}"#,
            )
            .expect("legacy cryptid event");
        assert_eq!(
            legacy_cryptid,
            GameEventDto::CryptidEvent {
                kind: CryptidKind::Domovoi,
                phase: 2,
                x: 64.0,
                y: 128.0,
                player: None,
            }
        );
        let attributed = GameEventDto::CryptidEvent {
            kind: CryptidKind::Domovoi,
            phase: 3,
            x: 64.0,
            y: 128.0,
            player: Some(7),
        };
        roundtrip_both(&attributed);
        let json = serde_json::to_value(&attributed).unwrap();
        assert_eq!(json["player"], 7);

        let legacy_kill: GameEventDto = serde_json::from_str(
            r#"{"type": "kill_feed", "killer": "A", "victim": "B", "cause": "melee"}"#,
        )
        .expect("legacy kill feed");
        assert_eq!(
            legacy_kill,
            GameEventDto::KillFeed {
                killer: "A".to_string(),
                victim: "B".to_string(),
                cause: "melee".to_string(),
                killer_id: None,
            }
        );
        let attributed = GameEventDto::KillFeed {
            killer: "A".to_string(),
            victim: "B".to_string(),
            cause: "melee".to_string(),
            killer_id: Some(9),
        };
        roundtrip_both(&attributed);
        let json = serde_json::to_value(&attributed).unwrap();
        assert_eq!(json["killer_id"], 9);
        let without = serde_json::to_value(GameEventDto::KillFeed {
            killer: "A".to_string(),
            victim: "B".to_string(),
            cause: "melee".to_string(),
            killer_id: None,
        })
        .unwrap();
        assert!(without.get("killer_id").is_none());

        // 7. A legacy SelfHudState without the quest fields defaults to 0 and
        // a populated HUD round-trips.
        let hud = SelfHudState {
            blessings: 0b10111,
            echo_ready: 0b10000,
            ..sample_self_hud()
        };
        roundtrip_both(&hud);
        let json = serde_json::to_value(&hud).unwrap();
        assert_eq!(json["blessings"], 0b10111);
        assert_eq!(json["echo_ready"], 0b10000);

        // 8. A snapshot carrying a quest shrine entity round-trips (§3 item 8:
        // the shrine rides the existing `label` + `kind`).
        let mut e = sample_entity(5150);
        e.kind = EntityKind::QuestShrine(QuestShrineKind::DrownedBell);
        e.label = Some("The Drowned Bell of Sadko".into());
        roundtrip_both(&e);
        assert_eq!(e.label, Some("The Drowned Bell of Sadko".to_string()));
    }

    /// World NPC protocol additions (`07` §1.1): `WorldNpcKind`,
    /// `EntityKind::WorldNpc`, the new `SelfHudState` fields, and the four
    /// new `GameEventDto` variants round-trip through JSON + MessagePack,
    /// stay wire-backward-compatible (optional fields defaulted), and the
    /// NPC entity is neutral (W3).
    #[test]
    fn world_npc_roundtrip() {
        // 1. Every WorldNpcKind value round-trips both formats.
        for npc in WorldNpcKind::ALL {
            roundtrip_both(&npc);
            roundtrip_both(&EntityKind::WorldNpc(npc));
        }
        assert_eq!(WorldNpcKind::ALL.len(), 2);

        // 2. Metadata helpers are total, unique, and match `07` §1.1.
        let names: Vec<_> = WorldNpcKind::ALL.iter().map(|n| n.name()).collect();
        let trophies: Vec<_> = WorldNpcKind::ALL.iter().map(|n| n.entry_trophy()).collect();
        for list in [&names, &trophies] {
            let unique: std::collections::HashSet<_> = list.iter().copied().collect();
            assert_eq!(unique.len(), list.len(), "values must be unique");
            assert!(list.iter().all(|v| !v.is_empty()));
        }
        assert_eq!(WorldNpcKind::MossboundPilgrim.name(), "Mossbound Pilgrim");
        assert_eq!(WorldNpcKind::HollowedWatchman.name(), "Hollowed Watchman");
        assert_eq!(
            WorldNpcKind::HollowedWatchman.entry_trophy(),
            "trophy_secret_hollow_duel"
        );

        // 3. The World NPC entity kind is neutral (W3: no faction, no
        // structure, no boss — the boss HP bar is client-side, §2.4).
        let kind = EntityKind::WorldNpc(WorldNpcKind::HollowedWatchman);
        assert!(!kind.is_lumberjack_faction());
        assert!(!kind.is_structure());
        assert!(!kind.is_boss());
        assert_eq!(
            kind.world_npc_kind(),
            Some(WorldNpcKind::HollowedWatchman)
        );
        assert_eq!(EntityKind::Sprout.world_npc_kind(), None);
        assert_eq!(
            EntityKind::QuestShrine(QuestShrineKind::AshKiln).world_npc_kind(),
            None
        );

        // Wire form: data-carrying variants serialize as {"WorldNpc": k}
        // (the default unit-variant style, same as Cryptid/QuestShrine).
        let json =
            serde_json::to_value(EntityKind::WorldNpc(WorldNpcKind::MossboundPilgrim)).unwrap();
        assert_eq!(json["WorldNpc"], "MossboundPilgrim");

        // 4. The new GameEventDto variants round-trip with snake_case tags.
        let events: Vec<GameEventDto> = vec![
            GameEventDto::PilgrimDialogue {
                player_id: 7,
                offered_tithe: false,
            },
            GameEventDto::WatchmanChallenge {
                player_id: 7,
                awakened: false,
            },
            GameEventDto::WatchmanDefeated { player_id: 7 },
            GameEventDto::ShrineDiscovered {
                player_id: 7,
                quest: QuestShrineKind::AntlerGate,
            },
        ];
        for event in &events {
            roundtrip_json(event);
            roundtrip_msgpack(event);
        }
        let tag = |e: &GameEventDto| -> String {
            serde_json::to_value(e)
                .unwrap()
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap()
                .to_string()
        };
        assert_eq!(
            tag(&GameEventDto::PilgrimDialogue {
                player_id: 1,
                offered_tithe: true
            }),
            "pilgrim_dialogue"
        );
        assert_eq!(
            tag(&GameEventDto::WatchmanChallenge {
                player_id: 1,
                awakened: true
            }),
            "watchman_challenge"
        );
        assert_eq!(
            tag(&GameEventDto::WatchmanDefeated { player_id: 1 }),
            "watchman_defeated"
        );
        assert_eq!(
            tag(&GameEventDto::ShrineDiscovered {
                player_id: 1,
                quest: QuestShrineKind::WeepingFont
            }),
            "shrine_discovered"
        );

        // 5. Backward compatibility: a legacy SelfHudState payload without
        // `discovered_shrines` / `grove_resonance` deserializes with zeroed
        // defaults (`#[serde(default)]`), and a populated HUD round-trips.
        let hud = SelfHudState {
            discovered_shrines: 0b101,
            grove_resonance: true,
            ..sample_self_hud()
        };
        roundtrip_both(&hud);
        let json = serde_json::to_value(&hud).unwrap();
        assert_eq!(json["discovered_shrines"], 0b101);
        assert_eq!(json["grove_resonance"], true);
        let legacy_hud_json = r#"{
            "player_id": 7,
            "entity_id": 42,
            "display_name": "Eco Hero",
            "hp": 120,
            "max_hp": 160,
            "energy": 88,
            "max_energy": 100,
            "wood": 50,
            "biomass": 20,
            "carbon_credits": 250,
            "xp": 1180,
            "level": 5,
            "next_level_xp": 4500,
            "sprout_class": "Warden",
            "unlocked_pips": {"grove": 1, "law": 0, "tech": 2},
            "ability_cooldown_remaining": 3.5,
            "ability_max_cooldown": 14.0,
            "hotbar_cooldowns": [0.0, 0.5, 0.0, 0.25, 1.2],
            "equipped_cosmetics": {
                "skin": "skin_default",
                "tree": "tree_default",
                "drone": "drone_default",
                "kill": "kill_default",
                "emote": "emote_wave"
            },
            "active_bounty": null,
            "supporter_badge": true,
            "blessings": 3
        }"#;
        let legacy: SelfHudState =
            serde_json::from_str(legacy_hud_json).expect("legacy hud payload");
        assert_eq!(legacy.blessings, 3);
        assert_eq!(legacy.discovered_shrines, 0);
        assert!(!legacy.grove_resonance);

        // MessagePack: a legacy struct without the new fields deserializes
        // via the serde defaults.
        #[derive(serde::Serialize)]
        struct LegacyHud {
            player_id: PlayerId,
            entity_id: EntityId,
            display_name: String,
            hp: u16,
            max_hp: u16,
            energy: u8,
            max_energy: u8,
            wood: u16,
            biomass: u16,
            carbon_credits: u32,
            xp: u32,
            level: u8,
            next_level_xp: u32,
            sprout_class: SproutClass,
            unlocked_pips: UnlockedPipsDto,
            ability_cooldown_remaining: f32,
            ability_max_cooldown: f32,
            hotbar_cooldowns: [f32; 5],
            equipped_cosmetics: EquippedCosmeticsDto,
            active_bounty: Option<BountyDto>,
            supporter_badge: bool,
            blessings: u16,
        }
        let bytes = rmp_serde::to_vec(&LegacyHud {
            player_id: 7,
            entity_id: 42,
            display_name: "Eco Hero".to_string(),
            hp: 120,
            max_hp: 160,
            energy: 88,
            max_energy: 100,
            wood: 50,
            biomass: 20,
            carbon_credits: 250,
            xp: 1180,
            level: 5,
            next_level_xp: 4500,
            sprout_class: SproutClass::Warden,
            unlocked_pips: UnlockedPipsDto {
                grove: 1,
                law: 0,
                tech: 2,
            },
            ability_cooldown_remaining: 3.5,
            ability_max_cooldown: 14.0,
            hotbar_cooldowns: [0.0, 0.5, 0.0, 0.25, 1.2],
            equipped_cosmetics: EquippedCosmeticsDto::default(),
            active_bounty: None,
            supporter_badge: true,
            blessings: 0,
        })
        .unwrap();
        let legacy_mp: SelfHudState =
            rmp_serde::from_slice(&bytes).expect("msgpack legacy hud");
        assert_eq!(legacy_mp.discovered_shrines, 0);
        assert!(!legacy_mp.grove_resonance);

        // 6. A snapshot carrying a World NPC entity round-trips (label +
        // kind; `07` §1.1 item 2).
        let mut e = sample_entity(5151);
        e.kind = EntityKind::WorldNpc(WorldNpcKind::MossboundPilgrim);
        e.label = Some("Mossbound Pilgrim".into());
        roundtrip_both(&e);
        assert_eq!(e.label, Some("Mossbound Pilgrim".to_string()));
    }

    /// Almanac / trophy / boss-theatre DTOs round-trip and the category
    /// counts sum to the canonical 60 entries (`03` §5.2).
    #[test]
    fn test_almanac_trophy_theatre_dtos() {
        let categories = [
            AlmanacCategory::Relic,
            AlmanacCategory::Strain,
            AlmanacCategory::Cryptid,
            AlmanacCategory::Fever,
            AlmanacCategory::Hybrid,
            AlmanacCategory::Combo,
        ];
        let total: u16 = categories.iter().map(|c| c.entry_count() as u16).sum();
        assert_eq!(total, 60, "the Living Almanac has exactly 60 entries");
        for category in categories {
            roundtrip_both(&category);
            // SQL CHECK values match (002_almanac.sql).
            assert_eq!(
                category.as_str(),
                match category {
                    AlmanacCategory::Relic => "relic",
                    AlmanacCategory::Strain => "strain",
                    AlmanacCategory::Cryptid => "cryptid",
                    AlmanacCategory::Fever => "fever",
                    AlmanacCategory::Hybrid => "hybrid",
                    AlmanacCategory::Combo => "combo",
                }
            );
        }

        roundtrip_both(&AlmanacEntryDto {
            entry_id: "cryptid_06".to_string(),
            category: AlmanacCategory::Cryptid,
            slot: 6,
            discovered: true,
            discovered_at: Some(1_700_000_000_123),
            teaser: false,
        });
        roundtrip_both(&AlmanacEntryDto {
            entry_id: "combo_09".to_string(),
            category: AlmanacCategory::Combo,
            slot: 9,
            discovered: false,
            discovered_at: None,
            teaser: true,
        });
        roundtrip_both(&TrophyDto {
            trophy_id: "trophy_ember_wing".to_string(),
            earned: false,
            earned_at: None,
        });
        roundtrip_both(&BossTheatreDto {
            boss: 42,
            phase: 1,
            tell_type: TELEGRAPH_DIAMOND,
            tell_ticks: 36,
            bark: Some(4),
        });
        roundtrip_both(&BossTheatreDto {
            boss: 43,
            phase: 0,
            tell_type: TELEGRAPH_CHARGE,
            tell_ticks: 60,
            bark: None,
        });

        // Telegraph / comeback kind codes are the shared spelling.
        assert_eq!(
            (
                TELEGRAPH_CONE,
                TELEGRAPH_RING,
                TELEGRAPH_DIAMOND,
                TELEGRAPH_CHARGE
            ),
            (0, 1, 2, 3)
        );
        assert_eq!(
            (
                COMEBACK_LAST_SECOND_LEY,
                COMEBACK_PARRY_CHAIN,
                COMEBACK_BOSS_DELIVERY,
                COMEBACK_BANKRUPT_REBUILD,
                COMEBACK_CEO_BARRAGE
            ),
            (0, 1, 2, 3, 4)
        );
    }

    #[test]
    fn test_world_constants() {
        assert_eq!(GRID_WIDTH, 320);
        assert_eq!(GRID_HEIGHT, 320);
        assert_eq!(TILE_SIZE, 64.0);
        assert_eq!(TICK_RATE, 30);
        assert_eq!(MAX_LEVEL, 30);
        assert_eq!(EVOLUTION_LEVELS, [5, 10, 15]);
        assert_eq!(CARBON_MIN, 0.0);
        assert_eq!(CARBON_MAX, 1000.0);
        assert_eq!(CARBON_START, 500.0);
        assert_eq!(TEMP_MIN_C, 14.0);
        assert_eq!(TEMP_MAX_C, 30.0);
    }
}
