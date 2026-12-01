# SPEC.md — Technical Architecture & Engineering Specification (`green-tech-2`)

## 1. System Overview

**Green Tech 2: Eco-Wars (.io)** is an authoritative, high-concurrency multiplayer `.io` game built in Rust with a zero-build HTML5 Canvas + WebAudio frontend served directly by the Rust binary.

### Core Architectural Tenets
1. **Zero-Config Clone-and-Run (`cargo run --release`):**
   - No external Postgres/Redis server required: uses embedded **SQLite in WAL mode** (`green-tech.db`, automatically created and migrated on boot).
   - No external frontend bundler required: `crates/server` serves `client/` via `tower_http::services::ServeDir` with ES6 modules and copied legacy assets (`client/assets/img/*.png`, `client/assets/audio/footstep.mp3`).
   - Dual-Mode Cloud Integrations: Real **Google OAuth2/OIDC** and **Stripe Checkout** activate automatically when `GOOGLE_CLIENT_ID` and `STRIPE_SECRET_KEY` are provided in `.env` or environment variables; when unset, the server seamlessly provides a **One-Click Dev/Sandbox Google Sign-In** and **Interactive Sandbox Stripe Checkout** using the exact same database transactions and idempotency ledger.
2. **100% Deterministic Simulation Core (`crates/sim`):**
   - Pure Rust logic with zero network, database, or wall-clock dependencies.
   - Driven solely by `World::step(&mut self, inputs: &[PlayerInputCmd]) -> StepEvents`.
   - Capable of running headlessly at **>1,500 TPS** inside `cargo test` so subagents can simulate full 20-minute 24-player + AI Lumberjack matches in seconds to verify game balance, memory safety, and determinism.
3. **Authoritative 30 TPS Server + 60 FPS Client Interpolation:**
   - The server steps the world every `33.33ms` (`30 TPS`), performs viewport spatial culling (`AABB` camera query with a 2-tile margin), and streams compact snapshots (`JSON` or `rmp-serde` MessagePack) over WebSockets (`/ws`).
   - The client renders at `60+ FPS` (`requestAnimationFrame`) using snapshot interpolation for remote entities and client-side prediction for the local player's movement.

---

## 2. Repository & Cargo Workspace Structure

```text
green-tech-2/
├── AGENTS.md                        # Subagent routing, phase gates, orchestration rules
├── SPEC.md                          # This technical specification
├── DESIGN.md                        # Complete game design, math formulas, UI & audio spec
├── SYSTEM_PROMPT.md                 # Master one-shot prompt to execute the build
├── Cargo.toml                       # Workspace root (members = ["crates/*"], resolver = "2")
├── .env.example                     # Optional GOOGLE_CLIENT_ID, STRIPE_SECRET_KEY, etc.
├── crates/
│   ├── protocol/                    # Shared serde types: WS messages, DTOs, SKUs, enums
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs
│   ├── sim/                         # Pure deterministic PvPvE simulation & AI engine
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs               # World struct, step() loop, deterministic RNG
│   │       ├── config.rs            # Constants from DESIGN.md
│   │       ├── grid.rs              # 200x200 Tile grid, occupancy, spatial AABB queries
│   │       ├── pathfind.rs          # Binary MinHeap + Chebyshev A* + throttled queue
│   │       ├── entities.rs          # Sprout, Tree, PoliceStation, Police, Lumberjack, etc.
│   │       ├── combat.rs            # Melee, projectiles, knockback (moveBy), wall contact
│   │       ├── economy.rs           # Wood, Biomass, Carbon Credits, XP, 3x3 Tech Pips
│   │       ├── climate.rs           # Global Carbon (0..1000), Temp (14..30C), Event state machine
│   │       ├── ai_bots.rs           # Rival Sprout bots (Farmer, Raider, Eco-Guardian)
│   │       └── ai_lumberjacks.rs    # Wave director: Regular, Brute, Bulldozer Mech, CEO, Mega
│   └── server/                      # Axum HTTP + WebSocket server + SQLite + Auth + Store
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs              # Entrypoint, CLI/env config, server bootstrap
│           ├── lib.rs               # App router builder (used by integration tests)
│           ├── state.rs             # AppState, active lobby handle, broadcast channels
│           ├── ws.rs                # WebSocket upgrade, input ingestion, viewport culling
│           ├── db.rs                # SQLite WAL pool, schema migrations, repository methods
│           ├── auth.rs              # Google OIDC JWT verifier + DevMock + Guest + linking
│           └── shop.rs              # SKU catalog, Stripe Checkout + Webhook + Sandbox ledger
├── client/                          # Static HTML5 Canvas + ES6 Module Web Client
│   ├── index.html                   # Completed Green Tech HUD + Modals (Auth, Shop, Class)
│   ├── style.css                    # Original CSS variables/bars + new modal/HUD styles
│   ├── assets/
│   │   ├── audio/
│   │   │   └── footstep.mp3         # Copied from reference/green-tech/assets/audio/
│   │   └── img/
│   │       ├── tree.png             # Copied from reference/green-tech/assets/img/
│   │       ├── lumberjack.png
│   │       ├── sproutFront.png
│   │       ├── sproutBack.png
│   │       ├── sproutLeft.png
│   │       └── sproutRight.png
│   └── js/
│       ├── main.js                  # Bootstrap, game state, UI bindings
│       ├── net.js                   # WebSocket client, reconnect, REST API client
│       ├── renderer.js              # 60 FPS Canvas renderer, sprites, skins, lighting/weather
│       ├── interpolation.js         # Snapshot ring buffer + local movement prediction
│       ├── particles.js             # Object-pooled particles, floating combat text, screen shake
│       ├── audio.js                 # Hybrid WebAudio synth + footstep.mp3 playback
│       ├── hud.js                   # Resource/Carbon/Temp bars, 5-slot hotbar, 3x3 side-box
│       ├── minimap.js               # 200x200 territory, trees, bosses, pollution heatmap
│       └── modals.js                # Hamburger menu: Google Login, Cosmetics Locker, Store, Battle Pass
└── reference/
    └── green-tech/                  # READ-ONLY legacy p5.js reference project
```

---

## 3. Shared Wire Protocol (`crates/protocol`)

All messages exchanged over `/ws` and REST endpoints are strongly typed in `crates/protocol` using `serde::{Serialize, Deserialize}`. To simplify browser debugging while keeping high performance, WebSocket frames may use JSON (or MessagePack with a JSON fallback toggle), with numbers quantized to 1 decimal place where appropriate.

### 3.1 Core Identifiers & Enums

```rust
pub type EntityId = u64;
pub type PlayerId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HotbarSlot {
    Slot1Sapling = 0,       // Key 1 or T
    Slot2PoliceStation = 1, // Key 2 or P
    Slot3SolarPanel = 2,    // Key 3
    Slot4Wall = 3,          // Key 4 or R (Spike Wall / Vine Wall / Poison Thorn)
    Slot5Turret = 4,        // Key 5 (Eco-Turret / Seed Mortar)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TechBranch {
    Grove = 0, // Row 1 in side-box (3 pips)
    Law = 1,   // Row 2 in side-box (3 pips)
    Tech = 2,  // Row 3 in side-box (3 pips)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SproutClass {
    Sproutling,     // Levels 1-4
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClimateEvent {
    GaiaBloom,          // <= 15.5 C
    Cool,               // 15.5 C - 20.5 C
    SmogHaze,           // >= 20.5 C
    AcidRain,           // >= 24.0 C
    MegaLumberjackBoss, // >= 26.0 C (spawns Mega-Lumberjack)
    ClimateCatastrophe, // >= 28.5 C (30s evacuation countdown)
}
```

### 3.2 Client-to-Server WebSocket Messages (`ClientMsg`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Authenticate / join arena with optional session token & chosen display name
    Join {
        display_name: String,
        session_token: Option<String>,
    },
    /// Continuous movement & facing input (sent at up to 30Hz)
    Input {
        seq: u32,
        move_x: f32,      // -1.0..=1.0
        move_y: f32,      // -1.0..=1.0
        sprint: bool,     // Shift key
        aim_angle: f32,   // Radians from player center to mouse cursor
    },
    /// Action command: chop/melee (E or left-click with no build slot selected)
    PrimaryAction {
        world_x: f32,
        world_y: f32,
    },
    /// Place or upgrade structure on tile (Click with hotbar slot 0..=4 selected)
    PlaceStructure {
        slot: HotbarSlot,
        tile_x: u16,
        tile_y: u16,
    },
    /// Activate class ability (Spacebar)
    UseAbility {
        world_x: f32,
        world_y: f32,
    },
    /// Purchase a pip in the right-hand side-box (GROVE / LAW / TECH, pip 1..=3)
    BuyTechPip {
        branch: TechBranch,
    },
    /// Choose class evolution at Level 5, 10, or 15
    SelectEvolution {
        target_class: SproutClass,
    },
    /// Place a Carbon Credit bounty on a rival Sprout
    PlaceBounty {
        target_player_id: PlayerId,
    },
    /// Trigger in-game emote (Key C wheel)
    SendEmote {
        emote_id: String,
    },
    /// Update viewport dimensions for server-side spatial culling
    Viewport {
        width: f32,
        height: f32,
    },
    /// Ping for latency indicator
    Ping {
        client_ts: u64,
    },
}
```

### 3.3 Server-to-Client WebSocket Messages (`ServerMsg`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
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
    Pong {
        client_ts: u64,
        server_tick: u64,
    },
    /// Error / notification toast
    Notice {
        kind: String,
        message: String,
    },
}
```

---

## 4. Deterministic Simulation Engine (`crates/sim`)

### 4.1 Coordinate System & Legacy Bug Fixes
- **Map Size:** `200 × 200` tiles (`grid_width = 200`, `grid_height = 200`).
- **Tile Size:** `64.0` world units (`12,800 × 12,800` total world units).
- **Tick Rate:** `30 TPS` (`dt = 1.0 / 30.0 = 0.033333s`).
- **Legacy Bug Fixes Mandated in Rust Port:**
  1. **A* Diagonal Corner-Cutting Check:** In `reference/green-tech/component/pathfind.js`, lines 124–125 wrote `const dy = neighbourTile.y - neighbourTile.y; const dx = neighbourTile.x - neighbourTile.x;` (which always evaluated to `0`). In `crates/sim/src/pathfind.rs`, compute `dx = (next.x as i32 - curr.x as i32).abs()` and `dy = (next.y as i32 - curr.y as i32).abs()`. When `dx + dy == 2`, require both orthogonal adjacent tiles `(curr.x, next.y)` and `(next.x, curr.y)` to be passable.
  2. **Spatial Indexing:** In `reference/green-tech/component/kdTree.js`, `insert()` failed to assign `node.left = ...` / `node.right = ...`. In `crates/sim/src/grid.rs`, use the `200 × 200` tile occupancy grid (`Vec<SmallVec<[EntityId; 4]>>`) for O(1) collision, 3×3/5×5 neighbor lookups, and fast AABB range queries.
  3. **Police Station Vulnerability & Collision:** In the original code, `PoliceStation` had no HP and wasn't attacked by Lumberjacks. In `crates/sim`, `PoliceStation` has `400 HP` (upgradable via LAW pips) and is a valid target for Lumberjacks, Brutes, Bulldozer Mechs, and enemy Raiders.

### 4.2 Knockback & Movement Physics
- Preserve the signature `moveBy` knockback feel from `reference/green-tech/sprites/lumberjack.js`:
  - When a Lumberjack or melee strike hits a Sprout, apply a knockback velocity impulse `(dir_x * force, dir_y * force)` over `6 ticks` (`200ms`), unless the Sprout has evolved to `GaiaTitan` (knockback immune) or is mid-dash i-frames.
  - Axis-separated sliding collision (`try_move_x`, then `try_move_y`) against Rocks, Trees, Walls, Stations, and World Bounds (`0.0..12800.0`).

### 4.3 Throttled A* Pathfinding Budget
- Each Lumberjack-faction entity and Sprout AI bot maintains a cached path (`Vec<(u16, u16)>`) and re-requests pathfinding at most once every `30 ticks` (`1.0s`) or when blocked.
- The world processes up to `32` A* requests per tick (`MAX_PATHFINDS_PER_TICK = 32`), with `max_iterations = 240` per search using a binary min-heap and Chebyshev heuristic:
  $$h(n, \text{goal}) = \Delta x + \Delta y + (\sqrt{2} - 2) \cdot \min(\Delta x, \Delta y)$$

---

## 5. Database Schema, Google OAuth2 & In-Game Store (`crates/server`)

### 5.1 Embedded SQLite WAL Schema
On startup, `crates/server/src/db.rs` opens `SQLITE_PATH` (default `./green-tech.db`, or `:memory:` in tests) with:
- `PRAGMA journal_mode = WAL;`
- `PRAGMA synchronous = NORMAL;`
- `PRAGMA foreign_keys = ON;`
- `PRAGMA busy_timeout = 5000;`

#### Tables
```sql
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    google_sub TEXT UNIQUE,
    is_guest INTEGER NOT NULL DEFAULT 0,
    email TEXT,
    display_name TEXT NOT NULL,
    avatar_url TEXT,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS profiles (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    carbon_credits INTEGER NOT NULL DEFAULT 150 CHECK (carbon_credits >= 0),
    lifetime_xp INTEGER NOT NULL DEFAULT 0,
    matches_played INTEGER NOT NULL DEFAULT 0,
    high_eco_score INTEGER NOT NULL DEFAULT 0,
    supporter_pass INTEGER NOT NULL DEFAULT 0,
    battle_pass_premium INTEGER NOT NULL DEFAULT 0,
    battle_pass_xp INTEGER NOT NULL DEFAULT 0,
    unlocked_pips_json TEXT NOT NULL DEFAULT '{"grove":0,"law":0,"tech":0}',
    owned_cosmetics_json TEXT NOT NULL DEFAULT '["skin_default","tree_default","drone_default","kill_default"]',
    equipped_cosmetics_json TEXT NOT NULL DEFAULT '{"skin":"skin_default","tree":"tree_default","drone":"drone_default","kill":"kill_default","emote":"emote_wave"}'
);

CREATE TABLE IF NOT EXISTS ledger (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    idem_key TEXT UNIQUE NOT NULL,
    tx_type TEXT NOT NULL,            -- 'stripe_checkout', 'sandbox_checkout', 'credit_purchase', 'match_reward'
    sku TEXT,
    amount_cents INTEGER NOT NULL DEFAULT 0,
    credits_delta INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL,             -- 'completed', 'declined', 'pending'
    created_at INTEGER NOT NULL
);
```

### 5.2 Google OAuth2 / OIDC + Zero-Config Dev Mock Flow
1. `GET /api/auth/config`
   - Returns `{ "google_client_id": Option<String>, "mock_google_enabled": bool }`.
2. `POST /api/auth/google`
   - **Production Mode (`GOOGLE_CLIENT_ID` set):** Verifies the Google ID token (`credential` JWT) against Google's RS256 JWKS (`https://www.googleapis.com/oauth2/v3/certs`) or Google `tokeninfo` endpoint, checking `aud == GOOGLE_CLIENT_ID`, `iss`, and `exp`. Extracts `sub`, `email`, `name`, `picture`.
   - **Dev/Sandbox Mode (`GOOGLE_CLIENT_ID` unset):** Accepts `{ "mock_email": "eco.hero@gmail.com", "mock_name": "Eco Hero", "link_session_token": Option<String> }`, derives deterministic `google_sub = "google-mock:<mock_email>"`, and executes the **exact same database upsert and account-linking transaction** as production.
   - **Guest-to-Google Account Upgrade:** If `link_session_token` (or `Authorization: Bearer <token>`) belongs to a guest user (`is_guest = 1`), the server merges the guest's `carbon_credits`, `lifetime_xp`, and `owned_cosmetics_json` into the Google user account in a single SQLite transaction.
3. `POST /api/auth/guest`
   - Creates a guest user + profile (`carbon_credits = 150` starter bonus) and returns `{ session_token, user, profile }`.
4. `GET /api/profile` & `POST /api/auth/logout`
   - Returns current authenticated user profile, owned/equipped cosmetics, battle pass progress, and recent transaction ledger entries.

### 5.3 In-Game Transactions, Cosmetics Store & Idempotent Ledger
1. `GET /api/shop/catalog`
   - Returns the full SKU list from `DESIGN.md` §4.3 (Prices in USD cents and/or Carbon Credits).
2. `POST /api/shop/checkout`
   - Request: `{ "sku": "supporter_pass", "idem_key": "<uuid>", "payment_method": "stripe" | "sandbox_card" | "credits", "card_number": Optional<String> }`.
   - **Idempotency Guarantee:** Before any mutation, check `SELECT * FROM ledger WHERE idem_key = ?`. If already `completed`, return the existing receipt with HTTP 200 and **never double-grant**.
   - **Test Card Validation (Sandbox Mode):**
     - `4242 4242 4242 4242` (or default when omitted in credit/sandbox mode): Approved (`status = 'completed'`), grants SKU entitlement (`supporter_pass`, `battle_pass_premium`, cosmetic item, or Carbon Credit pack) inside the same SQLite transaction.
     - `4000 0000 0000 0002`: Declined (`status = 'declined'`), returns HTTP 402 with structured decline error (`"card_declined"`).
   - **Real Stripe Mode (`STRIPE_SECRET_KEY` set):** Creates a Stripe Checkout Session with `metadata: { user_id, sku, idem_key }` and returns `{ checkout_url }`, fulfilled by `POST /api/webhook/stripe` verifying `Stripe-Signature` HMAC-SHA256 over the raw request body.
3. `POST /api/shop/equip`
   - Request: `{ "category": "skin" | "tree" | "drone" | "kill" | "emote", "item_id": "skin_solar_knight" }`.
   - Verifies ownership in `owned_cosmetics_json`, updates `equipped_cosmetics_json`, and immediately updates the player's active entity appearance in the live simulation if connected.

---

## 6. Verification & Automated Test Suite Requirements

Every implementation phase must maintain a 100% passing test suite across three levels:

1. **Unit & Protocol Tests (`cargo test -p green-tech-protocol`):**
   - Round-trip serialization of all `ClientMsg`, `ServerMsg`, and SKU/Profile structs.
2. **Deterministic Simulation & Bot-Arena Tests (`cargo test -p green-tech-sim`):**
   - `test_deterministic_replay`: Identical seeds + inputs produce identical state hashes after 1,000 ticks.
   - `test_astar_no_diagonal_corner_clipping`: Proves the legacy `neighbourTile.x - neighbourTile.x` bug is fixed and Lumberjacks cannot walk diagonally through diagonal rock/wall corners.
   - `test_tree_lifecycle_and_climate_events`: Verifies Sapling -> Young -> Mature -> Ancient/Shrine growth, carbon sequestration, temperature lag formula, and climate event transitions (Gaia Bloom through Climate Catastrophe).
   - `test_bot_arena_3000_ticks_balance`: Runs 24 Sprout bots (`Farmer`, `Raider`, `Eco-Guardian`) + Lumberjack Wave Director for 3,000 ticks and verifies active combat, building placement, class evolutions, and tick throughput.
3. **Full-Stack Server, Auth, Ledger & WebSocket Integration Tests (`cargo test -p green-tech-server`):**
   - `test_google_oauth_and_guest_upgrade`: Tests Guest creation -> earning credits -> linking to Google account without losing credits or cosmetics.
   - `test_shop_idempotency_and_decline`: Tests purchasing `supporter_pass` and skins with `4242424242424242`, replaying the exact same `idem_key` (asserting single grant), and testing `4000000000000002` card decline.
   - `test_websocket_gameplay_loop`: Connects to `/ws`, sends `Join`, `Input`, `PlaceStructure`, `PrimaryAction`, and `BuyTechPip`, and asserts valid `Welcome` and `Snapshot` frames are received.
