# 07 — Wandering NPCs & World Secrets: The Mossbound Pilgrim, the Hollowed Watchman, Shrine-Grace Pins, Grove Resonance & the Almanac Polish

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 7 Expansion (Wandering neutral NPCs · Secret optional duel boss · Minimap Site-of-Grace pins · Grove Resonance passive · Almanac polish & spawn protection)
**Status:** **Authoritative specification.** Extends `01`–`06` additively, binds to the actual code — the deterministic 30 TPS sim (`TILE_SIZE = 64.0`, `Rng` streams, `EntityBody` slot-arena), `QuestDirector` (`crates/sim/src/quest_shrines.rs`), the wire protocol (`crates/protocol/src/lib.rs`), `almanac.rs` (sole writer of the Almanac family, `SECRET_TROPHY_IDS`), the WS broadcast path (`RadarAndLeaderboard`, every 15 ticks), and `client/js/minimap.js` / `client/js/almanac.js`. Written to be executed milestone-by-milestone without further design decisions.
**Inputs:** `06` (shrine placement streams, commune rate-limit, blessing bits, `SECRET_TROPHY_IDS` pattern, hook-site idiom, `almanac_counters` ledger), `03` (Relic rarity roll R60/E30/L10, cursed filter, 60-entry book, Q9), `05` (C1–C10, wire-compat strategy, one-writer-per-crate), AGENTS.md §5 (playtest-gate invariants, `WaveDirector::observe_count` rule, HUD overlap audit, `[BALANCE_BUG]`).
**Feeds:** implementation workers (Rust `crates/protocol`, `crates/sim`, `crates/server`; client `client/js/*`), the playtest gate, and the final release audit.

---

## 0. Scope & Non-Negotiable Invariants

This document adds the **open-world life layer**: two wandering/fixed neutral **World NPCs**, **Site-of-Grace-style minimap pins** for discovered shrines, the **Grove Resonance** passive, the **top-10% Leshy's Avatar band**, Almanac veiling polish, a **Shrine Discovery ledger**, the **6th Secret Deed badge**, and a **5-second spawn grace** for fresh Sprouts.

| # | Invariant | Rationale / Enforcement |
| :--- | :--- | :--- |
| **W1** | **Zero new binary assets (C8).** Pilgrim and Watchman are procedural canvas silhouettes; pins/halos/rings are canvas paths; all audio reuses existing WebAudio synth voices. No PNG, no new files in `client/assets/`. | Phase-4 gate |
| **W2** | **Zero-P2W (C7/R7).** No SKU, no wallet column, no equip API anywhere in this layer. All rewards are earned in-match by play; the only persistence is trophy/badge/ledger rows in the Almanac family (open-TEXT id space, schema-isolated). | `no_sku_references_almanac_or_trophy_ids` + schema-isolation tests |
| **W3** | **World NPCs are neutral and passive-by-default.** `WorldNpc(_)` is in **no** faction list: not `is_lumberjack_faction()`, not `is_structure()`, not a structure/tree/melee target; `blocks_tiles() == false`; turrets/police/officers/bots never target them while dormant or pilgriming. Only the **Awakened Watchman** becomes targetable (and only by the challenger — §2.4). | C2/C3 gates + code review |
| **W4** | **Determinism (C6).** The Pilgrim loop and Watchman post are pure functions of the world seed via a **new dedicated RNG stream** (`seed ^ 0x5EED_7E7C`) — the shrine stream (`0x5EED_5E5A`) and legacy scatter order are untouched. All state is per-player-per-match, integer-tick, hashed into `World::state_hash()`. | golden determinism test |
| **W5** | **Bots never commune, tithe, or duel.** No brain hooks for World NPCs; the `headless_bot_arena_3000_ticks` assertions stay bit-exact. Pilgrim/Watchman AI run but never interact with quest/duel state. | arena test |
| **W6** | **No power spikes (R1).** Tithe and Resonance numbers sit at or below the Charm band (e.g. HearthCharm 2 HP/s): Tithe grants a 60 s **+6.0 energy/s** regen window + a non-cursed Relic; Resonance is +8% max HP / +2 HP/s at 2+ blessings. The Watchman is a *fully optional* duel — 1,400 HP, same boss-theatre cadence as existing bosses, no wave-director pressure (W7). | balance review |
| **W7** | **Wave-director honesty (AGENTS §5.4 C2).** The Watchman is spawned/despawned by the **World NPC director**, never through `spawn_lumberjack`; it is **never registered with `WaveDirector::observe_count`** (it is not a wave unit — it is a fixed world feature). All existing `observe_count(kind, -1)` sites are untouched. | code review + arena test |
| **W8** | **`TROPHY_IDS` stays at 16; the 60-entry book is unchanged (Q9).** `trophy_secret_hollow_duel` joins `SECRET_TROPHY_IDS` (5 → 6). The `len()` assertions in `almanac.rs` tests are updated to 6 (the spec calls this out; the test change is part of this milestone, not spec tampering). | `cargo test -p green-tech-server` |
| **W9** | **HUD/netcode untouched constants.** `WALK_SPEED`/`SPRINT_SPEED` untouched (C1); the Resonance ring, pins, and grace visuals render inside existing audited HUD regions (no new DOM nodes outside existing containers) and must pass the 12-selector bounding-box audit at 1280×720 and 1024×768. | `[NETCODE_BUG]`/`[HUD_OVERLAP]` gates |
| **W10** | **Idempotent under replay.** `Commune`-family verbs are rate-limited (30-tick cooldown shared with shrines); Tithe/duel state transitions are monotonic; the 120 s respawn timer is tick-based. A duplicated frame can never double-grant. | test 8 |

---

## 1. World NPC infrastructure (shared by §1.1 Pilgrim & §2 Watchman)

### 1.1 Protocol (`crates/protocol/src/lib.rs`)

1. **New enum `WorldNpcKind`** (serde unit-variant names, mirroring `QuestShrineKind`'s style):
   ```rust
   pub enum WorldNpcKind { MossboundPilgrim, HollowedWatchman }
   ```
   - `pub const fn name(self) -> &'static str` — `"Mossbound Pilgrim"`, `"Hollowed Watchman"`.
   - `pub const fn accent(self) -> &'static str` — Pilgrim `"#d9c48a"` (worn-gold lichen), Watchman `"#8a9bb5"` (cold iron-blue).
2. **`EntityKind::WorldNpc(WorldNpcKind)`** — new neutral variant, appended after `QuestShrine`:
   - `kind_hash()` in `entities.rs`: `EntityKind::WorldNpc(k) => 1300 + (k as u64)`.
   - `blocks_tiles()` stays `false` (default arm).
   - `Entity::radius()`: falls into the existing `_ => TILE_SIZE * 0.5` arm.
   - `is_lumberjack_faction()` / `is_structure()` / `is_boss()`: `false` by omission. **The Watchman's boss HP bar is client-side** (§2.4), driven by a snapshot field, not by `is_boss()`.
   - New accessor `pub const fn world_npc_kind(self) -> Option<WorldNpcKind>` (matches the `cryptid_kind()`/`quest_shrine_kind()` pattern).
3. **`EntitySnapshotDto` gains** (all `#[serde(default)]` where optional):
   - `#[serde(default)] pub npc_phase: Option<u8>` — `0` = Dormant, `1` = Active/Pilgriming, `2` = Awakened (Watchman combat), `3` = Respawning-collapsed (dead post). Same convention as `cryptid_phase`.
   - The label server-side: `label: Some(npc.name())`.
4. **`SelfHudState` gains:**
   ```rust
   /// Bitmask of discovered quest shrines (bit i = QuestShrineKind::ALL[i]).
   #[serde(default)]
   pub discovered_shrines: u8,
   /// Grove Resonance active (2+ full-blessing bits set, §4).
   #[serde(default)]
   pub grove_resonance: bool,
   ```
5. **Minimap wire (the decision, lowest bandwidth):** **reuse `MinimapPointDto` with per-viewer gating.** In the `RadarAndLeaderboard` broadcast, the server appends one `MinimapPointDto { tile_x, tile_y, kind: EntityKind::QuestShrine(k), team: 0 }` per shrine **only when the receiving player's `discovered_shrines` bit `i` is set** (discovery per §3.1). Zero new DTO, zero new message: at most 5 extra points × 8 bytes per player per 0.5 s broadcast, and *nothing* is sent for undiscovered shrines — secrets stay secret on the wire (Q7/R5). A `shrine_positions` snapshot field is explicitly **rejected**: it would broadcast all 5 positions unconditionally (a leak) or duplicate the gating that minimap points already carry. `WorldNpc` points are additionally appended per-viewer: the Pilgrim always (it's visible world life, team 0), the Watchman **only after the viewer has discovered its watchpost** (bit 0 of `watchman_seen` per player, set within 8 tiles — §3.1).
6. **New `GameEventDto` variants** (living-world-gated, appended to the Loop 6 block):
   - `NpcDialogue { player_id: PlayerId, npc: WorldNpcKind, line: u8 }` — reply to every NPC commune/challenge (owning player only; `line` indexes the client's flavor table).
   - `PilgrimsTitheAccepted { player_id: PlayerId }` — reward granted (toast + HUD).
   - `WatchmanAwakened { x: f32, y: f32 }` — broadcast (map feed + boss bar mount).
   - `WatchmanDefeated { player_id: PlayerId, x: f32, y: f32 }` — broadcast; drives badge telemetry.
   - `ShrineDiscovered { player_id: PlayerId, quest: QuestShrineKind }` — owning player; drives the pin paint + almanac ledger (§3, §5).
   - `GroveResonanceGained { player_id: PlayerId }` / `GroveResonanceLost { player_id: PlayerId }` — owning player (ring fade in/out).
7. **`ClientMsg::Commune { shrine_id: EntityId }` is reused verbatim for both NPCs.** The parameter name is historical (a "shrine id" is just a target entity id); the server routes by entity kind: `QuestShrine` → quest path, `WorldNpc(MossboundPilgrim)` → dialogue/Tithe path (§1.3), `WorldNpc(HollowedWatchman)` + Dormant → duel challenge (§2.3). No new verb, no new gating arm — the existing capability-gated match arm in `ws.rs` already matches `Commune`. **Wire-compat:** zero new input verbs.
8. **Serialization round-trip test** `world_npc_roundtrip`: JSON + MessagePack for `EntityKind::WorldNpc(_)`, `SelfHudState` with/without `discovered_shrines`/`grove_resonance` (old-wire compat: a payload without them deserializes), all 6 new `GameEventDto` variants.

### 1.2 Sim (`crates/sim`)

1. **New module `crates/sim/src/world_npcs.rs`** — the World NPC director:
   ```rust
   pub struct NpcState {
       pub kind: WorldNpcKind,
       pub entity_id: EntityId,
       pub x: f32, pub y: f32,
   }
   pub struct WorldNpcDirector {
       pub npcs: Vec<NpcState>,                  // exactly 2: Pilgrim + Watchman
       pub pilgrim: PilgrimBrain,                // §1.3
       pub watchman: WatchmanState,              // §2
       pub commune_cd: BTreeMap<PlayerId, u64>,  // shared 30-tick rate limit (W10)
       pub tithe_used: BTreeMap<PlayerId, u8>,   // 0/1 once per match per player (W10)
       pub watchman_seen: BTreeMap<PlayerId, u8>,// bit 0: discovered the post (per viewer)
       pub challenge_locked: bool,               // one duel at a time (§2.3)
   }
   ```
   **`state_hash` (FNV-1a, BTree order):** all npc ids/kinds/positions, the Pilgrim path index + pause timer, the full Watchman state, and every per-player map (commune_cd, tithe_used, watchman_seen, challenge_locked). Required by the golden determinism gate (W4).
2. **`EntityBody::WorldNpc { kind: WorldNpcKind }`** in `entities.rs` — a unit variant mirroring `EntityBody::QuestShrine`. HP `1/1` while dormant/pilgriming (indestructible by construction — nothing targets it, W3); the Awakened Watchman's HP is **director-owned** (`WatchmanState.hp`, §2.4), not entity HP, so damage routing is a dedicated path (§2.4) and no generic damage site needs a kind check.
3. **Placement (`World::new`)**, dedicated stream `Rng::new(seed ^ 0x5EED_7E7C)` (W4 — a *new* constant; the shrine stream `0x5EED_5E5A` and legacy scatter order are byte-untouched):
   - **Pilgrim**: spawns at the Drowned Bell's tile center (`world.quests.shrines[0]` — the pilgrimage starts at a shrine by construction, zero RNG draws for the start point).
   - **Watchman**: one draw `next_range(95, 116)` for `tx`, one `next_range(135, 156)` for `ty`, then `find_free_tile_near(tx, ty, 4)` (fallback clamp `(95..115, 135..155)` per the task band) → tile center. **Seed-stable watchpost**: the same seed always yields the same post.
   - Spawn cost: 2 `alloc_entity` calls at `World::new` — no per-tick allocation.
4. **`step_1hz` director scan** (piggybacked on the existing 1 Hz tick, `tick % 30 == 0`, beside `QuestDirector::step_1hz`): proximity discovery for all humans — distance from each human sprout to each shrine (≤ 6 tiles → set `discovered_shrines` bit, emit `ShrineDiscovered` once) and to the Watchman post (≤ 8 tiles → set `watchman_seen` bit 0, no event — the pin simply appears, Q7). Cost: ≤ (humans × 7) distance checks per second — the same order as the existing Q-4 scan. Plus the Pilgrim pause timer (§1.3) and the Watchman respawn timer (§2.6) tick down here.

### 1.3 The Mossbound Pilgrim — deterministic pilgrimage loop

**Identity:** a moss-shrouded, staff-carrying wanderer of Leshy's grove, eternally walking the shrine circuit. Pure world life — an escort-free, faction-free landmark that teaches the map (Pillar 4: discoverability).

**Movement (deterministic):**
- The Pilgrim walks the 5 shrines **in roster order Q-1 → Q-2 → Q-3 → Q-4 → Q-5 → Q-1 …** using the existing **throttled A\* pathfinding queue** (`pathfind.rs`, binary min-heap, Chebyshev heuristic) — the same path system bots use, with **path cached and traversed across ticks** (never re-computed per tick; AGENTS §5.4 rule 4).
- Speed: **96.0 u/s** (a slow, readable walk — 0.53× `WALK_SPEED`; a player can always catch up on foot).
- On arrival within **1.5 tiles** of a shrine: pause **180 ticks (6.0 s)** (`pilgrim.pause_ticks: u16`, decremented in `step_1hz`), then re-path to the next shrine. Pause + path index are hashed (W4).
- `blocks_tiles() == false`, `radius() = TILE_SIZE * 0.5`, no collision push (players walk through; W3).

**[F] Commune (dialogue):** within **2.5 tiles** (`TILE_SIZE * 2.5`, matching `COMMUNE_RANGE`), pressing [F] sends `Commune { pilgrim_entity_id }`. Server (rate-limited 30 ticks, shared cooldown with shrines so a player can't shrine-spam then instantly tithe):
- Emits `NpcDialogue { player_id, npc: MossboundPilgrim, line }` — `line` cycles 0..3 through the client's flavor table (§6.2), deterministically `(tick / 900) % 4` so the same moment shows the same line to everyone (no RNG).
- **Reveal:** if the player has *not yet discovered* the next un-visited shrine on the Pilgrim's current leg, the dialogue line hints at it (flavor only — no coordinates, no verb; Q7). This is pure client flavor from `line` + the player's local `discovered_shrines` state — zero server logic.

**Pilgrim's Tithe (once per match per player):**
- On commune, if the player holds **≥ 25 Wood and ≥ 15 Biomass** and `tithe_used[player] == 0` and the Pilgrim is **paused at a shrine** (the Tithe is offered only at a place of power — a soft "follow the Pilgrim" quest loop), the server deducts the resources and grants, all at once:
  1. **One non-cursed Relic** granted into the player's empty relic slot (reusing the `03` §1.1 rarity roll — Rare .60 / Epic .30 / Legendary .10 — **filtered to `cursed() == false`** and re-rolled on a cursed draw; 8 of the 16 relics are non-cursed so the roll terminates fast). If the relic slot is occupied, the Tithe is refused with a `Notice` ("Your hands are full — the forest keeps its gift."). No 17th `RelicId` exists (Q9 / the 60-entry book is untouched); this is the existing roll plus a filter.
  2. **+200 XP** (`world.grant_xp_to(player_id, 200)`).
  3. **Energy Regen buff, 60 s (1800 ticks):** `+6.0 energy/s` while active (a `pilgrim_boon_until: Option<u64>` on the `Player` struct, hashed; at 100 max energy this is a full refill window, matching the Charm band's 90 s/2 HP/s scale — W6). HUD: the energy bar gets a faint golden shimmer while the boon is live.
  4. `PilgrimsTitheAccepted { player_id }` + `ParticleBurst` (16, "pollen", accent `"#d9c48a"`) + `SoundCue "upgrade"` + `FloatingText "✦ The Pilgrim's Tithe"` in the accent.
- `tithe_used[player] = 1` — **once per match per player** (survives death; the forest remembers its debt). Bots: never (W5).
- Idempotency: the `tithe_used` flag flips *inside* the same rate-limited commune turn, so a replayed frame is a no-op (W10).

---

## 2. The Hollowed Watchman — secret optional duel boss

**Identity:** a rusted, hollow iron sentinel asleep at a border watchpost in the far south. The map's hardest optional fight: a "Site of Grace + secret boss" anchor that rewards mastery, not progression.

### 2.1 Fixed seed-stable watchpost
- Tile band **`tx 95..115, ty 135..155`** (drawn via `next_range(95, 116)` / `next_range(135, 156)`, `find_free_tile_near(_, _, 4)`, §1.2 item 3 — seed-stable, in the far-south border region, far from all 5 shrine bands so it never collides with quest flow).
- The post renders as a collapsed watch-tower silhouette (procedural canvas, W1) with the Watchman kneeling dormant at its base.

### 2.2 Dormant (neutral) state
- `npc_phase = 0`. Neutral, untargetable, un-damageable (W3). No wave-director registration (W7). A faint blue lantern glow pulses at 0.25 Hz — visible from ~12 tiles, the only advertisement (Q7: discoverability, not instruction).
- **Discovery:** within **8 tiles** (1 Hz scan, §1.2 item 4) the player's `watchman_seen` bit sets → the Watchman minimap point starts broadcasting to that viewer (§1.1 item 5) and the [F] prompt appears (§6.2).

### 2.3 Challenge via [F]
- Within **2.5 tiles**, [F] sends `Commune { watchman_entity_id }`. Server: if `phase == Dormant` and `!challenge_locked`:
  1. `challenge_locked = true` (one duel at a time per match; W10 — a second challenger within the duel gets a `Notice` "The Watchman already has a challenger.").
  2. **Awaken transition (3 s / 90 ticks, `phase → 1` "rousing"):** `TelegraphPainted { kind: TELEGRAPH_RING (1), x, y, radius: 6.0 * TILE_SIZE, fill_secs: 3.0 }`, `SoundCue "thunder"` (existing synth), the lantern flare `ParticleBurst` (24 sparks, `"#cfe8ff"`), and `NpcDialogue { line: 0 }` — *"The Watchman's Oath: none shall pass untested."*
  3. On transition end: `WatchmanAwakened { x, y }` broadcast, `phase → 2` (Awakened).

### 2.4 Awakened boss combat (server-authoritative, boss-theatre compliant)
- **HP: 1,400**, tracked in `WatchmanState.hp` (director-owned, §1.2 item 2). The challenger — and *only* the challenger — may damage it: `perform_primary_action` / projectile hits route to a dedicated `watchman_take_damage(dmg)` when the target entity is the Awakened Watchman (a single, contained match arm in the existing damage dispatch; no generic site changes). Non-challenger damage (turret, police, other players) is **ignored** — this is a duel (W3/W6; it also guarantees turret AI never beelines to it, because it is not in any target list).
- **Client boss bar:** on `WatchmanAwakened`, the client mounts the top-center boss bar (the existing boss-theatre UI component) for `EntityKind::WorldNpc(HollowedWatchman)`, driven by the snapshot's `hp`/`max_hp` — since the entity's HP is director-mirrored into the entity each tick while Awakened (below). `EntityKind::is_boss()` is **not** extended (W3: extension would make every existing boss-path — alerts, wave director greps, minimap BOSS_KINDS — treat it as a wave boss; the client instead adds `WorldNpc`-Awakened to its own boss-bar predicate).
- **The two telegraphed attacks (Three-Tell Rule, integer-tick windows — M5):**
  - **AoE Slam** — every **5.0 s (150 ticks)** while a challenger is within 4 tiles: `TelegraphPainted { kind: TELEGRAPH_RING (1), radius: 3.5 tiles, fill_secs: 1.2 }`, then 110 damage + 300 u/s radial knockback (the existing `moveBy` knockback impulse path) to every sprout inside the radius. Windup ticks stored as `BossTheatreDto::tell_ticks` on the entity snapshot (`boss_theatre` projection), exactly like existing bosses.
  - **4-Way Sawblade Spin** — every **8.0 s (240 ticks)** regardless of distance: `TelegraphPainted { kind: TELEGRAPH_CHARGE (3), radius: 5.0 tiles, fill_secs: 2.0 }`, then 4 `ProjectileKind::BossSawblade` projectiles fired along the cardinal axes at **260 u/s**, 45 damage on hit, 3.0 s lifetime. Reuses the existing sawblade projectile kind, collision, and renderer — zero new projectile code.
- **Movement:** stationary (it guards the post). Turn-to-face the challenger only.
- **Cadence:** both attacks are tick-timer driven (`slam_cd_ticks`, `spin_cd_ticks` on `WatchmanState`, hashed); deterministic, no RNG (W4).

### 2.5 Victory rewards (all at once, at lethal damage)
- **Guaranteed `EntityKind::PowerCore(PowerCoreKind::Overdrive)` drop** at the post (`alloc_entity` at the Watchman's position, `ttl` per the existing core rules; **with `power_cores_live += 1`** — the live-core accounting invariant that Q-1 stage II consumes against).
- **One non-cursed Relic** granted into the killer's empty relic slot (the §1.3 rarity roll + cursed filter; refused-with-Notice if the slot is full, same as Tithe).
- **+800 XP** (`grant_xp_to`), **+100 Carbon Credits** (`p.credits += 100.0`).
- `WatchmanDefeated { player_id, x, y }` broadcast + kill-feed line ("{player} kept the Watchman's Oath") + `ParticleBurst` (32 embers, `"#cfe8ff"`) + `SoundCue "boss"` (existing synth).
- **Secret Trophy Badge `trophy_secret_hollow_duel` ("Watchman's Oath")** — routed through `MatchDiscoveries.secret_quests` at match end (§5.2, the exact `QuestCompleted` → `accumulate_discoveries` → once-ever `INSERT OR IGNORE` path from `06` §5.3, driven here by `WatchmanDefeated`).

### 2.6 Defeat / despawn / respawn
- If the Watchman's HP reaches 0: rewards (§2.5), `remove_entity`, `challenge_locked = false`, `respawn_in: 3600 ticks (120 s)` on `WatchmanState` (ticked in `step_1hz`).
- On respawn: re-`alloc_entity` at the **same fixed post** (seed-stable coordinates cached in `WatchmanState`), `phase → 0` (Dormant), full 1,400 HP, lantern re-lit. The badge is once-ever; **the duel itself is repeatable** every 120 s (the PowerCore/Relic/XP/Credits rewards repeat — this is a farmable world boss gated by its 120 s cooldown and its difficulty, exactly like existing boss respawns; W6 holds because 1,400 HP at mid-match damage output is ≥ 30 s of focused combat).
- If the challenger dies or leaves > 12 tiles for > 90 ticks: the duel **resets** — HP restores to full, `phase → 0` after a 1 s collapse animation, `challenge_locked = false`, no rewards. (Anti-cheese: no chip-and-run.)

---

## 3. Minimap Site-of-Grace pins

**Discovery rule (server-authoritative, per player per match):**
- `Player.discovered_shrines: u8` — bitmask, **bit `i` = `QuestShrineKind::ALL[i]`** (DrownedBell=bit 0 … WeepingFont=bit 4). Survives death. Hashed in `state_hash`. Bots: never discover (W5 — no pins on bot HUDs; irrelevant anyway, but keeps the arena hash clean... note: bots' zero-mask contributes nothing to the hash, so the arena test is unaffected).
- A bit is set when either:
  1. **Proximity:** the player's sprout comes within **6 tiles** (`6.0 * TILE_SIZE`) of a shrine (1 Hz scan, §1.2 item 4), **or**
  2. **Commune:** the player's first commune at that shrine (`commune()` sets the bit unconditionally on any non-rejected commune — commune range 2.5 tiles ⊂ discovery range, so this is a belt-and-braces path for fast movers between 1 Hz scans).
- First set of each bit emits `ShrineDiscovered { player_id, quest }` (owning player; pin paint + ledger, §5.3). Idempotent — the bit guard makes replays no-ops (W10).
- Mirrored to `SelfHudState.discovered_shrines` (§1.1 item 4) for the HUD glyph row (§6.2).

**Wire (the chosen representation — §1.1 item 5):** discovered shrines ride the existing `RadarAndLeaderboard.minimap_points` (team 0), gated per-viewer by the bitmask. Undiscovered shrines are never sent. **Rejected alternative:** `shrine_positions: Vec<(QuestShrineKind, u16, u16)>` on `SelfHudState`/`Welcome` — either leaks all 5 positions (breaks Q7 secret-keeping) or duplicates the per-viewer gating that minimap points already implement, at higher per-tick bandwidth (a full array in every 30 TPS snapshot vs. ≤5 points in a 0.5 s broadcast). **`MinimapPointDto` + per-viewer gating wins on both bandwidth and secrecy.**

**Client (`client/js/minimap.js`):**
- In `update()`'s point loop, add a branch: `kind === "QuestShrine"` (the serde unit-variant name — the exact string `QuestShrine(DrownedBell)` **does not** serialize that way; `EntityKind` is a serde enum, so `kind` arrives as the tagged object/string of the variant — **implementation note for the worker:** confirm the exact wire shape of `EntityKind::QuestShrine(k)` in JSON (internally-tagged `{"QuestShring":...}`-style) vs. MessagePack and normalize in the existing `kind`-string extraction helper that already maps `PowerCore`/`Cryptid` variants for the minimap; if no such normalization exists, add a tiny `parseKind(raw)` helper returning the bare variant stem, e.g. `"QuestShrine"`, plus the inner kind) — then draw a **golden/accent diamond pin**:
  - `this._diamond(ctx, x, y, 2)` in the shrine's accent color (`#7fd4d9`/`#4a7c2f`/`#808080`/`#cfe8ff`/`#9acd32` — the same per-kind accents `almanac.js`'s `SECRET_QUESTS` already carries), with a 1 px `#ffd700` outline.
- In `_loop()` (the animated overlay pass), add `_shrineHalo(ctx, x, y, accent, now)` — a slow 2.4 s breathing ring, modeled exactly on `_groveHalo` (radius 2 + 3·t, alpha 0.8 → 0.3), colored the shrine accent with a faint gold echo ring — the "Site of Grace" feel. The halo list is populated in `update()` from the discovered-shrine points (and pruned when the point disappears).
- The **Watchman post pin** (after `watchman_seen`): a cold-iron `#8a9bb5` diamond with a static lantern dot; while Awakened, it reuses the `_bossRing` overlay (already in the file).
- Update `MINIMAP_TITLE` legend: append `"· ◆ Accent: Discovered Shrine"`.
- **No new DOM nodes** — all pin drawing is inside the existing `#minimap-canvas` (W9: the bounding-box audit set is untouched by construction).

---

## 4. Grove Resonance

**Rule:** while a player has **2 or more full Quest Blessings** active (the low 5 bits of `Player.blessings` — Echo bits at 5..9 do **not** count; researcher decision recorded: full pilgrimages only, so the 50% Echo cannot shortcut Resonance), the player gains:

| Effect | Value | Exact wiring site |
| :--- | :--- | :--- |
| Max HP | **+8%** | the max-HP computation for Sprouts (where `sprout_class.base_stats().0` is scaled by GROVE pips/level modifiers) — applied **downstream** of the class stat, never by editing class tables |
| Regen | **+2 HP/s** | the existing per-tick Sprout HP regen site in `step.rs` (the same site the HearthCharm cluster regen uses) |
| Visual | subtle **golden-emerald ring** | client renderer: a 1.4 Hz breathing double ring (inner `#ffd700`, outer `#50fa7b`, alpha ≤ 0.35) at the sprout's feet in the entity render pass, driven by `SelfHudState.grove_resonance` for self and a snapshot flag for others |

- **Evaluated at 1 Hz** (the same director scan): `let n = (p.blessings & 0x1f).count_ones(); let active = n >= 2;` — on a false→true edge emit `GroveResonanceGained`, true→false emit `GroveResonanceLost` (owning player). The HUD/render flag mirrors `SelfHudState.grove_resonance` each snapshot.
- **Max HP grant semantics:** the +8% is recomputed each tick from the live blessing count — gaining a 2nd blessing immediately raises max HP (and current HP by the same delta, so the grant is a heal, not a cap raise); losing a blessing (impossible in-match since blessings never regress, but defensive) clamps current HP to the new max.
- Hashed: derived from `blessings` (already hashed) — no new hash fields needed; the 1 Hz edge state (`resonance_announced: bool` per player, hashed) prevents event replay.
- Bots can hold blessings? No — bots never commune (W5), so bots never resonate. Arena test unaffected.
- Balance: +8% max HP at Gaia-Titan 380 HP is +30 HP; +2 HP/s matches the HearthCharm band exactly (W6 — deliberately at, not above, the Charm ceiling).

---

## 5. Almanac polish & spawn grace

### 5.1 `Leshy's Avatar` top-10% band (`crates/server/src/almanac.rs`)

**The gap (direct evidence):** the module comment promises *"Leshy's Avatar top 0.5%, percentile-gated at read time"* but `band_for()` maps only the 5 threshold bands and `grove_band_and_trend()` returns the **stored** `grove_rank.band` — the Avatar band is never computed. **This spec implements it at the task's 10% figure** (task instruction overrides the stale comment; update the comment to "top 10%").

**Read-time computation (in `grove_band_and_trend`, no write-path change):**
```rust
// After the stored band is read:
let stored_rating: f64 = conn.query_row(
    "SELECT rating FROM grove_rank WHERE user_id = ?1", params![user_id], |r| r.get(0),
).optional().map_err(internal)?.unwrap_or(RATING_START);
let total: i64 = conn.query_row("SELECT COUNT(*) FROM grove_rank", [], |r| r.get(0))?;
let at_or_above: i64 = conn.query_row(
    "SELECT COUNT(*) FROM grove_rank WHERE rating >= ?1", params![stored_rating], |r| r.get(0),
)?;
// Top-10% gate: this user is in the top decile of all rated players.
// (≥ is intentional: ties at the decile boundary all qualify; floor 1 avoids div-by-zero.)
let band = if total >= 10 && at_or_above * 10 <= total && stored_rating > RATING_START {
    "Leshy's Avatar"
} else { stored_band };
```
- **Read-time only**: `grove_rank.band` (the stored column) is **not** rewritten by the read path — the Avatar band is computed per `/api/almanac` response. The stored band keeps the 5-threshold semantics; `GROVE_BANDS` stays `[(&str, f64); 5]` and its comment gains `// Leshy's Avatar is read-time percentile-gated (07 §5.1), not a threshold`.
- `minimum_match` safeguard: `total >= 10` requires at least 10 rated players before anyone can be Avatar (a 1-player lobby is not a "top 10%").
- The rating number still never crosses the boundary — only the band string (the `rating_never_leaves_the_database` test keeps guarding this).
- **New test** `grove_band_avatar_top_decile`: seed 10+ users with staggered ratings, assert exactly the top decile reads `"Leshy's Avatar"` and the flush path still stores only 5-band values.

### 5.2 The 6th Secret Deed badge (`almanac.rs` + `almanac.js`)

**Server (`almanac.rs`):**
- `SECRET_TROPHY_IDS: [&str; 6]` — append `"trophy_secret_hollow_duel"` (index 5 → talisman bit 5; `earned_talismans_mask_for_user` extends to bits 0..5 with zero code change — `u8` holds it).
- Update the two `len()` assertions in tests (`migration_seeds_exactly_60_entries_and_16_trophy_slots`: `SECRET_TROPHY_IDS.len() == 5` → `== 6`; `secret_quests_grant_once_and_surface_in_secret_trophies`: `resp.secret_trophies.len() == 5` → `== 6`). **These are test-expectation updates accompanying a spec'd feature, not spec tampering (W8).**
- `MatchDiscoveries.secret_quests` + `flush_match_end` need **zero changes** — the slug rides the existing once-ever `INSERT OR IGNORE` path. `WatchmanDefeated` is accumulated in `ws.rs`'s `accumulate_discoveries`: `GameEventDto::WatchmanDefeated { player_id, .. }` → `acc.secret_quests.insert((uid, "trophy_secret_hollow_duel"))` (one match arm; the `06` §5.3 pattern).

**Client (`almanac.js`):**
- `SECRET_TROPHIES` gains `{ id: "trophy_secret_hollow_duel", quest: "HollowedWatchman", name: "Watchman's Oath", glyph: "quest_lantern", feat: "Rouse the border sentinel and keep the Oath" }`.
- New `SECRET_QUESTS.HollowedWatchman` entry (accent `"#8a9bb5"`, riddle-free — its `riddles` array holds the 3 dialogue lines from §2.3/§2.4, flavor only, no numbers — Q7).
- New `QUEST_GLYPHS.HollowedWatchman` SVG path (a lantern outline: a 24×24 hanging-lantern path with a cold-blue core) — used by both the badge plate (`almanacIconSvg` gains `quest_lantern`) and the duel dialogue portrait.
- The Secret Deeds row (`#almanac-secret-deeds`) automatically renders 6 veiled silhouettes — the loop is already data-driven over `SECRET_TROPHIES`.

### 5.3 Veiled entries show `"???"` — the tease-leak fix (`almanac.js` render())

**Direct evidence of the leak:** the current line
```js
const tease = row.teaser || row.discovered ? (info ? esc(info.tease) : "") : (info ? esc(info.tease) : "Not yet encountered.");
```
renders `info.tease` in **both** branches — every veiled entry leaks its riddle line. **The fix:**
```js
const tease = row.discovered
  ? (info ? esc(info.tease) : "")                       // discovered: quip/tease as epigraph
  : row.teaser
    ? (info ? esc(info.tease) : "")                     // near-miss teaser only: the one-line riddle
    : "Not yet encountered.";                           // fully veiled: no text, name stays "???"
```
- Fully-veiled rows (no teaser flag) render name `"???"` (already correct) and **no tease text at all** — the entry is a silhouette plus `"Not yet encountered."`. Only the server's `teaser: true` near-miss rows (category-touched, `06` §5.4 rule) reveal the one-line riddle, exactly as `03` §5.4 specifies. Riddle text remains pure client data (unchanged).

### 5.4 Shrine Discovery ledger (Almanac)

- **Persistence:** the existing `almanac_counters` table (06 §5.1) — **no new table** (schema isolation tests untouched). Key scheme: `"shrine_" + quest_entry_id` per shrine — keys `shrine_drowned_bell`, `shrine_antler_gate`, `shrine_ash_kiln`, `shrine_storm_stone`, `shrine_weeping_font` — value = lifetime discovery count (0 or 1 per match, so lifetime = number of matches in which that shrine was discovered).
- **Accumulation (`ws.rs` `accumulate_discoveries`):** `GameEventDto::ShrineDiscovered { player_id, quest }` → `acc.counters[uid]["shrine_" + slug_stem] += 1` (the slug stem from `quest.entry_trophy()` minus the `trophy_secret_` prefix — or a direct match on `QuestShrineKind` → stem; one match arm).
- **Render (`almanac.js`):** a new **"Shrine Discoveries"** ledger strip below the Secret Deeds row (inside the existing Almanac modal DOM — no new top-level containers, W9): 5 accent-tinted dots (one per shrine), each lit when the ledger shows a lifetime discovery, with a tooltip of the shrine's flavor name once *any* discovery exists and `"???"` before. Fed by a new read: extend `AlmanacResponse` with `#[serde(default)] pub shrine_counters: Vec<(String, u32)>` (the 5 stems + lifetime counts, one `SELECT` in `almanac_response`), `#[serde(default)]`-guarded for old-client/new-server skew.
- Zero-P2W: pure cosmetic feat data, no SKU, no wallet column (W2 — the `almanac_counters` isolation tests keep passing since no new table is added).

### 5.5 Spawn grace (`spawn_grace_ticks: u16`)

**Sim (`entities.rs` + the damage dispatch in `step.rs`):**
- `EntityBody::Sprout { ... }` gains `spawn_grace_ticks: u16` — set to **150** (5.0 s at 30 TPS) at every spawn **and respawn** (both the `add_human_player`/`add_bot_player` entity creation and the bot respawn path in the bot AI), decremented once per tick in the sprout status tick, floor 0. Hashed (part of the entity body hash).
- **Blocked while > 0 (the exact damage-source list — task wording: "damage from bot turrets/projectiles"):**
  1. **Bot-owned turret fire** — Eco-Turret/Seed-Mortar/PoliceOfficer projectiles whose `owner_id` belongs to an `is_bot` player: the projectile-hit damage site returns early when the target's grace > 0.
  2. **Lumberjack-faction projectiles and melee** — `Projectile.hostile == true` (the flag's exact existing semantics: "shot by a lumberjack-faction entity") and lumberjack melee swings: same early return.
  3. **Not blocked:** challenger Watchman damage (it can only hit the challenger, who consented — §2.4; note the duel cannot start against a grace-shielded camper because the challenge requires [F] within 2.5 tiles while *Dormant*, and grace expires in 5 s), climate/environmental ticks (acid rain — the world is the world), and **human PvP melee** (the task scopes grace to "bot turrets/projectiles"; researcher decision recorded: PvP stays live so grace cannot be used as an aggression window — a fresh spawn cannot *deal* player-targeted damage either, see below).
- **Grace ends early on aggression:** the player's own outgoing damage (any melee swing or structure placement whose damage lands on another sprout/lumberjack) zeroes `spawn_grace_ticks` at the outgoing-attack resolution site (one line: "attack breaks the shield"). This closes the "spawn-then-instakill" exploit while keeping the protective intent.
- **Client:** the energy-bar shimmer pattern (§1.3) is reused: a soft white-gold pulse outline on the HP bar while `EntitySnapshotDto` carries grace. Add `#[serde(default)] pub spawn_grace: bool` to `EntitySnapshotDto` (self and others — other players' grace visible as a faint ring, readable "don't waste shots" feedback).
- **Arena test note (W5):** bots spawn with grace too (uniform rule) — the 3,000-tick test's first 150 ticks of lumberjack-vs-bot damage change slightly. **The spec's test obligation:** re-run `headless_bot_arena_3000_ticks` and confirm its assertions (`lumberjacks_killed > 10` etc.) still pass — the first 5 s of a 100 s arena is 5% of the window; wave escalation at later ticks dominates, so the assertion margins hold. If a worker observes a failure, the fallback is bots-only grace exemption (`is_bot → grace = 0`), recorded here as the sanctioned fallback, not a first choice (uniform rules are cheaper to verify).
- **Determinism:** pure tick-count state, hashed, no RNG (W4).

---

## 6. Client changes (`client/js`)

### 6.1 `minimap.js` — pins & halos (§3)

### 6.2 `main.js` + renderer + dialogue

- **[F] target unification:** the existing nearest-`QuestShrine`-within-2.5-tiles prompt (06 §7.2) extends to the nearest interactable of {`QuestShrine`, `WorldNpc(MossboundPilgrim)`, `WorldNpc(HollowedWatchman)` + Dormant}: prompt text `"[F] Commune"` / `"[F] Speak"` / `"[F] Challenge the Watchman"`. One `Commune { shrine_id }` send for all three (§1.1 item 7).
- **Pilgrim dialogue:** reuses the 06 §7.2 dialogue overlay (silhouette + line + no pips): the Pilgrim silhouette is a procedural staff-and-cloak canvas path in `"#d9c48a"`; `NpcDialogue` lines from a 4-entry flavor table (riddle-free, Q7).
- **Tithe toast:** on `PilgrimsTitheAccepted`: full-width banner 3 s (`"✦ The Pilgrim's Tithe — blessed"`), `upgrade` synth cue, energy-bar shimmer for the 60 s boon.
- **Watchman:** on `WatchmanAwakened`: mount the boss bar (§2.4), camera shake 0.4 s; telegraphs render through the existing decal layer (`TELEGRAPH_RING`/`TELEGRAPH_CHARGE` — already implemented for boss tells). On `WatchmanDefeated`: banner + badge toast via `AlmanacStore.onQuestCompleted`-style handler (`onWatchmanDefeated` → `load(true)` refetch so the 6th badge lights up — the exact 06 §7.1 pattern).
- **ShrineDiscovered:** toast `"✦ A shrine stirs from the fog"` in the shrine accent (no name — Q7 until communed; the minimap pin appears simultaneously) + the HUD glyph row (06 §7.2's blessing row container) gains a discovered-dot per bit.
- **Grove Resonance:** the golden-emerald foot ring in the entity render pass (§4); `GroveResonanceGained/Lost` → a small HUD chip beside the blessing row (inside the existing `.health-bars` bounding region, W9).
- **Spawn grace:** HP-bar pulse + faint white ring on graced sprouts (§5.5).
- **almanac.js:** §5.2 badge/glyph/table additions, §5.3 tease-leak fix, §5.4 ledger strip, `onWatchmanDefeated` handler.

### 6.3 Netcode gate

`Join`'s `features` array already includes `"living_world"` — all new verbs/events ride the existing gate; old clients ignore unknown fields/variants by serde default (06 §3 strategy).

---

## 7. Verification & test plan (10 items)

**Protocol (`green-tech-protocol`)**

1. **`world_npc_roundtrip`** — JSON + MessagePack round-trip: `EntityKind::WorldNpc(_)`, the 6 new `GameEventDto` variants, `SelfHudState` with and without `discovered_shrines`/`grove_resonance`, `EntitySnapshotDto` with and without `npc_phase`/`spawn_grace` (old-wire compat both ways).

**Sim (`green-tech-sim`)**

2. **`world_npcs_deterministic`** — two `World::new(seed)`: identical Watchman post tile, identical Pilgrim start; `state_hash` equal after 1,000 ticks with identical inputs (and the shrine stream untouched: shrine ids/positions byte-identical to a pre-change run of the 06 determinism test).
3. **`pilgrim_loop_and_tithe`** — assert the Pilgrim visits all 5 shrines in roster order with 6.0 s pauses; drive a human to the paused Pilgrim with 25 Wood/15 Biomass → Tithe grants a non-cursed relic (assert `cursed() == false`), +200 XP, the 1800-tick boon, `tithe_used` set; a second commune same match = no-op; a replayed `Commune` frame = no-op; slot-occupied = `Notice` + no deduction.
4. **`watchman_duel_lifecycle`** — challenge → 90-tick rouse → Awakened: 1,400 HP, challenger-only damage (turret/police/other-player damage ignored), slam every 150 ticks with ring telegraph, 4-way sawblade every 240 ticks; kill → PowerCore live count +1, non-cursed relic, +800 XP, +100 credits, `WatchmanDefeated`; reset-on-leave (12 tiles / 90 ticks → full HP, Dormant); 120 s respawn at the same tile.
5. **`shrine_discovery_and_resonance`** — walk within 6 tiles of each shrine → bits set + `ShrineDiscovered` exactly once each; commune also sets the bit; 2 blessings → max HP +8% (heal-equal delta) + 2 HP/s + `GroveResonanceGained`; drop to 1 blessing (synthetic) → event + clamp. Echo bits do not trigger resonance.
6. **`spawn_grace_protection`** — a graced sprout takes 0 damage from a bot turret projectile and a hostile lumberjack projectile; takes normal damage from human PvP melee; grace zeroes on the graced player's first outgoing hit; expires at tick 150; **`headless_bot_arena_3000_ticks` still green** (or the sanctioned bots-only fallback, §5.5).

**Server (`green-tech-server`)**

7. **`watchman_badge_flush`** — synthetic `WatchmanDefeated` → `accumulate_discoveries` → flush → `trophy_secret_hollow_duel` granted once-ever across two match_keys; `SECRET_TROPHIES` response lists 6 rows; `earned_talismans_mask_for_user` includes bit 5.
8. **`grove_band_avatar_top_decile`** — 15 seeded users, staggered ratings → exactly the top decile of `/api/almanac` responses reads `"Leshy's Avatar"`; no `rating` key anywhere (existing guard); `total < 10` → no Avatar band.
9. **`shrine_discovery_ledger`** — two matches with `ShrineDiscovered(AntlerGate)` → `almanac_counters["shrine_antler_gate"] == 2`; `AlmanacResponse.shrine_counters` lists 5 stems; schema-isolation and zero-P2W tests still pass (no new table).

**Playtest gate (`playtest_verify --mode=deep`, both viewports)**

10. — Drive: discover 2 shrines (pins + toasts), commune the Pilgrim, take the Tithe, challenge the Watchman (dormant → rouse telegraph → boss bar → defeat → badge), assert the blessing row / resonance chip / grace pulse cause **zero bounding-box overlaps** in the 12-selector audit at 1280×720 and 1024×768, and the Almanac shows 6 Secret Deeds with veiled entries rendering `"???"` + no tease text.

---

## 8. Implementation order (one writer per crate, parallelizable)

1. **`crates/protocol`** — `WorldNpcKind`/`EntityKind::WorldNpc`, DTO fields, 6 events, round-trip test 1. (No dependents broken; `#[serde(default)]` everywhere.)
2. **`crates/sim`** — `world_npcs.rs` (director, Pilgrim brain, Watchman state), `entities.rs` (`EntityBody::WorldNpc`, Sprout `spawn_grace_ticks`), `step.rs` (commune routing, damage dispatch arms, grace gate, resonance 1 Hz), `lib.rs` wiring, tests 2–6.
3. **`crates/server`** — `almanac.rs` (6th slug, len-test updates, Avatar band, shrine counters), `ws.rs` (`WatchmanDefeated`/`ShrineDiscovered` accumulation, minimap per-viewer gating), tests 7–9. *(Parallelizable with 4 after 2.)*
4. **`client/js`** — `minimap.js` pins/halos, `main.js` [F]-unification + dialogue/banners/chips, renderer silhouettes + rings, `almanac.js` badge/leak-fix/ledger; `node --check` all modules.
5. **`playtest_verify --mode=deep`** → commit.

Steps 1→2 are strictly ordered; 3 and 4 run in parallel after 2 (server owns `crates/server`, client owns `client/` — the one-writer-per-directory rule holds). `git commit` is gated on `playtest_verify` passing with `ok: true`, `issues: []`, `hudOverlaps: []` at both viewports (C10).

---

## 9. Disclosed design decisions & open questions (recorded, not silent)

1. **Watchman faction neutrality** — chosen: neutral `WorldNpc`, never wave-registered (W7), duel-scoped damage (§2.4). Rejected: lumberjack-faction membership (would drag turret AI, wave bookkeeping, and the `[BALANCE_BUG]` audit surface into an optional world boss).
2. **Shrine pin wire rep** — chosen: per-viewer-gated `MinimapPointDto` (§3). Rejected: `shrine_positions` array on SelfHudState/Welcome (leak or duplicate gating; higher 30 TPS bandwidth).
3. **Grace blocks PvP or not** — chosen: no (task scopes to bot turrets/projectiles; §5.5 records the anti-exploit outgoing-attack break). Fallback if playtesting shows spawn-camping: extend the block to PvP melee for the grace window.
4. **Avatar percentile tie semantics** — `>=` with `at_or_above * 10 <= total` (ties at the boundary qualify). A strict `<` variant halves tie bloat; either is defensible; the test pins the chosen one.
5. **Watchman repeat-rewards** — the duel repeats every 120 s with full rewards (§2.6). If balance review finds the PowerCore+Relic loop too farmable, the sanctioned tuning knob is the respawn timer (120 s → 240 s), *not* removing rewards.
6. **EntityKind wire shape for tagged variants in minimap points** — the worker must verify the exact JSON/MessagePack shape of `EntityKind::QuestShrine(k)`/`WorldNpc(k)` as it arrives in `MinimapPointDto.kind` (§3 implementation note) and normalize once; this is the single unspecified wire detail in this document.
