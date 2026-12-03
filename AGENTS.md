# AGENTS.md — Autonomous Orchestration & Engineering Constitution for `green-tech-2`

Welcome, Orchestrator and Subagents. This repository (`green-tech-2`) is configured for **100% autonomous, end-to-end game production** of **Green Tech 2: Eco-Wars (.io)**—a full-featured, high-concurrency Rust multiplayer PvPvE territory/base-builder and class-evolution `.io`.

Read this file before taking any action. Every rule here is a hard invariant.

---

## 1. Source of Truth Documents

Before delegating or writing code, understand the 6 foundational source-of-truth layers:

1. **`AGENTS.md` (this file):** Model routing, subagent orchestration rules, worktree isolation, 6-Phase execution pipeline, and mandatory verification gates.
2. **`SPEC.md`:** Technical specification—Cargo workspace architecture (`crates/protocol`, `crates/sim`, `crates/server`), network wire protocol, deterministic simulation engine, SQLite WAL persistence, Google OAuth2/OIDC (with zero-config local mock fallback), Stripe Checkout + local Sandbox transaction ledger, and automated verification test suites.
3. **`DESIGN.md`:** Complete mathematical game design — economy formulas, 5-slot hotbar, 3×3 side-box upgrade tree, class evolutions, AI Sprout bot personalities, escalating Lumberjack waves, climate/temperature events, visual juice, and WebAudio synthesizer spec.
4. **`SYSTEM_PROMPT.md`:** The master copy-paste one-shot prompt and autonomous execution checklist used to drive the Orchestrator from an empty workspace to a verified, production-ready `.io` game.
5. **`LORE.md`:** Lukomorye's Last Grove narrative layer — Leshy/Iron-Tooth Guild/Koschei cast, display-string rename table, luck systems, and the 3-second zero-tutorial clarity contract. Display copy only; code/protocol identifiers untouched.
6. **`docs/design/` (00–06):** The 5-Loop design bible — `00-MASTER-SPEC.md` (executive index), `01-DIAGNOSIS-AND-PILLARS.md`, `02-CHAIN-MECHANICS-AND-MASTERY.md`, `03-COLLECTIBLES-AND-ASSETS.md`, `04-LORE-EVENTS-AND-JUICE.md`, `05-INTEGRATION-AND-RUBRIC.md`, and `06-LESHY-QUESTS-AND-EXPANSION.md` (the Open-World Secret Quests layer). `00` is the executive index; `05` binds the corpus to the actual code.

---

## 2. Strict Tri-Provider Model Routing Policy

You must strictly enforce this exact model routing across all `subagent` tool calls to maximize speed, quality, and quota preservation:

| Role / Tier | Exact `model` Parameter (`bifrost/` or `omniroute/` prefix, or bare ID) | Target Agent(s) | Quota & Usage Policy |
| :--- | :--- | :--- | :--- |
| **Tier 1: Master Orchestrator** | `vertex/gemini-4-argon` *(e.g. `bifrost/vertex/gemini-4-argon` or `omniroute/vertex/gemini-4-argon`)* | Main parent session (`you`), `oracle` (only if critical) | Owns the master state machine, phase transitions, integration verification, and conflict resolution. Never waste main-session turns writing boilerplate when `ilmucode` workers can do it in parallel. |
| **Tier 2: Heavy Workers, Scouts, Researchers & Code Reviewers** | `ilmucode/ilmu-glm-5.3` *(or `ilmucode/ilmu-glm-5.3-flash`, under `bifrost/` or `omniroute/`)* | `worker`, `coder`, `implementer`, `reviewer`, `researcher`, `scout` | **1.3 Billion Token Budget.** Use liberally! Always pass `model: "ilmucode/ilmu-glm-5.3"` (or prefixed with the active provider `bifrost/` or `omniroute/`) explicitly in every `subagent` call because user global defaults in `~/.pi/agent/settings.json` may point `worker` or `scout` elsewhere. |
| **Tier 3: Milestone Council / Sparse Design Critic** | `tokenharbor/deepseek-v4.1-flash` *(under `bifrost/` or `omniroute/`)* | `advisor` or read-only `reviewer` | **Strict $2.00 Total Quota Cap.** NEVER use for scouting, coding, or routine per-step checks. Invoke **at most 3 times total** across the entire build: (1) Post-Phase 2 Sim/Balance Audit, (2) Post-Phase 3 Auth/Economy Security Audit, and (3) Final Phase 6 Release Gate Audit. |

### Mandatory `subagent` Call Rule
Because `~/.pi/agent/settings.json` maps `scout` to `deepseek-v4.1-flash` and `worker` to `gemini-4-argon` by default, **you MUST explicitly pass `model: "ilmucode/ilmu-glm-5.3"` (or `bifrost/ilmucode/ilmu-glm-5.3` / `omniroute/ilmucode/ilmu-glm-5.3`) on every worker, scout, researcher, and routine reviewer call.** Never omit the `model` field on a subagent call!

---

## 3. Subagent Orchestration & Concurrency Rules

1. **One Writer Per Crate / Directory:**
   - When running parallel `worker` subagents on the same worktree, partition file ownership strictly by directory (e.g., Worker A owns `crates/protocol` + `crates/sim`; Worker B owns `client/`; Worker C owns `crates/server/src/auth.rs` + `shop.rs`).
   - If two workers must touch overlapping crates simultaneously, use `worktree: true` (requires a clean git status first) or sequence them via a scripted workflow (`subagent({ workflow: true })`).
2. **Self-Contained Subagent Briefs:**
   - Every child starts with zero conversation history.
   - Always tell the child:
     - Exact `cwd`: `/home/lhl/proj/rust/green-tech-2`
     - Which section of `SPEC.md` and `DESIGN.md` to read first
     - Exact files it is authorized to create/edit
     - Exact verification command it must run before returning (e.g., `cargo test -p green-tech-sim`, `cargo check --workspace`, `node --check client/js/main.js`).
3. **Async Native Wake:**
   - `subagent` runs are async by default. After launching a child or parallel workflow, yield control and wait for the native completion notification. Do not poll or sleep in bash loops.
4. **Never Stop Early:**
   - Do not ask the human operator *"Would you like me to proceed to Phase 2?"* or *"Should I implement the UI now?"*
   - Proceed automatically from Phase 1 through Phase 6 until every single acceptance test, headless simulation benchmark, API integration test, and headless browser check passes.

---

## 4. The 6-Phase Autonomous Execution Pipeline

The Orchestrator must execute the project in **6 sequential phases**, using parallel `ilmucode/ilmu-glm-5.3` subagents inside each phase and verifying the phase's hard gate before advancing.

### Phase 1: Workspace Scaffolding, Shared Protocol & Asset Migration
- **Deliverables:**
  - Root `Cargo.toml` workspace (`crates/protocol`, `crates/sim`, `crates/server`), `.env.example`, and SQLite migration SQL files (`crates/server/migrations/`).
  - All art/audio assets are vendored under `client/assets/img/` (`sproutFront/Back/Left/Right.png`, `tree.png`, `lumberjack.png`) and `client/assets/audio/footstep.mp3`; the repository is self-contained with no external reference tree. New living-world art is procedural Canvas/SVG only (`docs/design/03` §6, M9 performance budget).
  - Complete `crates/protocol` with all client-to-server (`ClientMsg`) and server-to-client (`ServerMsg`) types, entity snapshots, delta compression structs, upgrade/tech-tree enums, and cosmetic/shop SKU definitions.
- **Hard Gate 1:** `cargo test -p green-tech-protocol` passes round-trip JSON and MessagePack serialization tests for every message variant.

### Phase 2: Deterministic Simulation Core (`crates/sim`) & AI Ecosystem
- **Deliverables:**
  - Complete 100% deterministic, I/O-free simulation engine in `crates/sim` operating at 30 TPS across a `200×200` tile world (`64.0` units/tile).
  - Spatial grid & tile occupancy index with the legacy diagonal corner-clipping bug fixed (`SPEC.md` §4.1.1 Legacy Bug Fix #1).
  - Throttled A* pathfinding queue with binary min-heap (`pathfind.rs`) and Chebyshev heuristic.
  - All entities & mechanics from `DESIGN.md`:
    - Sprouts (walk/sprint, melee chop/attack, knockback physics `moveBy`, 3-tier Class Evolution at levels 5/10/15, 5 active abilities on `Space`).
    - 5-slot hotbar placement: Sapling -> Young -> Mature -> Ancient World Tree / Golden Eco-Shrine; Police Station -> SWAT Barracks -> Eco-Ranger Outpost; Solar Panel / Wind Capacitor; Spike / Vine / Poison Wall; Eco-Turret / Seed Mortar.
    - 3×3 Side-Box Tech Tree (`GROVE`, `LAW`, `TECH` branches, 3 pips each, purchased with Carbon Credits).
    - Global Carbon Emission Meter (`0..=1000`), Global Temperature (`14.0°C..=30.0°C`), and the 6 Climate Events (Gaia Bloom, Cool, Smog Haze, Acid Rain, Mega-Lumberjack Boss Wave, Climate Catastrophe).
    - AI Ecosystem: Rival Sprout AI Bots (`Farmer`, `Raider`, `Eco-Guardian`) filling lobby to 24 players + Escalating Lumberjack Faction (`Regular Lumberjack`, `Chainsaw Brute`, `Bulldozer Mech`, `CEO Polluter Boss`, `Mega-Lumberjack`), plus the boss-faction specialist units **Pyro-Sawyer** (Scorch Bolt ranged + saw-barrage cadence) and **Shield-Harvester** (slam windup; drops Power Cores).
- **Hard Gate 2:**
  - `cargo test -p green-tech-sim` passes:
    1. `golden_determinism_test`: Two worlds with identical seeds and input streams produce identical state hashes after 1,000 ticks.
    2. `headless_bot_arena_3000_ticks`: 24 AI Sprout bots + Lumberjack director run for 3,000 ticks (100 simulated seconds) in < 2 seconds wall-clock time (>1,500 TPS headless speed), asserting: zero panics, trees planted > 50, structures built > 15, lumberjacks killed > 10, level-ups > 5, and carbon/temperature stay within valid bounds.
  - **Milestone Audit #1 (`tokenharbor/deepseek-v4.1-flash` via `bifrost` or `omniroute`):** Run a single read-only reviewer child to audit `crates/sim` gameplay balance and edge cases.

### Phase 3: Authoritative Rust Server, SQLite WAL, Google OAuth & In-Game Store (`crates/server`)
- **Deliverables:**
  - `axum` + `tokio` server serving `client/` static files (`ServeDir`), WebSocket game endpoint (`/ws`), and REST API (`/api/*`).
  - Dedicated 30 TPS simulation loop broadcasting viewport-culled snapshots + HUD/leaderboard/climate telemetry to connected WebSocket clients.
  - SQLite WAL database layer (`sqlx` or `rusqlite` with embedded schema initialization) storing `users`, `profiles`, `wallets`, `cosmetics`, `battle_pass`, and `ledger`.
  - **Google OAuth2 / OIDC + One-Click Dev Mock:**
    - Real RS256 Google ID Token verification when `GOOGLE_CLIENT_ID` is set.
    - Automatic **Dev/Sandbox Google Sign-In mode** (`POST /api/auth/google` accepting `{ mock_email, mock_name }` and `GET /api/auth/config` returning `{ google_enabled: false, mock_google_enabled: true }`) when `GOOGLE_CLIENT_ID` is unset, plus instant Guest sessions (`POST /api/auth/guest`) and Guest-to-Google account linking.
  - **In-Game Store, Persistent Cosmetics & Idempotent Stripe/Sandbox Transactions:**
    - Complete SKU catalog from `DESIGN.md` (Sprout skins, Tree variants, Police drone skins, Kill effects, Emote pack, Supporter Pass, Season Battle Pass).
    - Real Stripe Checkout Session + HMAC-SHA256 raw-body `/api/webhook/stripe` verification when `STRIPE_SECRET_KEY` is configured.
    - Automatic **Sandbox Checkout Mode** (`/api/shop/checkout` + `/api/shop/sandbox-complete`) supporting test cards (`4242...` success, `4000...0002` decline) and instant idempotent ledger fulfillment when `STRIPE_SECRET_KEY` is unset.
    - In-game Carbon Credit exchange & cosmetic equip endpoints (`/api/shop/equip`, `/api/profile`).
- **Hard Gate 3:**
  - `cargo test -p green-tech-server` passes integration tests covering:
    1. Guest login, Dev-Google login, and Guest-to-Google account upgrade preserving Carbon Credits and cosmetics.
    2. Sandbox purchase checkout, idempotency replay test (sending the same `idem_key` twice credits the item/wallet once), declined test card handling, and equipping cosmetics into the active WebSocket player entity.
    3. Full WebSocket connect -> join -> move/chop/plant -> receive authoritative snapshot round-trip.
  - **Milestone Audit #2 (`tokenharbor/deepseek-v4.1-flash` via `bifrost` or `omniroute`):** Run one read-only security & ledger audit on `crates/server`.

### Phase 4: Masterpiece HTML5 Canvas Client, Original UI Completion & WebAudio (`client/`)
- **Deliverables:**
  - Zero-build-step modular ES6 client (`client/index.html`, `client/style.css`, `client/js/*.js`) realizing Green Tech 2's original dark-emerald bioluminescent forest identity (glassmorphic HUD, emerald/gold accents) while elevating it to a modern `.io` masterpiece.
  - **Completed Original UI:**
    - Top-left `.bars`: `#resources` (Wood `#7c521d` + Biomass `#2e8b57`), `#carbon-emmision` (`hsl(18, 40%, 35%)`), and the newly completed `#temp` bar (dynamic thermometer gradient `14°C–30°C` + active Climate Event badge).
    - Bottom-left `#health-bar` (dynamic `hsl` color) + Energy bar (`0/100`) + XP/Level progress bar.
    - Bottom-center 5-slot `.inventory-container` with custom crisp SVG/Canvas icons + original `tree.png`, hotkey badges (`1–5`, `E` Chop, `Space` Ability, `Shift` Sprint), cooldown sweep overlays, and resource cost tags.
    - Right-edge collapsible `#side-box-container` with the **3 branches × 3 pips (`div.box`)** wired to live Carbon Credit upgrades (`GROVE`, `LAW`, `TECH`) with hover tooltips and purchase animations.
    - Top-right `.menu` hamburger button wired to a sleek **Account, Google Login, Cosmetics Locker, Battle Pass & In-Game Store Modal**, plus live Top-10 Leaderboard, Kill/Event Feed, Bounty Board, and 200×200 Minimap with territory/pollution heatmap.
  - **60 FPS Canvas Renderer & Game Feel ("Juice"):**
    - Smooth snapshot interpolation + client-side movement prediction.
    - Vendored PNG sprites (`client/assets/img/`) enhanced with cosmetic skin shaders/overlays, procedural animations, directional knockback trails, floating damage/resource numbers, screen shake, particle bursts (wood chips, leaves, bullets, acid rain, blossoms), boss health bars, and living-world render passes — strain/cryptid/hybrid overlays, telegraph decals (cone/ring/diamond/charge), domino falls, ley arcs, parry flashes, snare shimmer, boss phase rings, and Power Core pickup orbs (gold/cyan/violet).
  - **Hybrid Audio Engine (`client/js/audio.js`):**
    - Uses vendored `assets/audio/footstep.mp3` for movement + procedural WebAudio API synthesis for tree chopping, planting, police laser shots, upgrade chimes, bounty alerts, acid rain thunder, and ambient eco-synth background music, with spatialized cue playback (`SoundCue { x, y }` → distance/pan attenuation around the listener position).
- **Hard Gate 4:** All JS modules pass `node --check`, all assets exist and resolve with HTTP 200 from the running Rust server.

### Phase 5: End-to-End Live Server & Headless Browser Verification (`playtest_verify`)
- **Deliverables:**
  - Never rely on an operator-started server on port `3000` (which may run a stale binary or dirty DB).
  - Run the **`playtest_verify`** tool (powered by `.pi/extensions/playtest-gate.ts` and `scripts/playtest-harness.mjs`, `mode: 'standard' | 'deep'`), which automatically:
    1. Compiles the latest `green-tech-server` binary.
    2. Spawns an isolated ephemeral server on a free TCP port with a fresh temporary SQLite DB in `/tmp`.
    3. Drives headless Chromium (`1280×720` and `1024×768`) through a live session (spawn, 60 FPS walk/stop rubber-band telemetry, hotbar slot selection & sapling placement, tree chopping, side-box tech pip purchase, store modal open, and HUD bounding-box collision audit).
    4. Computes the **Game Experience Scorecard** (`0–100` weighted score from `window.__GT2.telemetry` across frame pacing, netcode, visual juice, audio, and AI ecosystem) and attaches live PNG screenshots directly into the tool result before tearing down the ephemeral server.
- **Hard Gate 5:** `playtest_verify` returns `"ok": true` with `issues: []` and `hudOverlaps: []` (at both `1280×720` and `1024×768`), and visual inspection of the attached screenshots and scorecard confirms clean layout and smooth gameplay feel.

**Director Mode Audit (`director_audit` / `/director`):**
- Use the **`director_audit`** tool (or the `/director` slash command, e.g. `/director all`, `/director shrines`, `/director almanac`) — powered by `.pi/extensions/director-mode.ts` and `scripts/director-audit.mjs` — to verify **hidden/endgame/living-world features that `playtest_verify` cannot reach in a normal session**: Shrines, Cryptids, Relics, Hybrids, Climate Events, Combo SSS, and Almanac/Trophies. It builds the latest server (pass `skipBuild: true` only when no Rust changed), spawns an isolated ephemeral server with `GT2_DEV_TEST=1` and drives it through `/api/dev/director` scenario scripts (`--scenario=all|shrines|cryptids|relics|hybrids|climate|combo|almanac`, or the path to a custom JSON scenario file), capturing headless Chromium screenshots of features that would otherwise take a full run to reach.
- It returns a **Director Mode Audit Scorecard** (per-scenario PASS/FAIL, executed checks, issues, and timings) with up to 6 attached PNG screenshots (cached at `.pi/director-last-report.json`). Run it after implementing or changing any hidden/endgame/living-world feature, and fix every failing or disconnected feature it reports before committing.

### Phase 6: Gameplay Polish, Balance Tuning & Final Council Sign-Off
- **Deliverables:**
  - Run `cargo test --workspace --release` and confirm 100% green tests and zero compiler warnings.
  - Run `playtest_verify` one final time after all edits (required by `.pi/extensions/playtest-gate.ts` before `git commit` is allowed).
  - Run **Milestone Audit #3 (`tokenharbor/deepseek-v4.1-flash` via `bifrost` or `omniroute`)** to verify every requirement in `SPEC.md` and `DESIGN.md` is met with zero placeholders or `TODO`s.
  - Commit clean, production-ready code to git.

---

## 5. Anti-Loop & Game-Feel Invariants (Enforced by `.pi/extensions/playtest-gate.ts`)

To prevent blind code-only patching loops, the project-local extension `.pi/extensions/playtest-gate.ts` enforces the following invariants and **blocks `git commit`** until `playtest_verify` passes all of them:

1. **Self-Managed Ephemeral Server Only:**
   - Never assume port `3000` has your latest Rust changes. Always test via `playtest_verify` (or `node scripts/playtest-harness.mjs --mode=standard|deep`), which builds and runs an isolated server instance per run. Use `mode: "deep"` to additionally verify live Lumberjack combat, turret/police AI, the sandbox economy/checkout flow, bounty, and a combat filmstrip.
2. **Zero Client/Server Speed Drift (`[NETCODE_BUG]` / `[FEEL_FAIL]`):**
   - `WALK_SPEED` (`180.0`) and `SPRINT_SPEED` (`320.0`) in `client/js/main.js` must exactly match `crates/sim/src/config.rs`, and `client/js/interpolation.js` must not drag `localPos` backward (`postStopSlidebackPx <= 6.0px`).
3. **Zero HUD Bounding-Box Overlaps at Both Viewports (`[HUD_OVERLAP]`):**
   - `.bars`, `#controls-guide`, `.health-bars`, `#inventory-container`, `#side-box-container`, `#leaderboard-panel`, `#minimap-container`, `#menu-button`, `#account-badge`, plus `#combo-badge`, `#relic-slot`, and `#discovery-toast` (12 total audited selectors) must have **zero bounding-box collisions and zero clipping at both `1280×720` and `1024×768`** (the harness audits both viewports).
   - Never stack `#side-box-container` on top of `#leaderboard-panel`, and ensure `.health-bars` does not collide with `#inventory-container`.
4. **Simulation & AI Loop Integrity (`[SIM_BUG]`):**
   - `WaveDirector::observe_count(kind, -1)` must be called whenever a Lumberjack dies (`kill_lumberjack` and climate removals) so wave/boss spawns never starve.
   - Computed A* paths in `crates/sim/src/step.rs` must be cached and traversed across ticks—never call `lpath.clear(); *path_index = 0;` immediately after computing a path on every tick.
5. **Progression & Pacing Integrity (`[BALANCE_BUG]`):**
   - Never spawn a free endgame `TreeStage::GoldenEcoShrine` ("SANCTUARY CORE") on human join in `add_human_player`, and keep `MIN_REGULAR_LUMBERJACKS <= 16` as specified in `DESIGN.md` instead of stacking multiple overlapping raid hacks.
6. **No Spec Tampering:**
   - Editing `DESIGN.md` or `SPEC.md` is blocked by the extension. Fix the code to satisfy the design, not the reverse.
7. **Director Mode Audit (`director_audit` / `/director`):**
   - Hidden/endgame/living-world features — Shrines, Cryptids, Relics, Hybrids, Climate Events, Combo SSS, and Almanac/Trophies — are invisible to normal `playtest_verify` sessions. Never claim such a feature works based on code inspection alone: run the **`director_audit`** tool (or the `/director` slash command) after implementing or changing it, and fix every failing or disconnected scenario reported in the Director Mode Audit Scorecard (per-scenario PASS/FAIL, checks, issues, timings, screenshots; cached at `.pi/director-last-report.json`) before committing. It drives an isolated `GT2_DEV_TEST=1` ephemeral server via `/api/dev/director` with headless Chromium, so never assume an operator-started server or port `3000` for it.

