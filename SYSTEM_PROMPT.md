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
  - Copy all original sprites (`reference/green-tech/assets/img/*.png`) and audio (`reference/green-tech/assets/audio/footstep.mp3`) into `client/assets/` without modifying `reference/green-tech/`.
  - Implement `crates/protocol` with full `ClientMsg`, `ServerMsg`, HUD/Entity/Climate DTOs, TechBranch/Hotbar/SproutClass enums, and Store SKU catalogs.
  - Gate 1: Run `cargo test -p green-tech-protocol`.

- **Phase 2 (Deterministic PvPvE Simulation Engine & AI Ecosystem):**
  - Implement `crates/sim` at 30 TPS on a 200x200 tile grid (64u tiles).
  - Fix the legacy `reference/green-tech` bugs documented in `SPEC.md` §4.1 (A* diagonal corner-clipping check, spatial grid occupancy, PoliceStation HP/collision).
  - Implement the full Tree lifecycle (Sapling 6s countdown -> Young -> Mature -> Ancient World Tree / Golden Eco-Shrine), 5-slot hotbar structures (Sapling, Police Station + Police officers with yellow tracer bullets, Solar Panel, Vine/Spike/Poison Wall, Eco-Turret/Seed Mortar), 3x3 Side-Box Tech Tree (`GROVE`, `LAW`, `TECH`), Sprout Class Evolutions at Levels 5/10/15, and 5 active `Space` abilities.
  - Implement the Global Carbon Emission Meter (`0..1000`), Global Temperature (`14.0°C..30.0°C`), and all 6 Climate Events (Gaia Bloom, Cool, Smog Haze, Acid Rain, Mega-Lumberjack Boss Alert, Climate Catastrophe).
  - Implement the 24-player AI Bot fill (`Farmer`, `Raider`, `Eco-Guardian` personalities) and the Escalating AI Lumberjack Wave Director (`Regular Lumberjack` with `moveBy` knockback, `Chainsaw Brute`, `Bulldozer Mech`, `CEO Polluter Boss`, `Mega-Lumberjack`).
  - Gate 2: Run `cargo test -p green-tech-sim` (including deterministic replay test, A* corner-clipping test, and a 3,000-tick 24-bot arena simulation test), then run Milestone Audit #1 on `tokenharbor/deepseek-v4.1-flash` (`bifrost` or `omniroute`).

- **Phase 3 (Authoritative Server, SQLite WAL, Google OAuth2 & In-Game Store):**
  - Implement `crates/server` using `axum`, `tokio`, `tower-http` (`ServeDir` serving `client/`), and embedded SQLite in WAL mode (`rusqlite` or `sqlx` runtime queries, zero external DB setup required).
  - Implement real Google OAuth2/OIDC ID token verification (`POST /api/auth/google`) with automatic fallback to One-Click Dev/Sandbox Google Sign-In when `GOOGLE_CLIENT_ID` is unset, plus Guest login (`POST /api/auth/guest`) and seamless Guest-to-Google account upgrade preserving Carbon Credits and cosmetics.
  - Implement the In-Game Store & Idempotent Transaction Ledger (`POST /api/shop/checkout`, `POST /api/webhook/stripe`, `POST /api/shop/equip`) supporting both real Stripe Checkout + raw-body HMAC webhook verification and instant Sandbox Checkout (`4242 4242 4242 4242` approval, `4000 0000 0000 0002` decline, strict `idem_key` replay protection).
  - Connect the 30 TPS simulation loop to `/ws` with viewport spatial culling, radar/leaderboard broadcasts, and live cosmetic synchronization.
  - Gate 3: Run `cargo test -p green-tech-server` covering Auth, Guest-to-Google upgrade, Idempotent Store Checkout, and WebSocket gameplay round-trip, then run Milestone Audit #2 on `tokenharbor/deepseek-v4.1-flash` (`bifrost` or `omniroute`).

- **Phase 4 (Masterpiece HTML5 Canvas Client, Completed Legacy UI & WebAudio):**
  - Build `client/index.html`, `client/style.css`, and modular ES6 scripts in `client/js/`.
  - Preserve and complete every element of `reference/green-tech`:
    1. Top-left `.bars`: `#resources` (Wood & Biomass), `#carbon-emmision` (`0..1000`), and the completed `#temp` bar (`14.0°C..30.0°C` + active Climate Event badge).
    2. Bottom-left `#health-bar` (dynamic HSL color), Energy bar (`0..100`), and Level/XP bar.
    3. Bottom-center 5-slot `.inventory-container` with crisp icons, hotkeys `1–5` (`T/P/R`), costs, and cooldown overlays.
    4. Right-edge collapsible `#side-box-container` with the 3 branches (`GROVE`, `LAW`, `TECH`) × 3 clickable `.box` upgrade pips and live tooltips.
    5. Top-right `.menu` hamburger button opening the tabbed **Account (One-Click Google Login / Guest Link), Cosmetics Locker, Season 1 Battle Pass & In-Game Store Modal** (with interactive Sandbox Card Checkout & Carbon Credit purchases).
    6. Live Top-10 Leaderboard, Bounty Board, Kill/Climate Banner Feed, Evolution Picker overlay (Levels 5/10/15), and 200x200 Minimap.
  - Implement 60 FPS snapshot interpolation, local movement prediction, pooled particle effects, floating combat/harvest text, screen shake, cosmetic skin rendering, and the hybrid WebAudio engine (`footstep.mp3` + procedural synth SFX & ambient music).
  - Gate 4: Validate all JS files with `node --check`.

- **Phase 5 (Live End-to-End Server & Automated Playtest Verification):**
  - Launch the compiled server binary in the background, run an automated end-to-end verification script / headless browser check verifying HTTP 200 on all static assets, Google Mock Login, Sandbox Store purchase + equip persistence, and a multi-second live WebSocket bot-arena gameplay session.

- **Phase 6 (Final Polish & Release Audit):**
  - Run `cargo test --workspace --release` and `cargo clippy --workspace` (or `cargo check --workspace` with zero warnings).
  - Run Milestone Audit #3 on `tokenharbor/deepseek-v4.1-flash` (`bifrost` or `omniroute`) to confirm 100% completion against `SPEC.md` and `DESIGN.md`.
  - Present a final summary of the completed game and how to launch it.
```

---

## Optional Pre-Flight Checklist for the Operator

1. **Zero-Config Local Run:** You do not need to set any environment variables at all—both Google Sign-In and Stripe In-Game Transactions automatically enable their interactive Dev/Sandbox modes when `.env` is absent.
2. **Production Credentials (When Deploying):** Copy `.env.example` to `.env` and populate `GOOGLE_CLIENT_ID`, `STRIPE_SECRET_KEY`, and `STRIPE_WEBHOOK_SECRET` to switch from Sandbox mode to live Google OAuth and live Stripe Checkout with zero code changes.
