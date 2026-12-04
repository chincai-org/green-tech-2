# 09-LOOP-WORKFLOW — 20-Loop Implementation Plan for `09-ALMANAC-SECRETS-TRIGGER-AND-QUEST.md`

**Purpose:** Break the massive `09` Elden-Ring-style open-world specification (320×320 world, 7 regions, 8 towns, 5 landmarks, 6 threads, 60 distinct Almanac quests) into **20 incremental, deterministic, verifiable loops**. Every loop ends with `cargo test --workspace --release`, `node --check client/js/*.js`, and `playtest_verify` / `director_audit` before committing.

---

## Phase A — World & Infrastructure (Loops 1–4)

### Loop 1: 320×320 World, 7-Region Biome Map & Core Sim Primitives
- **Scope:** `crates/protocol`, `crates/sim`, `client/js/interpolation.js`, `client/js/minimap.js`
- **Deliverables:**
  - Expand `GRID_WIDTH` / `GRID_HEIGHT` from `200` to `320` (`WORLD_SIZE = 20480.0`), embed the legacy 200×200 Heartland at `(+56, +56)` (shifting Q-1..Q-5 shrines, spawns, and minimap coordinate scaling cleanly).
  - Extend `BiomeKind` with `ThunderRidge`, `SunkenSaltFlats`, `RailScar` (`biome_at_v2`).
  - Add `WorldMemory`, `QuestEcho` (6 resonance threads), `TimeOfDay` (20-min day cycle), `MoonPhase` (8 phases), and `RiteRecord` to `crates/sim` (`state_hash()`-hashed, bot-inert).
  - Update `client/js/interpolation.js` (`PREDICT_MAX`) and `client/js/minimap.js` (320→200px projection).
- **Gate:** `cargo test --workspace --release`, `headless_bot_arena_3000_ticks < 2.0s`, `playtest_verify(mode: "standard")` 0 overlaps.

### Loop 2: The Eight Towns, Five Landmarks & `TownMood`
- **Scope:** `crates/protocol`, `crates/sim`
- **Deliverables:**
  - Seed-deterministic placement of all 8 towns (*Koren' Root-Market*, *Mokraya Zvonnitsa*, *Rzhavaya Vetka*, *Gromovoy Outpost*, *Banya Beloy Berezy*, *Kuryach'ya Khromushka*, *Solyanoy Dvor*, *Ugol'noye Prilogie*) and 5 landmarks (*Lantern Cape*, *Quiet Commons*, *Oak-Chain Stump*, *Duck's Second Pond*, *Mile-Zero*).
  - `TownMood` (`Bloom | Weary | Bracing | Grieving | Silent`) evaluated at 1 Hz per town.
  - Procedural town/landmark ground decals & silhouettes in `client/js/renderer.js` (`C8` zero binary assets).
- **Gate:** `cargo test -p green-tech-sim`, `playtest_verify(mode: "standard")`.

### Loop 3: Ambient Town NPCs, Offering Bowls & Whispering Signposts
- **Scope:** `crates/protocol`, `crates/sim`, `crates/server`, `client/`
- **Deliverables:**
  - `EntityKind::AmbientNpc` (`blocks_tiles = false`, non-targetable) for the 18 named town NPCs + `NpcDialogueState` murmur-pool selector driven by `WorldMemory`, `QuestEcho`, and `TownMood`.
  - `OfferingBowl` & `WhisperingSignpost` interactive props (`[F]`/`[E]` *Listen / Touch / Offer*) with progressive riddle restoration as `QuestEcho` rises.
  - Client procedural NPC rendering + folkloric dialogue card reuse.
- **Gate:** `cargo test --workspace --release`, `director_audit`, `playtest_verify`.

### Loop 4: The Six Interlocking Threads & Capstone Signposts
- **Scope:** `crates/sim`, `client/js/renderer.js`, `client/js/audio.js`, `client/js/minimap.js`
- **Deliverables:**
  - Wire `QuestEcho.resonance[0..6]` triggers, 90 s anti-farm cooldowns, and 2-min decay.
  - Implement all 6 high-resonance world effects (Fire/Debt NPC depth, Thunder/Salt correspondence, +1 visual parry-clarity frame, warm NPC murmurs, Marsh war-banner audio mute, Rail-Scar rust minimap tint & tier-2 offering bowls) + 6 Capstone Signposts.
- **Gate:** `cargo test --workspace --release`, `director_audit`.

---

## Phase B — The Sixteen Relic Quests (Loops 5–8)

### Loop 5: Relics 01–04 (`HollowNeedle`, `FirebirdFeather`, `LeshyCompass`, `EchoingAcorn`)
- **Deliverables:** Eggshell shards & fragile `GoldenEgg` slow-crossing (`relic_01`); burn-scar ember walk & Zhar-Ptitsa molt (`relic_02`); 9×9 Clearcut Scar 3×3 sapling ring & lie-trust (`relic_03`); 600-tick death-echo ring buffer & true/false ghost split (`relic_04`).
- **Gate:** Unit tests per quest in `crates/sim` + `director_audit`.

### Loop 6: Relics 05–08 (`WitchToll`, `HourglassBark`, `BottledAcidCloud`, `ChainsawTooth`)
- **Deliverables:** Rain-toll hut stump & Far Bank ferry (`relic_05`); reverse-aging `Yava-Tree` seed-moment catch (`relic_06`); Drowned Bottle unshielded rain fill & Kiln rain-shadow (`relic_07`); defector Chainsaw Brute stealth trade & knock-surf rescue (`relic_08`).
- **Gate:** Unit tests per quest + `director_audit`.

### Loop 7: Relics 09–12 (`SingingBirchBark`, `UpsideDownAcorn`, `LightningJar`, `VodyanoyMirror`)
- **Deliverables:** 60-tick Volt-Birch metronome choir & solo `relic_04` duet (`relic_09`); Fever-rotated trunk shadows & Beetle herding (`relic_10`); Smog-window 7-core StormStone delivery + knock-surf core #6 (`relic_11`); Whirlpool lagging-reflection item return (`relic_12`).
- **Gate:** Unit tests per quest + `director_audit`.

### Loop 8: Relics 13–16 (`YagaStupa`, `HearthDebt`, `SilkRibbon`, `MidnightFern`)
- **Deliverables:** Far Bank ascending 5-rung alchemy mortar (`relic_13`); Domovoi Bulldozer-raid abandonment trial (`relic_14`); Rusalka passive-gift & willow ribbon (`relic_15`); dual-weather transition tick & wilting Midnight Fern (`relic_16`).
- **Gate:** Full 16-relic unit test suite + `director_audit` + `playtest_verify`.

---

## Phase C — The Ten Mutated Strain Rites (Loops 9–11)

### Loop 9: Strain Rites 01–04 (`IronbarkOak`, `GaiaCherry`, `GoldenGinkgo`, `BrambleThorn`)
- **Deliverables:** `RiteRecord` state machine; Tolling Trunk (`strain_01` + *Bell-Heart*), Still Heart (`strain_02` + *Hanging Petals*), Open Hands (`strain_03` + *Tithed Bark*), Held Gardener (`strain_04` + *Grafted Kin*).
- **Gate:** Strain Rite unit tests + `director_audit`.

### Loop 10: Strain Rites 05–07 (`VoltBirch`, `SporeCapAsh`, `FrostPine`)
- **Deliverables:** Birch Choir equilateral triangle (`strain_05` + *Choir-Node*), Counting Dark pacifism timer (`strain_06` + *Counted Spores*), Courteous Winter mercy-thaw (`strain_07` + *Thaw-Grace*).
- **Gate:** Strain Rite unit tests + `director_audit`.

### Loop 11: Strain Rites 08–10 (`BloodAlder`, `CharcoalBonsai`, `WeepingWillow`)
- **Deliverables:** Ledger's Closure domino+death-site (`strain_08` + *Closed Entry*), 1-HP micro-vigil (`strain_09` + *Patient Smoke*), Two Waters unspilled Font-Wet (`strain_10` + *Mourning Wet*).
- **Gate:** Strain Rite unit tests + `director_audit` + `playtest_verify`.

---

## Phase D — The Six Hybrid Pilgrimages (Loops 12–13)

### Loop 12: Hybrid Pilgrimages 01–03 (`VodyanoyConductor`, `IronSapling`, `ZharPtitsaHerald`)
- **Deliverables:** Wet Relay uphill Salt-Wet carry (`hybrid_01`), Spare Hand Shield-Harvester truce (`hybrid_02`), Patient Ember 3× no-sprint Firebird catch + SSS (`hybrid_03`), plus persistent **Pilgrim's Marks 1–3**.
- **Gate:** Pilgrimage unit tests + `director_audit`.

### Loop 13: Hybrid Pilgrimages 04–06 (`YagaApprentice`, `PerunStormWarden`, `BlightRoot`) & Secret Closing Page
- **Deliverables:** Three Chores (`hybrid_04`), Held Ground 7 rain parries (`hybrid_05`), Fed Shadow 5-hop poison (`hybrid_06`), **Pilgrim's Marks 4–6**, and the **6/6 Almanac Secret Closing Page**.
- **Gate:** Pilgrimage unit tests + `director_audit` + `playtest_verify`.

---

## Phase E — The Twelve Cryptid Encounter Quests (Loops 14–16)

### Loop 14: Cryptid Quests 01–04 (`ZharPtitsa`, `BabaYagaHut`, `Rusalka`, `KoscheiDuck`)
- **Deliverables:** 4-stage encounters + Solved/Angered dynamic world reactions for `cryptid_01..04`.
- **Gate:** Cryptid quest unit tests + `director_audit`.

### Loop 15: Cryptid Quests 05–08 (`Domovoi`, `AlbinoStag`, `BeetleSwarm`, `MeteorCrater`)
- **Deliverables:** 4-stage encounters + Solved/Angered dynamic world reactions for `cryptid_05..08`.
- **Gate:** Cryptid quest unit tests + `director_audit`.

### Loop 16: Cryptid Quests 09–12 (`GhostSapling`, `LeshyShadow`, `Sirin`, `Vodyanoy`)
- **Deliverables:** 4-stage encounters + Solved/Angered dynamic world reactions for `cryptid_09..12`.
- **Gate:** Cryptid quest unit tests + `director_audit` + `playtest_verify`.

---

## Phase F — Fever Secrets, Combo Masteries & Final Integration (Loops 17–20)

### Loop 17: The Six Fever World-State Secret Quests (`fever_01`–`fever_06`)
- **Deliverables:** Cathedral Beneath the Market (`fever_01`), Ledger of the Good Part (`fever_02`), Smokestack Confession (`fever_03`), Rust-Dissolve Surveyor Plates (`fever_04`), Evacuated Armory 4-bell order (`fever_05`), Truce or Reckoning (`fever_06`), with ≤ +12% Q6-legal blessings.
- **Gate:** Unit tests + `director_audit(scenario: "climate")`.

### Loop 18: Combo Mastery Quests 01–05 (`combo_01`–`combo_05`)
- **Deliverables:** Lantern Cape lighthouse (`combo_01`), Bloom-Bearer petal road (`combo_02`), Whirlpool Cryo shatter (`combo_03`), Salt-Flats Chasm log-bridge (`combo_04`), Pied Piper doorbell delivery (`combo_05`).
- **Gate:** Unit tests + `director_audit(scenario: "combo")`.

### Loop 19: Combo Mastery Quests 06–10 (`combo_06`–`combo_10`)
- **Deliverables:** 4-quarter Rain-Maker's Sigil (`combo_06`), 24-tile town-connecting Bramble Corridor (`combo_07`), Dual Golden Goose calm delivery (`combo_08`), 7-region Cherry Blossom (`combo_09`), Quiet Commons Bell-Still (`combo_10`).
- **Gate:** Unit tests + `director_audit(scenario: "combo")`.

### Loop 20: Director Audit Expansion, Client Polish & Full 60-Entry Regression Gate
- **Deliverables:**
  - Expand `scripts/director-audit.mjs` & `crates/sim/src/director.rs` to cover 320×320 towns, NPCs, Threads, and representative quests from every loop.
  - Full `cargo test --workspace --release`, `node --check client/js/*.js`, `director_audit(scenario: "all")`, and `playtest_verify(mode: "deep")` + `playtest_verify(mode: "standard")` with zero issues and zero HUD overlaps.
- **Gate:** Final Milestone Sign-Off & commit.
