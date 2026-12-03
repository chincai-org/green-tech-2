# 05 — Integration Spec & the "Fun & Mastery" Playtest Rubric

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 5 Synthesis (Technical Integration · Master Index Reference · Phased Roadmap · Adversarial Rubric)
**Status:** **Authoritative integration specification.** It binds `01`–`04` to the *actual* code (`crates/protocol/src/lib.rs`, `crates/sim/src/*`, `crates/server/src/*`, `client/js/*`, `.pi/extensions/playtest-gate.ts`, `scripts/playtest-harness.mjs`) and is written to be executed milestone-by-milestone without further design decisions.
**Inputs:** `01-DIAGNOSIS-AND-PILLARS.md` (5 Pillars), `02-CHAIN-MECHANICS-AND-MASTERY.md` (G1–G8, GDL-1, movement stack, Chains 1–8, style layer, snowball valves), `03-COLLECTIBLES-AND-ASSETS.md` (R1–R10, 16 relics / 10 strains / 12 cryptids / 6 hybrids / 60-entry Almanac / 16 trophies, procedural assets), `04-LORE-EVENTS-AND-JUICE.md` (Three-Tell Rule, boss phases, interactive events, HUD geometry §4.4, JuiceDirector).
**Feeds:** implementation workers (Rust `crates/*`, client `client/js/*`), the playtest gate, the final release audit, and the Open-World Secret Quests expansion spec (`06-LESHY-QUESTS-AND-EXPANSION.md`).

---

## 0. Non-Negotiable Compatibility Contract (read before writing any code)

Everything in this document is **additive** to the shipped game. The following invariants are hard gates, checked by `.pi/extensions/playtest-gate.ts` and by new tests:

| # | Invariant | Enforcement |
| :--- | :--- | :--- |
| **C1** | `WALK_SPEED = 180.0` / `SPRINT_SPEED = 320.0` in `crates/sim/src/config.rs` and `client/js/main.js` are **byte-identical and unchanged** (`[NETCODE_BUG]` gate). The momentum law adds a *separate additive channel*; it never edits the Layer-1 constants. | grep + gate |
| **C2** | `WaveDirector::observe_count` call sites are **never bypassed or added-to** by chain aggro pings, cryptids, or hybrids (`[SIM_BUG]` gate). New entities (cryptids, ley-nodes, pollen clouds) are *not* Lumberjack-faction; boss phase logic reuses existing kill/removal paths that already decrement. | code review + `headless_bot_arena_3000_ticks` |
| **C3** | Computed A* paths stay cached and traversed across ticks. New movers (cryptids) use the same `pathfind.rs` throttled queue — never per-tick `path.clear(); *path_index = 0;` (`[SIM_BUZ]`/`[SIM_BUG]` gate). | code review |
| **C4** | No free endgame entities on human join; `MIN_REGULAR_LUMBERJACKS ≤ 16` (`[BALANCE_BUG]` gate). Cryptid/relic spawns are state-gated, never join-gated. | gate + tests |
| **C5** | `DESIGN.md` / `SPEC.md` are **never edited** (gate-enforced via the spec-tamper guard). `LORE.md` display copy and `docs/design/*` may be updated to track as-built state — never to change protected spec numbers. All Loop 2–4 numbers land as *new* `config.rs` blocks. | spec-tamper guard |
| **C6** | Determinism: every new state field is hashed by `World::state_hash()`; every new roll reads `self.rng` inside `step()`; all windows are integer tick counts. Golden determinism + `headless_bot_arena_3000_ticks` (< 2 s) stay green at every milestone. | `cargo test -p green-tech-sim` |
| **C7** | Zero-P2W: no new column reachable from the shop/ledger touches rating, Almanac, or trophies; no cosmetic id crosses the sim↔server boundary into `ClientMsg`/`ServerMsg` power fields. | §3.4 audit checklist |
| **C8** | Zero new binary assets; all new visuals procedural (Canvas/SVG), all new audio synthesized (WebAudio). Original PNGs and `footstep.mp3` untouched. | Phase-4 gate |
| **C9** | The 9 gate-protected HUD elements keep their measured geometry; the 3 new elements (`#combo-badge`, `#relic-slot`, `#discovery-toast`) are added to the harness audit list (making it 12) and must assert zero overlap at 1280×720 **and** 1024×768. **Status: implemented** — the harness audits all 12 selectors at both viewports (`client/style.css` header documents the 12 audited selectors). | `playtest_verify` |
| **C10** | `playtest_verify` (ok: true, issues: [], hudOverlaps: []) passes before any `git commit` (project invariant; required by the extension). | gate |

**Wire-compatibility strategy (binding decision):** the client is zero-build and served by the same binary, so client and server always ship together; the residual risk is a *stale cached client* against a new server. Therefore:

1. All new `EntitySnapshotDto` / `SelfHudState` fields use `#[serde(default)]` — an old client deserializing a new snapshot simply ignores them.
2. New `GameEventDto` / `ServerMsg` / `ClientMsg` *enum variants* are gated: `ClientMsg::Join` gains a `#[serde(default)] features: Vec<String>` field (old clients send nothing → empty). The server only emits the new event variants to sockets that advertised `"living_world"` in `features`, and only accepts `DropRelic` / `BreakBargain` / `AcceptHybridEvo` from them. Everything else is byte-identical to today.
3. `EntityKind::Cryptid(CryptidKind)` is a new enum variant. Wire-additive via serde, but Rust `match` sites must be updated in the same commit (exhaustive matches make the compiler the checklist). `is_lumberjack_faction()`, `is_structure()`, `is_boss()` return `false` for it; the tile-occupancy grid treats cryptids as **non-blocking roamers** (no `grid.rebuild_from` semantics change).

---

## 1. Additive Protocol & Wire Extensions (`crates/protocol/src/lib.rs`)

All additions live in `lib.rs` after the existing sections, in the order below. Every type gets a doc comment citing its source doc section. Serde derives mirror the file's existing style (`Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize` for IDs; `#[serde(tag = "type", rename_all = "snake_case")]` for message enums).

### 1.1 New ID enums (from `03` Appendix A — the unified ID ledger)

```rust
// ---------------------------------------------------------------------------
// Leshy's Curiosities — 16 one-slot relics (03 §1)
// ---------------------------------------------------------------------------

/// The 16 Curiosities (`03` §1.3 quick-reference). Canonical order = display
/// order = Almanac `relic_01..relic_16` slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelicId {
    HollowNeedle,      // relic_01 Koschei's Hollow Needle (Legendary, Cursed)
    FirebirdFeather,   // relic_02 (Legendary, Cursed)
    LeshyCompass,      // relic_03 (Epic, Writer)
    EchoingAcorn,      // relic_04 (Rare, Toy)
    WitchToll,         // relic_05 (Epic, Cursed)
    HourglassBark,     // relic_06 (Rare, Writer)
    BottledAcidCloud,  // relic_07 (Rare, Toy)
    ChainsawTooth,     // relic_08 (Epic, Cursed)  Overclocked Chainsaw Tooth
    SingingBirchBark,  // relic_09 (Rare, Toy)
    UpsideDownAcorn,   // relic_10 (Epic, Writer)
    LightningJar,      // relic_11 (Epic in 03 §1.2, Legendary in table; see 1.1.1)
    VodyanoyMirror,    // relic_12 (Epic, Cursed)
    YagaStupa,         // relic_13 (Epic, Toy)
    HearthDebt,        // relic_14 (Epic, Cursed)  Domovoi's Hearth-Debt
    SilkRibbon,        // relic_15 (Epic, Cursed)  Rusalka's Silk Ribbon
    MidnightFern,      // relic_16 (Legendary, Cursed) Kupala's Midnight Fern
}

impl RelicId {
    /// Almanac entry id (`relic_01`..`relic_16`).
    pub const fn entry_id(self) -> &'static str { /* "relic_01".. match */ }
    /// Bounty heat added per second while carried (`03` §1.3 heat column).
    pub const fn heat_per_sec(self) -> f32 { /* 0.0..=4.0 match */ }
    pub const fn cursed(self) -> bool { /* per §1.3 */ }
    /// Ground-drop weight class; CEO 40% roll / stump 20% jackpot share.
    pub const fn rarity_weight(self) -> f32 { /* Rare .60 / Epic .30 / Legendary .10 */ }
}

/// Power Core pickup kinds dropped by the boss-faction specialists
/// (`04` §2.4 supplemental; `02` §4.6). Neutral pickups, TTL-despawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerCoreKind {
    Overdrive,   // +35% attack rate, 8 s (golden racing-chevron aura)
    ShieldCell,  // +80 shield (cyan orb)
    TeslaCharge, // +50 energy + full cooldown reset (violet orb)
}

/// Cryptid reward items: match-scoped, no relic slot, never death-dropped
/// (`03` §3.4, `charm_01..charm_11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharmId {
    WaterSilk, Comb, IronNeedle, HearthCharm, StagGrace,
    BeetleHusk, LeshyWhistle, DarkFeather, VodyanoyScale, GhostRoot, MeteoriteSprout,
}

// ---------------------------------------------------------------------------
// Grove Genetics — 10 mutated strains (03 §2)
// ---------------------------------------------------------------------------

/// Mutated botanical strains (`03` §2.2; `strain_01..strain_10`).
/// (Naming note: `03` calls this `StrainId`; the protocol type is `TreeStrain`
/// — one spelling per concept, `TreeStrain` wins and the docs' alias dies.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreeStrain {
    IronbarkOak,     // strain_01
    GaiaCherry,      // strain_02 Gaia Blossom Cherry
    GoldenGinkgo,    // strain_03
    BrambleThorn,    // strain_04 Bramble-Thorn Sapling
    VoltBirch,       // strain_05
    SporeCapAsh,     // strain_06
    FrostPine,       // strain_07
    BloodAlder,      // strain_08
    CharcoalBonsai,  // strain_09 Koschei's Charcoal Bonsai
    WeepingWillow,   // strain_10 Weeping Willow of Rusalka
}

impl TreeStrain {
    pub const fn entry_id(self) -> &'static str { /* "strain_01".. */ }
    /// Aura radius in tiles (03 §2.2 table: 1.5..=8).
    pub const fn aura_tiles(self) -> f32 { /* match */ }
    /// Multiplier on base-tree carbon sequestration (0.5×..3×; Bonsai = −1.0×).
    pub const fn sequester_mult(self) -> f32 { /* match */ }
    /// Relative burn-rate multiplier (fire counter-language; Volt-Birch 3.0).
    pub const fn burn_rate_mult(self) -> f32 { /* match */ }
}

// ---------------------------------------------------------------------------
// Living cryptids — 12 kinds (03 §3)
// ---------------------------------------------------------------------------

/// The twelve cryptids (`03` §3.2; `cryptid_01..cryptid_12`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CryptidKind {
    ZharPtitsa,     // cryptid_01 Firebird
    BabaYagaHut,    // cryptid_02
    Rusalka,        // cryptid_03
    KoscheiDuck,    // cryptid_04
    Domovoi,        // cryptid_05
    AlbinoStag,     // cryptid_06
    BeetleSwarm,    // cryptid_07
    MeteorCrater,   // cryptid_08 Meteorite Crater Seed
    GhostSapling,   // cryptid_09
    LeshyShadow,    // cryptid_10
    Sirin,          // cryptid_11
    Vodyanoy,       // cryptid_12 Whirlpool
}

// ---------------------------------------------------------------------------
// Secret hybrid evolutions — 6 kinds (03 §4.3)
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
```

**1.1.1 Binding reconciliation (resolve before implementing `RelicId`):** `03` §1.2.11 labels Perun's Lightning Jar "Legendary / Weird Toy" while its §1.3 quick-reference row says "Epic". The detailed spec (§1.2) is authoritative per `03`'s own header ("Where those drafts disagreed, this document is the single source of truth" — and §1.2 is the detailed entry). **Lightning Jar = Legendary.** `rarity_weight` and the Epic/Legendary badge glow follow the detailed entry; the quick-reference table is the typo. Implement `entry_id()`/glow accordingly and add a one-line comment citing this decision.

### 1.2 Combo rank & momentum (from `02` §4.1 / §1.2)

```rust
/// Eco-Combo style rank (`02` §4.1.2). `D`/`C` render nothing client-side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ComboRank {
    #[default]
    D,   // N=1, x1.00 — never shown
    C,   // N=2, x1.15 — never shown
    B,   // N=3, x1.30 — corner badge fades in
    A,   // N=4, x1.60 — badge + soft chime
    S,   // N=5, x2.20 — badge + emerald feet-ring
    Sss, // N=6, x3.00 — map-wide broadcast, bounty x2
}

impl ComboRank {
    /// XP/credit multiplier while live (`02` §4.1.3).
    pub const fn multiplier(self) -> f32 { /* 1.0 + 0.15*N, hard cap 3.0 */ }
    /// Distinct-verb count N that maps to this rank.
    pub const fn chain_count(self) -> u8 { /* 1..=6 */ }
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
```

### 1.3 `EntityKind` addition

```rust
pub enum EntityKind {
    // ...existing 19 variants byte-identical...
    /// Roaming neutral cryptid (03 §3). Non-blocking, non-Lumberjack,
    /// non-boss; ownership-free; not a valid structure target.
    Cryptid(CryptidKind),
    /// Boss-faction wildfire specialist (04 §2.4 supplemental): Scorch
    /// Bolts + BossSawblade barrages. Lumberjack-faction, not is_boss().
    PyroSawyer,
    /// Boss-faction armored harvester (04 §2.4 supplemental): slam
    /// windup; drops Power Cores on death. Lumberjack-faction, not
    /// is_boss().
    ShieldHarvester,
    /// Neutral timed Power Core pickup (02 §4.6): non-faction,
    /// non-boss, non-structure; walk-over collect.
    PowerCore(PowerCoreKind),
}
```

**As-built (25 variants):** beyond the 19+Cryptid baseline, the shipped enum carries `PyroSawyer`, `ShieldHarvester`, and `PowerCore(PowerCoreKind)`; `kind_hash` assigns `PyroSawyer` 19, `ShieldHarvester` 20, and `PowerCore(kind)` from base `1100 + kind` (`crates/sim/src/entities.rs`).

Compiler-driven checklist for the exhaustive `match` sites: `entities.rs` (spawn/draw classification), `step.rs` (faction dispatch), `grid.rs` (occupancy — skip), `combat.rs` (validity checks), `minimap` server culling (`team = 0` neutral), `renderer.js` (client side handled in §4). Each site returns the "neutral/ignored" arm.

### 1.4 Snapshot field additions (all `#[serde(default)]`)

```rust
// EntitySnapshotDto — appended fields:
    /// Active relic held by this Sprout (03 §1.0; 1-slot).
    #[serde(default)]
    pub relic: Option<RelicId>,
    /// Active match-scoped charm (03 §3.4).
    #[serde(default)]
    pub charm: Option<CharmId>,
    /// Active secret hybrid evolution (03 §4.2).
    #[serde(default)]
    pub hybrid: Option<HybridKind>,
    /// Mutated strain overlay for tree entities (03 §2).
    #[serde(default)]
    pub strain: Option<TreeStrain>,
    /// Eco-Combo rank (server-authoritative; 02 §4.1.6). None => sub-B/invisible.
    #[serde(default)]
    pub combo_rank: Option<ComboRank>,
    /// Chain-window seconds remaining (0.0..=6.0), badge drain bar.
    #[serde(default)]
    pub combo_window_secs: f32,
    /// Additive momentum channel projection (02 §1.2).
    #[serde(default)]
    pub momentum: MomentumState,
    /// Cryptid lifecycle phase (0 = spawning, 1 = active, 2 = fading).
    #[serde(default)]
    pub cryptid_phase: Option<u8>,

// SelfHudState — appended fields:
    /// Local player's live combo rank + window (02 §4.1).
    #[serde(default)]
    pub combo_rank: Option<ComboRank>,
    #[serde(default)]
    pub combo_multiplier: f32,          // 1.0 when no live chain
    #[serde(default)]
    pub combo_window_secs: f32,
    /// Pending secret hybrid offer awaiting Space/E (03 §4.2 rule 1).
    #[serde(default)]
    pub hybrid_offer: Option<HybridKind>,
    /// 1..=3 stored charges (Perun's Lightning Jar HUD pips; else 0).
    #[serde(default)]
    pub relic_charges: u8,

// --- As-built additions (supplemental milestone, all #[serde(default)]) ---
    /// Secondary Power `[R]` cooldown remaining, seconds (POWER slot fill).
    #[serde(default)]
    pub secondary_cooldown_remaining: f32,
    #[serde(default)]
    pub secondary_max_cooldown: f32,
    /// Overdrive Power Core buff seconds remaining (HUD pill + aura).
    #[serde(default)]
    pub overdrive_secs_remaining: f32,

// EntitySnapshotDto — as-built additions (supplemental milestone):
    /// Structure/Outpost energy shield HP (LAW pip 3).
    #[serde(default)]
    pub shield_hp: u16,
    /// Luck-layer HUD flags riding the generic snapshot (LORE §3 mapping).
    #[serde(default)]
    pub firebird_active: bool,   // Firebird Frenzy live
    #[serde(default)]
    pub blessed: bool,           // Blessed Golden Sapling sparkle
    #[serde(default)]
    pub dashing: bool,
    #[serde(default)]
    pub invisible: bool,         // Stalker camouflage
    #[serde(default)]
    pub rooted: bool,            // e.g. Thorn Lance root / Break-Bargain channel
```

Snapshot cost audit: `Option<enum>` ≈ 1 byte each; `MomentumState` 12 bytes (f32,f32,u32, bool packed); total ≤ 22 bytes/player — within the `03` §7 budget (≤ 6 bytes/player for the *relic/charm/hybrid/hybrid-counter* group alone; momentum is the one deliberate exception and is only serialized for Sprout entities in the local viewport, matching the existing culling path).

### 1.5 New `GameEventDto` (StepEvent) variants

Appended to the existing `#[serde(tag = "type", rename_all = "snake_case")]` enum — these are the "StepEvent variants" of the design docs, flowing through the sim's `StepEvents.events` vec into the snapshot `events` array, gated on the `living_world` feature flag (C10 §0.2):

```rust
pub enum GameEventDto {
    // ...existing 7 variants byte-identical...

    // --- Loop 2: kinetic & mastery layer (02) ------------------------------
    /// Combo rank crossed the visibility threshold (B+) or SSS broadcast.
    ComboRankUp { player_id: PlayerId, rank: ComboRank },
    /// Flow State entered/exited (local-player feed only).
    FlowState { player_id: PlayerId, active: bool },
    /// Successful Axe-Parry (deflection resolved server-side; 02 §2.2).
    ParryLanded { player_id: PlayerId, x: f32, y: f32 },
    /// Wall-Slam crit credited (02 §2.3) — kill-feed witty line source.
    WallSlam { slammer: String, victim: String, damage: u16 },
    /// Domino Timber telegraph started (36-tick fall line, 02 §2.4).
    DominoTelegraph { x: f32, y: f32, dir_x: f32, dir_y: f32, stage: TreeStage },
    /// Domino crush resolution hop (damage + 300 u/s knock impulse).
    DominoCrush { x: f32, y: f32, hop: u8 },
    /// Map-wide SSS broadcast: "{player} became Leshy's Avatar" (max 3/match).
    SssBroadcast { player_id: PlayerId, name: String },

    // --- Loop 3: living world (03) -----------------------------------------
    RelicPickedUp  { player_id: PlayerId, relic: RelicId, x: f32, y: f32 },
    RelicDropped   { player_id: PlayerId, relic: RelicId, x: f32, y: f32 },
    /// A relic rule-bend fired (gold floating text; LORE.md §3 juice).
    RelicProc      { player_id: PlayerId, relic: RelicId, text: String },
    BargainBroken  { player_id: PlayerId, relic: RelicId },
    StrainCrossBred{ x: f32, y: f32, strain: TreeStrain },
    /// Cryptid lifecycle: spawn / contact / flee / despawn / reward phases.
    CryptidEvent   { kind: CryptidKind, phase: u8, x: f32, y: f32 },
    /// Server-detected Almanac discovery (03 §5; routed to the local player
    /// only — the server accumulates the same event into match telemetry).
    AlmanacDiscovery { player_id: PlayerId, entry_id: String },
    /// Hybrid transformation (03 §4.2 rule 4 broadcast rule).
    HybridTransformed { player_id: PlayerId, kind: HybridKind, public: bool },

    // --- Loop 4: boss theatre & interactive events (04) --------------------
    BossPhaseChange { boss: EntityId, new_phase: u8, x: f32, y: f32 },
    /// Deterministic boss/bark line id (04 §3.2 B-series; feed rate-capped).
    BossBark { id: u8 },
    /// Client decal paint (cone/ring/diamond; zero sim-side ground objects).
    TelegraphPainted { kind: u8, x: f32, y: f32, radius: f32, fill_secs: f32 },
    LeyNodeCaptured  { player_id: PlayerId, x: f32, y: f32 },
    LeySpringPlanted { player_id: PlayerId, x: f32, y: f32 },
    EraAverted       { tick: u64 },
    /// Curated comeback highlight (04 §3.5) for the highlight reel.
    ComebackHighlight { kind: u8, player_id: PlayerId },
}
```

`kind: u8` codes for `TelegraphPainted` (0 = cleave cone, 1 = radial ring, 2 = mortar diamond, 3 = surge charge ring) and `ComebackHighlight` (0 = last-second ley-capture, 1 = parry chain, 2 = boss delivery, 3 = bankrupt rebuild, 4 = CEO's own barrage) are `const` in `crates/protocol` (e.g. `pub const TELEGRAPH_CONE: u8 = 0;`) so client and server share one spelling.

**As-built status:** the variant list above is **implemented as specified** — all Loop 2/3/4 variants are live in `crates/protocol` `GameEventDto`, including `SssBroadcast`, `RelicProc`, `AlmanacDiscovery`, `BossPhaseChange`, `TelegraphPainted`, and `ComebackHighlight`. **Accepted implementation mapping (recorded divergence):** the `LORE.md` §3 luck events (`LuckyCrit`, `MysteryChest`, `FirebirdFrenzy`, `BlessedSapling`) ride the generic `FloatingText`/`ParticleBurst`/`SoundCue`/`KillFeed` variants plus the snapshot flags (`firebird_active`, `blessed`) instead of dedicated enum variants — one spelling per concept is preserved; the LORE §3.5 "new StepEvents variants" wording is superseded by this mapping. The supplemental milestone also extended `SoundCue` with optional `{x, y}` spatialization (§4.2/`04` §4.7).

### 1.6 New `ClientMsg` variants

```rust
pub enum ClientMsg {
    // ...existing 11 variants byte-identical, EXCEPT Join gains:
    Join {
        display_name: String,
        session_token: Option<String>,
        /// Capability flags (C10 §0.2). Old clients omit -> empty vec;
        /// server gates new event emission + new input verbs on
        /// features.contains("living_world").
        #[serde(default)]
        features: Vec<String>,
    },

    /// G tap (spec alias Q): instantly drop the active *non-cursed* relic
    /// at the player's feet (03 §1.0). Cursed relics reject with a Notice
    /// (see BreakBargain).
    DropRelic,
    /// G hold (spec alias Q): begin the 2 s rooted, interruptible "Break the
    /// Bargain" channel on a cursed relic (03 §1.0). Server-authoritative
    /// rooting.
    BreakBargain,
    /// Respond to a pending secret hybrid offer (03 §4.2 rule 1):
    /// accept = transform, decline = final for the match.
    AcceptHybridEvo { accept: bool },

    /// Fire the lineage Secondary Power at a world position (02 §2.5
    /// supplemental): `R`/right-click POWER verb, 20⚡ / 7 s CD.
    UseSecondaryPower { world_x: f32, world_y: f32 },
}
```

### 1.7 New `ServerMsg` variant

```rust
pub enum ServerMsg {
    // ...existing 6 variants byte-identical...
    /// A secret hybrid trigger completed; whisper banner (dark vignette,
    /// "The forest kept a seed for you.", Space/E to answer; 03 §4.2).
    /// SelfHudState.hybrid_offer mirrors it for reconnect safety.
    HybridOffer { kind: HybridKind, expires_secs: f32 },
}
```

### 1.8 Protocol test additions (Hard Gate 1 extension)

Extend the existing round-trip test module (`all_client_msgs` / `all_server_msgs` / `sample_snapshot`):

1. `test_relic_strain_cryptid_hybrid_roundtrip` — every `RelicId`/`TreeStrain`/`CryptidKind`/`CharmId`/`HybridKind` value JSON + MessagePack round-trips.
2. `test_step_event_variants_roundtrip` — one instance of each new `GameEventDto` variant (both serializations; assert the snake_case tag string too, since the client switch-statements key on it).
3. `test_snapshot_backward_compat` — a JSON snapshot produced *with* the new fields deserializes into a struct where all new fields are `Default` when absent (simulates the old-client path: parse the JSON with the new fields stripped).
4. `test_join_features_default` — `Join` JSON without `features` deserializes with `features == vec![]`.
5. `test_entity_kind_cryptid_neutral` — `EntityKind::Cryptid(ZharPtitsa).is_lumberjack_faction() == false`, `is_structure() == false`, `is_boss() == false`, and it serializes to `"Cryptid"`-tagged form round-tripping.
6. `test_combo_rank_multiplier_table` — the rank→multiplier table equals `02` §4.1.2 exactly (1.0/1.15/1.30/1.60/2.20/3.00, cap 3.0).

**As-built status:** items 1–6 landed in `crates/protocol/src/lib.rs` (`test_relic_strain_cryptid_hybrid_roundtrip`, `test_step_event_variants_roundtrip`, `test_snapshot_backward_compat`, `test_join_features_default`, `test_entity_kind_cryptid_neutral`, `test_combo_rank_multiplier_table`), plus the supplemental **`test_power_core_and_secondary_power_variants`** — `PowerCoreKind` round-trips; `EntityKind::PowerCore(_)` is non-faction/non-boss (neutral pickup semantics) while `PyroSawyer`/`ShieldHarvester` are Lumberjack-faction; `ProjectileKind::{ScorchBolt, BossSawblade}` and `ClientMsg::UseSecondaryPower` round-trip — and `test_almanac_trophy_theatre_dtos`.

---

## 2. Simulation Architecture (`crates/sim`)

### 2.1 Module plan (all new files; existing files only gain additive fields + call sites)

| Module | Owns | Size estimate | Source |
| :--- | :--- | :--- | :--- |
| **`momentum.rs`** (new) | `MomentumChannel` (authoritative full state: `vel`, impulse grants this tick, surf window flags, thorn-skip tails, flow meter ring, per-source impulse constants table), `grant_impulse()`, `resolve_tick()` (friction → input brake → channel cap → compose with `v_move` → `clamp_soft`), wall-slam detection callbacks, trap-bin evaluation on crossing | ~500 LoC | `02` §1 |
| **`chains.rs`** (new) | `ChainRecord` ledger (`chain_id/depth/source_id/origin_id` + `(chain_id, depth, tag)` dedup set), `CHAIN_DECAY` application, hop floor, `CHAIN_BURST_CAP_FRAC` enforcement, the Style-verb registry + 6 s window + `ComboRank` evaluation, Flow State (90-tick window, 260 u/s floor), hybrid trigger evaluation (reads the verb stream; `03` §4.2), underdog median gate, bounty heat ledger + tiers + pulses, death-drop math | ~700 LoC | `02` §3.1, §4, §5 |
| **`relics.rs`** (new) | Relic ground drops (spawn/despawn/magnet), pickup & swap, `DropRelic`/`BreakBargain` channels, per-relic rule-bend hooks (`match relic_id` — one fn per hook point: `on_chop`, `on_hit_taken`, `on_ability_cast`, `on_plant`, `on_cooldown_tick`, `on_death`), charm timers, Lightning-Jar charge storage, cursed-heat emission into `chains.rs`'s ledger | ~900 LoC | `03` §1, §3.4, §4.3 |
| **`cryptids.rs`** (new) | The **Cryptid Director**: spawn predicates (state-gated), dwell leashes, per-kind cooldown floors, once-per-player reward bitsets, routing via `pathfind.rs`, capture resolution (`E` melee checks server-side), biome gate `biome_at(x,y)` (pure function of seed), the 7 anti-camp invariants. **No-ops when zero humans are connected.** | ~800 LoC | `03` §3 |
| **`strains.rs`** (new) | Breeding-pair scans (10 s cadence, capped: pairs sorted by entity id; max 2 parents per tile-region scan), the 10-recipe climate/position table, fusion spawn, mortar/stupa guaranteed-breed trigger, per-strain building-mutation auras (recomputed on a 30-tick cadence, cached), per-player caps (6 live / 3 per 16×16 region), the dud rule | ~450 LoC | `03` §2 |
| **`boss_theatre.rs`** (new; **as-built**) | Multi-Phase Boss Theatre (`04` Part 2): `BossPhase` machines (`phase`, `phase_channel`, `staggered_ticks`, parry count, axe-shatter), telegraph event emission, the B-series bark table, Local Micro-Fever Pockets (`FeverPocket`, `local_fever_at`) and Anti-Polluter Catastrophe Justice (Erratum #3) | shipped | `04` §2, `00` Part 7 |
| **`living_world.rs`** (new; **as-built**) | Fever micro-objective ground state (`FeverObjectives`: Pollen Clouds, Temperate Stumps, Smog Towers, Rainshield Crystals, Cooling Ley-Nodes/Ley-Springs) + Catastrophe window bookkeeping (Carbon Kill-Relay, Great Planting, Avenger pip, contributor set) and per-player `FeverBuffs` — the feature-gated event-routing / luck-layer glue consumed by `step.rs` | shipped | `04` §2.3 |

Touched existing files: `entities.rs` (+ fields, §2.2), `step.rs` (tick order, §2.3), `combat.rs` (knockback → `momentum.rs` delegation, parry resolution), `climate.rs` (micro-climate overlay read API — **read-only consumer**; no threshold/formula edits, `04` Part 2 law), `ai_lumberjacks.rs` (aggro-ping targeting hint; boss phase machines live in the as-built `boss_theatre.rs`, fever objectives in `living_world.rs`), `lib.rs` (new module decls, `state_hash` extension), `config.rs` (constant blocks, §2.4), `tests.rs` (§2.5).

**Ownership rule (one writer per system, `03` R8):** the Cryptid Director owns all cryptid state; the chain ledger owns all depth/decay decisions; the momentum channel owns all velocity impulses. No other module writes those structs — they call the owner's API. This is what keeps `observe_count` integrity and the golden hash reviewable.

### 2.2 Entity / Player state additions

```rust
// entities.rs — EntityBody::Sprout gains (additive):
    /// Additive momentum channel (02 §1.2). Replaces the legacy
    /// `knockback: Option<Knockback>` after M1's delegation window.
    momentum: MomentumChannel,
    /// Active relic (1-slot; 03 §1.0).
    relic: Option<RelicId>,
    /// Match-scoped charm + expiry tick (03 §3.4).
    charm: Option<(CharmId, u64)>,
    /// Secret hybrid evolution (03 §4.2).
    hybrid: Option<HybridKind>,
    /// Pending hybrid offer expiry tick (None = no offer).
    hybrid_offer_until: Option<u64>,
    /// Per-hybrid scratch counters (03 §7.2): brace_converted, egg_until,
    /// debt_biomass, poison_chain_progress, parry_streak, boss_kill_credit.
    hybrid_counters: HybridCounters,
    /// Light-charge storage (Perun's Lightning Jar, 0..=3).
    relic_charges: u8,
    /// Cryptid guaranteed-reward claim bitset (12 bits).
    cryptid_rewards_claimed: u16,

// EntityBody::Tree gains:
    strain: Option<TreeStrain>,

// Entity (top level) gains:
    /// Boss phase machine (04 §2.0): phase + channel + stagger.
    phase: u8,
    phase_channel: Option<f32>,
    staggered_ticks: Option<u32>,

// Player gains (02 §4.1, §4.5):
    /// Live style-verb chain state (registry in chains.rs).
    combo: ComboChainState,      // distinct verbs bitset, window_until, rhythm bonus
    /// Telemetry accumulators flushed post-match (02 §4.5.3).
    telemetry: MasteryTelemetry, // peak_flow_speed, longest_chain, carbon_swung,
                                 // relics_stolen, bosses_redirected, resonance_ticks
    /// Bounty heat (02 §4.3.2).
    heat: f32,
    /// Underdog gate state (02 §5.5.4).
    underdog_until_tick: u64,
```

Legacy `Knockback` migration (two-step, inside M1): (a) `apply_knockback` writes into `momentum` and keeps the legacy field as a mirror for one commit so the arena metrics can't regress silently; (b) delete the mirror once `momentum_law` passes. `02` §1.2 pins the drift tolerance (single-impulse total travel within ±10% of the legacy 19.2 u) — the test asserts it.

> **As-built divergence (recorded, not silently resolved):** the legacy `Knockback` field was **retained**, not deleted after M1 — `EntityBody::Sprout` carries both `knockback: Option<Knockback>` and `momentum: MomentumChannel`, and `combat.rs::apply_knockback` still writes the legacy path. The two coexist permanently: the legacy 6-tick impulse (SPEC.md §4.2 semantics) handles standard knockbacks while the additive `MomentumChannel` (`02` §1.2) owns impulse chaining, surfing, and the soft caps. Whether to consolidate is a code decision for the parent; this spec documents the as-built coexistence.

### 2.3 The deterministic 30 TPS tick order (the new constitution)

One fixed order inside `World::step`, replacing today's `bots → sprouts → trees → structures → lumberjacks → projectiles → climate` tail with the merged order below. Reordering existing subsystems is safe *within* a milestone build (golden determinism compares two worlds running the *same* binary); the order is then frozen and documented here forever. Every stage lists its owner module and the source-doc mandate it satisfies:

| # | Stage | Owner | Notes / source |
| :--- | :--- | :--- | :--- |
| 1 | Apply authoritative inputs (`p.input_seq`, `p.last_input`) | `step.rs` | unchanged |
| 2 | Rebuild occupancy grid + lumberjack cache | `step.rs` | unchanged; cryptids excluded (roamers) |
| 3 | Respawn countdowns (all dead players) | `step.rs` | unchanged |
| 4 | **Climate step** (global event resolution, catastrophe timer; micro-climate overlay update) | `climate.rs` | moved *before* director so `03`'s "after climate" holds; read-only API for locals |
| 5 | **Cryptid Director** (spawn predicates, routing, captures, despawns) | `cryptids.rs` | `03` §3.1: after climate, before bots; no-ops with 0 humans |
| 6 | **Relic procs & impulse grants** (relic hooks, boss slam windups resolving, chords, recoil) | `relics.rs` → `momentum.rs` | `02` §5.8 stage 1 |
| 7 | **Momentum resolution**: friction → input brake → channel cap → compose → movement + collision → **wall-slam detection**; **trap-bin checks** on snares crossed this tick | `momentum.rs` | `02` §5.8 stages 2–3 |
| 8 | Bot decisions (steering + intents at `BOT_DECISION_INTERVAL_TICKS`) | `ai_bots.rs` | movement itself executed via stage 7's resolver next tick |
| 9 | Sprout action resolution: abilities (Perfect Bloom release windows), melee, chop, parry checks, hybrid `Space` overhauls | `step.rs` + `chains.rs` | `02` §5.8 stage 5 |
| 10 | Trees: growth, stage transitions, Ancient regrow, **strain breeding rolls** (10 s cadence) | `step.rs` + `strains.rs` | `03` §7.5 |
| 11 | Structures: turret/station/mortar cadence, **ley-line overcharge recompute** (30-tick cadence, cached) | `step.rs` + `chains.rs` | `02` §3.2 |
| 12 | Lumberjack AI + **boss phase machines** (CEO/Mega `phase_channel` advance, telegraph decal events) | `ai_lumberjacks.rs` (as-built: phase machinery extracted to `boss_theatre.rs`) | `04` §2 |
| 13 | **Projectile flight + parry resolution** (deflection flips owner *before* damage; `02` §2.2) | `combat.rs` | `02` §5.8 stage 4 (parry resolved at the projectile's collision tick) |
| 14 | **Chain ledger roll/decay** (GDL-1: δ=0.6, depth ≤ 4, dedup, floor) | `chains.rs` | `02` §5.8 stage 6 |
| 15 | **Verb / style + Flow + hybrid trigger evaluation** (rank changes, SSS broadcast, Flow enter/exit, trigger completion → `HybridOffer`) | `chains.rs` | `02` §5.8 stage 7; `03` §4.2 ("after verb/kill resolution, before ability resolution" — ability *cooldowns* for the offer tick are consumed next tick at stage 9, preserving the doc's intent without re-entering stage 9) |
| 16 | Deaths, death-drops (relic always; 30% wood/bio/credits), bounty heat accrual/decay, underdog gate (every 10 s), all *time-decay* (rubble/egg/rot — own constants, never `CHAIN_DECAY`), metrics accumulate | `step.rs` + `chains.rs` | `02` §4.3, §5.7 |

All RNG draws happen in fixed (slot/id-ordered) iteration order per stage — the existing determinism rule, extended to the new modules.

`state_hash()` extension (M1, mandatory in the same commit as the fields): hash `momentum.vel`, `relic`, `charm` (+expiry), `hybrid`, `hybrid_counters`, `relic_charges`, `cryptid_rewards_claimed`, tree `strain`, entity `phase`/`phase_channel`/`staggered_ticks`, player `combo`/`heat`/`telemetry` (telemetry hashed — it is deterministic sim output), and the full cryptid-director + chain-ledger state (cryptid positions/dwell/cooldown bitsets; ledger dedup set in iteration order).

### 2.4 `config.rs` constant blocks (single source of truth; C5: new blocks only)

```rust
// --- MOMENTUM_* (02 §1.2) ---
pub const MOMENTUM_FRICTION: f32 = 0.78;
pub const MOMENTUM_SOFT_CAP: f32 = 480.0;
pub const SOFT_CAP_ONSET: f32 = 480.0;
pub const SOFT_CAP_SLOPE: f32 = 0.25;
pub const SPEED_ASYMPTOTE: f32 = 640.0;
pub const MOMENTUM_INPUT_BRAKE: f32 = 0.85;
pub const IMPULSE_CHAIN_DECAY: f32 = 0.6;
pub const IMPULSE_LASER: f32 = 330.0;      // + SPIKE_WALL 240, BOSS_SLAM 420,
pub const IMPULSE_MELEE: f32 = 180.0;      //   DASH 540, MORTAR_RECOIL 60,
pub const SURF_WINDOW_TICKS: u32 = 1;      //   DART_RECOIL 25 (02 §1.2 table)
pub const SURF_BOOST: f32 = 1.25;
pub const SURF_TAIL_FRICTION: f32 = 0.89;
pub const SURF_TAIL_TICKS: u32 = 9;
pub const SURF_DASH_ENERGY_REFUND: f32 = 10.0;
pub const THORN_SKIP_BONUS_FRAC: f32 = 0.25;   // x SPRINT_SPEED x remaining
pub const THORN_SKIP_TAIL_TICKS: u32 = 18;
pub const THORN_SKIP_TAIL_FRICTION: f32 = 0.90;
pub const GROVE_GLIDE_BUFFER_TICKS: u32 = 6;
pub const GROVE_GLIDE_STREAK_BONUS: f32 = 30.0;
pub const RECOIL_GLIDE_THRESHOLD: f32 = 200.0;
pub const RECOIL_GLIDE_MULT: f32 = 2.0;    // 120 mortar / 50 dart sustained
pub const ROCKET_GAP_CARRY: f32 = 0.35;    // x dash impulse
pub const FLOW_WINDOW_TICKS: u32 = 90;
pub const FLOW_SPEED_FLOOR: f32 = 260.0;
pub const FLOW_TECH_COUNT: u8 = 3;

// --- TRAP_* (02 §1.7/§1.8) ---
pub const TRAP_TRIGGER_FLOOR: f32 = 260.0;
pub const TRAP_BIN1_MAX: f32 = 320.0;   // 260-320: CLIP 1.0s slow 0.4x
pub const TRAP_BIN2_MAX: f32 = 480.0;   // 320-480: SNARE 1.2s root + 0.6s slow
                                        // >480: SHATTER 1.8s root + cryo window
pub const ROOT_IMMUNITY_MULT: f32 = 1.5;
pub const ROOT_IMMUNITY_MIN_SECS: f32 = 1.5;
pub const ROOTED_DISCOUNT_AFTER_SECS: f32 = 0.5;
pub const ROOTED_DISCOUNT_MULT: f32 = 0.6;
pub const VINE_SNARE_ARM_TICKS: u32 = 12;
pub const VINE_SNARE_LIFETIME_SECS: f32 = 45.0;
pub const VINE_SNARE_MAX_LIVE: u8 = 2;
pub const CRYO_NET_SLOW: f32 = 0.40;
pub const CRYO_NET_SECS: f32 = 2.5;
pub const CRYO_NET_FRICTION: f32 = 0.61;

// --- CHAIN_* (02 §3.1) ---
pub const CHAIN_DECAY: f32 = 0.6;
pub const MAX_CHAIN_DEPTH: u8 = 4;
pub const CHAIN_CEILING_ANALYTIC: f32 = 2.0625;
pub const CHAIN_BURST_CAP_FRAC: f32 = 0.85;
pub const CHAIN_ENV_DECAY: f32 = 0.85;   // C1 self-feed
pub const CHAIN_FLOOR: f32 = 1.0;

// --- STYLE_* (02 §4.1) ---
pub const STYLE_WINDOW_SECS: f32 = 6.0;
pub const STYLE_RHYTHM_BONUS: f32 = 0.02;  // repeat-verb, cap +0.10
pub const SSS_BROADCAST_MAX_PER_MATCH: u8 = 3;

// --- COMBAT WINDOWS (02 §2) ---
pub const PERFECT_BLOOM_TICKS: u32 = 6;
pub const PERFECT_BLOOM_MULT: f32 = 1.5;
pub const PERFECT_BLOOM_ENERGY_REFUND: f32 = 0.5;
pub const PARRY_WINDOW_TICKS: u32 = 5;
pub const PARRY_ARC_DEG: f32 = 45.0;
pub const PARRY_SPEED_MULT: f32 = 1.25;
pub const PARRY_LOCKOUT_TICKS: u32 = 8;
pub const WALL_SLAM_THRESHOLD: f32 = 240.0;
pub const WALL_SLAM_DMG_AT_CAP: f32 = 55.0;   // dmg = (v/480)*55
pub const WALL_SLAM_STUN_TICKS: u32 = 15;
pub const WALL_SLAM_CREDIT_TICKS: u32 = 30;
pub const DOMINO_TELEGRAPH_TICKS: u32 = 36;
pub const DOMINO_CRUSH_TICKS: u32 = 9;
pub const DOMINO_AIM_TOLERANCE_DEG: f32 = 30.0;
pub const DOMINO_KNOCK_IMPULSE: f32 = 300.0;
pub const MELEE_SPROUT_VS_SPROUT_MULT: f32 = 0.7;
pub const COMBO_KILL_FLOOR_SECS: f32 = 1.5;

// --- SNOWBALL VALVES (02 §5.2/§5.5) ---
pub const HUMAN_START_WOOD: u16 = 40;      // replaces 120 (M1, tested)
pub const HUMAN_START_BIOMASS: u16 = 20;   // replaces 40
pub const UNDERDOG_CREDIT_MULT: f32 = 1.35;
pub const UNDERDOG_SAPLING_COST: u16 = 1;
pub const UNDERDOG_GROWTH_MULT: f32 = 0.85;
pub const TERRITORY_RADIUS_TILES: f32 = 12.0;
pub const SHRINE_PULSE_SHIELD_SECS: f32 = 80.0;
pub const SHRINE_PULSE_VULN_SECS: f32 = 10.0;
pub const STALEMATE_GRACE_SECS: f32 = 90.0;

// --- RELIC_* / STRAIN_* / CRYPTID_* / HYBRID_* / ALMANAC_* (03 §7.3) ---
// One block per family; exact values transcribed from 03 §1-§5 tables
// (drop weights, heat/s, aura tables, dwell/cooldown ticks, caps 6/3, 12-bit
// reward sets, hybrid trigger constants from 03 Appendix A tuning ledger).

// --- BOSS_THEATRE_* (04 §5.1) ---
pub const CEO_P2_HP_FRAC: f32 = 0.5;
pub const MEGA_P2_HP_FRAC: f32 = 0.4;
pub const PHASE_CHANNEL_SECS: f32 = 2.0;
pub const CLEAVE_TELEGRAPH_SECS: f32 = 1.0;
pub const PARRY_WINDOW_SECS: f32 = 0.3;
pub const MORTAR_DECAL_SECS: f32 = 1.2;
pub const LEY_NODE_COUNT: u8 = 5;
pub const LEY_NODE_CARBON_RELIEF: f32 = 150.0;
pub const LEY_CHANNEL_SECS: f32 = 3.0;
```

**Supplemental blocks (as-built, shipped in `crates/sim/src/config.rs`):**

```rust
// --- SECONDARY POWERS / POWER CORES (02 §2.5 / §4.6 supplemental) ---
pub const SECONDARY_POWER_COOLDOWN_SECS: f32 = 7.0;
pub const SECONDARY_POWER_ENERGY_COST: u8 = 20;
pub const OVERDRIVE_DURATION_SECS: f32 = 8.0;
pub const POWER_CORE_TTL_SECS: f32 = 25.0;
pub const POWER_CORE_PICKUP_RADIUS: f32 = 42.0;

// --- GUILD SPECIALISTS (04 §2.4 supplemental) ---
pub const PYRO_SAWYER_HP: u16 = 260;
pub const PYRO_SAWYER_SPEED: f32 = 155.0;
pub const PYRO_SAWYER_DAMAGE: u16 = 22;
pub const PYRO_SAWYER_RANGE: f32 = 340.0;
pub const PYRO_SAWYER_XP: u32 = 55;
pub const PYRO_SAWYER_CREDITS: u32 = 18;
pub const MAX_PYRO_SAWYERS: usize = 4;
pub const PYRO_SAWYER_EMISSION_PER_SEC: f32 = 4.0;

pub const SHIELD_HARVESTER_HP: u16 = 520;
pub const SHIELD_HARVESTER_SHIELD: u16 = 180;
pub const SHIELD_HARVESTER_SPEED: f32 = 115.0;
pub const SHIELD_HARVESTER_DAMAGE: u16 = 28;
pub const SHIELD_HARVESTER_SLAM_RADIUS: f32 = 145.0;
pub const SHIELD_HARVESTER_XP: u32 = 85;
pub const SHIELD_HARVESTER_CREDITS: u32 = 28;
pub const MAX_SHIELD_HARVESTERS: usize = 3;
pub const SHIELD_HARVESTER_EMISSION_PER_SEC: f32 = 8.0;
// plus the secondary-power projectile damage/speed rows
// (THORN_LANCE_*, ARC_BOLT_*, GALE_CHAKRAM_*) and
// ScorchBolt/BossSawblade damage rows in the projectile block.
```

`HUMAN_START_WOOD/BIOMASS` are the *only* edits to existing values anywhere in this plan (mandated by `02` §5.2, asserted in `snowball_valves`); everything else is a new symbol.

### 2.5 Automated tests (ported into `crates/sim/src/tests.rs` + protocol crate)

The 10 `02` §5.9 acceptance tests, the `03` §8 sim test list, and protocol tests, as one tracked suite (18 tests — the 10+ mandate is exceeded deliberately):

| # | Test | Asserts (source) |
| :--- | :--- | :--- |
| 1 | `chain_budget` | 5-link chain ≤ 2.0625×; per-target ≤ 0.85 max HP; depth > 4 = zero damage/procs (positional OK); dedup; self-closure (`02` §5.9.1) |
| 2 | `momentum_law` | channel ≤ 480; composed ≤ 640.1; slope ≤ 0.25 + ε; single impulse → < 5% in 0.5 s, drift ±10% of 19.2 u; recoil from rest ≤ 120 (`02` §5.9.2) |
| 3 | `surf_timing` | ±60° one-tick window; ×1.25 + 0.89/9-tick tail; dash-in-tail refunds exactly 10 Energy; laser case 732 → 543 (`02` §5.9.3) |
| 4 | `thorn_skip_consumes_slow` | clear + convert (+25% sprint × remaining, 18-tick 0.90 tail); 8-tick lockout; self-slow ×0.5 (`02` §5.9.4) |
| 5 | `trap_bins` | 4 bins exactly; `< 260` never; root-immunity downgrade (`02` §5.9.5) |
| 6 | `wall_slam_credit` | `< 240` no slam; (v/480)×55; 15-tick stun 0.5 friction; 30-tick/±90° credit; 25% wall damage; Mech reflect ×0.6; dash/Titan immune (`02` §5.9.6) |
| 7 | `domino_chain_bound` | 36-tick telegraph, 3-tile/9-tick crush, 60/90/120, 300 u/s; tree-to-tree + wall-shatter hops decay 0.6, depth-4 stop; own structures 25%; 50% wood; ranged kill → random fall (`02` §5.9.7) |
| 8 | `combat_windows_deterministic` | Bloom ×1.5 only in 6 ticks, 50% refund; parry flips owner/×1.25 at collision tick pre-damage; hash stable with chains/verbs/Flow live (`02` §5.9.8) |
| 9 | `snowball_valves` | abandoned wall ≤ 50% in 300 ± 20 s; defended never decays; no decay < 30 s; solo 50-DPS can't, duo 110-DPS can one-pulse a shrine; drill = 1.0/s at 200 s stalemate; underdog ∈ [1.0, 1.35] zero combat stats; **spawn = 40/20; first 30 s no underdog pricing** (`02` §5.9.9) |
| 10 | `ttk_floor` | full combo on rooted target ≥ 1.5 s; sprout-duel ×0.7 TTK ≥ 3.0 s (`02` §5.9.10) |
| 11 | `relic_frame_determinism` | pickup/drop/swap/1-slot; cursed Break-Bargain 2 s rooted + damage interrupt; per-relic seeded statistical tests ±0.3% (drop weights, 30% Fern bloom, Toll rent); death-drop = relic always + 30% wood/bio/credits (`03` §1, §8.7) |
| 12 | `cryptid_anti_camp_invariants` | ≤ 3 concurrent; never spawns within 20 tiles of a player; 90 s kind cooldown; once-per-player reward lock (second contact = XP only); director no-op in bot-only lobbies (`03` §3.1, §8.7) |
| 13 | `strain_crossbreed_determinism` | identical forests → identical states after 10,000 ticks; caps 6/3; dud rule; mortar guaranteed-breed only on sprout (`03` §2.3, §8.7) |
| 14 | `hybrid_trigger_deterministic` | same seed ⇒ same transformation tick for all 6 triggers; transformation consumes relic, locks slot, one per match; suppress/counter clauses (shrine suppresses Turncoat, Gaia cleanses Blight, cryo breaks Herald Flow, grounding halves Storm-Warden) (`03` §8.7) |
| 15 | `almanac_detection_server_side_and_bot_blind` | discoveries emitted only for humans satisfying conditions; bots triggering spawn conditions emit nothing; fever-event discoveries persist across the match boundary, combos/cryptids are match-scoped (`03` §5.1) |
| 16 | `boss_theatre_three_tell` | phase transition at exact HP tick; 2.0 s invulnerable channel; parry stagger 2.5 s + 2.5× amp; Ancient-slam 1,000 burst; contribution-share payout; `observe_count` bookkeeping unchanged (`04` §2, §5.6) |
| 17 | `climate_event_micro_objectives` | Ley-Node capture → carbon == old − 150 (clamped); relay double-count window; Smog Tower −60; rainshield/avenger flags; **`for_temperature` thresholds byte-identical** (`04` §2.3) |
| 18 | `headless_arena_regression` | `headless_bot_arena_3000_ticks` still < 2 s wall-clock, all original assertions (trees > 50, structures > 15, jacks > 10, level-ups > 5, bounds) — **with director, ledger, strains, and momentum active** (`03` §8.7) |

Test 18 is the perf contract: all new procs O(1) per tick; pair scans capped (strain breeding scans at most the 64 nearest Mature+ trees via the spatial grid); particle/event emission rate-limited; the cryptid director no-ops with zero humans.

---

## 3. Server & SQLite Migration (`crates/server`)

> **Implementation status: shipped.** The migration runner executes the ordered list (001 + `002_almanac.sql`, verbatim schema match incl. the 60-row seed); the match-end flush, `GET /api/almanac`, profile band-only exposure (never the raw `grove_rank.rating`), and the `living_world` event gating are live. The planned quest-counters migration and Almanac persistence fixes are specced in `06-LESHY-QUESTS-AND-EXPANSION.md` §5–§6.

### 3.1 Migration runner (db.rs)

`db.rs` currently executes `include_str!("../migrations/001_init.sql")` on boot. Extend to an ordered list so future migrations compose:

```rust
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_init.sql"),
    include_str!("../migrations/002_almanac.sql"),
];
// for sql in MIGRATIONS { conn.execute_batch(sql)?; }
```

`002_almanac.sql` is fully `IF NOT EXISTS` / `INSERT OR IGNORE` — idempotent, safe on existing WAL databases, zero downtime.

### 3.2 `crates/server/migrations/002_almanac.sql`

```sql
-- Leshy's Living Almanac + mastery telemetry (03 §5.3, 02 §4.5).
-- Cosmetic/feat layer ONLY: orthogonal to profiles power columns and the
-- shop/ledger schema (R7). No column here is writable by any shop,
-- checkout, webhook, or equip code path (see §3.4).

-- ---- The 60-entry discovery book ----------------------------------------
CREATE TABLE IF NOT EXISTS almanac_entries (
    entry_id  TEXT PRIMARY KEY,           -- 'relic_01' .. 'combo_10'
    category  TEXT NOT NULL CHECK (category IN ('relic','strain','cryptid','fever','hybrid','combo')),
    slot      INTEGER NOT NULL            -- display order within category (1-based)
);

CREATE TABLE IF NOT EXISTS almanac_discoveries (
    user_id       INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    entry_id      TEXT    NOT NULL REFERENCES almanac_entries(entry_id),
    discovered_at INTEGER NOT NULL,       -- unix ms
    match_key     TEXT,                   -- server match instance id, audit trail
    PRIMARY KEY (user_id, entry_id)
);

CREATE TABLE IF NOT EXISTS almanac_trophies (
    user_id   INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    trophy_id TEXT    NOT NULL,           -- 'trophy_ember_wing' .. 16 total (03 §5.5)
    earned_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, trophy_id)
);

-- ---- MMR-lite telemetry (02 §4.5) ---------------------------------------
-- One row per human per finished match; written once, never updated.
CREATE TABLE IF NOT EXISTS mastery_matches (
    match_key           TEXT PRIMARY KEY,
    user_id             INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    started_at          INTEGER NOT NULL,          -- unix ms
    ended_at            INTEGER NOT NULL,
    -- raw telemetry (deterministic sim output, 02 §4.5.3 table):
    placement_percentile REAL NOT NULL,
    peak_combo_rank      INTEGER NOT NULL,         -- 0..=5 (D..SSS)
    carbon_earned        REAL NOT NULL,
    carbon_lost          REAL NOT NULL,            -- drops + bounties claimed against
    credits_per_min      REAL NOT NULL,
    territory_score      REAL NOT NULL,            -- decay-weighted resonance fields held
    objective_score      REAL NOT NULL,            -- bosses redirected, bounties claimed
    survival_integrity   REAL NOT NULL,
    peak_flow_speed      REAL NOT NULL,            -- u/s, sustained >= 3 s
    longest_chain        INTEGER NOT NULL,         -- distinct verbs
    relics_stolen        INTEGER NOT NULL,
    bosses_redirected    INTEGER NOT NULL,
    kills                INTEGER NOT NULL,
    deaths               INTEGER NOT NULL,
    -- derived (computed server-side from the above, 02 §4.5.2 formula):
    match_score          REAL NOT NULL,
    grove_band           TEXT    NOT NULL          -- visible band only
);

-- Hidden rating; the API exposes band + trend arrow, never the number.
CREATE TABLE IF NOT EXISTS grove_rank (
    user_id    INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    rating     REAL    NOT NULL DEFAULT 1500.0,
    band       TEXT    NOT NULL DEFAULT 'Seedling',
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_almanac_disc_user ON almanac_discoveries(user_id);
CREATE INDEX IF NOT EXISTS idx_almanac_troph_user ON almanac_trophies(user_id);
CREATE INDEX IF NOT EXISTS idx_mastery_user      ON mastery_matches(user_id, ended_at);
```

**Seed data (60 rows, exact):** appended to the same file as idempotent inserts — 16 `relic_01..relic_16`, 10 `strain_01..strain_10`, 12 `cryptid_01..cryptid_12`, 6 `fever_01..fever_06`, 6 `hybrid_01..hybrid_06`, 10 `combo_01..combo_10`, `slot` = position within category (per `03` Appendix A order):

```sql
INSERT OR IGNORE INTO almanac_entries (entry_id, category, slot) VALUES
 ('relic_01','relic',1),('relic_02','relic',2),('relic_03','relic',3),
 ('relic_04','relic',4),('relic_05','relic',5),('relic_06','relic',6),
 ('relic_07','relic',7),('relic_08','relic',8),('relic_09','relic',9),
 ('relic_10','relic',10),('relic_11','relic',11),('relic_12','relic',12),
 ('relic_13','relic',13),('relic_14','relic',14),('relic_15','relic',15),
 ('relic_16','relic',16),
 ('strain_01','strain',1),('strain_02','strain',2),('strain_03','strain',3),
 ('strain_04','strain',4),('strain_05','strain',5),('strain_06','strain',6),
 ('strain_07','strain',7),('strain_08','strain',8),('strain_09','strain',9),
 ('strain_10','strain',10),
 ('cryptid_01','cryptid',1),('cryptid_02','cryptid',2),('cryptid_03','cryptid',3),
 ('cryptid_04','cryptid',4),('cryptid_05','cryptid',5),('cryptid_06','cryptid',6),
 ('cryptid_07','cryptid',7),('cryptid_08','cryptid',8),('cryptid_09','cryptid',9),
 ('cryptid_10','cryptid',10),('cryptid_11','cryptid',11),('cryptid_12','cryptid',12),
 ('fever_01','fever',1),('fever_02','fever',2),('fever_03','fever',3),
 ('fever_04','fever',4),('fever_05','fever',5),('fever_06','fever',6),
 ('hybrid_01','hybrid',1),('hybrid_02','hybrid',2),('hybrid_03','hybrid',3),
 ('hybrid_04','hybrid',4),('hybrid_05','hybrid',5),('hybrid_06','hybrid',6),
 ('combo_01','combo',1),('combo_02','combo',2),('combo_03','combo',3),
 ('combo_04','combo',4),('combo_05','combo',5),('combo_06','combo',6),
 ('combo_07','combo',7),('combo_08','combo',8),('combo_09','combo',9),
 ('combo_10','combo',10);
```

**16 trophy ids** (slugs from `03` §5.5, seeded nowhere — earned only): `trophy_ember_wing`, `trophy_bearded_by_leshy`, `trophy_crowned_in_white`, `trophy_drowned_ledger`, `trophy_deathless_debtor`, `trophy_house_guest`, `trophy_choirbreaker`, `trophy_grave_gardener`, `trophy_star_seeder`, `trophy_beetle_baron`, `trophy_first_quill`, `trophy_half_wise`, `trophy_leshy_confidant`, `trophy_combo_cartographer`, `trophy_naturalists_vow`, `trophy_fortunes_favorite`.

### 3.3 Server data flow & endpoints

| Surface | Behavior |
| :--- | :--- |
| **WS runtime** | The server already drives `sim.step()` per tick. It consumes the returned `StepEvents`, routes `GameEventDto`s into the per-player snapshot `events` vec (new variants only to `living_world` sockets; `AlmanacDiscovery` / `HybridOffer` strictly to the owning player), and accumulates a per-match `HashMap<UserId, BTreeSet<String>>` of discoveries + a `MasteryTelemetry` copy per human (from `Player.telemetry`). **Zero in-match Almanac network traffic beyond the already-carried events** (`03` §5.3). |
| **New input handling** | `ClientMsg::DropRelic` → `world.drop_relic(pid)`; `BreakBargain` → `world.begin_break_bargain(pid)`; `AcceptHybridEvo` → `world.answer_hybrid_offer(pid, accept)`; **`UseSecondaryPower { world_x, world_y }` → `world.perform_use_secondary_power(pid, x, y)`** (as-built addition, capability-gated with the other living-world verbs). All validated sim-side (idempotent, rate-safe); server only forwards. |
| **Match end (host loop)** | For each human: batch `INSERT OR IGNORE` into `almanac_discoveries` (with `match_key`); compute trophy grants as **pure SQL** over lifetime counts (e.g. `SELECT COUNT(*) FROM almanac_discoveries WHERE user_id=? AND entry_id LIKE 'cryptid_%'` ≥ 10 for Firebird-catch-style feats — feats sourced from `mastery_matches`/telemetry counters per `03` §5.5); insert the `mastery_matches` row; update `grove_rank` with the Elo band math (`02` §4.5.2 `match_score` formula; K=24; band from rating thresholds Seedling→Leshy's Avatar, top 0.5%). Disconnect forfeiture (`03` §5.1): combos & cryptid discoveries from the aborted match are dropped; fever-event discoveries persist — implemented by tagging accumulated entries with their category before insert. |
| **`GET /api/almanac`** | `{ entries: [{ entry_id, category, slot, discovered, discovered_at, teaser: bool }], trophies: [trophy_id...] }` — cosmetic flags only, no mechanics, no riddles server-side (riddle text is client data, `03` §5.4). |
| **`GET /api/profile`** | Gains additive fields: `grove_band: String`, `grove_trend: i8` (-1/0/+1, from the last two `mastery_matches`). **Never the raw rating.** |
| **Bots** | Never inserted into any 002 table; bot telemetry is only lobby-percentile context for the human summary. |

### 3.4 Zero-P2W enforcement checklist (auditable; each becomes a `cargo test -p green-tech-server` assertion)

1. **Schema separation:** no FK, JOIN, or shared column between `almanac_*`/`mastery_matches`/`grove_rank` and `profiles`/`ledger`/`cosmetics`. Test: introspect `sqlite_master` + `PRAGMA foreign_key_list` — assert zero cross-family references.
2. **Write-path separation:** the only code writing 002 tables is the match-end flush + `/api/almanac` (read). `shop.rs` / `stripe_webhook` / `sandbox-complete` / `equip` compile-time never import the almanac module (enforce with a `mod` visibility boundary: `pub(crate) mod almanac` used only by `state.rs`/`ws.rs` match-end path).
3. **No purchasable discovery:** no `sku` in the catalog references `almanac`/`trophy`/`relic_`/`strain_` ids. Test: parse `SKU` catalog, assert disjoint id sets.
4. **No cosmetic id in power wire:** `ClientMsg`/`ServerMsg` variants added in §1 contain no cosmetic ids; equipped cosmetics remain the existing `EquippedCosmeticsDto` path. Almanac cosmetic unlocks (trophy trails/skins) are client-render-only overlays gated on `/api/almanac` flags — the sim never sees them (`03` R7 one-way dataflow).
5. **Rating integrity:** `grove_rank.rating` is never returned by any handler (grep + test over the DTO serializer: assert the response JSON has no `rating` key).
6. **Idempotency:** re-running the match-end flush with the same `match_key` inserts nothing twice (`match_key` PRIMARY KEY; discoveries `INSERT OR IGNORE`).
7. **Standard-match requirement:** `match_key` must reference a standard 24-slot instance — private/solo lobbies don't write telemetry (`03` §5.1).

Integration tests to add in `crates/server` (Hard-Gate-3 style): (a) migration applies on a fresh and on a pre-existing 001 DB; (b) sim-driven discovery → match end → `/api/almanac` round-trip (seed a world, force a `StrainCrossBred` + `AlmanacDiscovery`, flush, read back); (c) trophy lifetime-count grant fires exactly once (replay same match_key); (d) profile exposes band but not rating; (e) the zero-P2W checklist asserts 1–5.

---

## 4. Client Modules (`client/js/`)

Zero build step, ES6 modules, `node --check` clean (Hard Gate 4). No new binary assets (C8).

### 4.1 New modules

| File | Contents | Source |
| :--- | :--- | :--- |
| **`client/js/combo.js`** | `ComboBadge` class: `#combo-badge` DOM lifecycle (`hidden` until rank ≥ B; slide-in 300 ms; rank-tinted flash on upgrade; 250 ms fade + `visibility:hidden` reserved box on expiry), the 2 px `combo_timer` drain bar driven from `SelfHudState.combo_window_secs` (snapshot-direct, no interpolation guessing), `StyleMeter` option (Full/Minimal/Off, `localStorage`), SSS gold-border breathe. **Renders nothing below B.** | `02` §4.1.4, `04` §4.1 |
| **`client/js/almanac.js`** | `AlmanacStore` (fetch `/api/almanac`, local cache, `discovered`/`teaser`/`veiled` tri-state), the Almanac modal tab on the menu (60 entries, `???` silhouettes, riddle text from a client-side `data` map — never mechanics, `03` §5.4), `#discovery-toast` queue (max 3, 3.0 s each, wall-clock timer, `pointer-events:none`), the replay-vignette stub (renders the discovery tick from local snapshot history). | `03` §5 |
| **`client/js/juice.js`** (~120 LoC) | `JuiceDirector`: single `freezeFrames` counter (2/3/4-frame hit-stop split; hard cap 4 per 300 ms), directional `punch` routing into `particles.shakeOffset()` (12 px clamp, additive), master-gain duck envelopes (floor 0.20, ≤ 200 ms), `Reduced Juice` toggle (`localStorage`: half hit-stop, 4 px shake clamp, no chromatic). Hit-stop freezes *visual time only* (interpolation clock + particle `dt`), snapshots keep buffering — the rubber-band gate stays intact. | `04` §4.5 |

### 4.2 Extended modules

> **As-built status:** `combo.js`, `almanac.js`, the renderer atlases (`_relicAtlas`/`_strainAtlas`/`_cryptidAtlas` + `CORE_STYLE`/specialist draws), the `hud.js` relic slot (G keybind) & wit map, the `audio.js` cue table, and the `main.js` living-world wiring are **implemented**.

- **`renderer.js`**: private lazy `_relicAtlas` / `_strainAtlas` / `_cryptidAtlas` offscreen canvases (16 + 50 + 12 cached stamps, 2× scale, drawn once); strain canopy overlay branch in the tree draw path; cryptid draw branch in the entity pass (silhouette `#0e2418` until first 900 px sighting; cached body stamp + closed-form animation — hut IK, boid swarm, weeping willow curves per `03` §6.4); Flow wind ribbon (10-sample ring buffer polyline, ≤ 30 `windRibbon`); ley-line arcs (3-segment jagged polylines, hop-count alpha, visible decay `lineWidth 2→1.4→0.9`); domino telegraph/fall/shockwave; 1-frame parry white flash + spark star; SSS 3-ring rune aura + minimap gold halo; hit-stop `dt` freeze plumbing + 112 px center-exemption clip + chromatic triple-draw helper. All in the `03` §6.7 performance contract: no `shadowBlur`, no per-frame gradient allocation outside the ≤ 3 visible relic-drop auras, pooled particles, < 3 ms/frame profiled on the headless rig.
- **`audio.js`**: the `_noiseBP(start, dur, gain, freq, q, freqEnd)` bandpass helper (exact code in `03` §6.6) + the cue table: `perfect_bloom` bell, `parry` clang, `surf` doppler, `chainlightning` crackle ladder (fork generations × 0.75 pitch / × 0.8 gain), `relic`/`relic_drop`, `mutation_hiss`, `strain_bloom`, `domino_creak`/`domino_impact`, `cryptid_cry`, `ghost_hum`, `hut_creak`, `hybrid_whisper`, `sss`/`sss_end` fanfare, plus `04` Part-4 cues (whetstone shiiing, ka-ching, furnace roar, klaxon→flash-cool, petal pad, three Sister-voice chimes). Every cue routed through `master` (0.35 + compressor) and `T.recordAudioCue` telemetry with the cue names allowlisted in the playtest harness. **As-built: spatialized playback** — the engine keeps a listener position (`listenerX`/`listenerY`, updated from the local Sprout) and routes every positioned cue through a per-cue gain/pan chain (`_spatialOut`: distance attenuation + stereo pan, `±0.85` clamp) before master; `GameEventDto::SoundCue` carries the optional `{x, y}` world position (`04` §4.7).
- **`hud.js`**: `CAUSE_VERB` wit map (composed *after* `escapeHtml` — the escape call stays between wire and DOM), `#relic-slot` lifecycle (empty = hidden; slide-in; cursed red-thread border; radial Break-Bargain conic sweep driven by server rooting state), rarity pip, `data-tip` tooltip reuse, combo rank-up local feed lines, discovery toast. **As-built (HUD inventory):** the hotbar gained SKILL and POWER slots — **7 slots × 56 px + 4 px gaps in the same reserved 416 px footprint** (`client/style.css` hotbar comment); the controls-guide line now reads "`R` Power · `G` Relic"; the bottom-center POWER slot shows the lineage Secondary Power with the `SECONDARY_TIPS` hover tooltip and a `secondary_cooldown_remaining` fill.
- **`main.js`**: `G` keybind (spec alias `Q`; tap = `drop_relic` client msg; hold 2.0 s = `break_bargain`), the `[R]`/POWER-slot secondary-power input (`useSecondaryPower` → `net.sendUseSecondaryPower(cursor world coords)`), `Space`/`E` answer routing for `HybridOffer` (offer pauses nothing — banner overlays), `features: ["living_world"]` in the Join message, unknown `type` tags in `events` are dropped silently (stale-client safety). **As-built juice:** camera-proximity falloff (`_proximity`) scales particle bursts, directional punches, screen shake, and boss-alert shake (full 1.0 within ~200 px, smoothstep to 0 at 1300–1800 px) and culls off-camera floating text/bursts. **`WALK_SPEED`/`SPRINT_SPEED` untouched; prediction stays Layer-1-only** — momentum comes from snapshot `vx/vy/momentum` for trails; `interpolation.js` never drags `localPos` backward (`postStopSlidebackPx ≤ 6.0` gate preserved).
- **`particles.js`**: the 8 new `PARTICLE_STYLES` (`relicGlint`, `emberRibbon`, `spore`, `windRibbon`, `barkShard`, `paleBirch`, `crackle`, `feather`) + directional `punch` in `shakeOffset()` — existing API unchanged.
- **`index.html` / `style.css`**: `#combo-badge`, `#relic-slot`, `#discovery-toast` appended after `#minimap-container` (hidden by default); ~60 lines of CSS reusing the existing HUD skin (`hsla(0,0%,0%,0.68)`, 1 px border, radius 10). **Zero geometry changes to the 9 protected elements.**
- **`scripts/playtest-harness.mjs`**: append `"#combo-badge"`, `"#relic-slot"`, `"#discovery-toast"` to the HUD audit `selectors` array (12 total; both 1280×720 and 1024×768 viewports). The guide-label truncation guard: one `scrollWidth ≤ max-width` assertion on `#controls-guide` with the `G` Relic label (compact fallback).

### 4.3 HUD zero-overlap layout (1280×720 — measured against the existing `style.css`)

Directly from `04` §4.4 (the only free quadrants):

| Element | Rect | Nearest protected neighbor (gap) | Overlap |
| :--- | :--- | :--- | :--- |
| `#combo-badge` | x 950..1090, y 666..710 | minimap x 1103 (13 px); hotbar x ≤ 810 (140 px) | **none** |
| `#relic-slot` | x 302..338, y 618..654 | health-bars x ≤ 290 (12 px); hotbar x ≥ 470 (132 px) | **none** |
| `#discovery-toast` | x 430..850, y 138..172 | climate-banner y ≤ ~132 (6 px, transient); kill-feed x ≤ 364 (66 px) | **none** |

All three are `pointer-events: none` except the `#relic-slot` icon (tooltip + click-to-drop). The harness audit (C9) proves the boxes stay clear after implementation; sub-B rendering must be a fully empty DOM box (`visibility:hidden` reserved, no reflow).

**As-built (supplemental):** the hotbar gained SKILL (`Space`) and POWER (`[R]`) slots — 7 × 56 px + 4 px gaps in the same reserved 416 px footprint (x 432..848 @1280×720, x 296..712 @1024×768) — so the 12-selector audit still reports zero overlaps at both viewports (`client/style.css` documents the geometry).

---

## 5. Phased Implementation Roadmap (M1–M4) & the Fun & Mastery Rubric

### 5.1 Milestones

Each milestone ends with its gate list green **and** `playtest_verify` passing (C10 — no commit otherwise). Workers are partitioned one-writer-per-directory per AGENTS.md §3.1: M1 = protocol+sim worker; M2 = sim worker (server consume-only); M3 = server worker; M4 = client worker (+ harness edit last).

#### **M1 — Kinetic Law & Protocol Foundation** (the physics layer)
- `crates/protocol`: §1.1 ID enums, `ComboRank`, `MomentumState`, `EntityKind::Cryptid`, snapshot fields, `Join.features` + input variants, 6 protocol tests.
- `crates/sim`: `momentum.rs` (law, impulse table, surf, thorn-skip, grove-glide, recoil-glide, trap bins), `config.rs` `MOMENTUM_*`/`TRAP_*`/`COMBAT` windows blocks, `entities.rs` momentum field (+ legacy `Knockback` delegation; see the §2.2 as-built divergence note — the mirror was retained, not removed), `state_hash` extension, tests 2–7.
- **Gate:** `cargo test -p green-tech-protocol && cargo test -p green-tech-sim` (existing suite + tests 1–7 minus chain ledger internals), `cargo check --workspace` zero warnings, `playtest_verify` ok (client unchanged → all existing invariants trivially hold; rubber-band gate re-verified with hit-stop absent).

#### **M2 — Chains, Style Layer & the Living World** (sim-complete)
- `chains.rs` (ledger, GDL-1, verbs/ranks/Flow, hybrid triggers, bounty heat, underdog, death drops, snowball valves), `relics.rs`, `cryptids.rs`, `strains.rs`, boss phase machines (as-built: extracted into `boss_theatre.rs` + the fever objective state in `living_world.rs`), micro-climate read API, `HUMAN_START_*` change, `climate.rs` micro-objective consumers (Ley-Nodes/Smog Towers via `relieve_carbon` only).
- **Gate:** all 18 sim tests green; `headless_bot_arena_3000_ticks` < 2 s with everything active; golden determinism with full new state; `cargo test --workspace`; `playtest_verify` (server still emits only legacy events to the un-flagged client — the game plays identically; that *is* the backwards-compat proof).

#### **M3 — Persistence, Telemetry & Almanac Backend**
- `crates/server`: `002_almanac.sql` (+ runner), match-end flush, trophy SQL, `grove_rank` Elo, `GET /api/almanac`, profile additive fields, `living_world` event gating in `ws.rs`, new input forwarding.
- **Gate:** `cargo test -p green-tech-server` (new integration tests a–e + the §3.4 zero-P2W asserts + the full existing Phase-3 suite); idempotent migration on fresh + legacy DBs; `playtest_verify`.

#### **M4 — Presentation, Juice & Discovery UX**
- `client/js`: `combo.js`, `almanac.js`, `juice.js`, renderer atlases + draw branches, audio cue table, hud relic slot + wit map, `Q`/offer input, `features` flag; harness selector list + guide-truncation guard.
- **Gate:** `node --check` on all modules; `playtest_verify` with the 12-element HUD audit asserting zero overlaps at both viewports, sub-B badge empty, frame pacing inside budget; screenshots (spawn/action/modal) visually inspected; final `cargo test --workspace --release` 100 % green, zero warnings.

Milestone Council note (AGENTS.md §2 Tier-3 policy): the three mandated audits are already budgeted for the base build; this extension consumes at most the **final release-gate audit** slot — the "Fun & Mastery" rubric below is designed to be machine-checkable precisely so the council reviews *evidence*, not vibes.

> **As-built status: M1–M4 passed their gates as landed code** (18-test sim suite, protocol round-trips, `002_almanac.sql` + flush, the 12-selector HUD audit at both viewports). A supplemental milestone shipped after M4:

#### **M5 (supplemental) — Secondary Powers, Power Cores, Guild Specialists, Spatial Audio** (as-built)
- `crates/protocol`: `PowerCoreKind`, `EntityKind::{PyroSawyer, ShieldHarvester, PowerCore(_)}`, `ProjectileKind::{ThornLance, ArcBolt, GaleChakram, ScorchBolt, BossSawblade}`, `ClientMsg::UseSecondaryPower`, `SelfHudState` secondary/overdrive fields, `SoundCue { x, y }` spatialization, `EntitySnapshotDto` shield/luck/status flags.
- `crates/sim`: `perform_use_secondary_power` (lineage verbs), Power Core spawn/collect/TTL loop, Pyro-Sawyer/Shield-Harvester bodies (`saw_barrage_cd`, `slam_windup`, 180 shield), `config.rs` supplemental blocks (`02` §2.5/§4.6, `04` §2.4).
- `client/`: SKILL + POWER hotbar slots (7 × 56 px, same 416 px footprint), `SECONDARY_POWERS`/`SECONDARY_TIPS` HUD, `CORE_STYLE` orbs + `_overdriveAura`, spatialized `audio.js`, proximity-scaled juice + off-camera culling in `main.js`.
- **Gate:** `test_power_core_and_secondary_power_variants` (protocol), the specialist sim tests, `playtest_verify` ok at both viewports with the 12-selector audit, harness cue allowlist extended (`power_core` etc.).

### 5.2 The "Fun & Mastery" Playtest Rubric (measurable pass criteria)

Every row is binary and automatable (sim test, harness assertion, or telemetry threshold). **A milestone is not done until every applicable row passes.**

#### A. The 3-second promise (surface layer never regresses)

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| A1 | Intro card unchanged (one card, ≤ 3 steps, first-keystroke dismiss) | `intro.js` diff = none; harness step-timing | card dismisses on WASD, no swallowed key |
| A2 | Spawn → first chop ≤ 10 s for a new player | headless playtest timeline | ≤ 10 s |
| A3 | New-player HUD identical (sub-B invisibility) | scripted 5-min "casual" run (no deliberate chains) in the harness | `#combo-badge` computed `visibility: hidden` for the entire run; zero relic/toast DOM |
| A4 | Zero HUD overlaps | harness 12-element audit, 1280×720 **and** 1024×768 | `hudOverlaps: []` |
| A5 | Controls guide reflects the shipped keybinds without truncation | `hud.js` `CONTROLS_LINE` + harness `scrollWidth ≤ max-width` assertion | guide reads `… Space Skill · R Power · G Relic · B Store` with no clipping |

#### B. The physics lawyer (Pillar 1)

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| B1 | Momentum law bounded | sim tests 2 (`momentum_law`) | channel ≤ 480, composed ≤ 640.1, slope ≤ 0.25+ε |
| B2 | Legacy feel preserved | drift assertion in test 2 | single impulse within ±10 % of 19.2 u |
| B3 | Speed floor/cap honest | test 5 (`trap_bins`) + arena | < 260 passes traps; > 480 shatters; mastered walker ≤ 3.6× a walker, never 8× |
| B4 | Rubber-band invariant | `postStopSlidebackPx` (existing gate) with hit-stop active (M4) | ≤ 6.0 px |
| B5 | `[R]` power cooldowns honored | sim/protocol assertions + harness POWER-slot fill | 7 s cooldown, 20⚡ cost; no double-fire under key auto-repeat |

#### C. The recursive engine (Pillar 2 — chains are legal and bounded)

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| C1 | Chain ceiling | test 1 (`chain_budget`) | ≤ 2.0625×; ≤ 0.85 max HP per target; depth > 4 damage-free |
| C2 | Every chain loud | code audit: all 8 chains emit a listed Visible Tell (event + render + audio cue) | 8/8 mapped in the §1.5 event set |
| C3 | Every chain countered | tests 5/6 + dedicated counter assertions (snare vs Flow; cool-zone vs Pyro; middle-panel vs ley-line) | each chain's counter clause asserted |
| C4 | No infinite engines | test 1 + cycle-prevention cases (`02` §3.1.3 table) | all 3 killer loops bounded |

#### D. Mastery is real and rankable (Pillar 5 / competitive layer)

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| D1 | TTK floors | test 10 (`ttk_floor`) | duel ≥ 3.0 s; combo-kill ≥ 1.5 s; no one-punch |
| D2 | Opener spread | scripted opener A/B/C timings vs the XP curve | Level-5 rush feasible ≈ 2:15 with perfect play; turtle/M2 economy ≥ 35 wood/min at minute 2 |
| D3 | Rank math | test 6 (protocol) + arena | multipliers exactly 1.0/1.15/1.30/1.60/2.20/3.00; XP/credits only (never wood/biomass/feats) |
| D4 | Death costs tempo, not strategy | test 11 death-drop math + respawn path | 30/30/30 % + relic always; pips/level/hybrid kept |
| D5 | Anti-snowball | test 9 (`snowball_valves`) | all six valve assertions incl. spawn 40/20 |

#### E. The living world (Pillars 3–4)

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| E1 | Cryptids un-campable | test 12 | ≤ 3 concurrent, never-on-player, cooldown floor, once-per-player |
| E2 | Cryptid economy bounded | arena budget test | per-player per-match take ≤ ~80 ⚡-equivalent |
| E3 | Determinism everywhere | tests 13/14 + golden hash | identical seeds ⇒ identical hashes, incl. all new state |
| E4 | Almanac server-side & bot-blind | test 15 + server test (b) | client can't fabricate; bots don't discover |
| E5 | Riddle contract | `almanac.js` data audit | zero numbers/key-names/thresholds/verbs in any tease line |
| E6 | Discovery pacing | telemetry target band after M3 soak | 1 new discovery per ~1.5 matches average (60–120 matches to complete); flag for tuning if outside 1–3 matches |
| E7 | Power Core drops bounded & TTL-despawned | sim assertions on the specialist death-drop loop | 25 s TTL despawn; walk-over collect at 42 u radius; neutral kind semantics (non-faction, non-boss) |

#### F. Presentation & performance

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| F1 | 60 FPS budget | headless rig profiling loop | new-render worst case < 3 ms/frame; ≤ 60 live new-style particles; no `shadowBlur` |
| F2 | Zero new binary assets | `git status` on `client/assets/` | unchanged set |
| F3 | Audio cue coverage | harness telemetry allowlist | every §4.2 cue fires ≥ once in a scripted tour; master never clips (compressor on) |
| F4 | Hit-stop discipline | JuiceDirector unit assertions | 2/3/4 split; cap 4/300 ms; reduced-juice halves |
| F5 | Arena perf | test 18 | < 2 s wall-clock, original assertions intact |
| F6 | Spatial audio cues pan/attenuate correctly | `audio.js` listener/gain-pan chain + harness cue allowlist | positioned cues attenuate with distance and pan ±0.85 around the listener; unpositioned cues fall back to master |

#### G. Integration & release

| # | Criterion | Measurement | Pass |
| :--- | :--- | :--- | :--- |
| G1 | Full workspace | `cargo test --workspace --release` | 100 % green, zero warnings |
| G2 | Client syntax | `node --check` all `client/js/*.js` | clean |
| G3 | Live gate | `playtest_verify` | `ok: true, issues: [], hudOverlaps: []` + screenshots inspected |
| G4 | Spec tamper | gate guard | `DESIGN.md`/`SPEC.md`/`LORE.md` untouched |
| G5 | Zero-P2W audit | §3.4 checklist tests 1–5 | all green |
| G6 | Backwards-compat proof | M2 `playtest_verify` with un-flagged client + protocol test 3 | old client path byte-stable, new fields ignored |

### 5.3 Residual risks & explicit open items carried forward

1. **Storm-Warden's 7-parry streak rarity** (`03` App. B.1) — decided at M2 playtest: keep strict; the 5-with-zero-whiffs fallback is one constant.
2. **Bot hunt-weight +0.3 on hybrids** vs `lumberjacks_killed > 10` — tune inside test 18's budget; if the arena dips, cap the weight at 0.2.
3. **Telemetry discovery pacing (E6)** — post-M3 soak number; per-category tease-rate caps may need one tuning pass (data-only change). *Open item:* the missing `AlmanacDiscovery` emission sites (cryptid/hybrid/fever/combo) and lifetime-counter wiring are specced as fixes in `06-LESHY-QUESTS-AND-EXPANSION.md` §6.
4. **Meteorite Sprout smoke rider** (`03` App. B.5) — defer to a data flag; sequester-ledger test asserts the cap regardless.
5. ~~**Boss contribution-share payout**~~ — **resolved (shipped):** the contribution-share payout landed with the boss-theatre code (`crates/sim/src/boss_theatre.rs`); the last-hit fallback is no longer needed.
6. **Sirin black-ink variants** extending to other cryptids — out of scope for M1–M4; Almanac schema already supports it.
7. ~~**Harness selector list**~~ — **resolved (shipped):** the harness audits all 12 HUD selectors at both viewports (C9).
8. **Legacy `Knockback` + `MomentumChannel` coexistence** (§2.2 as-built divergence) — documented, not fixed; consolidating the two knockback writers is a code decision for the parent (removal touches `combat.rs::apply_knockback` and the drift assertions).

---

## Appendix — Traceability matrix (doc claim → integration artifact)

| Design claim | Lands as | Test |
| :--- | :--- | :--- |
| Momentum law (`02` §1.2) | `momentum.rs` + `MOMENTUM_*` | 2, 3, 4 |
| Trap bins / snares (`02` §1.7–1.8) | `momentum.rs` + `TRAP_*` | 5 |
| GDL-1 chain law (`02` §3.1) | `chains.rs` ledger + `CHAIN_*` | 1, C4 |
| Style ranks / Flow (`02` §4.1, §1.9) | `chains.rs` + `ComboRank` + `combo.js` | D3, A3 |
| Death drops / bounties / underdog (`02` §4.3, §5.5) | `chains.rs` + step stage 16 | D4, D5 |
| 16 relics (`03` §1) | `relics.rs` + `RelicId` + atlas | 11 |
| 10 strains (`03` §2) | `strains.rs` + `TreeStrain` + overlays | 13 |
| 12 cryptids (`03` §3) | `cryptids.rs` + `CryptidKind` | 12, E1 |
| 6 hybrids (`03` §4) | `chains.rs` triggers + `HybridKind` + silhouettes | 14 |
| 60-entry Almanac + 16 trophies (`03` §5) | `002_almanac.sql` + `almanac.js` | E4, E5, G5 |
| Procedural assets (`03` §6) | `renderer.js`/`particles.js`/`audio.js` | F1, F2, F3 |
| Boss theatre (`04` §2) | `boss_theatre.rs` + `living_world.rs` (as-built split) + `BOSS_THEATRE_*` | 16 |
| Interactive events (`04` §2.3) | `climate.rs` consumers + events | 17 |
| Barks / wit / feed (`04` §3) | `BossBark` event + `hud.js CAUSE_VERB` | harness cue/feed checks |
| HUD & juice (`04` §4) | `combo.js`/`juice.js`/`hud.js` + geometry table | A4, F4 |
| Secondary Powers (`02` §2.5 supplemental) | `step.rs::perform_use_secondary_power` + `SECONDARY_POWER_*` + POWER slot | B5, protocol `test_power_core_and_secondary_power_variants` |
| Power Cores (`02` §4.6 supplemental) | `EntityBody::PowerCore` + drop/collect/TTL loop + `CORE_STYLE` | E7 |
| Guild Specialists (`04` §2.4 supplemental) | `EntityKind::{PyroSawyer, ShieldHarvester}` + `config.rs` stat rows + `LJ` renders | protocol faction asserts |
| Spatial audio (`04` §4.7 supplemental) | `SoundCue { x, y }` + `audio.js` listener/pan chain | F6 |
| Boss theatre / fever objectives (`04` §2.3) | `boss_theatre.rs` + `living_world.rs` (as-built module split) | 16, 17 |
| MMR-lite (`02` §4.5) | `mastery_matches` + `grove_rank` | server test (d), G5 |
