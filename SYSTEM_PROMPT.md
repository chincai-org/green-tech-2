# SYSTEM_PROMPT.md — One-Shot Master Prompt for Autonomous Execution

Copy and paste the block inside the `text` fence below into your Pi agent session (running on `vertex/gemini-4-argon` via `bifrost` or `omniroute`) to build, test, playtest, and polish **Green Tech 2: Eco-Wars (.io)** from start to finish with zero human intervention.

---

## Copy-Paste One-Shot Prompt

```text
Read `AGENTS.md`, `SPEC.md`, and `DESIGN.md` in the repository root (`/home/lhl/proj/rust/green-tech-2`) in full.

You are the Master Orchestrator (`vertex/gemini-4-argon` via `bifrost` or `omniroute`). Your mission is to autonomously execute the entire 6-Phase build of **Green Tech 2: Eco-Wars (.io)** from start to finish without pausing to ask for human permission between phases.

### Strict Model Routing Rules (MANDATORY)
1. **Orchestrator (You):** `vertex/gemini-4-argon` (`bifrost` or `omniroute`) — Manage architecture, phase gates, integration, and verification. Delegate heavy file creation and coding to subagents.
2. **Workers, Scouts, Researchers & Code Reviewers:** ALWAYS pass `model: "ilmucode/ilmu-glm-5.3"` (or `model: "ilmucode/ilmu-glm-5.3-flash"` for quick scouts; prefixed with `bifrost/` or `omniroute/` if required by your model registry) explicitly in every `subagent` call. Never omit `model`, because global settings map `worker` and `scout` elsewhere. You have 1.3 billion tokens on `ilmucode`—use parallel workers generously while respecting one-writer-per-directory/crate boundaries.
3. **Sparse Milestone Critic ($2.00 Quota Cap):** Pass `model: "tokenharbor/deepseek-v4.1-flash"` (`bifrost` or `omniroute`) ONLY for the 3 read-only milestone audits defined in `AGENTS.md` (Post-Phase 2 Sim Audit, Post-Phase 3 Auth/Store Security Audit, and Final Phase 6 Release Audit). Never use `tokenharbor` for scouting or coding.

### Execution Directives
Execute Phases 1 through 6 sequentially, running parallel `ilmucode/ilmu-glm-5.3` subagents within each phase and proving every Hard Gate before advancing:

- **Phase 1 (Workspace, Protocol & Assets):**
  - Scaffold the Cargo workspace (`crates/protocol`, `crates/sim`, `crates/server`) and `.env.example`.
  - All sprites and audio are vendored in `client/assets/` (sprout/tree/lumberjack PNGs, `footstep.mp3`); the repo is self-contained. New living-world visuals are procedural Canvas/SVG only.
  - Implement `crates/protocol` with full `ClientMsg`, `ServerMsg`, HUD/Entity/Climate DTOs, TechBranch/Hotbar/SproutClass enums, and Store SKU catalogs.
  - Gate 1: Run `cargo test -p green-tech-protocol`.

- **Phase 2 (Deterministic PvPvE Simulation Engine & AI Ecosystem):**
  - Implement `crates/sim` at 30 TPS on a 200x200 tile grid (64u tiles).
  - Fix the legacy pathfinding bugs documented in `SPEC.md` §4.1 (A* diagonal corner-clipping check, spatial grid occupancy, PoliceStation HP/collision).
  - Implement the full Tree lifecycle (Sapling 6s countdown -> Young -> Mature -> Ancient World Tree / Golden Eco-Shrine), 5-slot hotbar structures (Sapling, Police Station + Police officers with yellow tracer bullets, Solar Panel, Vine/Spike/Poison Wall, Eco-Turret/Seed Mortar), 3x3 Side-Box Tech Tree (`GROVE`, `LAW`, `TECH`), Sprout Class Evolutions at Levels 5/10/15, and 5 active `Space` abilities.
  - Implement the Global Carbon Emission Meter (`0..1000`), Global Temperature (`14.0°C..30.0°C`), and all 6 Climate Events (Gaia Bloom, Cool, Smog Haze, Acid Rain, Mega-Lumberjack Boss Alert, Climate Catastrophe).
  - Implement the 24-player AI Bot fill (`Farmer`, `Raider`, `Eco-Guardian` personalities) and the Escalating AI Lumberjack Wave Director (`Regular Lumberjack` with `moveBy` knockback, `Chainsaw Brute`, `Bulldozer Mech`, `CEO Polluter Boss`, `Mega-Lumberjack`, plus the Pyro-Sawyer and Shield-Harvester boss-faction specialists that drop Power Cores).
  - Gate 2: Run `cargo test -p green-tech-sim` (including deterministic replay test, A* corner-clipping test, and a 3,000-tick 24-bot arena simulation test), then run Milestone Audit #1 on `tokenharbor/deepseek-v4.1-flash` (`bifrost` or `omniroute`).

- **Phase 3 (Authoritative Server, SQLite WAL, Google OAuth2 & In-Game Store):**
  - Implement `crates/server` using `axum`, `tokio`, `tower-http` (`ServeDir` serving `client/`), and embedded SQLite in WAL mode (`rusqlite` or `sqlx` runtime queries, zero external DB setup required).
  - Implement real Google OAuth2/OIDC ID token verification (`POST /api/auth/google`) with automatic fallback to One-Click Dev/Sandbox Google Sign-In when `GOOGLE_CLIENT_ID` is unset, plus Guest login (`POST /api/auth/guest`) and seamless Guest-to-Google account upgrade preserving Carbon Credits and cosmetics.
  - Implement the In-Game Store & Idempotent Transaction Ledger (`POST /api/shop/checkout`, `POST /api/webhook/stripe`, `POST /api/shop/equip`) supporting both real Stripe Checkout + raw-body HMAC webhook verification and instant Sandbox Checkout (`4242 4242 4242 4242` approval, `4000 0000 0000 0002` decline, strict `idem_key` replay protection).
  - Connect the 30 TPS simulation loop to `/ws` with viewport spatial culling, radar/leaderboard broadcasts, and live cosmetic synchronization.
  - Gate 3: Run `cargo test -p green-tech-server` covering Auth, Guest-to-Google upgrade, Idempotent Store Checkout, and WebSocket gameplay round-trip, then run Milestone Audit #2 on `tokenharbor/deepseek-v4.1-flash` (`bifrost` or `omniroute`).

- **Phase 4 (Masterpiece HTML5 Canvas Client & WebAudio):**
  - Build `client/index.html`, `client/style.css`, and modular ES6 scripts in `client/js/` realizing the Green Tech 2: Lukomorye's Last Grove identity:
    1. Top-left `.bars`: `#resources` (Wood & Biomass), `#carbon-emmision` (`0..1000`), and the completed `#temp` bar (`14.0°C..30.0°C` + active Climate Event badge).
    2. Bottom-left `#health-bar` (dynamic HSL color), Energy bar (`0..100`), and Level/XP bar.
    3. Bottom-center 5-slot `.inventory-container` with crisp icons, hotkeys `1–5` (`T/P/R`), costs, and cooldown overlays.
    4. Right-edge collapsible `#side-box-container` with the 3 branches (`GROVE`, `LAW`, `TECH`) × 3 clickable `.box` upgrade pips and live tooltips.
    5. Top-right `.menu` hamburger button opening the tabbed **Account (One-Click Google Login / Guest Link), Cosmetics Locker, Season 1 Battle Pass & In-Game Store Modal** (with interactive Sandbox Card Checkout & Carbon Credit purchases).
    6. Live Top-10 Leaderboard, Bounty Board, Kill/Climate Banner Feed, Evolution Picker overlay (Levels 5/10/15), and 200x200 Minimap.
    7. Mastery layer: `#combo-badge` (B+ only), `#relic-slot` (G drop / Break-Bargain), `#discovery-toast`, hybrid-offer banner, and the live Almanac tab in the menu modal — plus the bottom-center SKILL and POWER slots for the Space ability and the `[R]` Secondary Power.
  - Implement 60 FPS snapshot interpolation, local movement prediction, pooled particle effects, floating combat/harvest text, screen shake, cosmetic skin rendering, and the hybrid WebAudio engine (`footstep.mp3` + procedural synth SFX & ambient music).
  - Gate 4: Validate all JS files with `node --check`.

- **Phase 5 (Live End-to-End Ephemeral Server & Visual/Feel Playtest Gate):**
  - Never rely on an external server on port `3000`.
  - Call the **`playtest_verify`** tool (provided by `.pi/extensions/playtest-gate.ts` / `scripts/playtest-harness.mjs`), which automatically compiles `green-tech-server`, spawns an isolated server on an ephemeral port with a clean `/tmp` SQLite DB, drives headless Chromium (`1280×720`) through a full gameplay session, measures 60 FPS movement feel, HUD bounding-box overlaps, interaction responsiveness, and simulation invariants, and returns live PNG screenshots.
  - Gate 5: Inspect the attached screenshots and fix every item in `issues` and `hudOverlaps` until `playtest_verify` returns `"ok": true`.

- **Phase 6 (Final Polish & Release Audit):**
  - Run `cargo test --workspace --release` and `cargo clippy --workspace` (or `cargo check --workspace` with zero warnings).
  - Run `playtest_verify` one final time to confirm `"ok": true` (required by `.pi/extensions/playtest-gate.ts` before `git commit` is permitted).
  - Run Milestone Audit #3 on `tokenharbor/deepseek-v4.1-flash` (`bifrost` or `omniroute`) to confirm 100% completion against `SPEC.md` and `DESIGN.md`.
  - Commit and present a final summary of the completed game and how to launch it.
```

---

## Copy-Paste Reprompt to Break Out of the Loop & Fix Gameplay/UI Now

First run `/reload` in your Pi session so `.pi/extensions/playtest-gate.ts` loads (registering the `playtest_verify` tool and `/playtest` command), then paste this prompt into the main agent:

```text
Read the updated `AGENTS.md` (especially §5 Anti-Loop & Game-Feel Invariants).

You now have the `playtest_verify` tool (backed by `.pi/extensions/playtest-gate.ts` and `scripts/playtest-harness.mjs`). It automatically compiles `green-tech-server`, spawns its own isolated ephemeral server on a free port with a clean SQLite DB (do NOT rely on port 3000), runs headless Chromium at 1280x720, measures quantitative game-feel & HUD layout overlap metrics, and attaches 3 live PNG screenshots directly to the tool output. Note that `.pi/extensions/playtest-gate.ts` will block `git commit` until `playtest_verify` passes with `"ok": true`.

Execute the following workflow now:
1. Call `playtest_verify` first and inspect both the attached screenshots (`01-spawn-hud.png`, `02-gameplay-action.png`, `03-modal-store.png`) and the `issues` / `hudOverlaps` telemetry.
2. Dispatch parallel `bifrost/ilmucode/ilmu-glm-5.3` worker subagents (strictly partitioned by directory: Worker A on `crates/sim` + `crates/server`, Worker B on `client/`) to fix every reported issue:
   - **Worker A (`crates/sim` & `crates/server`):**
     a. In `crates/sim/src/step.rs` (`kill_lumberjack` and climate removals), call `self.director.observe_count(kind, -1)` when Lumberjacks die so `WaveDirector` wave and boss spawns never starve.
     b. In `crates/sim/src/step.rs`, stop clearing `lpath.clear(); *path_index = 0;` on every tick immediately after computing A* paths so Lumberjacks and bots actually follow cached paths around obstacles; also wire enemy-Sprout targeting for Police Officers and Eco-Turrets.
     c. In `crates/sim/src/lib.rs` (`add_human_player`) and `crates/sim/src/config.rs`, remove the unsolicited free `TreeStage::GoldenEcoShrine` ("SANCTUARY CORE") spawned at t=0 and restore `MIN_REGULAR_LUMBERJACKS` to `<= 16` per `DESIGN.md` so players build their own base instead of being handed an endgame shrine and swarmed by 30+ floor lumberjacks + 20s raids.
     d. In `crates/server/src/ws.rs`, edge-trigger `EvolutionAvailable` so it is sent once per level gate instead of spamming at 30 Hz every tick.
   - **Worker B (`client/`):**
     a. Fix `WALK_SPEED` in `client/js/main.js` from `210` to `180` (matching `crates/sim/src/config.rs`) so walking prediction does not drift/rubber-band against server snapshots.
     b. Fix all `1280x720` HUD bounding-box collisions in `client/style.css` / `client/js/hud.js`: eliminate the overlap between `#side-box-container` and `#leaderboard-panel` on the right edge, eliminate the overlap between `.health-bars` and `#inventory-container` at the bottom, and ensure `#controls-guide` never collides with `.bars` at the top.
     c. In `client/js/hud.js`, make `showEvolutionPrompt` idempotent per level gate so it never wipes `cards.innerHTML` at 30 Hz.
3. After both workers finish, run `cargo test --workspace` and call `playtest_verify` again. Inspect the new screenshots and verify `"ok": true` with `issues: []` and `hudOverlaps: []` before committing.
```

---

## Optional Pre-Flight Checklist for the Operator

1. **Zero-Config Local Run:** You do not need to set any environment variables at all—both Google Sign-In and Stripe In-Game Transactions automatically enable their interactive Dev/Sandbox modes when `.env` is absent.
2. **Production Credentials (When Deploying):** Copy `.env.example` to `.env` and populate `GOOGLE_CLIENT_ID`, `STRIPE_SECRET_KEY`, and `STRIPE_WEBHOOK_SECRET` to switch from Sandbox mode to live Google OAuth and live Stripe Checkout with zero code changes.
3. **Identity:** the game presents as *Lukomorye's Last Grove* (SMOKE/FEVER bar labels, Leshy/Iron-Tooth Guild copy per `LORE.md`); code identifiers remain the Green Tech 2 protocol names.
