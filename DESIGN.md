# DESIGN.md — Game Design, Mathematical Balance & UI/Audio Specification

**Title:** Green Tech 2: Eco-Wars (.io)  
**Genre:** Multiplayer PvPvE Territory / Base-Builder / Class-Evolution `.io` Game  
**Heritage:** Direct evolution of `reference/green-tech` (preserving 100% of its core soul, colors, sprites, UI layout, and mechanics while finishing every half-completed panel and scaling it into an addictive 24-player `.io` ecosystem).

---

## 1. Legacy Preservation & What We Are Completing

Every constant and visual cue from `reference/green-tech` is preserved as our baseline anchor:

| Feature / Element | Original `reference/green-tech` | `Green Tech 2: Eco-Wars (.io)` Evolution |
| :--- | :--- | :--- |
| **World Background & Grid** | `#1c6340` dark forest green, `1px` black grid lines, `tileSize = 64px` | Preserved (`#1c6340` base biome with dynamic climate tinting, `200×200` tiles, `64px` tile size). |
| **Sprout Sprites & Controls** | `sproutFront/Back/Left/Right.png`, WASD/Arrows, `Shift` sprint (`2×` speed), `E` chop wood | Preserved + skin overlays, directional tool swing animation, `Space` active ability, smooth 60fps prediction. |
| **Tree Lifecycle** | Cost `2`, `tree.png`, `6000ms` grow countdown text above sapling, `#00ff00` -> `#8B4513`, `polluteRate ±0.1` | Preserved (`2` Wood cost, `6.0s` Sapling countdown text) + evolves through Young -> Mature -> Ancient World Tree / Golden Eco-Shrine. |
| **Police Station & Police** | Cost `50`, `#ff0000`, spawns max `3` `#40E0D0` Police every `3000ms`; Police shoot yellow tracer bullets (`500ms`, `30` dmg, `10` tile range) | Preserved (`50` Wood, `3.0s` spawn, `3` cap, `#40E0D0` Police with 5-segment yellow tracer bullets) + upgrades to SWAT Barracks & Eco-Ranger Outpost. |
| **Lumberjack & Knockback** | `lumberjack.png`, `#808080`, A* `pathFindRange = 50`, attacks Trees/Police/Sprout (`10` dmg/s), throws Sprout back (`1.5×` vector over `200ms`) | Preserved + escalates into Chainsaw Brutes, Bulldozer Mechs, CEO Polluter Boss, and Mega-Lumberjack. |
| **Top-Left `.bars` UI** | `#resources` (`#7c521d` brown pill, `peachpuff` text), `#carbon-emmision` (`hsl(18,40%,35%)`), unfinished `#temp` bar | Completed! `#resources` shows Wood & Biomass, `#carbon-emmision` shows global Carbon (`0–1000`), and `#temp` is now the live Global Temperature (`14.0°C–30.0°C`) & Climate Event bar. |
| **Bottom-Center 5-Slot Hotbar** | 5 `.inventory-box` slots (`tree.png` in slot 1, placeholders in slots 2–5) | All 5 slots completed with custom icons, hotkeys `1–5` (plus legacy `T`, `P`, `R`), costs, and cooldown sweeps. |
| **Right Collapsible `#side-box`** | Toggle button + 1 big showcase + 3 rows × (3 `.box` upgrade pips + icon), unwired | Fully wired as the **3×3 Tech Tree** (`GROVE`, `LAW`, `TECH` branches × 3 pips each) bought with Carbon Credits! |
| **Top-Right `.menu` Button** | Inline SVG 3-bar hamburger button, unwired | Opens the **Account (Google OAuth), Cosmetics Locker, Battle Pass & In-Game Store Modal**. |

---

## 2. Core Economy, Progression & Dual Climate Loops

### 2.1 Currencies & Resources
1. **Wood (`🪵`, Cap `999`, Start `50`):** Primary construction material. Earned by chopping grown trees (`E` or click) and eliminating Lumberjacks.
2. **Biomass (`🌿`, Cap `999`, Start `20`):** Advanced bio-fuel used for high-tier structures, class abilities, and sprint stamina regeneration. Earned from Mature Trees, overgrowth patches, and Polluter kills.
3. **Carbon Credits (`⚡`, Uncapped, Account-Persistent):** Earned continuously from your living trees sequestering carbon (`+0.25 Credits` per sequestration point per second), killing Polluter bosses, and claiming PvP bounties. Used to buy **Side-Box Tech Tree Pips** in-match and **Cosmetics / Battle Pass Tiers** in the persistent Account Store.
4. **Energy (`🔋`, Cap `100`, Start `100`):** Per-player power pool that fuels active abilities (`Space`) and Eco-Turrets. Regenerates passively at `+3/s` plus `+2/s` (up to `+5/s`) per owned Solar Panel / Wind Capacitor.

### 2.2 Experience & Leveling Curve (Levels 1–20)
- **XP Sources:**
  - Planting a Sapling: `+5 XP`
  - Harvesting a Grown Tree: `+15 XP`
  - Building a Structure: `+20 XP`
  - Killing Regular Lumberjack: `+35 XP`
  - Killing Chainsaw Brute: `+150 XP`
  - Killing Bulldozer Mech: `+400 XP`
  - Killing Enemy Sprout: `+100 XP + 25% of victim's current level XP`
  - Killing CEO Polluter / Mega-Lumberjack Boss: `+1,500 XP`
- **Cumulative XP Formula for Level $N$:**
  $$\text{XP}(N) = \text{round}\left(120 \times (N - 1)^{1.65}\right)$$
  *(Fast early levels: Level 2 = 120 XP, Level 5 Evolution = 1,180 XP, Level 10 Evolution = 4,500 XP, Level 15 Evolution = 10,400 XP).*

### 2.3 Tree Growth & Carbon Sequestration Lifecycle

| Stage | Time in Stage | HP | Color / Visual | Carbon Offset | Chop Yield (`E`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Sapling** | `0.0s – 6.0s` *(Legacy 6000ms)* | `100` | `#00ff00` tint + live countdown text (`60..0`) | `0.0 / s` | `2 🪵` (uproot) |
| **2. Young Tree** | `6.0s – 24.0s` | `160` | `#2ecc71` medium canopy (`tree.png`) | `-0.5 / s` | `6 🪵`, `1 🌿` |
| **3. Mature Tree** | `24.0s+` | `250` | `#8B4513` trunk + lush canopy | `-1.2 / s` | `12 🪵`, `4 🌿` |
| **4. Ancient World Tree** *(GROVE Pip 2 upgrade)* | Permanent | `1,000` | Giant golden-ringed canopy (`1.5×` size) | `-4.0 / s` | `35 🪵`, `12 🌿` (regrows in `8s` instead of dying!) |
| **5. Golden Eco-Shrine** *(GROVE Pip 3 upgrade)* | Permanent | `850` | Radiant cyan/gold aura (`1.6×` size) | `-6.5 / s` | Generates `+2 ⚡ Credits/s` & `+5 HP/s` aura in 8-tile radius |

### 2.4 Global Carbon Emission & Temperature Mathematics

Every second (`30 ticks`), the server updates the global climate state shared by all 24 players:

$$\text{NetCarbonRate}(t) = 1.5_{\text{base}} + \sum \text{PolluterEmissions}(t) + \text{TreeDeathsThisSec} \times 2.0 - \sum \text{TreeSequestration}(t)$$

$$\text{Carbon}(t) = \text{clamp}\left(\text{Carbon}(t - 1) + \text{NetCarbonRate}(t) \cdot \Delta t,\; 0.0,\; 1000.0\right)$$

*(Note: Carbon starts at `500.0 / 1000.0` at match start so players can push it down toward Gaia Bloom or watch it climb toward Catastrophe).*

Global Temperature (`#temp` bar, displayed as `14.0°C` to `30.0°C` and mapped to `0..1000` on the bar) lags smoothly behind Carbon:

$$\text{TempTarget}(t) = 14.0 + 16.0 \times \frac{\text{Carbon}(t)}{1000.0}$$

$$\text{Temp}(t) = \text{Temp}(t - 1) + \left(\text{TempTarget}(t) - \text{Temp}(t - 1)\right) \times 0.04 \cdot \Delta t$$

### 2.5 Climate Event Table (Driven by `#temp`)

| Climate Event | Temperature Range | World & Gameplay Modifier | Visual & Audio Cue |
| :--- | :--- | :--- | :--- |
| **🌸 Gaia Bloom** | `≤ 16.5°C` | Trees grow `2×` faster; harvest yields `+50%`; all players regenerate `+3 HP/s` and `+2 ⚡/s`. | Emerald bloom tint, floating cherry/pollen petals, major-chord synth pad. |
| **🌤️ Temperate (Cool)** | `16.5°C – 20.5°C` | Standard baseline rules. | Crisp `#1c6340` forest floor. |
| **🌫️ Smog Haze** | `20.5°C – 23.5°C` | Lumberjack movement speed `+15%`; Solar Panel output `-25%`. | Amber-gray smog vignette overlay. |
| **🌧️ Acid Rain** | `23.5°C – 26.0°C` | Unprotected structures take `2 HP/s` corrosion damage; CEO Polluter Boss can spawn. | Diagonal neon-green acid raindrops + periodic thunder SFX. |
| **🪓 Mega-Lumberjack Alert** | `26.0°C – 28.5°C` | Spawns the **Mega-Lumberjack Boss** + 6 Brutes with a server-wide siren. | Crimson warning pulse + boss radar marker. |
| **🔥 Climate Catastrophe** | `≥ 28.5°C` | 30-second Emergency Cool-Down timer! If players do not drop Temp below `28.0°C` by killing polluters/planting trees, a Meteor/Firestorm resets outer structures and triggers an Era Reset. | Screen heat-shimmer + klaxon alarm. |

---

## 3. Complete 5-Slot Hotbar, Buildings & 3×3 Side-Box Tech Tree

### 3.1 The 5-Slot Inventory Bar (Bottom Center)

| Slot | Hotkeys | Item Name | Base Cost | Cooldown | Placement & Upgrade Behavior |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Slot 1** | `1` or `T` | **Sapling / Tree** | `2 🪵` | `0.25s` | Plants a Sapling on an empty tile. Clicking an existing Mature Tree when **GROVE Pip 2/3** is unlocked upgrades it to an **Ancient World Tree** (`60 🪵 + 25 🌿`) or **Golden Eco-Shrine** (`120 🪵 + 60 🌿`). |
| **Slot 2** | `2` or `P` | **Police Station** | `50 🪵` | `1.0s` | `400 HP`, `#ff0000` badge. Spawns 1 `#40E0D0` Police Officer every `3.0s` (cap `3` per station). Officers patrol within 14 tiles and shoot yellow tracer bullets (`30 dmg`, `0.5s` fire rate, `10` tile range) at Lumberjacks and hostile raiders. |
| **Slot 3** | `3` | **Solar Capacitor** | `25 🪵 + 10 🌿` | `0.8s` | `220 HP`, `#f1c40f` solar array. Generates `+3 Energy/s` and `+0.5 ⚡ Credits/s` for owner; energizes nearby turrets. |
| **Slot 4** | `4` or `R` | **Vine / Spike Wall** | `12 🪵 + 4 🌿` | `0.3s` | `450 HP` defensive barrier (replaces raw Rock placement). Blocks enemies & deals `20` contact thorn damage + `1.0s` slow to attacking Lumberjacks or enemy Sprouts. |
| **Slot 5** | `5` | **Eco-Turret / Mortar** | `70 🪵 + 30 🌿` | `1.5s` | `350 HP` automated defense tower. Fires high-velocity seed projectiles (`25 dmg`, `0.8s` interval, `12` tile range). Upgrades to **Seed Mortar** (`45 AoE dmg` + 25% chance to sprout a free Sapling on hit!). |

### 3.2 The Right-Edge Collapsible Side-Box (3 Branches × 3 Pips)

Completing the exact DOM structure in `reference/green-tech/index.html` (`#side-box-container` -> `.big-image` class banner + 3 `.small-image-container` rows, each with 3 `.box` pips):

- **Pip Costs:** Pip 1 = `40 ⚡ Credits`, Pip 2 = `80 ⚡ Credits`, Pip 3 = `140 ⚡ Credits`.
- **Row 1 — 🌳 GROVE Branch (Forestry & Sequestration):**
  - **Pip 1 (Fast Saplings):** Sapling growth time reduced from `6.0s` to `3.5s`; chop yield `+25%`.
  - **Pip 2 (Ancient World Tree):** Unlocks upgrading Mature Trees into `1,000 HP` Ancient World Trees (`-4.0/s` carbon offset, regrows when chopped).
  - **Pip 3 (Golden Eco-Shrine):** Unlocks upgrading Trees into Golden Eco-Shrines (`-6.5/s` carbon offset, heals friendly units & generates `+2 ⚡/s`).
- **Row 2 — 🚓 LAW Branch (Police & Fortifications):**
  - **Pip 1 (Patrol Surge):** Police Station spawn cap increased from `3` to `5`; Police Officer HP `100 -> 150` and movement speed `+35%`.
  - **Pip 2 (SWAT Barracks):** Stations upgrade to SWAT Barracks (`650 HP`); Police fire cryo-net rounds that slow targets by `40%` for `1.5s` and deal `42 dmg`.
  - **Pip 3 (Eco-Ranger Outpost):** Police gain energy shields (`220 HP`), `55 dmg` twin lasers, and repair nearby friendly structures for `+8 HP/s`.
- **Row 3 — ⚡ TECH Branch (Energy, Walls & Heavy Ordnance):**
  - **Pip 1 (Overcharged Grid):** Solar Capacitors generate `+6 Energy/s` and grant a `+15%` movement speed aura to owner within 6 tiles.
  - **Pip 2 (Poison Thorn Walls):** Slot 4 Walls gain `700 HP` and apply `8 dmg/s` stackable bio-poison for `4s` on contact.
  - **Pip 3 (Seed Mortar Artillery):** Slot 5 Eco-Turrets upgrade into long-range Seed Mortars (`16` tile range, `45 AoE dmg`, spawns Saplings on impact).

---

## 4. Sprout Class Evolution Tree (Levels 5, 10, 15) & Active Abilities (`Space`)

Every Sprout begins as a **Sproutling** (`100 HP`, `40 melee dmg`, `180 u/s` walk speed, `320 u/s` sprint speed, **Dash** ability on `Space`). At **Level 5**, **Level 10**, and **Level 15**, an interactive evolution banner lets the player evolve:

| Tier | Evolution Path A: **Guardian** | Evolution Path B: **Bio-Engineer** | Evolution Path B/C: **Stalker / Raider** |
| :--- | :--- | :--- | :--- |
| **Level 5** | **🛡️ Warden** (`160 HP`, `45 dmg`, `+20%` harvest, Ability: **Overgrowth** — instantly matures Saplings in 5-tile radius & heals self `35 HP`, `14s CD`) | **⚙️ Bio-Engineer** (`135 HP`, `40 dmg`, `-20%` build cost, Ability: **EMP Vine-Net** — stuns enemies & disables enemy turrets in 5-tile radius for `2.5s`, `15s CD`) | **🗡️ Raider** (`125 HP`, `55 melee dmg`, `+15%` speed, fires a ranged Seed Dart on primary attack, Ability: **Razor Dash** — 3× speed dash dealing `45 dmg` through targets, `8s CD`) |
| **Level 10** | **🌲 Grove Warden** (`240 HP`, `55 dmg`, structures in 8-tile radius gain `+25%` armor) | **🔋 Bio-Architect** (`200 HP`, `45 dmg`, Turret cap `2 -> 4`, Station cap `3 -> 5`) | **🏹 Woodland Stalker** (`180 HP`, `65 dmg`, dual Seed Darts, `+25%` damage to structures & bountied players) |
| **Level 15** | **👑 Gaia Titan** (`380 HP`, `75 AoE stomp dmg`, **Knockback Immune**, Ability: **Titan Stomp** — `90 AoE dmg` + roots enemies for `2.5s` + spawns 3 Saplings) | **💎 Eco-Mogul** (`300 HP`, `55 dmg`, all owned structures generate `+0.5 ⚡ Credits/s` passively; EMP Net also overcharges friendly turrets `+50%` fire rate) | **⚡ Apex Stalker** (`250 HP`, `80 dmg`, 3-round Seed Burst + brief camouflage while sprinting in forest tiles) |

---

## 5. AI Ecosystem: 24-Player Bot Lobby + Escalating Lumberjack Faction

To ensure the game is immediately chaotic, competitive, and addictive even when playing solo on localhost:

### 5.1 Rival Sprout AI Bots (`24 - human_players`)
Each bot has a realistic `.io` name, a chosen cosmetic skin, levels up with XP, buys tech pips, evolves classes, and runs a 10Hz utility-AI state machine:
1. **🌱 Farmer Bots (40%):** Claim a quiet map quadrant, plant dense `4×4` tree orchards, build a ring of Vine Walls, place 2 Police Stations, upgrade the `GROVE` branch, and harvest peacefully unless attacked.
2. **⚔️ Raider Bots (35%):** Farm to Level 5 (`Raider`), hunt bountied players or undefended tree farms, use `Razor Dash` to dodge bullets, and retreat at `<30% HP`.
3. **🌍 Eco-Guardian Bots (25%):** Prioritize keeping Global Temperature `< 20°C` by hunting Lumberjacks, Brutes, and Bosses, upgrading the `LAW` branch, and clustering around the Mega-Lumberjack during boss waves.

### 5.2 Escalating AI Lumberjack Faction
| Enemy Type | Spawn Condition | HP | Speed | Damage | Carbon Emission | Special Behavior |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **🪓 Regular Lumberjack** | Always (`2–16` active based on time & carbon) | `100` | `140 u/s` | `10 / 1.0s` | `+0.8 / s` | Uses A* (`50` tile range) to chop grown Trees or knock back Sprouts (`moveBy` impulse). Drops `20 🪵 + 15 🌿 + 10 ⚡`. |
| **⛓️ Chainsaw Brute** | Match time `> 2m` or Carbon `> 550` | `320` | `125 u/s` | `25 / 0.8s` (`2×` vs Trees) | `+2.5 / s` | Cleaves Saplings and Mature Trees alike. Drops `50 🪵 + 30 🌿 + 35 ⚡`. |
| **🚜 Bulldozer Mech** | Match time `> 5m` or Carbon `> 700` | `850` | `105 u/s` | `45 / 1.2s` | `+6.0 / s` | Charges straight toward player bases; crushes Walls; stunned for `3.0s` by EMP Vine-Net. Drops `120 🪵 + 80 🌿 + 90 ⚡`. |
| **🎩 CEO Polluter Boss** | Acid Rain (`≥ 23.5°C`) or every `4 minutes` | `2,800` | `95 u/s` | `55` ranged smog + `35` melee | `+15.0 / s` | Summons 3 Chainsaw Brutes at `50% HP`. Killing it instantly lowers Global Carbon by `-180` and awards `+300 ⚡ Credits`! |
| **🔥 Mega-Lumberjack** | Mega Alert (`≥ 26.0°C`) | `4,800` | `100 u/s` | `65` cleaver + flame trail | `+20.0 / s` | World Raid Boss with a top-center Boss HP bar. Killing it lowers Global Carbon by `-300` and grants `+600 ⚡ Credits`! |

---

## 6. Cosmetics, Battle Pass & In-Game Store Catalog

Accessible anytime via the top-right **Hamburger Menu (`.menu`)** or keyboard shortcut `B` / `Esc`:

| SKU ID | Display Name | Category | USD Price | Carbon Credit Price | Visual Effect in Renderer |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `skin_daisy` | **Daisy Sprout** | Sprout Skin | `$0.99` | `300 ⚡` | Golden-white daisy petal halo around Sprout sprite |
| `skin_solar_knight` | **Solar Knight** | Sprout Skin | `$2.99` | `800 ⚡` | Glowing cyan/gold visor & solar cape trail |
| `skin_gaia_avatar` | **Gaia Avatar (Legendary)** | Sprout Skin | `$5.99` | `1,800 ⚡` | Orbiting emerald leaves + rainbow bioluminescent aura |
| `tree_cherry_blossom` | **Sakura Cherry Blossom** | Tree Variant | `$1.99` | `500 ⚡` | Your planted trees bloom pink Sakura canopies with falling petals |
| `tree_cyber_pine` | **Neon Cyber-Pine** | Tree Variant | `$1.99` | `500 ⚡` | Synthwave neon-cyan wireframe/holo pine canopy |
| `drone_bumblebee` | **Bumblebee Patrol Pack** | Police Skin | `$1.49` | `400 ⚡` | Your Police Stations spawn striped Bee Drones firing honey-lasers |
| `kill_petal_burst` | **Petal Supernova** | Kill Effect | `$1.49` | `400 ⚡` | Eliminated enemies explode into a 36-particle flower shockwave |
| `supporter_pass` | **Founder Supporter Pass** | Account Pass | `$9.99` | *USD / Sandbox* | `[👑 FOUNDER]` gold leaderboard badge, `+1,000 ⚡` instant bonus, unlocks Sakura Tree & Solar Knight |
| `battle_pass_s1` | **Season 1: Gaia Rising Pass** | Battle Pass | `$4.99` | `1,200 ⚡` | Unlocks 10-tier seasonal reward track with instant tier-claim buttons |
| `credits_pack_1000` | **1,000 Carbon Credits Pouch** | Currency Pack | `$1.99` | *USD / Sandbox* | Instantly credits `+1,000 ⚡` to persistent SQLite wallet |
| `credits_pack_5000` | **5,000 Carbon Credits Vault** | Currency Pack | `$7.99` | *USD / Sandbox* | Instantly credits `+5,000 ⚡` to persistent SQLite wallet |
