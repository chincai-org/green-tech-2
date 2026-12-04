# 08 — Almanac Blessings & Mechanics: the 60-Bit Mask, Per-Entry Mini-Buffs & the Blessings UI

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 8 Synthesis (60-bit `almanac_mask: u64` · join-time DB load · mid-match bit unlock · bounded permanent Blessings · Almanac card UI contract)
**Status:** **Authoritative specification (design layer; not yet landed).** Extends `01`–`07` additively. It binds to the *actual* code: the per-player seen-bitmask family on `Player` (`cryptid_seen: u16`, `combo_seen: u16`, `fever_seen: u8`, `biomes_visited: u8`, all hashed in `World::state_hash()` — `crates/sim/src/entities.rs` / `lib.rs:1527–1530`), the `AlmanacDiscovery` emission sites (`crates/sim/src/step.rs`, wired per `06` §6), SQLite `002_almanac.sql` + `crates/server/src/almanac.rs` (sole writer of the Almanac family), the WS accumulation/flush path (`crates/server/src/ws.rs:437` `flush_almanac_for_player`), and `client/js/almanac.js` (`AlmanacStore`, `RELICS/STRAINS/CRYPTIDS/FEVERS/HYBRIDS/COMBOS`, the modal grid, `#discovery-toast`).
**Inputs:** `03-COLLECTIBLES-AND-ASSETS.md` (§5 the 60-entry book, §5.4 anti-spoiler contract, R1/R5/R7 invariants), `06-LESHY-QUESTS-AND-EXPANSION.md` (§6 discovery wiring, Q2 zero-P2W, Q4 determinism), `07-WANDERING-NPCS-AND-WORLD-SECRETS.md` (Almanac visibility polish), `02-CHAIN-MECHANICS-AND-MASTERY.md` (Charm band, `SPEED_BONUS_CAP`).
**Feeds:** implementation workers (Rust `crates/sim`, `crates/server`; client `client/js/almanac.js`), the playtest gate, and the final release audit.

---

## 0. Scope & Non-Negotiable Invariants

This document adds the **reward surface for the discovery pillar**: every one of the 60 Almanac entries, once discovered, grants a small permanent **Blessing** (a bounded mini-buff that echoes the entry's signature mechanic), tracked as a **60-bit `almanac_mask: u64`** on the sim's `Player`. A completed book (60/60, "Leshy's Confidant") must feel *rewarding* — a faint, book-wide hum of favors — without moving PvP win rates. One sentence each:

- **The mask is the book.** 60 bits, one per entry, join-time loaded from `almanac_discoveries` for authenticated users and OR-ed live mid-match on `AlmanacDiscovery` for everyone (guests included).
- **The Blessing Band.** Every mini-buff is a faint echo of its entry's mechanic, individually tiny, additively summed per stat family, then hard-clamped at family caps that sit *below the weakest Charm's sustained effect*. 60/60 never exceeds the band.

| # | Invariant | Rationale / Enforcement |
| :-- | :-- | :-- |
| **A1** | **Zero new binary assets (C8/Q1).** No new files in `client/assets/`; the Blessings pill/rollup are CSS + existing procedural SVG badge plates. | Phase-4 gate |
| **A2** | **Zero-P2W (R7/Q2).** Blessings are earned **only** by deterministic sim discovery, flushed through the existing `almanac_discoveries` rows. No SKU references a blessing, no wallet/ledger column, no equip API, no purchase path, no MMR influence. The mask never appears in any client→server message. | `no_sku_references_almanac_or_trophy_ids` + schema-isolation tests |
| **A3** | **The Blessing Band (bounded PvP scaling).** All mini-buffs are additive within a stat family and clamped by §1.5's caps table at a single clamp site. Summed worst case ≤ the weakest Charm effect's sustained equivalent (e.g. move cap +8% vs. Stag-Grace's +20% match-scoped). No multiplicative interaction with Charm/relic/pip multipliers. | balance review + `blessing_caps_clamp` sim test |
| **A4** | **Determinism (R2/Q4).** `almanac_mask: u64` lives on `Player`, is written only inside `step()` (bit OR at the existing discovery sites) or as a **join-time initial condition** (like cosmetics), and is hashed (`h.write_u64(p.almanac_mask)` beside the seen-mask family). Blessing math is a pure function of the mask — zero RNG, zero I/O in the sim. Golden determinism and `headless_bot_arena_3000_ticks` stay byte-identical (bots always mask 0; test worlds load no DB rows). | `cargo test -p green-tech-sim` |
| **A5** | **Server-authoritative only.** The mask is derived server-side from `almanac_discoveries` (never stored as a separate column — one writer, one truth: `almanac.rs`). Bits 60..63 are stripped on load (reserved-zero). A client can never claim a discovery or a bit. | existing `accumulate_discoveries` + flush tests |
| **A6** | **Casual invisibility (R5).** No mid-match HUD element advertises Blessings. In-match feedback reuses the existing player-local `#discovery-toast` only (its quip line may append the new blessing text). The Active-Blessings rollup lives **inside the Almanac modal header** — out-of-match UI. | design review |
| **A7** | **Anti-spoiler contract intact (03 §5.4).** Discovery conditions are never displayed. Blessing pills and mechanic summaries render **only on discovered cards**; veiled cards stay `"???"`, teased rows show the riddle only. Pills show the *reward*, never the *trigger*. | `client/js/almanac.js` review |
| **A8** | **Additive wire.** No new protocol trust surface; old clients ignore everything (all Blessing presentation is client-static data over rows `/api/almanac` already returns). | Hard Gate 1 unchanged |

**Reconciliation with 03 §5.1 ("No entry grants stats"):** this document **deliberately amends** that clause to *no entry grants unbounded or purchasable stats*. The rationale: the discovery pillar (Pillar 4) needed a permanent reward surface that is not a tooltip checklist and not a shop — the Blessings are it. Everything else in 03 §5.1 stands unchanged: no purchasable entry, no MMR influence, server-authoritative detection, bots never discover, cosmetic-orthogonal schema. Mini-buffs are formally exempted from the R1 No-Stat-Stick *law* for the same reason: they are discovery rewards (feat-only), not loadout choices; their boundedness is the replacement guarantee.

---

## 1. The 60-Bit `almanac_mask: u64` Architecture

### 1.1 Bit layout (binding)

One bit per Almanac entry, in `AlmanacCategory` order (Relic, Strain, Cryptid, Fever, Hybrid, Combo — the `crates/protocol` enum and the `002_almanac.sql` category CHECK order):

| Bits (inclusive) | Entries | Count |
| :-- | :-- | :-- |
| `0..15` | `relic_01` … `relic_16` | 16 |
| `16..25` | `strain_01` … `strain_10` | 10 |
| `26..37` | `cryptid_01` … `cryptid_12` | 12 |
| `38..43` | `fever_01` … `fever_06` | 6 |
| `44..49` | `hybrid_01` … `hybrid_06` | 6 |
| `50..59` | `combo_01` … `combo_10` | 10 |
| `60..63` | **reserved zero** — stripped on DB load, asserted by debug check, never written | 4 |

**Index formula:** `bit = CATEGORY_BASE[category] + (slot - 1)` with `CATEGORY_BASE = { relic: 0, strain: 16, cryptid: 26, fever: 38, hybrid: 44, combo: 50 }`. A single static table `ALMANAC_ENTRY_BITS: [(&str, u8); 60]` in `crates/server/src/almanac.rs` maps `entry_id` → bit (the only place the string↔bit mapping exists; the sim receives plain indices via a shared `const` block in `config.rs`).

### 1.2 Lifecycle — join-time load, mid-match unlock, flush

**Join-time DB load (authenticated users).** On the WS join path, after the session resolves `user_id`, the server calls a new `almanac.rs` helper:

```
fn almanac_mask_for_user(conn, user_id: i64) -> u64
  // SELECT entry_id FROM almanac_discoveries WHERE user_id = ?
  // map each row through ALMANAC_ENTRY_BITS; OR the bits; mask &= (1<<60) - 1
```

and passes the result into the world before the player's first tick, via `World::set_player_almanac_mask(pid, mask)` — the same ordering guarantee as `update_player_cosmetics` (initial condition, not a mid-match mutation; A4). Guests (and any join without a `user_id`) join with `mask = 0`. **The sim never performs I/O** — the mask enters as a plain `u64`.

**Seed the seen-guards from the mask.** At the same site, the per-match discovery guards for the categories that have them are seeded from the loaded mask — `cryptid_seen` (bits 26..37), `fever_seen` (38..43), `combo_seen` (50..59) — so already-known entries do not re-emit `AlmanacDiscovery` for a returning veteran. Relic/strain/hybrid guards keep their existing per-join reset semantics; their re-emission is harmless (the flush is `INSERT OR IGNORE`, the mask OR is a no-op, the toast dedupes per session).

**Immediate mid-match bit unlock (both guests and authenticated).** Exactly at the existing `AlmanacDiscovery` emission sites (the `06` §6 wiring: relic first pickup, strain cause, cryptid 8-tile proximity, hybrid transform/kill, fever deep engagement, combo execution incl. the Biome-Reader and Silent-Grove 1 Hz scans), the same branch that pushes the event also does `p.almanac_mask |= 1 << bit;` — one tick, one branch, no new plumbing, guarded by the same once-per-player-per-match seen bits. The Blessing goes live for that player **on that tick**, guests included (a taste of the book that encourages account creation). Cache invalidation: a small `p.blessing_totals` (§1.5) is recomputed at bit-set and at join, never per tick.

**Flush / persistence.** The existing path is untouched: the server accumulates the per-match discovery set, and `flush_almanac_for_player` batch-`INSERT OR IGNORE`s into `almanac_discoveries` on match end / disconnect. Next join re-derives the mask from the rows — the DB remains the single source of truth and the mask a derived cache. Guests forfeit their bits on disconnect (no `user_id`, no rows; existing disconnect-forfeiture semantics unchanged — fever rows only persist for authenticated users per the `03` reconciliation).

### 1.3 Determinism & `state_hash()`

- New field `Player.almanac_mask: u64` (default `0`, exactly like the seen-mask family in `entities.rs` / `economy.rs` / `lib.rs` initializers), hashed in the player loop: `h.write_u64(p.almanac_mask);` beside `h.write_u16(p.combo_seen)` etc.
- The only writers are (a) the join-time initial condition (server-owned, like cosmetics) and (b) the in-`step()` bit ORs at discovery sites. Identical `(seed, tick, ordered input stream, join-time masks)` ⇒ identical `state_hash()` — the mask is simply part of the input state, and replay tooling that reconstructs joins must replay the same masks.
- Bot players and all `World::new` paths default to `0`, so `golden_determinism_test` and `headless_bot_arena_3000_ticks` are byte-identical.
- Blessing *totals* (§1.5) are pure functions of the hashed mask and are **not** separately hashed (derived state, like cosmetic overlays).

### 1.4 PvP-safe bounded scaling — why 60/60 is safe

1. **Faint echoes, not engines.** Each Blessing is ≤ ~2–8% on a *single* axis and is thematically the ghost of its entry's mechanic — none grants a new verb, none touches the chain ledger, none alters Fever bands or cooldown ownership. All numbers live in one `config.rs` `ALMANAC_BLESSING_*` block.
2. **Situational tilt.** 38 of the 60 buffs are conditional (event-gated, biome-gated, target-state-gated, or once-per-match verbs like the hut modal), so a 60/60 veteran's *simultaneously active* PvP-relevant bonus is typically 2–4 small percentages — never the summed 60.
3. **The family caps (below) are the hard law.** Summed worst-case stacking (e.g. egg-carry + sprint + Catastrophe speed buffs) is clamped at the family cap in one site, before any combat math sees it.
4. **PvE bias where power lives.** The larger numbers (+8% vs Mega-Lumberjack during Alert, +5% vs boss-tier, structure regen) point at the Iron-Tooth and the climate, not at rival Sprouts.
5. **The band is below one Charm.** A single match-scoped Charm (Stag-Grace +20% walk, Water-Silk Wet-immunity) outweighs the entire permanent book on its axis. A 60/60 veteran's edge over a 0/60 guest is real but smaller than one lucky cryptid favor.

### 1.5 The Blessing Band — aggregate caps & stacking law

**Stacking law (R3-compatible):** buffs are **additive within a stat family**; the family sum is clamped once; clamped totals then participate in existing math *before* (never multiplied with) Charm/relic conversions. Two entries never stack multiplicatively; identical-axis entries (e.g. three Wet/Poison-duration buffs) sum then clamp.

| Stat family | Aggregate cap | Entries touching it (max sum) |
| :-- | :-- | :-- |
| Move speed (any condition) | **+8.0%** | cryptid_06 +4, hybrid_03 +3, fever_06 +6, combo_08 +4 (worst co-active +13 → clamped 8) |
| Melee/ability damage, unconditional PvP | **+4.0%** | none unconditional — only conditional entries touch PvP damage |
| Damage vs Lumberjack faction (incl. boss variants) | **+10.0%** | relic_08* (structures), relic_03? no — hybrid_02 +3, cryptid_04 +5, strain_09 +4, fever_05 +8 vs Mega (co-active ≤ +12 → clamped 10) |
| Damage vs Wet enemies | **+6.0%** | relic_11 +5 |
| Status duration from your sources (Wet/Poison/slow/root) | **+12.0%** | relic_07 +5, strain_06 +3, combo_06 +4 (= 12, exactly at cap) |
| Status duration *on* you (reductions) | **−20.0%** floor | relic_15 −10, cryptid_03 −10 (Wet gain), cryptid_11 −15, cryptid_12 −15 |
| XP gain | **+6.0%** | strain_08 +3/kill-flat, combo_09 +2 |
| Harvest yields (wood/biomass, any condition) | **+8.0%** | fever_01 +5, strain_02 +5, cryptid_07 +4 |
| Economy (credits, shrine rate, lucky rolls) | **+6.0%** | relic_05 +2, relic_03 +2, strain_03 +2, relic_16 +1, relic_13 +3 |
| Ability/chop cooldowns | **−6.0%** | relic_04 −2, relic_06 −3 |
| Structure max HP / regen | **+6.0% / +1.0 HP/s** | strain_01 +3, strain_04 +4, relic_14 +0.2 HP/s |
| Energy regen | **+10.0%** | fever_02 +6 (event), hybrid_01 +4 (in-ley), combo_10 +8 (still) |
| Parry window | **+1 tick** (hard, non-percentage) | hybrid_05 only |

\* relic_08's structure-damage buff rides the *harvest/economy-adjacent* structure axis, not the faction axis.

**Implementation contract:** one pure helper `fn blessing_totals(mask: u64) -> BlessingTotals` (popcount-weighted per family, clamped) computed at join and at each bit-set; one clamp consumer per family at the existing sites — movement input-normalization, damage calc, harvest grants, cooldown tick, energy regen, structure regen, parry window check. All constants in the single `ALMANAC_BLESSING_*` config block.

---

## 2. The Complete 60-Entry Blessing Table

Every entry below: **Entry ID & Display Name** (exact `client/js/almanac.js` spelling — one spelling per concept) → **Permanent Mini-Buff** (the exact stat/modifier active while the bit is set in `almanac_mask`) → **Signature Mechanic** (how the thing itself triggers or actively behaves in the world — the live rule-bend, aura, field behavior, or chain trigger the entry *is*; the Blessing is its faint echo).

### 2.1 Relics — bits 0..15 (Leshy's Curiosities; live behavior per `03` §1.2)

| Bit | Entry | Permanent Mini-Buff (exact) | Signature Mechanic (live world behavior) |
| :-- | :-- | :-- | :-- |
| 0 | `relic_01` — Koschei's Hollow Needle | **Respawn delay −15%** (3.0 s → 2.55 s, floor 2.0 s) — the needle teaches you its own exit from death. | **Death Refusal:** lethal hits leave you at 30% HP, rooted 5 s, stripped of all credits and 60% wood (once per 30 s; 5 cracks then the relic shatters). |
| 1 | `relic_02` — Firebird Feather | **Frenzy drop chance +2%** (10% → 12%) — the molt's scent lingers on you. | **Walking torch:** Frenzy duration doubled for the holder; a 2-tile ember trail heals allies 5 HP/s, burns enemies 8 DPS, and spikes local Fever +0.2°C per burning tile (cap 10). |
| 2 | `relic_03` — Leshy's Compass | **Lucky Stump jackpot +2%** (25% → 27%) — the forest tips its hand slightly more often. | **The needle minimap:** replaces your minimap with a single golden needle to top loot; +12% speed only on-needle; every 20 s it lies for 3 s, pointing at wave spawns. |
| 3 | `relic_04` — Echoing Acorn | **Ability cooldowns −2%** — every cast leaves a shorter shadow behind it. | **The echo:** every `Space` cast replays 1.0 s later at 0.6× strength from your current position and aim (re-aimable; 10 ⚡ or it fizzles and stuns you 0.5 s). |
| 4 | `relic_05` — Witch's Toll | **Credit gain +2%** — you have learned to read the fine print on gates. | **Tollgate Rune Ring:** stand still 1 s to plant a 3-tile ring; enemies crossing pay 15% of carried resources to you + 0.5 s slow. Rent: 1 credit/10 s or the witch takes wood. |
| 5 | `relic_06` — Hourglass Bark | **Chop cooldown −3%** (0.50 s → 0.485 s) — your personal clock stays a shade fast. | **Split time:** your cooldowns tick at 0.7×, your planted trees grow at 0.5×, buffs on you expire 1.3× faster — a raider's tempo in a builder's body. |
| 6 | `relic_07` — Bottled Acid Cloud | **Wet/Poison stack duration from your sources +5%** — you keep a little weather in your pocket. | **Throwable weather:** a 6-tile arc throws a 3-tile acid cloud (12 s, 1 Wet + 1 Poison/s); refills only by standing in actual Acid Rain 3 s. |
| 7 | `relic_08` — Overclocked Chainsaw Tooth | **Your chop damage vs structures +4%** — the work song taught you where walls are weak. | **Cleave chops:** every chop hits a 1.25-tile arc at full damage (+1 wood per extra target, 2× vs structures); every wave spawns +1 personal hunter that paths only to you. |
| 8 | `relic_09` — Singing Birch Bark | **Knockback impulses you emit +5% strength** — your shoves carry a note of the choir. | **Knockback chords:** 3 distinct knockback notes within 3 s detonate a 60-dmg radial chord with a 0.8-tile shove (hop-class 0.6 decay); the bark sings your position at 16 tiles, always. |
| 9 | `relic_10` — Upside-Down Acorn | **Your mortar/thrown projectile range +5%** — your arcs remember being inverted. | **Inverted physics:** projectiles ignore line-of-sight; your melee knockback *pulls* enemies 1.5 tiles; mortar recoil pushes you back 1 tile; incoming knockback drags you *into* the attacker. |
| 10 | `relic_11` — Perun's Lightning Jar | **+5% damage vs Wet enemies** — a residual charge clings to your strikes. | **Damage becomes ammunition:** store up to 3 charges from electrical/Ley-Line hits; discharge a 12-tile bolt at 80 dmg/charge + 1 Wet/charge; at 3 charges the jar leaks 2 HP/s. |
| 11 | `relic_12` — Mirror of Vodyanoy | **Projectile damage taken −3% while you are Wet** — the reflection lingers a half-step late for you too. | **The reflection takes the bullet:** while carrying ≥1 Wet, incoming projectiles reflect at 0.6× to the nearest enemy and you take only 70%; your Wet lasts 2× as long (freeze bait). |
| 12 | `relic_13` — Yaga's Stupa | **Mortar sapling-sprout chance +3%** (25% → 28%) — your shells land a little more alive. | **Artillery as transport:** your in-flight mortar shells are rideable (16-tile steerable flight); dismount is a 30-dmg AoE; a seeded 15% chance the flight betrays its direction. |
| 13 | `relic_14` — Domovoi's Hearth-Debt | **Your structures regen +0.2 HP/s** — the little housekeeper still sweeps for you. | **The tenant:** your structures self-repair 2 HP/s mid-siege and rubble auto-collects (60%); lose one structure and the Domovoi sulks 60 s — repairs stop, costs +50%. |
| 14 | `relic_15` — Rusalka's Silk Ribbon | **Snare/root duration on you −10%** — the ribbon disagrees with everything that grabs. | **Vengeance tether:** anyone who melees you is rooted 1.0 s and dragged 2 tiles *toward* you; stand still >3 s and the ribbon weeps, dragging you toward the nearest Wet zone. |
| 15 | `relic_16` — Kupala's Midnight Fern | **Blessed Sapling chance +1%** (8% → 9%) — one petal of the bloom-hour stays with you. | **Instant genetics:** 30% of your saplings bloom directly into a random Mature strain; each bloom steals 25 XP (can revoke an evolution) and −10 max HP, regenerating slowly. |

### 2.2 Strains — bits 16..25 (Grove Genetics; live auras per `03` §2.2)

| Bit | Entry | Permanent Mini-Buff (exact) | Signature Mechanic (live world behavior) |
| :-- | :-- | :-- | :-- |
| 16 | `strain_01` — Ironbark Oak | **Your structures +3% max HP** — a memory of bark in everything you build. | **Bark overgrowth aura (4 tiles):** structures gain +40% HP but build/place interval ×1.5 — the bark grows over your hands too. |
| 17 | `strain_02` — Gaia Blossom Cherry | **Healing received +5% during Gaia Bloom** — the petals still fall upward for you. | **Healing canopy (6 tiles):** heals all buildings 1 HP/s; Eco-Turrets trade DPS for healing-pollen bolts that patch allied Sprouts. |
| 18 | `strain_03` — Golden Ginkgo | **Shrine credit rate +2%** (2.0 → 2.04 credits/s) — your shrines remember being coins. | **Golden photosynthesis (5 tiles):** Solar Capacitors +50% Energy/s; shrines lay Golden Eggs 25% faster — the loudest money tree on the map. |
| 19 | `strain_04` — Bramble-Thorn Sapling | **Your Poison Thorn Walls +4% HP** — a thorn's patience in your fences. | **Co-mutation aura (1.5 tiles):** adjacent thorn walls gain +50% HP and +1 root duration — the core of the Bramble Corridor chain. |
| 20 | `strain_05` — Volt-Birch | **Your turret projectile speed +3%** — a static hum rides your barrels. | **Relay aura (6 tiles):** every building becomes a Ley-Line relay node (grid redundancy); turrets +10% projectile speed; the most burn-vulnerable strain (fire 3×). |
| 21 | `strain_06` — Spore-Cap Ash | **Poison stack duration from your sources +3%** — the dots keep counting themselves. | **Demolition traps (5 tiles):** walls in aura grow spore-pods that burst 3 poison stacks when the wall dies; mortars fire spore-laced shells. |
| 22 | `strain_07` — Frost-Pine | **Slows you apply +4% strength** — a polite winter in your fingertips. | **Living air-conditioning (5 tiles):** drags local Fever −0.5°C/s per building; turrets gain cryo-shots (0.4× slow) — the Pyro counter. |
| 23 | `strain_08` — Blood-Alder | **+3 XP per tree harvest** — the ledger remembers you fed it once. | **Fed-on-death aura (4 tiles):** police drones gain lifesteal (20% of their damage heals the nearest Sprout); enemy buildings −15% repair. |
| 24 | `strain_09` — Koschei's Charcoal Bonsai | **+4% damage vs Pyro-Sawyers** — your blows remember fire's patience. | **The anti-tree (3 tiles, fire-immune):** turrets +25% fire rate but overheat-stagger; other buildings lose 5% HP to char rot; smoke column visible at 20 tiles. |
| 25 | `strain_10` — Weeping Willow of Rusalka | **Fire damage to your structures −4%** — a water-film still clings to your walls. | **Wet-film aura (8 tiles — the largest):** buildings count as Wet (arcs fork off them, −20% fire damage); shrines charge Gaia Surge 30% faster; SWAT bolts cryo-tinted. |

### 2.3 Cryptids — bits 26..37 (the living world; field behaviors per `03` §3.2)

| Bit | Entry | Permanent Mini-Buff (exact) | Signature Mechanic (live world behavior) |
| :-- | :-- | :-- | :-- |
| 26 | `cryptid_01` — Zhar-Ptitsa (Firebird) | **Frenzy duration +2 s** (10 s → 12 s) — she remembers your warmth. | **The uncatchable gold:** flees at 400 u/s but stops 1.5 s wherever a tree burned in the last 30 s — pre-burn her perch trail, or wall-corridor her aviary; catch = melee `E` while perched. |
| 27 | `cryptid_02` — Baba Yaga's Walking Hut | **Yaga's Bargain offers 4 curiosities instead of 3** (still exactly 1 cursed) — the door remembers your knock. | **The 150 s calm-weather circuit:** the hut strolls the coast at 60 u/s; knock (`E`, once per match, only if you carry ≤1 curse) opens a modal-of-3 relics — or decline for a guaranteed jackpot roll. |
| 28 | `cryptid_03` — The Rusalka | **Wet-stack gain 10% slower** in rain and puddles — the water remembers you broke her line once. | **The pull-song:** a 10-tile ring drags you 30 u/s toward her; break line-of-sight behind any tree or wall; solo-dance 8 s inside without touching her and she gifts her comb. |
| 29 | `cryptid_04` — Koschei's Duck | **+5% damage vs boss-tier enemies** — the needle's guard respects your greed. | **The node-pecker:** waddles eating Ley-Line arc links (+30% speed per arc); cannot resist a Golden Egg or 20+ wood drop — bait the 2 s swallow, grab with `E`; victims are *compensated* one Golden Acorn per eaten arc. |
| 30 | `cryptid_05` — The Domovoi | **His contentment meter starts at +1** — the tenant recognizes a returning keeper. | **The housekeeping grade:** +1 per build/repair, +1 per 5-biomass offering, −2 per structure lost, −3 per cursed relic near his cluster; below 0 he misplaces your blueprints 3 tiles off-target. |
| 31 | `cryptid_06` — Albino Stag of Lukomorye | **+4% walk speed while no enemy is within 12 tiles** — you learned to move the way she listens. | **The silence test:** she flees *noise*, not proximity (12-tile hearing: sprints, chops, gunfire, builds); knock-surf impulses are silent — the master's route; catch = a silent `E` touch. |
| 32 | `cryptid_07` — Golden Beetle Swarm | **OvergrowthPatch biomass harvest +4%** — the herd left you a grazier's eye. | **Herd-by-harvest:** 12 beetles avoid felled timber — fell flank trees to compress the cloud against walls and sweep; full 12/12 capture mints the Beetle Husk (blessed-sapling chance doubled). |
| 33 | `cryptid_08` — Meteorite Crater Seed | **The seed dig takes 4 chops instead of 5** — your hands know how the sky bills. | **The timed excavation:** a 4-tile burning crater (20 DPS, 60 s cooling) guards a pulsing seed; wait out the cool, flash-cool in Acid Rain, or tank it with Water-Silk — then plant a 5 s full-growth ancient. |
| 34 | `cryptid_09` — Ghost Sapling | **Ghosts stay visible 1 s after you start moving** — the veil lingers for the patient. | **The stillness reveal:** spawns 20 s after any death, visible only to a player standing still ≥1.5 s; plant slot 1 exactly on its tile and the sapling is Blessed regardless of the 8% roll. |
| 35 | `cryptid_10` — Leshy's Shadow | **Your Shadow mirrors you at a 2.2 s delay** (2.0 s base) — you have learned your own tells. | **The 2 s mirror:** it replays your inputs 2 s behind (no energy cost, 200 HP, immune to direct attacks — only reflected/momentum damage lands); kill it via self-deception: feed it a wall-slam. |
| 36 | `cryptid_11` — Sirin, Songbird of Sorrow | **Sorrow on you −15% duration** (20 s → 17 s) — the song's grief thins for the harmony-singer. | **Two counters:** two players emote on opposite sides to break the song (Harmony — she drops two feathers), or hit her with a projectile (spite — Sorrow doubles first, one feather). |
| 37 | `cryptid_12` — Vodyanoy's Whirlpool | **Marsh tile slow on you −15%** — the vortex taught you where the peat is firm. | **The pull-everything spiral:** drags players (40 u/s), curves projectiles, and swallows structures placed inside; feed it a Brute wave or a Fermented Spore-Slurry to collapse it into its reward. |

### 2.4 Fever Events — bits 38..43 (climate adaptation; objectives per `04` §2.3)

| Bit | Entry | Permanent Mini-Buff (exact) | Signature Mechanic (live world behavior) |
| :-- | :-- | :-- | :-- |
| 38 | `fever_01` — Gaia Bloom | **+5% harvest yield during Gaia Bloom** — you memorized what winning looks like. | **The bloom window (≤16.5°C):** the grove's harvest/sequester surge; Stag stalks and Cherry recipes only fire here — the calm is an economy, not a break. |
| 39 | `fever_02` — Temperate Grove | **+6% energy regen during Temperate** — you breathe with the held-breath world. | **The building window (<20.5°C):** Baba Yaga walks, base tempo peaks, and fever-spike planning happens — the quiet quarter is when masters terraform. |
| 40 | `fever_03` — Koschei's Smog | **Ranged damage taken −4% during Smog Haze** — you learned to read the furnaces' light. | **The gloaming band (20.5–23.5°C):** the Firebird and Sirin perch, spore-blooms breed, and the fever-spike/flash-cool duel is fought from here — the thermostat's pivot. |
| 41 | `fever_04` — Acid Rain | **Your structures take −4% damage during Acid Rain** — you learned which walls the sky likes. | **Rain as weapon (<26.0°C):** Wet primes every Ley-Line fork and Cryo-Net freeze; Rusalka and the Whirlpool walk the coast; the Wet-primer chain is the event. |
| 42 | `fever_05` — Iron Giant Alert | **+8% damage vs the Mega-Lumberjack while the Alert is live** — all roots, all hands, and yours know the join. | **The siren (<28.5°C):** the horizon stands up — the boss wave every other system was baiting; the all-hands defense and boss-punish economy. |
| 43 | `fever_06` — World Fever Catastrophe | **+6% move speed while the Catastrophe klaxon is live** — the audit bell taught you to run the right errands. | **The audit (≥28.5°C):** firestorm DPS map-wide, Meteor seeds on escape (<28.0°C), Blight-Root's birth-window — the extraction economy's final exam. |

### 2.5 Hybrids — bits 44..49 (Lv.15 synthesis; forms per `03` §4.3)

| Bit | Entry | Permanent Mini-Buff (exact) | Signature Mechanic (live world behavior) |
| :-- | :-- | :-- | :-- |
| 44 | `hybrid_01` — Vodyanoy Conductor | **+4% energy regen while inside your own Ley-Line arcs** — the grid remembers your footsteps. | **The courier grid (Lv 15 + Lightning Jar + 5 wet hops):** your Ley-Line arcs ride your movement path — walk the circuit and the grid follows; standing in your own river of it is the point. |
| 45 | `hybrid_02` — Koschei's Turncoat (Iron-Sapling) | **+3% melee damage vs the Lumberjack faction** — iron remembers whose side you once held. | **The faction flip (Lv 15 + 3 boss kills holding the Hollow Needle):** waves treat you as Guild — walk the map un-harvested, and Break the Truce to deliver the boss on your enemies. |
| 46 | `hybrid_03` — Zhar-Ptitsa Herald | **+3% sprint speed** — the firebird's stride stays in your legs. | **The emberblood Flow (Stalker Lv 15 + Feather + SSS):** Frenzy's speed while Flow lives, an ember trail that ignites Brambles, and Dawn Crescendo — 5-tile leap, 60-dmg burst, +1.0°C. Rain is her kryptonite. |
| 47 | `hybrid_04` — Baba Yaga's Apprentice | **Sapling placement range +0.5 tiles** — you still landscape from the tree line. | **The Hedge-Witch rule (Bio Lv 15 + Witch's Toll + 3 strains):** mutant flora within 6 tiles obeys her (ownership flips), hexed trees bleed Volatile Biomass, and planting is thrown on a 6-tile arc — with a 30 s rent in flesh. |
| 48 | `hybrid_05` — Perun's Storm-Warden | **Parry window +1 tick** (5 → 6 base) — the storm steadied your hands. | **The sky answers (Guardian Lv 15, no relic, 7 rain parries):** parries fork 0.6× lightning to two enemies in rain; Perun's Judgment hurls the axe — 70 AoE, Wet-chain, and the game's only *defensive* flash-cool (−1.5°C). |
| 49 | `hybrid_06` — Chernobog's Blight-Root | **Your poison stacks decay 15% slower** — the ledger keeps a line for you. | **The Blight Ledger (any Lv 15 + Catastrophe + 5-hop poison chain):** your stacks stop decaying and propagate on death (0.6 per hop, depth 4); Black Blossom detonates the epidemic; Gaia's light is the counter. |

### 2.6 Secret Combos — bits 50..59 (the chains; triggers per `02` §3, `03` §5.2)

| Bit | Entry | Permanent Mini-Buff (exact) | Signature Mechanic (live world behavior) |
| :-- | :-- | :-- | :-- |
| 50 | `combo_01` — Chain 1 — The Ley-Line | **Ley-Line fork damage +3%** — the wired ground hums at your pitch. | **Wire the ground and it fights with you:** Solar panels + arcs chain into a series circuit that forks onto Wet targets — build the grid, prime the rain, route the river. |
| 51 | `combo_02` — Chain 2 — The Gaia Surge | **Gaia Surge flash-cool 0.3°C deeper** (−6.0 → −6.3) — the bloom answers you a half-breath sooner. | **Growth, weaponized gently:** shrine density overcharges into a −6°C flash-cool — the thermostat duel's defensive move, ending Smog engines and Catastrophe edges. |
| 52 | `combo_03` — Chain 3 — The Cryo Net | **Your Cryo-Net freeze/root duration +0.2 s** — the frost keeps your books now. | **Cold, set like a table:** Wet stacks + SWAT nets freeze ≥1-slowed targets into a Debt Prison — the counter-primer economy's teeth. |
| 53 | `combo_04` — Chain 4 — Domino Timber | **Domino fall damage +4%** — your felled oaks introduce themselves a little harder. | **One felled oak introduces the next:** aim fall lines into neighbors; each crash is a knockback + shrapnel impulse feeding the next domino — C4 cadence is mastery. |
| 54 | `combo_05` — Chain 5 — The Pied Piper | **Your noise −5% on the piper ledger** — the Guild's ear loses you a little. | **Deliver the enemy to someone else's doorbell:** knock-surf Brutes and wave aggro across the map as a leash — wave-director economics as a weapon, priced in noise. |
| 55 | `combo_06` — Chain 6 — The Wet Primer | **Wet stack duration from your sources +4%** — you schedule rain like a tradesman. | **Rain is a weapon that falls on schedule:** every Wet stack is a fork license and a freeze contract — the primer half of the wet-chain meta. |
| 56 | `combo_07` — Chain 7 — The Bramble Corridor | **Your Vine Snare root duration +0.15 s** — the toll booths recognize their landlord. | **The forest grows toll booths:** Brambles + snares + slurry goop turn lanes into gauntlets that farm the escape route — C3's corridor language. |
| 57 | `combo_08` — Chain 8 — The Goose Run | **+4% move speed while carrying a Golden Egg** — the run's rhythm lives in your feet. | **Full value only in calm weather:** steal the egg, survive the handoff, deliver through the calm — hunters, tollgates, and the weather itself all take their cut. |
| 58 | `combo_09` — Secret Combo — Biome Reader | **+2% XP gain** — the whole forest taught you, and it shows. | **Walk the whole forest in one walk:** visit Coastal Fringe, Deep Grove, Marsh Hollows, and Ashen Clearings in a single match — the minimap's ±4% biome tint is the secret's face. |
| 59 | `combo_10` — Secret Combo — Silent Grove | **Energy regen +8% while standing still ≥1.5 s** — grace, held perfectly still, is a skill you keep. | **Grace beside a ghost:** Stag's Grace active while a Ghost Sapling is planted — silence, stillness, and the kill-site's second objective combined into the book's quietest page. |

---

## 3. Almanac UI Contract (`client/js/almanac.js`)

All additions are **client-static data + render changes** over the rows `/api/almanac` already returns (A8: zero new endpoints, zero new binary assets, `node --check` clean).

### 3.1 New static table — `BLESSINGS`

One entry per Almanac id, pure client data (numbers allowed here — this is *post-discovery* reward text, never a trigger):

```js
export const BLESSINGS = {
  relic_01:   { buff: "Respawn −15%",                 mech: "Death Refusal: survive lethal hits at 30% HP — at the price of your fortune." },
  relic_02:   { buff: "Frenzy drop +2%",              mech: "You are a walking torch: an ember trail that heals allies and burns enemies." },
  // ... all 60 entries, exact `buff` / `mech` strings mirroring §2's
  //     Mini-Buff and Signature Mechanic columns verbatim (one spelling per concept).
  combo_10:   { buff: "Stillness energy +8%",         mech: "Grace, held perfectly still, beside a ghost." },
};

// Client copy of §1.5's caps — DISPLAY ONLY; the server clamp is authoritative.
export const BLESSING_CAPS = { move: 8, status_out: 12, xp: 6, /* ... family: percent */ };
```

### 3.2 Card render states (extending the existing three-state grid)

| State | Name | Body | Blessing pill |
| :-- | :-- | :-- | :--- |
| **Veiled** | `"???"` | `"Not yet encountered."` (bare silhouette) | **none** — never rendered |
| **Teased** (near-miss) | `"???"` | one-line riddle only | **none** — the blessing is unknown until resolved (A7) |
| **Discovered** | true name | epigraph quip, then the mechanic summary line | **`.almanac-buff` pill** above the name |

Discovered card markup (category accent chip, ~64 px wide, emerald glass style consistent with the HUD):

```html
<div class="almanac-entry discovered">
  <div class="almanac-icon">…SVG…</div>
  <div>
    <span class="almanac-buff" style="--buff-accent:#4a7c2f">✦ Respawn −15%</span>
    <div class="almanac-name">Koschei's Hollow Needle</div>
    <div class="almanac-tease">…epigraph quip…</div>
    <div class="almanac-mech">Death Refusal: survive lethal hits at 30% HP…</div>
  </div>
  <span class="almanac-cat">relic</span>
</div>
```

The pill uses the entry's existing accent (`RELICS[k].accent` etc.); veiled cards render exactly as today (`"???"` + silhouette + `"Not yet encountered."`).

### 3.3 Header — the compact Active Almanac Blessings rollup

A single rollup row rendered at the top of the modal tab (in/adjacent to `#almanac-summary`; **modal-only — no mid-match HUD element, R5/A6**):

> **✦ Active Blessings — 23/60** · Move +2.4% *(cap 8%)* · vs Iron-Tooth +5% · XP +5% · Harvest +5% *(Gaia)*

- Computed client-side: discovered rows × `BLESSINGS`, summed per stat family, clamped with `BLESSING_CAPS` (cap shown only when a family is non-zero).
- Only families with a non-zero total appear; the row collapses to `✦ Active Blessings — 0/60 · the quill is patient` for a fresh book.
- Data source is the rows `AlmanacStore.load()` already holds (plus session flips via `onDiscovery`, which also re-renders the rollup) — no extra fetch, no mask on the wire.

### 3.4 In-match feedback (unchanged surfaces)

The existing `#discovery-toast` remains the *only* in-match Blessing signal: on `AlmanacDiscovery`, the toast's quip line may append `— ✦ <buff>` (player-local, deduped per session via `_seen`). No buff icons, no bars, no banners mid-match (A6).

### 3.5 Degradation

Older server / offline: `load()` already degrades to the static 60-entry table with everything veiled — the Blessings rollup shows 0/60 and pills never render. Zero behavior change for stale clients.

---

## 4. Test & cross-reference ledger

**Sim tests (Hard Gate 2 additions):**
1. `almanac_mask_determinism` — two worlds, identical seed, identical join-time masks and input streams → identical `state_hash()` after 1,000 ticks; mask-0 default path bit-identical to today.
2. `blessing_caps_clamp` — set all 60 bits; assert every family total equals its cap (esp. move +8.0%, status-out +12.0%), never the raw sum.
3. `mid_match_bit_unlock` — force each discovery site (cryptid contact, fever transition, combo execution, relic pickup, strain cause, hybrid transform); assert the bit OR and the `AlmanacDiscovery` event land on the *same tick*, exactly once per player per match; join-time mask seeding suppresses re-emission for known entries.
4. `headless_bot_arena_3000_ticks` unchanged — bots' masks stay 0; hash and perf byte-identical.

**Server tests (Hard Gate 3 additions):** discover → disconnect flush → rejoin → `almanac_mask_for_user` re-derives the exact bits (round-trip); guest join = mask 0 and no flush rows; bits 60..63 stripped on load; no SKU/ledger/wallet column anywhere near the mask (zero-P2W checklist).

**Client:** `node --check client/js/almanac.js`; HUD bounding-box audit unaffected (no new fixed-position elements — everything renders inside the existing modal grid).

**Cross-references:** `00-MASTER-SPEC.md` §2.2 artifact map + §3.1 inventory cite this document for Almanac Blessings; `03-COLLECTIBLES-AND-ASSETS.md` §5 status blockquote points here for the bounded-blessing amendment. `DESIGN.md` and `SPEC.md` are untouched by this layer.
