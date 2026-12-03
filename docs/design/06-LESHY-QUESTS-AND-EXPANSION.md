# 06 — Leshy's Quests & Expansion: Secret Quest Shrines, Blessings, Talisman Echoes & the Almanac Persistence Fixes

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 6 Synthesis (Open-World Secret Quest Shrines · Quest Blessings · Secret Trophy Badges · Talisman Echoes · Almanac persistence repair · lifetime counter ledger)
**Status:** **Authoritative specification.** Extends `01`–`05` additively. It binds the quest system to the *actual* code — the deterministic 30 TPS sim (200×200 tiles, `TILE_SIZE = 64.0`), the `biome_at(seed, tx, ty)` biome gate (`crates/sim/src/cryptids.rs`), the entity slot-arena (`crates/sim/src/entities.rs`), SQLite `002_almanac.sql` + `almanac.rs` (sole writer of the Almanac family), the WS event-accumulation path (`crates/server/src/ws.rs`), and `client/js/almanac.js` (riddle text is pure client data per `03` §5.4 riddle contract) — and is written to be executed milestone-by-milement without further design decisions.
**Inputs:** `01-DIAGNOSIS-AND-PILLARS.md` (Pillars 4–5: discoverability, not instruction), `02-CHAIN-MECHANICS-AND-MASTERY.md` (GDL-1, parry window, energy regen), `03-COLLECTIBLES-AND-ASSETS.md` (Relic Frame, `AlmanacDiscovery` flush, 60-entry book, 16 trophies, Charm band, R1/R5/R7 invariants), `04-LORE-EVENTS-AND-JUICE.md` (climate event transitions, `ClimateBanner`), `05-INTEGRATION-AND-RUBRIC.md` (C1–C10 compatibility contract, living-world feature gate, zero-P2W audits).
**Feeds:** implementation workers (Rust `crates/protocol`, `crates/sim`, `crates/server`; client `client/js/*`), the playtest gate, and the final release audit.

---

## 0. Scope & Non-Negotiable Invariants

This document adds an **Elden-Ring-style open-world secret-quest layer** to the living world: 5 fixed shrines whose positions are pure functions of the world seed, 3-stage cryptic riddle dialogues resolved server-side, match-scoped **Quest Blessings**, permanent **Secret Trophy Badges**, and a cross-match **Talisman Echo** reward for players who have already earned a badge. It also specifies the **Almanac persistence fixes** — the missing `AlmanacDiscovery` emission sites and the lifetime counter ledger (`almanac_counters`) that make the existing 10×/25×/50× cryptid lifetime trophies and the jackpot trophy actually reachable.

| # | Invariant | Rationale / Enforcement |
| :--- | :--- | :--- |
| **Q1** | **Zero new binary assets (C8).** All shrine visuals are procedural canvas/SVG paths; all quest audio reuses the existing WebAudio synth voices. No PNG, no new files in `client/assets/`. | Phase-4 gate |
| **Q2** | **Zero-P2W (C7 / R7).** No SKU references, no wallet/ledger columns, no equip API, no purchase path anywhere in the quest layer. Every power effect is earned **in-match by play**; the only cross-match carryover (Talisman Echo, §2.3) is *chosen in-match by walking to a shrine* and costs nothing. | `no_sku_references_almanac_or_trophy_ids` + schema-isolation tests |
| **Q3** | **Neutral, non-blocking, non-targetable shrines.** Shrine entities ride the exact same wire/occupancy semantics as `EntityKind::Cryptid` — `blocks_tiles() = false`, no `is_structure()`/`is_lumberjack_faction()`/`is_boss()` membership. A*, `blocks_tiles()`, turret targeting, wave director, bot AI, and the anti-camp invariants are **untouched**. | C2/C3 gates + code review |
| **Q4** | **Determinism (C6).** Shrine placement reads a dedicated RNG stream (`seed ^ 0x5EED_5E5A`) so the existing scatter draw order is unperturbed; all quest state is per-player-per-match, integer-tick windowed, and fully hashed into `World::state_hash()`. Golden determinism and `headless_bot_arena_3000_ticks` stay byte-identical. | `cargo test -p green-tech-sim` |
| **Q5** | **Bots never commune.** No brain hooks, no quest interaction, no Q3 guardian spawn on bot stage-II entry — the 3,000-tick arena test's assertions and pacing remain bit-exact. | `headless_bot_arena_3000_ticks` |
| **Q6** | **Blessings are rule-flavored nudges, not power spikes (R1).** All numbers sit at or below the `CharmId` band (e.g. StagGrace walk +20% for 60 s); the strongest blessing is +12% and biome- or faction-gated. Blessings **survive death** — the shrine's gift belongs to the spirit, not the body. | balance review |
| **Q7** | **Discoverability, not instruction (R5 / Pillar 4).** Riddles describe *where/when*, never the trigger verb or its numbers; no HUD element advertises a shrine until the player is standing at one; the Almanac Secret Deeds row renders veiled silhouettes until earned. | design review |
| **Q8** | **`WALK_SPEED`/`SPRINT_SPEED` constants untouched (C1).** The Tidebinder multiplier is applied downstream of the constants, in the per-tick movement step. | `[NETCODE_BUG]` grep gate |
| **Q9** | **`TROPHY_IDS` is not extended.** The 16-trophy count is asserted in `almanac.rs` tests and the 60-entry book is unchanged; secret badges live in a separate `SECRET_TROPHY_IDS` list inside the same open-TEXT id space of `almanac_trophies`. | existing tests keep passing |
| **Q10** | **Idempotent under replay.** `ClientMsg::Commune` is rate-limited (30-tick cooldown) and stage transitions are monotonic (0→3, never regress), so a duplicated frame can never double-grant a reward. | test 3 |

---

## 1. The Five Secret Quest Shrines

Each shrine is a **fixed, world-placed neutral entity** whose position is a pure function of the seed. Each quest is a **3-stage dialogue**: pressing **[F] commune** advances a stage only when a deterministic, server-authoritative condition holds (§1.3). Stage state is **per-player-per-match** (bots never commune). Completing stage III grants the rewards (§1.4) and emits the trophy event.

### 1.1 The shrine roster

| # | Quest / Shrine | Region (tile band, seed-stable) | Visual silhouette (procedural canvas, 64×64 world-units tall) | Accent color |
| :--- | :--- | :--- | :--- | :--- |
| **Q-1** | **The Drowned Bell of Sadko** | North coastal rim: `tx 20..180, ty 3..7` (CoastalFringe by construction) | A cracked bronze bell half-sunk in a whale-rib arch; slow 4 s sway | `#7fd4d9` |
| **Q-2** | **Leshy's Antler Gate** | DeepGrove mid-north: `tx 60..140, ty 60..90` | Two mossy antlers arched into a gate; fireflies orbit at 0.5 Hz | `#4a7c2f` |
| **Q-3** | **Koschei's Ash Kiln** | SW interior block: `tx 30..90, ty 120..180` (seed-stable quadrant regardless of Ashen/Marsh label) | A ring of charred standing stones around a cold kiln mouth; ember particles | `#808080` |
| **Q-4** | **Perun's Storm Stone** | DeepGrove high-north: `tx 25..175, ty 12..28` | A granite thumb-stone wrapped in a frozen lightning bolt; sparks on approach | `#cfe8ff` |
| **Q-5** | **The Weeping Font** | SE interior block: `tx 110..180, ty 110..180` (always MarshHollows) | A moss basin fed by a weeping willow; droplet ripple rings at 1 Hz | `#9acd32` |

### 1.2 The riddles (client-side strings, 3 stages each)

Riddle text is **pure client data** — no mechanics, no numbers (the `03` §5.4 riddle contract). Riddles deliberately describe *where/when*, never the trigger:

- **Q-1 Drowned Bell**
  - I: *"The sea keeps every bell it swallows. Salt remembers the shape of thunder."*
  - II: *"The Tsar's tithe is not paid in words. Bring the sky's coin to the ring."*
  - III: *"One more toll and the tide gives back what it took. The sky must be weeping for it."*
- **Q-2 Antler Gate**
  - I: *"The forest does not open for the swift. It opens for the patient gardener."*
  - II: *"Circle me in green, seed by seed, and I will count them."*
  - III: *"What you planted, raise to fullness, and call the blossom-hour to witness."*
- **Q-3 Ash Kiln**
  - I: *"Death hides his needle where fire learns to be patient. Warm your hands on my grief."*
  - II: *"The kiln is fed by the burning ones. Silence one of the fire-carriers near my stones."*
  - III: *"Ash asks for ash. Fell the old wood in my yard, then speak."*
- **Q-4 Storm Stone**
  - I: *"The thunder god does not honor bravery. He honors timing."*
  - II: *"Turn their anger back at them, here, where the stone can see it."*
  - III: *"Stand your ground through the sky's complaint. Do not leave, do not run."*
- **Q-5 Weeping Font**
  - I: *"The marsh grieves in green. Grief loves company."*
  - II: *"Clear my banks of the choking mats. Five, no more, no less."*
  - III: *"The font only takes what was freely found. Offer the forest's keepsake — not one that holds you."*

### 1.3 Stage conditions (server-authoritative, all deterministic)

| Quest | Stage I (free commune) | Stage II trigger | Stage III trigger | Completion check site |
| :--- | :--- | :--- | :--- | :--- |
| **Q-1** | Commune at shrine | Commune while a live `EntityKind::PowerCore(_)` entity exists within **3.0 tiles** of the shrine → core consumed (`remove_entity`) | Commune while active climate event is `AcidRain` (or `ClimateCatastrophe`) and player is within **2.5 tiles** | `commune()` |
| **Q-2** | Commune | Commune when **≥6 saplings/trees owned by the player** exist in the annulus **2..4 tiles** around the shrine | Commune when **≥1 tree in that annulus is `TreeStage::Mature` or higher** AND active event is `GaiaBloom` | `commune()` (grid ring query, 0 cost — only on commune) |
| **Q-3** | Commune | **Kill any PyroSawyer within 12 tiles** of the shrine (a guardian PyroSawyer is deterministically spawned 8 tiles out when stage II is entered, guaranteeing availability; registered with `director.observe_count`), then commune | **Chop 3 trees within 10 tiles** of the shrine (counter incremented in `chop_tree` via position check), then commune | `commune()` + kill/chop hooks |
| **Q-4** | Commune | **≥5 parries landed within 6 tiles** of the stone this stage (hook at the `ParryLanded` resolution site in `step.rs`), then commune | **Attunement**: remain within **5 tiles** of the stone for **30 continuous seconds (900 ticks) during `AcidRain`**; leaving > 1.5 s (45 ticks) resets the timer; then commune | 1 Hz proximity scan (§4.2) |
| **Q-5** | Commune | **Harvest 5 `OvergrowthPatch` entities within 8 tiles** of the font (counter in `harvest_overgrowth`), then commune | Commune while holding a **non-cursed relic** (`relic_frame.relic`, `cursed() == false`) → relic consumed (slot cleared) | `commune()` |

**Stage-advance rules (all quests):**

- Commune is rate-limited to **1.0 s per player** (30-tick cooldown).
- Each successful advance replays the next riddle line to the owning player only.
- **Stage regressions never happen** — `stage[player][q]` is monotonic 0→3.
- **Stages survive death** — the state lives in the `QuestDirector`'s per-player maps, not on the entity.

### 1.4 Rewards per completed quest (all granted at stage III resolution)

- **+600 XP** (`grant_xp_to`, ≈1 level mid-curve), **+80 Carbon Credits**, `ParticleBurst` (20 particles, quest accent), `SoundCue "upgrade"`, map-safe `FloatingText "✦ [Quest name] — BLESSED!"`.
- **Quest Blessing** (match-scoped passive, §2.1) applied immediately.
- **Secret Trophy Badge** (permanent, §2.2) via the match-end flush (§5).
- Bots never commune; the Q-3 guardian PyroSawyer only spawns on **human** stage-II entry, so `headless_bot_arena_3000_ticks` is unaffected.

---

## 2. Quest Blessings, Secret Trophy Badges & Talisman Echoes

### 2.1 Quest Blessings — match-scored passives (the "talisman effect")

Stored as a **5-bit bitmask on `Player`** (`blessings: u16`, hashed in `state_hash`). Active from grant until match end; **survives death** (the shrine's gift, not the body's). Numbers deliberately sit at or below the `CharmId` band (e.g. StagGrace walk +20% for 60 s) so no blessing is a power spike:

| Blessing | From | Effect (match-long) | Numeric |
| :--- | :--- | :--- | :--- |
| **Tidebinder's Toll** | Q-1 | Move speed bonus while inside the Coastal Fringe ring (biome check at 1 Hz, applied in the movement input-normalization site) | **+12%** walk & sprint speed, CoastalFringe only |
| **Leshy's Patience** | Q-2 | Sapling growth acceleration at `spawn_sapling` | `growth_total × 0.80` (6.0 s → 4.8 s base) |
| **Kiln-Forged Bark** | Q-3 | Melee damage vs Lumberjack faction (melee + dash + EMP paths that deal melee damage) | **+12%** damage, rounded |
| **Storm-Touched** | Q-4 | Parry window extension + energy regen | parry window **7 → 9 ticks**; energy regen **+10%** |
| **Font's Purity** | Q-5 | Biomass yield multiplier in `harvest_overgrowth` and `chop_tree` biomass grant | **×1.20**, floor-rounded |

### 2.2 Secret Trophy Badges — permanent unlocks below the Almanac

5 new trophy slugs in a **separate** `SECRET_TROPHY_IDS` list. Do **not** extend `TROPHY_IDS` — the 16-trophy count is asserted in `almanac.rs` tests and the 60-entry book is unchanged:

```rust
pub const SECRET_TROPHY_IDS: [&str; 5] = [
    "trophy_secret_drowned_bell",   // Q-1
    "trophy_secret_antler_gate",    // Q-2
    "trophy_secret_ash_kiln",       // Q-3
    "trophy_secret_storm_stone",    // Q-4
    "trophy_secret_weeping_font",   // Q-5
];
```

They live in the existing `almanac_trophies` table (the id space is open TEXT), granted **exactly once** by `flush_match_end` (§5). The zero-P2W audit tests (`no_sku_references_almanac_or_trophy_ids`, schema isolation) continue to pass: no new table with wallet columns, no SKU touching `trophy_`.

### 2.3 Talisman Echo — cross-match reward for earned badges (the "equippable" slot)

On `Join`, the server loads the account's earned secret trophies (`get_almanac_response_by_user` → parse the 5 slugs) and passes a bitmask into `World::add_human_player` (new final parameter `earned_talismans: u8`). One **free commune at the matching shrine in any later match** instantly grants the same blessing at **50% strength** ("Echo") for that match — the player chooses which talisman to attune **by which shrine they walk to**. No shop, no equip API, no purchase path:

- **Echo strengths:** Q-1 +6% coastal speed · Q-2 `growth_total × 0.90` · Q-3 +6% vs Lumberjacks · Q-4 parry 7→8 ticks, +5% energy regen · Q-5 ×1.10 biomass.
- A full in-match completion of the same quest **replaces** the Echo with the full blessing (blessing bits are `max`, never toggled off).
- Guests (no account) simply get no Echo — anonymous matches stay fair.

---

## 3. Protocol changes (`crates/protocol/src/lib.rs`)

All additions follow the `05` §0 wire-compatibility strategy (serde defaults, living-world feature gating, exhaustive-match compiler checklist).

1. **`EntityKind::QuestShrine(QuestShrineKind)`** — new neutral variant, listed last. Update:
   - `kind_hash()`: `EntityKind::QuestShrine(k) => 1200 + (k as u64)`.
   - `blocks_tiles()` stays `false` (not in the match list — already the default).
   - `Entity::radius()`: falls into the existing `_ => TILE_SIZE * 0.5` arm.
   - `is_structure()` / `is_lumberjack_faction()` / `is_boss()`: `false` by omission.
2. **New enum `QuestShrineKind`** (serde unit-variant names `DrownedBell`, `AntlerGate`, `AshKiln`, `StormStone`, `WeepingFont`):
   - `const ALL: [QuestShrineKind; 5]`
   - `entry_trophy(): &'static str` → the 5 `trophy_secret_*` slugs (§2.2)
   - `name(): &'static str`, `accent(): &'static str` (the colors in §1.1), `blessing_bit(): u16` (1..16)
3. **`ClientMsg::Commune { shrine_id: EntityId }`** — new living-world input verb; routed through the existing `living_world_players` capability gate in `ws.rs` (added to the `DropRelic | BreakBargain | AcceptHybridEvo | UseSecondaryPower` match arm).
4. **New `GameEventDto` variants** (all living-world-gated automatically by `is_living_world_variant` — the "everything after the 7 legacy variants" rule; they are new, so they qualify):
   - `QuestDialogue { player_id, quest: QuestShrineKind, stage: u8 }` — reply to **every** commune (routed to the owning player's snapshot only; the client renders the riddle modal).
   - `QuestStageCleared { player_id, quest: QuestShrineKind, stage: u8 }`
   - `QuestCompleted { player_id, quest: QuestShrineKind }` — triggers the client toast + badge telemetry.
   - `LuckyStump { player_id }` — the jackpot counter fix (§6.2).
5. **`CryptidEvent` gains attribution:** add `#[serde(default, skip_serializing_if = "Option::is_none")] player: Option<PlayerId>`. Old clients ignore unknown struct-variant fields by serde default; the new server always fills it on reward resolution.
6. **`KillFeed` gains attribution:** same treatment — `killer_id: Option<PlayerId>` (all existing constructors updated; wire-compat kept by the default).
7. **`SelfHudState`**: `#[serde(default)] pub blessings: u16` (5 low bits) and `#[serde(default)] pub echo_ready: u16` (which shrines still offer a free Echo attunement this match) for the HUD glyph row.
8. **`EntitySnapshotDto`**: no new fields — the shrine rides the existing `label: Option<String>` (server sets `Some(shrine.name())`) and `kind`.

**Serialization round-trip tests:** add `quest_shrine_roundtrip` (`Commune` / `QuestDialogue` / `QuestCompleted` / `QuestShrineKind` over JSON + MessagePack) beside the existing protocol tests; add the 5 variants to any exhaustive-variant test.

---

## 4. Sim changes (`crates/sim`)

### 4.1 New module `crates/sim/src/quest_shrines.rs`

```rust
pub struct ShrineState {
    pub kind: QuestShrineKind,
    pub entity_id: EntityId,
    pub x: f32,
    pub y: f32,
}

pub struct QuestDirector {
    pub shrines: Vec<ShrineState>,                 // exactly 5, placed at World::new
    // per-player, per-match:
    pub stage:       BTreeMap<PlayerId, [u8; 5]>,  // 0..=3 per shrine
    pub commune_cd:  BTreeMap<PlayerId, u64>,      // last commune tick
    pub q3_chops:    BTreeMap<PlayerId, u32>,      // stage-II/III chop counter
    pub q4_parries:  BTreeMap<PlayerId, u32>,
    pub q4_attune:   BTreeMap<PlayerId, u64>,      // continuous ticks in radius
    pub q4_left_at:  BTreeMap<PlayerId, Option<u64>>,
    pub echoes_used: BTreeMap<PlayerId, u8>,       // per-shrine one-shot bitmask
}
```

- **Placement** at the end of `World::new` using a dedicated RNG stream `Rng::new(seed ^ 0x5EED_5E5A)` — zero perturbation of the existing scatter draw order, so existing determinism snapshots and bot behavior are byte-identical. Per quest: pick `tx, ty` uniform in the §1.1 band, then `find_free_tile_near(tx, ty, 6)` (any tile works — shrines are non-blocking; the search just avoids visually stacking on a rock), then `alloc_entity(EntityKind::QuestShrine(kind), tile_center, 1, EntityBody::QuestShrine { kind })` with `hp = 1, max_hp = 1`. Indestructible **by construction**: nothing targets neutral kinds, and melee target selection in `perform_primary_action` only picks trees/patches/Lumberjacks/enemy sprouts — verify with a test that a melee swing at a shrine is a no-op.
- **`state_hash`**: hash all shrine ids/kinds/positions and every per-player map (BTree order) into `World::state_hash` — required by the golden determinism gate.
- **`commune(&mut self, world, player_id, shrine_id)`** (called from `apply_client_msg`): validates player alive, `shrine_id` is a live `QuestShrine`, distance ≤ `TILE_SIZE * 2.5`, `tick - commune_cd >= 30`; then per-quest stage logic (§1.3 table), grants rewards/blessing bits, pushes `QuestDialogue` (+ `QuestStageCleared` / `QuestCompleted`) into `pending_events`, and handles the Echo path (`stage == 0 && player has echo bit && !echoes_used` → set 50% blessing bits, `echoes_used |= bit`, `QuestStageCleared { stage: 1 }`-style feedback).
- **1 Hz director scan** (`tick % 30 == 0`, inside `step` after climate): for each human player with Q-4 stage 2, check distance to the Storm Stone; maintain `q4_attune` per the 45-tick grace rule. Cost: ≤ (humans × 5) distance checks per second — negligible; the 3,000-tick arena test spends ~100 comparisons total (bots skip).

### 4.2 Hook sites in existing code (each is a 3–6 line call into `QuestDirector`)

| Site | File / function | Hook |
| :--- | :--- | :--- |
| PyroSawyer death near kiln | `kill_lumberjack(id, Some(player_id))` in `step.rs` | if killer's Q-3 stage == 2 and `dist(killer, kiln) <= 12 * 64` → advance stage (the killed PyroSawyer is the trigger; nothing despawns), emit `QuestStageCleared` |
| Guardian spawn | Q-3 stage-II entry | `spawn_lumberjack(EntityKind::PyroSawyer, kiln + 8 tiles at deterministic angle)` + `director.observe_count(PyroSawyer, 1)` (keeps wave bookkeeping honest — C2) |
| Tree chopped near kiln | `chop_tree` (killing-blow branch) | Q-3 stage-3 counter within 10 tiles |
| Parry landed | the `ParryLanded` resolution site in `step.rs` | if within 6 tiles of the Storm Stone and stage 2 → `q4_parries += 1` (cap at 5) |
| Overgrowth harvested near font | `harvest_overgrowth` | Q-5 stage-2 counter within 8 tiles |
| PowerCore consumed / relic offered | `commune()` itself | direct entity checks/consumption |

### 4.3 Blessing effect wiring (exact sites)

| Blessing | Site | Change |
| :--- | :--- | :--- |
| Tidebinder's Toll | movement speed application (where the `WALK_SPEED`/`SPRINT_SPEED` scale is applied in the per-tick sprout movement step) | `× 1.12` (or `× 1.06` Echo) when `biome_at(seed, tile) == CoastalFringe` and bit set; compute the biome at 1 Hz into a `Player`-cached `current_biome: u8` to keep the hot path branch-free |
| Leshy's Patience | `spawn_sapling` | `growth = growth * if full { 0.80 } else if echo { 0.90 } else { 1.0 }` |
| Kiln-Forged Bark | melee/dash/EMP damage computation against `is_lumberjack_faction()` targets | `dmg = ((dmg as f32) * (1.0 + bonus)).round() as u16` |
| Storm-Touched | parry activation (`parry_until = tick + 7`) | `+2` ticks full / `+1` echo; energy regen site `× 1.10` / `× 1.05` |
| Font's Purity | `harvest_overgrowth` biomass grant + `chop_tree` biomass | `× 1.20` / `× 1.10`, floor |

**Netcode note (Q8):** the `WALK_SPEED`/`SPRINT_SPEED` constants are untouched (playtest-gate netcode invariant #2) — the multiplier is applied **downstream of the constant**.

### 4.4 Determinism & anti-abuse invariants

- All stage/counter state is per-player-per-match and fully hashed; no wall-clock, no RNG after placement (the Q-3 guardian angle uses the dedicated shrine stream).
- Shrine entities are never damageable, never block paths, never count as structure/tree targets → wave director, bot AI, and anti-camp invariants are unaffected.
- `apply_client_msg(ClientMsg::Commune)` is idempotent under replay (rate limit + stage monotonicity), so a duplicated frame can never double-grant.
- Bots: zero quest interaction (no brain hooks), keeping `headless_bot_arena_3000_ticks` assertions and pacing bit-exact.

---

## 5. Server changes (`crates/server`)

### 5.1 Migration `crates/server/migrations/003_quest_counters.sql` (new file, idempotent)

```sql
-- Lifetime feat counters for the almanac family (03 §5.5 lifetime thresholds).
-- Cosmetic/feat layer ONLY: no FK or shared column with profiles/ledger/cosmetics.
CREATE TABLE IF NOT EXISTS almanac_counters (
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    counter_key TEXT    NOT NULL,   -- 'cryptid_01'..'cryptid_12', 'jackpot'
    value       INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, counter_key)
);
CREATE INDEX IF NOT EXISTS idx_almanac_counters_user ON almanac_counters(user_id);
```

Run in the same migration runner as 001/002 (replay-safe). **`almanac.rs` remains the only writer** (the module boundary is preserved — one writer per system).

### 5.2 `almanac.rs`

1. `MatchDiscoveries` gains `pub secret_quests: BTreeSet<(i64, String)>` (trophy slugs completed this match) and `pub counters: BTreeMap<i64, BTreeMap<String, u32>>` (per-match cryptid/jackpot deltas for the lifetime counters).
2. `flush_match_end`: after the discovery upserts —
   - `INSERT OR IGNORE INTO almanac_trophies` for each `secret_quests` slug (once-ever, same pattern as the existing grants);
   - `INSERT INTO almanac_counters ... ON CONFLICT(user_id, counter_key) DO UPDATE SET value = value + excluded.value` for each counter delta;
   - fix `evaluate_lifetime_trophies`: cryptid thresholds read `almanac_counters` (`cryptid("cryptid_01")` becomes a SUM over the lifetime table + this match's delta), and `trophy_fortunes_favorite` reads `counter_key = 'jackpot'` instead of the bogus `SUM(longest_chain)` (delete the dead `jackpot_total` / `let _ = jackpot_total;` block).
3. `AlmanacResponse` gains `pub secret_trophies: Vec<TrophyDto>` built from `SECRET_TROPHY_IDS` (same query pattern as `TROPHY_IDS`). No `rating` key ever crosses the boundary (the existing test keeps guarding this).

### 5.3 `ws.rs`

1. **Join:** when the session token resolves a `user_id`, fetch `get_almanac_response_by_user(uid)`, map earned secret-trophy slugs → a `u8` bitmask, pass to `world.add_human_player(..., earned_talismans)`. (Guests pass `0`.) A single read on Join is fine — it never runs in the 30 TPS loop.
2. **`ClientMsg::Commune` handling:** add to the capability-gated arm (with `DropRelic | BreakBargain | AcceptHybridEvo | UseSecondaryPower`).
3. **`accumulate_discoveries`** (the §6 fix core):
   - `GameEventDto::QuestCompleted { player_id, quest }` → `acc.secret_quests.insert((uid, quest.entry_trophy()))`;
   - `GameEventDto::LuckyStump { player_id }` → `acc.jackpots[uid] += 1` and `acc.counters[uid]["jackpot"] += 1`;
   - `CryptidEvent { phase: 2, player: Some(pid), kind }` → `cryptids_resolved[uid].insert(kind.entry_id())` and `cryptid_counts[uid][kind.entry_id()] += 1` and `counters[uid][entry] += 1`;
   - `KillFeed { killer_id: Some(pid), .. }` → replace the O(players) `resolve_user_by_name` lookup: `acc.zero_kills.remove(&uid)` directly (keep the name path as fallback for old-event compat).
4. **`flush_almanac_for_player`:** drain `secret_quests` and `counters` alongside the existing fields (the same `split_off(&user_id)` pattern).

---

## 6. Almanac persistence fixes — exact wiring of the missing `AlmanacDiscovery` events

All emissions follow **one pattern**: push `GameEventDto::AlmanacDiscovery { player_id, entry_id }` into `pending_events` **once per player per match**, guarded by a per-player seen-bitmask on `Player` (`cryptid_seen: u16`, `combo_seen: u16`, `fever_seen: u8`, `biomes_visited: u8` — all hashed). The owning-player routing + `accumulate_discoveries` + the match-end flush then do the rest with zero new plumbing.

### 6.1 Missing entry emissions

| Missing entries | Emission site (sim) | Trigger condition |
| :--- | :--- | :--- |
| `cryptid_01..12` | cryptid resolution site in `step.rs` (where `CryptidEvent { phase: 1 }` first-contact and `phase: 2` reward are emitted — the director's capture/contact resolution) and the charm-grant site in `cryptids`/`step.rs` | first per-player **contact** with a live cryptid of that kind (contact = within 8 tiles) **or** guaranteed-reward resolution; set `cryptid_seen` bit `kind as usize` |
| `hybrid_01..06` | `World::accept_hybrid_evo`, accept branch (after `*hybrid = Some(kind)`) | every accepted transformation (the per-match dedupe is inherent — one transformation per player per match, so no bitmask is needed; emit unconditionally) |
| `fever_01..06` | the climate-transition site in `step.rs` where `climate.update_event()` returns `Some(new_event)` (beside the `ClimateBanner` push) | on each event transition, loop `players` where `!is_bot` and the `fever_seen` bit for that event is clear → emit + set bit. Mapping: `GaiaBloom → fever_01`, `Cool → fever_02`, `SmogHaze → fever_03`, `AcidRain → fever_04`, `MegaLumberjackBoss → fever_05`, `ClimateCatastrophe → fever_06` |
| `combo_01..08` | `chains.rs` named-combo resolution site (each of the 8 chain archetypes already resolves through the chain ledger; at each resolution, emit for the chain owner with the `combo_0N` id) | first time per player per match that chain archetype N resolves; `combo_seen` bit N |
| `combo_09` (Secret — Biome Reader) | 1 Hz director scan (same sub-step as the Q-4 attunement) | player's `biomes_visited` (updated 1 Hz from `biome_at(seed, tile)`) reaches all 4 bits → emit `combo_09` |
| `combo_10` (Secret — Silent Grove) | 1 Hz director scan | player idle (`last_input` zero-vector) for **90 continuous ticks** within 5 tiles of a live `Cryptid(GhostSapling)` → emit `combo_10` |

### 6.2 Trophy-counter fixes (the lifetime ledger)

- **Cryptid lifetime counts** (`trophy_ember_wing`, `bearded_by_leshy`, `crowned_in_white`, `drowned_ledger`, `deathless_debtor`, `house_guest`, `choirbreaker`, `grave_gardener`, `star_seeder`, `beetle_baron`): per-match counts were only ever visible to `evaluate_lifetime_trophies`, making the 10×/25×/50× lifetime thresholds practically unreachable. **Fixed by the `almanac_counters` table (§5.1–5.2)** fed by the attributed `CryptidEvent` (§3 item 5).
- **Jackpot count** (`trophy_fortunes_favorite`): `harvest_overgrowth`'s stump-jackpot branch (all four reward arms + the relic-share arm) additionally emits `LuckyStump { player_id }` (one line per arm exit); `accumulate_discoveries` counts it (§5.3); the lifetime total comes from `almanac_counters["jackpot"]`, replacing the incorrect `SUM(longest_chain)` read.
- **Naturalist's Vow zero-kill tracking:** `KillFeed.killer_id` (§3 item 6) removes the display-name-resolution fragility (duplicate names silently disqualified the wrong player).
- **`zero_kills` seeding:** players start eligible only if inserted; keep the existing behavior but insert **every linked human on Join** (`acc.zero_kills.insert(uid)` at Join time) so the set semantics are explicit.

### 6.3 Disclosed open question

The `relic_*` / `strain_*` discoveries were **not** exhaustively confirmed as already wired end-to-end (this spec scopes the missing set to cryptid/hybrid/fever/combo). If any `relic_*` emission site is also absent, the same one-line-per-site pattern at the `RelicPickedUp` / `StrainCrossBred` resolution sites closes it.

---

## 7. Client changes (`client/js`)

### 7.1 `almanac.js`

- New exported table `SECRET_QUESTS` (5 entries: `{ id, name, accent, riddles: [i, ii, iii], blessing: { name, desc } }` — flavor only, no numbers).
- New `SECRET_TROPHIES` array (5 badges with procedural glyphs via the existing `almanacIconSvg` path set — add one `quest` glyph shape per shrine: **bell arc, antler curve, kiln ring, bolt, basin**) rendered in a dedicated `#almanac-secret-deeds` row **below** `#almanac-trophies`, headed `"✦ Secret Deeds — Leshy's Hidden Shrines"`.
- `load()` reads `res.data.secret_trophies` into `this.secretTrophies` (static fallback = 5 veiled rows).
- New handler `onQuestCompleted(quest)` → toast (`discoveryToastText`-style, deduped via `_seen`) + `load(true)` refetch so the badge lights up.

### 7.2 `main.js` + renderer

- **[F] commune**: keybind `F`; each snapshot, find the nearest `EntityKind::QuestShrine` within `TILE_SIZE * 2.5` of the local sprout → show a floating `"[F] Commune"` prompt (same pattern as the chop hint); on press send `{ type: "commune", shrine_id }`.
- On `QuestDialogue` event: open a minimal dialogue overlay (bottom-center, above the hotbar; reuse `.menu` modal styling): shrine silhouette (canvas path per kind), riddle line for the current stage, `stage/3` pips. Auto-dismiss after 12 s or on movement.
- On `QuestCompleted`: full-width banner 3 s (`"✦ [name] — BLESSED"` in the quest accent) + audio cue via the existing WebAudio `upgrade` synth.
- **HUD:** render `self_state.blessings` / `echo_ready` as a small 5-slot glyph row in the bottom-left cluster (under the energy bar). It **must pass the HUD bounding-box audit at 1280×720 and 1024×768** — place it inside the existing `.health-bars` bounding box, extending downward ≤ 22 px, and verify via `playtest_verify` before commit.
- **Renderer:** draw each shrine as a 64×64 procedural silhouette (the paths in §1.1) with the accent color and the listed idle animation (sway / fireflies / embers / sparks / ripples) — no PNG, no new assets, C8-safe.

### 7.3 Netcode gate

`Join`'s features array already includes `"living_world"` (required for the verbs/events above); the client degrades gracefully when `QuestDialogue` never arrives.

---

## 8. Verification & test plan (10 items, all runnable via `cargo test` + `playtest_verify`)

**Protocol (`green-tech-protocol`)**

1. **`quest_shrine_roundtrip`** — JSON + MessagePack round-trip for `Commune`, `QuestDialogue`, `QuestStageCleared`, `QuestCompleted`, `LuckyStump`, `EntityKind::QuestShrine(_)`; `CryptidEvent`/`KillFeed` with and without the new optional attribution fields (old-wire compat: a payload without `player`/`killer_id` deserializes).

**Sim (`green-tech-sim`)**

2. **`quest_shrines_deterministic`** — two `World::new(seed)` → identical shrine ids/positions; `state_hash` equal after 1,000 ticks with identical inputs (extends the golden test pattern).
3. **`quest_completion_paths`** — one scripted test per quest — drive a human player through stages I→III (plant ring, kill the guardian PyroSawyer, parry ×5 near the stone, consume the PowerCore, offer the relic, chop/harvest counters) and assert: `QuestCompleted` emitted once, blessing bits set, +80 credits, +600 XP, stage monotonic, duplicate `Commune` frames are no-ops.
4. **`quest_blessing_effects`** — numeric assertions for each blessing (growth 6.0 → 4.8 s, Lumberjack melee +12%, parry 9 ticks, biomass ×1.2, coastal speed +12%) and the Echo 50% variants.
5. **`almanac_discovery_wiring`** — step a world through forced climate transitions, a cryptid contact, a hybrid accept, and a 4-biome walk → assert the exact `AlmanacDiscovery` entry ids appear **exactly once per player per match**.
6. **`arena_unchanged`** — `headless_bot_arena_3000_ticks` still passes with assertions untouched (bots never touch quests; shrine scan cost ≤ 1 ms over 3,000 ticks).

**Server (`green-tech-server`)**

7. **`accumulate_and_flush_secret_quests`** — feed synthetic `QuestCompleted`/`LuckyStump`/attributed `CryptidEvent` events through `accumulate_discoveries` → flush → assert `almanac_trophies` has the secret slug once-ever; `almanac_counters` accumulates across two matches (e.g. two matches × 5 `cryptid_01` → value 10 → `trophy_ember_wing` grants); jackpot lifetime 100 grants `trophy_fortunes_favorite`.
8. **`talisman_echo_join`** — a user with `trophy_secret_antler_gate` joins → the world player has the echo bit; one commune grants the 50% blessing; a second commune (same shrine, same match) does nothing.
9. **`zero_p2w_unchanged`** — the existing `schema_is_isolated_from_wallet_and_ledger` + `no_sku_references_almanac_or_trophy_ids` still pass with `almanac_counters` added to the audited table list.

**Playtest gate (`playtest_verify`, both viewports)**

10. **Mode `deep`** — drive a live session: commune at the Drowned Bell (dialogue modal screenshot), complete Q-2 (sapling ring → Mature → Gaia Bloom forced via carbon control), assert the blessings HUD row has **zero bounding-box overlaps** and the Almanac modal shows the Secret Deeds row with 1 earned badge.

---

## 9. Implementation order (one writer per crate, parallelizable)

1. **`crates/protocol`** — kinds/verbs/events/DTO fields + round-trip tests (no dependents broken; `#[serde(default)]` keeps old wire compat).
2. **`crates/sim`** — `quest_shrines.rs` + `entities.rs` (`EntityBody::QuestShrine`), `lib.rs` wiring (`World.quests`, the `add_human_player` parameter), `step.rs` hooks + discovery emissions + blessing sites + tests 2–6.
3. **`crates/server`** — `003_quest_counters.sql`, `almanac.rs` (secret trophies + counters + lifetime fixes), `ws.rs` (Join load, Commune routing, accumulate fixes) + tests 7–9.
4. **`client/js`** — `almanac.js` tables/render, `main.js` [F] + dialogue + HUD row, renderer silhouettes; `node --check` all modules.
5. **`playtest_verify --mode=deep`** → commit.

Steps 1→2 are strictly ordered; 3 and 4 can run in parallel after 2 (different crates/directories: server owns `crates/server`, client owns `client/` — the one-writer-per-directory rule holds). `git commit` is gated on `playtest_verify` passing with `ok: true`, `issues: []`, `hudOverlaps: []` at both 1280×720 and 1024×768 (C10).
