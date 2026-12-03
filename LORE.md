# LORE.md — Lukomorye's Last Grove: Story, Zero-Tutorial Clarity & Lucky Mechanics
**Green Tech 2: Eco-Wars (.io) — Lore & Luck Systems Design (Flavor Layer Only)**
> This document is **flavor, UX clarity, and new RNG mechanics only**. It renames display labels and adds luck systems in `crates/sim`. **All existing protocol IDs, entity IDs, wire enums, and constants from `SPEC.md` / `DESIGN.md` stay byte-identical.** Nothing here may require editing `DESIGN.md` or `SPEC.md`.

---

## 1. The Story of Lukomorye's Last Grove

*"At the ocean's edge stands the oak of Lukomorye; a golden chain winds around it…"* — Pushkin, *Ruslan and Lyudmila* (prologue).

**The Grove (the map).** The `200×200` world is **Lukomorye**, the sacred oak-forest by the sea whose trees chain the sky to the earth. The old guardian **Leshy** — shapeshifting forest lord with a lichen beard and bark-colored skin — is fading. As the world's **Smoke (Carbon, 0–1000)** rises and the **World Fever (Temperature, 14°C–30°C)** climbs, Leshy loses his strength and can no longer shepherd the wild alone.

**The Sprouts (players).** Each player is a **Sprout** — one of Leshy's `leshonki`, his leaf-children, sent out to regrow the forest. You are born small (Sproutling, `100 HP`), and every tree you plant feeds Leshy; every tree you chop *well* (never greedily — the forest forgives the axe, not the fire) is a gift he returns as Wood. Sprouts grow through three **Evolutions** (Levels 5/10/15: Guardian / Bio-Engineer / Stalker lines) — already specced in `DESIGN.md` §4; flavor stays as-is.

**The Iron-Tooth Guild (the enemy faction).** From beyond the fiery river marches the **Iron-Tooth Guild**, sworn to **Koschei the Deathless** — the withered skeletal merchant-king whose death is hidden in a needle inside an egg inside a duck, so *he cannot be killed, only bankrupted*. Koschei's lust is gold and smoke: he pays mortal mercenaries to grind Lukomorye into charcoal credits.
- **🪓 Lumberjacks** — hired choppers in gray (existing `Regular Lumberjack`).
- **⛓️ Chainsaw Brutes** — Guild enforcers with iron teeth (from Baba Yaga's epithet *"with iron teeth"*, reframed as the Guild's signature iron jaws).
- **🔥 Pyro-Sawyer** — Guild wildfire contractor; hurls Scorch Bolts and whirling Boss Sawblades in barrages (`saw_barrage_cd`).
- **🛡️ Shield-Harvester** — Guild repo-man in armored plate; telegraphs a slam windup and, when felled, spills its **Power Cores** (`Overdrive` / `ShieldCell` / `TeslaCharge`) — Koschei's payroll, literally leaking.
- **🚜 Bulldozer Mechs** — Guild siege engines.
- **🎩 The CEO Polluter** — Koschei's tax-collector, a mortal magnate in a top hat who burns groves for quarterly profit.
- **🔥 The Mega-Lumberjack** — the Guild's iron giant, unleashed when the Fever runs hot.
**All existing entity IDs/HP/speeds/damage tables in `DESIGN.md` §5.2 remain unchanged — this is a pure rename of *display strings* only.**

**The Sprouts' Second Gift (`[R]` Secondary Powers).** As a Sprout's evolution deepens, Leshy grants a second gift — a lineage verb on `R` / right-click (`20⚡`, 7 s cooldown), distinct from the `Space` class ability:
- **🌿 Thorn Lance** (Guardian line) — a piercing root-lance that roots foes `1.5 s` and heals nearby friendly flora `+25 HP`.
- **⚡ Arc Bolt** (Bio line) — chain lightning arcing to `3` nearby enemies that overclocks your turrets/stations (+fire rate).
- **🌪 Gale Chakram** (Stalker line) — a returning boomerang disc that hits on both passes and grants `1.5 s` of Overdrive speed.

**Living-World Canon (Open-World Secret Quests).** Beneath the PvPvE grove war lies the deeper game — the secret-quest identity documented in `docs/design/03` and `docs/design/06-LESHY-QUESTS-AND-EXPANSION.md`: **16 cursed relics**, **10 mutated tree strains**, **12 roaming cryptids**, **6 secret hybrid evolutions**, and the persistent **60-entry Almanac** of discoveries, trophies, and Grove Rank. These are discovered, never taught — Leshy's forest keeps its secrets, and only players who wander, experiment, and remember earn the book that remembers them back.

**Wandering NPCs & World Secrets (Loop 7).** The grove walks and watches — documented in `docs/design/07-WANDERING-NPCS-AND-WORLD-SECRETS.md`:
- **🌿 The Mossbound Pilgrim** — a moss-shrouded, staff-carrying wanderer eternally walking the five-shrine circuit in roster order. Neutral, factionless, untargetable; approach within 2.5 tiles and press `[F]` to commune. Offer **the Pilgrim's Tithe** (once per match: ≥ 25 🪵 + 15 🌿 while the Pilgrim rests at a shrine) for a non-cursed relic, +200 XP, and a 60-second golden energy boon — Leshy's mendicant rewards those who keep pace with him.
- **🕯️ The Hollowed Watchman** — a rusted, hollow iron sentinel asleep at a seed-stable border watchpost in the far south. Its blue lantern is the only advertisement. Commune to rouse it into the map's hardest **fully optional duel** (1,400 HP, ring/charge telegraphed slam + four-way sawblades, challenger-only damage). Keep the Watchman's Oath (`trophy_secret_hollow_duel`, the 6th secret deed) and claim a Power Core, a non-cursed relic, +800 XP, and +100 ⚡; the duel resets and returns every 120 s.
- **◆ Minimap Site-of-Grace pins** — discovered shrines (and the Watchman's post) appear as accent-colored diamond pins with breathing halos, broadcast per-viewer only after discovery — secrets stay secret on the wire.
- **✨ Grove Resonance** — holding 2+ full Quest Blessings grants a golden-emerald breathing ring and +8% max HP / +2 HP/s at the Charm band's ceiling; discovered shrines mirror into a HUD glyph row.
- **🛡️ Spawn Grace** — fresh Sprouts carry a 5-second white-gold shield blocking bot turret/projectile and Lumberjack-faction damage; it shatters the moment the newborn strikes first.
- **📖 Almanac visibility** — the top-10% read-time "Leshy's Avatar" band, the veiled `"???"` tease-leak fix, and the lifetime Shrine Discovery ledger strip.
All display flavor above is keyed to `07`'s authoritative systems; protocol IDs, `WALK_SPEED`/`SPRINT_SPEED`, and the 60-entry book are untouched (W1–W10).

**Why the world heats up.** Guild smoke pushes **Smoke (Carbon)** up; living trees pull it down. Fever triggers the six **Fever Events** (existing climate events, re-labeled in UI copy only): **🌸 Gaia Bloom** (Leshy's blessing returns), **🌤️ Temperate**, **🌫️ Smog Haze**, **🌧️ Acid Rain**, **🪓 Iron Giant Alert** (Mega-Lumberjack), **🔥 World Fever Catastrophe**.

**Baba Yaga's hut cameo (ambient, zero gameplay cost).** Deep in the map corners, decorative **chicken-legged hut stumps** (`OvergrowthPatch`-style harvestable nodes) slowly rotate and creak. Harvesting one risks a **Leshy's Lucky Stump** roll (§3.3) — Baba Yaga's hut is where lost luck goes to be found. *Pure visual re-skin of existing overgrowth/harvest nodes; no new entity type required if infeasible — drop the hut art, keep the stump roll.*

**The Golden Acorn (economy flavor).** Carbon Credits (`⚡`) are re-framed in UI copy as **Golden Acorns** — seeds of the Sacred Oak, the only currency Koschei truly fears because planting them starves his smoke empire. Protocol/wire name stays `CarbonCredits`. Client label only: `⚡ 1,250` (do **not** rename in code, tooltips may say "Golden Acorns").

**Rename table (display strings ONLY — code/protocol identifiers untouched):**
| Code identifier (unchanged) | New display name (client copy) |
| :--- | :--- |
| `Wood` | Wood 🪵 |
| `Biomass` | Biomass 🌿 |
| `Carbon` (meter) | SMOKE (bar label "SMOKE 500/1000") |
| `CarbonCredits` | Golden Acorns ⚡ (tooltip only; HUD shows ⚡) |
| `Temp` / climate events | FEVER + event names above |
| Lumberjack faction | The Iron-Tooth Guild |
| Sprout | Sprout — child of Leshy |
| Police (cosmetic copy) | Leshy's Watch / Grove Wardens (tooltip text; sprite `#40E0D0` unchanged) |

---

## 2. Zero-Tutorial Instant Clarity (3-Second Rule)

**Goal:** any new player, no language fluency required, understands: *green thing = me, gray things = enemies, press 1 to plant, click trees to chop.*

### 2.1 Hotbar — 1-Word Labels + Unmistakable Icons
Bottom-center 5-slot bar (existing DOM). Every slot: **one word, one emoji-style custom SVG, cost tag under the icon.** No tooltips needed to understand function.

| Slot | Hotkey | LABEL (14px, bold, uppercase, white) | Icon (crisp custom SVG, 1 shape + 1 color) | Cost tag |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `1`/`T` | **PLANT** | Sapling: green stem + 2 leaves (`#00ff00`), the existing `tree.png` in slot art is kept behind the label | `2 🪵` |
| 2 | `2`/`P` | **GUARD** | Shield with badge cross (`#ff0000` badge + `#40E0D0` shield face) | `50 🪵` |
| 3 | `3` | **SOLAR** | Sun disc with rays (`#f1c40f`) | `25 🪵 10 🌿` |
| 4 | `4`/`R` | **WALL** | 3 vertical brick bars + 2 thorns (`#2e8b57`) | `12 🪵 4 🌿` |
| 5 | `5` | **TURRET** | Turret head: triangle on base + muzzle dot (`#e67e22`) | `70 🪵 30 🌿` |

Icon test (acceptance): show icon with label hidden → 5/5 test players guess function. No icon may reuse another slot's silhouette or color.

### 2.2 The 3-Step Visual Intro Card (first join, per account/browser, `localStorage["gt2_intro_seen"]`)
One semi-transparent dark card, centered, ~380px wide, no text walls:

```
┌────────────────────────────────────────────┐
│        🌱 LUKOMORYE'S LAST GROVE 🌱         │
│                                            │
│  🪓  1. CHOP TREES        [E / Click]      │
│      (icon: axe + tree, arrow to a tree)   │
│                                            │
│  🏗️  2. BUILD YOUR BASE    [Keys 1–5]      │
│      (icon: mini hotbar with slot 1 lit)   │
│                                            │
│  🐣  3. SURVIVE & EVOLVE   [WASD + Space]  │
│      (icon: Sprout → Level 5 Warden arrow) │
│                                            │
│         [ click anywhere to start ]        │
└────────────────────────────────────────────┘
```
- **Auto-dismiss triggers (whichever first):** click/tap anywhere · any WASD/Arrow keypress · hotkey `1–5` or `E` press · **10s fade-out timer**.
- Implementation: `client/js/intro.js` ES6 module, `keydown`/`pointerdown` listeners, CSS `opacity` transition `600ms`, `pointer-events: none` once fading. Game input continues underneath (card never blocks the sim; it overlays but doesn't capture WASD — only its own click-to-dismiss). Never shown mid-match, never on reconnect.

---

## 3. Addictive Deterministic Luck Systems (`crates/sim`)

All rolls use the **existing seeded `self.rng`** (`World`'s deterministic RNG). All luck outcomes emit **new `StepEvents` variants** appended to the existing events enum (additive protocol change — new optional fields on existing snapshot/event structs only; old clients ignore unknown). Every event carries `player_id` + `world_pos` so the client can render floating text/particles server-authoritatively.

**Shared client juice:** gold floating text (rise 40px, 1.2s, 900ms fade), gold spark particle burst (8–14 particles), lucky chime (`audio.js`: short 2-note sine arpeggio `C6→G6`).

### 3.1 Lucky Critical Chops — `15%`
- **Roll point:** `crates/sim/combat.rs` / harvest resolution, when a chop `E`/click *destroys or yields from* a grown tree (Young/Mature/Ancient; not Sapling uproot).
- `if self.rng.next_f64() < 0.15 { crit = true }`
- **Effect:** `2.5×` Wood **and** XP for that yield (e.g. Mature Tree: `12 🪵 → 30 🪵`, `+15 XP → +38 XP`, rounded down).
- **Event:** `LuckyCrit { player, pos }` → client shows `"⚡ LUCKY CRIT!"` gold text + sparks. Deterministic: same seed + input stream → same crits (verified by extending `golden_determinism_test`'s hash — crits mutate state, so they are covered automatically).

### 3.2 Firebird Feather Drop — `10%`
- **Roll point:** on tree-fell (harvest completion) **and** on Lumberjack-faction kill. `if self.rng.next_f64() < 0.10`.
- **Effect (10.0s, on the player):** **Firebird Frenzy** — `+35%` move speed (walk `180→243`, sprint `320→432 u/s`), `+50%` melee/chop damage, golden aura. Buff struct on player entity: `firebird_until: Option<Tick>` (expires naturally in `step()`; no timer thread — deterministic).
- **Event:** `FirebirdFrenzy { player, pos }` → top-center gold banner `"🔥 FIREBIRD FRENZY!"` (2.5s), feather-glow aura ring on sprite, fire-chime SFX. Stacks with class speed bonuses multiplicatively? **No — additive with a hard cap at `+50%` total speed bonus** to avoid Stalker+Frenzy runaway.
- **Lore:** a glowing golden tail-feather of the Zhar-Ptitsa falls where the tree/foe fell — "one feather can light a whole room."

### 3.3 Leshy's Lucky Stump / Mystery Chest — `25%` on `OvergrowthPatch` harvest
- **Roll point:** `economy.rs` overgrowth/patch harvest resolution. `if self.rng.next_f64() < 0.25` → jackpot roll (uniform `1/4` each, via `self.rng.next_range(0..4)` or `% 4` on a `next_u32`):
  1. `🪵 Timber Jackpot` → `+45 Wood` (clamped to 999)
  2. `⚗️ Golden Acorn` → `+35 Carbon Credits`
  3. `💖 Leshy's Blessing` → Full HP heal + Energy refilled to `100`
  4. `🔥 Instant Firebird Frenzy` → apply §3.2 buff immediately
- **Event:** `MysteryChest { player, pos, reward }` → chest-pop animation at the stump, reward name floats up. Lore: Baba Yaga's hut left its luck-stump behind.
- **Addiction hook:** variable-ratio reinforcement — chest pop sound + "?" icon above harvestable patches in the renderer so players *seek out* patches (existing nodes, just get a small `?` bobbing glyph client-side).

### 3.4 Blessed Golden Sapling — `8%` on Slot 1 plant
- **Roll point:** `economy.rs`/placement path for hotbar slot 1. `if self.rng.next_f64() < 0.08`.
- **Effect:** the planted sapling becomes a **Lucky Golden Sapling**: growth stage durations **÷2** (Sapling `6.0s→3.0s`, Young `18s→9s`), harvest yields **×2** Wood/Biomass, sequestration **×2** carbon offset, and it grants **×2 Credits/s** if later upgraded into Eco-Shrine. Flag on the tree entity: `blessed: bool` (one field; snapshot gets an optional bit).
- **Visual:** golden trunk tint + sparkle motes + `✨` above it while a sapling. **Event:** `BlessedSapling { pos }`.
- **Note:** cannot double-dip with GROVE Pip 1 (`3.5s`) — apply as `min(3.5s, base/2)` for stage 1 to keep GROVE Pip 1 meaningful. Yields stack multiplicatively with GROVE Pip 1 `+25%` (golden luck is meant to feel huge).

### 3.5 Implementation Checklist — as-built status ledger

> Status: all sim/server/client items **implemented** (as of the current release). One accepted implementation divergence: the luck outcomes of §3.1–§3.4 are routed through the generic juice events (`FloatingText`, `ParticleBurst`, `SoundCue`, kill-feed/banner layers) plus HUD/snapshot flags (`firebird_active`, `blessed`, `firebird_secs_remaining`) instead of the dedicated `StepEvents` variants item 4 originally specified — deterministic rolls, effects, and client juice are all live; only the enum shape differs.

| Item | Original plan | As-built status |
| :--- | :--- | :--- |
| 1. `config.rs` luck constants (`LUCKY_CRIT_CHANCE`, `FIREBIRD_*`, `STUMP_JACKPOT_CHANCE`, `BLESSED_SAPLING_CHANCE`, `SPEED_BONUS_CAP`, …) | ✅ implemented | constants live in `crates/sim/src/config.rs` |
| 2. `firebird_until` on Sprout; `blessed` on Tree | ✅ implemented | `crates/sim/src/entities.rs`; exposed via snapshot flags |
| 3. Roll points in `combat.rs` / `economy.rs` after cost/state mutation | ✅ implemented | deterministic `self.rng` rolls, hash-covered |
| 4. Dedicated `StepEvents` luck variants | ⚠️ implemented via mapping | generic `FloatingText`/`ParticleBurst`/`SoundCue` juice events + snapshot flags carry the luck outcomes (see note above) |
| 5. `step.rs` expiry + `+50%` speed cap | ✅ implemented | firebird expiry and cap in `crates/sim/src/step.rs` |
| 6. Tests (statistics, determinism, arena perf, expiry) | ✅ implemented | covered by the workspace suites (`cargo test --workspace --release`) |
| 7. Client juice (`effects`/banner/aura/chest pop, intro card) | ✅ implemented | `client/js/effects.js`-equivalent juice in `client/js/{hud,main,particles,renderer}.js`; intro card in `client/js/intro.js` |

---

## 4. Atmosphere Palette (quick reference for the client worker)
- Base forest `#1c6340` (unchanged). Luck color: **gold `#ffd700`** (crit text, frenzy aura, golden sapling, acorns). Firebird accent: **ember `#ff7b25`**. Guild/iron: **`#808080` + rust `#6e3b1f`**. Leshy green: **moss `#4a7c2f`**.
- Ambient one-liners (event feed, optional): `"Leshy murmurs: the forest remembers."`, `"The Iron-Tooth Guild marches."`, `"A feather of the Firebird drifts down…"`, `"Baba Yaga's hut creaks in the distance."`
- Audio: existing hybrid engine; luck chime (2-note sine), frenzy fanfare (perfect-5th sawtooth swell), chest pop (filtered noise + pitch-up blip).

---
*Lore accuracy notes (researched): Leshy = shapeshifting Slavic forest guardian who misguides wanderers, protects the woods, favored gifts of eggs/bread; Koschei the Deathless = skeletal near-immortal whose death hides in a needle-in-egg-in-duck-in-hare-in-chest, loves gold; Zhar-Ptitsa/Firebird = glowing bird whose golden feathers never stop shining; Baba Yaga = "with iron teeth," hut on chicken legs deep in the forest, ambiguous helper/hazard. (Sources: Wikipedia — Leshy, Koschei, Firebird (Slavic folklore), Baba Yaga.)*
