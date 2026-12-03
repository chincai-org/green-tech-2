# Green Tech 2: Eco-Wars (.io)

**Green Tech 2: Eco-Wars (.io)** — *Lukomorye's Last Grove* — is an authoritative, high-concurrency multiplayer PvPvE territory/base-builder and class-evolution `.io` game built in Rust (`axum`, `tokio`, `rusqlite`) with a zero-build HTML5 Canvas + WebAudio frontend. Players are Sprouts — Leshy's leaf-children — regrowing the sacred grove of Lukomorye against the Iron-Tooth Guild in a deterministic 30 TPS simulation, with an open world of secret quests hidden underneath: 16 cursed relics, 10 mutated tree strains, 12 roaming cryptids, 6 secret hybrid evolutions, and a persistent 60-entry Almanac of discoveries earned only through play.

---

## Quick Start (Zero-Config Local Run)

No external database or frontend bundler is required. SQLite runs embedded in WAL mode (`./green-tech.db`), and Google Sign-In + Stripe Checkout automatically enable their interactive Dev/Sandbox modes when `.env` credentials are unset:

```bash
cargo run --release -p green-tech-server
```

Then open **http://localhost:3000** in your browser.

---

## Controls & Gameplay

| Input | Action |
| :--- | :--- |
| **`WASD` / Arrow Keys** | Move Sprout |
| **`Shift`** | Sprint (`320 u/s`, consumes Energy / Biomass) |
| **`E` or Left-Click (no slot)** | Chop Tree / Harvest Overgrowth / Melee Attack / Fire Seed Dart |
| **`1` (`T`)** | Slot 1: Plant Sapling (`2 🪵`) or upgrade Mature Tree into Ancient World Tree / Golden Eco-Shrine |
| **`2` (`P`)** | Slot 2: Build Police Station (`50 🪵`, spawns patrolling Police Officers) |
| **`3`** | Slot 3: Build Solar Capacitor (`25 🪵 + 10 🌿`, generates Energy & Carbon Credits) |
| **`4` (`R`)** | Slot 4: Build Vine / Poison Thorn Wall (`12 🪵 + 4 🌿`, reflects contact thorn damage) |
| **`5`** | Slot 5: Build Eco-Turret / Seed Mortar (`70 🪵 + 30 🌿`) |
| **`Space`** | Activate Class Ability (`Dash`, `Overgrowth`, `EMP Vine-Net`, `Razor Dash`, `Titan Stomp`) and answer Hybrid offers (`Space`/`E`) |
| **`R`** (or Right-Click) | Secondary Power (Thorn Lance / Arc Bolt / Gale Chakram per class lineage, `20⚡ · 7s CD`) |
| **`G`** | Relic drop (tap) / Break the Bargain (hold 2s on cursed relics) |
| **`C`** | Trigger Emote Bubble |
| **`B` / `Esc` / Top-Right Menu** | Open Account (Google Sign-In), In-Game Store, Cosmetics Locker & Season 1 Battle Pass |

---

## Workspace Architecture

- **`crates/protocol`** (`green-tech-protocol`): Shared wire protocol (`ClientMsg`, `ServerMsg`), HUD/Entity/Climate DTOs, XP curve, 11-SKU store catalog, and 10-tier Season 1 Battle Pass definitions, plus the living-world layer: `RelicId`/`CharmId`/`TreeStrain`/`CryptidKind`/`HybridKind` enums, `ComboRank` + `MomentumState`, `PowerCoreKind` drops, Secondary Power (`UseSecondaryPower`) messaging, Almanac/Trophy DTOs, and boss-theatre telegraph/bark events.
- **`crates/sim`** (`green-tech-sim`): 100% deterministic 30 TPS simulation engine on a `200×200` tile world (`64px` tiles), spatial occupancy grid, binary min-heap Chebyshev A* pathfinding (with diagonal corner-clipping fix), 6 climate events, 3×3 Tech Tree (`GROVE`, `LAW`, `TECH`), class evolutions (Levels 5/10/15), 24-player utility AI Sprout bots, and escalating Lumberjack Wave Director, plus the living-world modules (`momentum.rs`, `chains.rs`, `relics.rs`, `cryptids.rs`, `strains.rs`, `boss_theatre.rs`, `living_world.rs`), lineage Secondary Powers, the Pyro-Sawyer & Shield-Harvester boss-faction units, and Power Core drops.
- **`crates/server`** (`green-tech-server`): Authoritative 30 TPS `axum` WebSocket server, SQLite WAL persistence, Google OAuth2/OIDC + One-Click Dev Mock Sign-In, Guest-to-Google account linking, and idempotent Stripe / Sandbox Checkout transaction ledger.
- **`client/`**: Modular ES6 HTML5 Canvas client (`60 FPS` snapshot interpolation + local prediction, pooled particle engine, hybrid `footstep.mp3` + procedural WebAudio synth with spatialized cue playback, Green Tech 2 bars/hotbar (5 build slots + SKILL + POWER slots)/side-box HUD, combo badge, relic slot, discovery toasts, and the live Almanac tab, minimap, leaderboard, and Store/Locker modals).

---

## Running Automated Verification Suites

```bash
# Run the full unit, determinism, 3,000-tick 24-bot arena, auth, ledger, and WebSocket test suites
cargo test --workspace --release

# Check JavaScript syntax across all ES6 client modules
for f in client/js/*.js; do node --check "$f"; done
```

## Headless Playtest Verification

The automated playtest harness builds the latest `green-tech-server`, spawns an isolated ephemeral server on a free TCP port with a fresh temporary SQLite DB, and drives headless Chromium through a live gameplay session before tearing everything down:

```bash
node scripts/playtest-harness.mjs --mode=standard|deep [--skip-build]
```

- **`--mode=standard`** (default): spawn & pacing, movement/frame-pacing (walk/sprint rubber-band telemetry), building & resource stages, and dual-viewport HUD audits.
- **`--mode=deep`**: additionally exercises live Lumberjack combat, turret/police AI, the sandbox economy/checkout flow, bounty, and captures a combat filmstrip.
- **`--skip-build`**: reuse the previously compiled server binary.

The `playtest_verify` tool (powered by `.pi/extensions/playtest-gate.ts` and `scripts/playtest-harness.mjs`) wraps the same harness with a structured **Game Experience Scorecard**: a `0–100` weighted score (frame pacing `25`, netcode `25`, visual juice `25`, audio `12.5`, AI ecosystem `12.5`; grades: `≥85` excellent, `≥65` good, `≥40` rough, below `40` broken) computed from `window.__GT2.telemetry` — the client-side experience metrics collected by `client/js/telemetry.js`. Runs fail with tagged issues (`[HUD_OVERLAP]`, `[NETCODE_BUG]`, `[FEEL_FAIL]`, `[SIM_BUG]`, `[BALANCE_BUG]`, `[AI_DEAD]`, `[EXPERIENCE_GAP]`, …) instead of a raw pass/fail.

**HUD layout is verified at two viewports (`1280×720` and `1024×768`)**: the harness audits bounding-box collisions and clipping of the 12 HUD selectors `.bars`, `#controls-guide`, `.health-bars`, `#inventory-container`, `#side-box-container`, `#leaderboard-panel`, `#minimap-container`, `#menu-button`, `#account-badge`, `#combo-badge`, `#relic-slot`, and `#discovery-toast` at both resolutions.
