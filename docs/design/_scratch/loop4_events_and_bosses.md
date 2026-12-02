# Loop 4 Scratch — Theatrical Bosses, Climate Spectacles & Clutch Comebacks

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 4 (Theatrical Encounters & Live-World Juice) — scratch input for `04-LORE-EVENTS-AND-JUICE.md`
**Status:** Draft
**Feeds:** Pillar 3 (Thermostat Warfare), Pillar 5 (Anti-Snowball & Counter-Knowledge), Pillar 4 (Relic drops close the Loop 3 loop)
**Reads as prerequisites:** `DESIGN.md` §2.5 & §5.2, `01-DIAGNOSIS-AND-PILLARS.md` §1–§3, Loop 2 scratch (`loop2_chain_engines.md` Chains 1–8 + GDL, `loop2_kinetic_combat.md` knock-surfing), Loop 3 scratch (`loop3_relics_and_strains.md` §1.0 Relic Frame), `LORE.md` §1 (Koschei, Iron-Tooth Guild).

**Design law for this whole document — the "Three-Tell Rule":**
> Every attack, phase transition, and climate escalation must expose **(1) a telegraph** (≥0.6s of readable warning: ground decal, sound, bark), **(2) a dodge/counter verb** (an existing movement or build tech — never a new button), and **(3) a punish window** (the boss/event *pays* you for reading it: damage amp, dropped loot, carbon relief). No unavoidable damage, no cutscene you watch instead of play. All boss AI is deterministic state on existing entities (`self.rng` only for cosmetic jitter and loot rolls — golden hash covers everything).

**Golden baseline (unchanged):** CEO Polluter `2,800 HP` · `95 u/s` · `55` ranged / `35` melee · `+15.0/s` carbon · −180 Carbon & `+300 ⚡` on kill. Mega-Lumberjack `4,800 HP` · `100 u/s` · `65` cleaver · `+20.0/s` carbon · −300 Carbon & `+600 ⚡` on kill. Existing `WaveDirector::observe_count` bookkeeping and the phase-summon rule (CEO summons 3 Brutes at 50% HP) are kept and *expanded*, never deleted.

---

## 1. Multi-Phase Boss Overhaul

### 1.0 The Boss Phase Frame (shared contract)

| Rule | Spec |
| :--- | :--- |
| **Phase state** | One `phase: u8` + `phase_channel: Option<f32>` (seconds remaining) field on the boss entity. Phase thresholds are HP fractions; transition *channels* for 2.0s during which the boss is **invulnerable, rooted, loud** — the theatrical beat. Channel emits a `BossPhaseChange { boss, new_phase, pos }` StepEvent (additive wire variant; old clients ignore). |
| **Boss HP bar** | Top-center segmented bar (one segment per phase) with the active segment pulsing; segment boundaries show a hairline at the HP threshold. Client-only rendering of existing boss HP — no new wire field beyond `phase`. |
| **Aggro law** | Boss targets the *noisiest* nearby player (Chain 5's bribe economy) blended 50/50 with highest structure-density quadrant — bosses want spectacle, not the weakest player. Anti-snowball: a boss parked on the leader is a **public utility** everyone can farm. |
| **Drops** | Boss loot follows the Loop 3 §1.0 Relic Frame: CEO death → 40% relic roll (Koschei's Ledger at Legendary weight); Mega first death → **guaranteed** relic. Loot bursts as ground pickups (existing drop economy), never direct-to-inventory — contested by design (Pillar 5). |
| **Determinism tests** | (a) Phase transition at exact HP tick, both bosses; (b) parry/stagger interactions in seeded unit tests; (c) golden hash + `headless_bot_arena_3000_ticks` perf unchanged (all phase logic O(1) per tick, telegraph decals are client-rendered from event data). |

### 1.1 🎩 CEO Polluter — *"Koschei's tax collector"* (2,800 HP)

**Theme:** a mortal magnate who fights like a corrupt quarterly earnings report — Phase 1 is *money* (drones, bribes, denial), Phase 2 is *hostile acquisition* (heavy machinery, artillery). Every attack buys or burns something, and every tell is ledger-flavored.

**Spawn drama (both phases shared):** spawns with a 3s "arrival" channel — a gold-edged limousine-door SFX, a top-hat radar ping map-wide, and the bark broadcast (§3.1 B1). During arrival the CEO is invulnerable and *emits double carbon* — kill-priority pressure from second one.

#### Phase 1 — "Q3 Earnings Call" (100% → 50% HP)

| Attack | Telegraph (Three-Tell #1) | Effect | Counter verb (Tell #2) | Punish window (Tell #3) |
| :--- | :--- | :--- | :--- | :--- |
| **Quarterly Tax Bribe-Drones** | 4 golden coin-drones (60 HP each) launch from his hat with a cash-register *ka-ching*; they visibly pick a player each and trail gold lines. | Drone orbits its target for 5s, then latches and **siphons 15% of their carried Wood + Credits per second** back to the CEO (he heals 2 HP per 10 stolen). Shooting the CEO does nothing to the siphon. | Shoot the drone (60 HP, one turret volley). A *bribed* player can also sprint through a Thorn Wall — the drone detonates on the thorns (contact 20 dmg kills it). | Every drone destroyed drops **25 ⚡** at the kill site. Feed the drones to a turret line and the boss *funds your tech tree*. Deliberate bait tech: stand in turret range and let them latch. |
| **Smoke Barrel Salvo** | CEO stamps his cane 3× (0.9s total); 3 rust barrels arc to marked 2-tile ground decals (dark rust rings, 0.8s of travel). | Barrel lands, vents for 1.5s (gray plume), then **explodes: 40 AoE + a persistent 6s smoke pool (+0.6°C/s local Fever, blocks turret line-of-sight through it)**. | Walk out of the decal (plenty of time), or knock-surf *out* (Loop 2 movement stack). Eco-Ranger/EMP Vine-Net pops a barrel early mid-air? No — EMP **detonates the venting barrel harmlessly** (LAW counter-play synergy). | A detonating barrel deals 40 to **anything**, including Brutes and the CEO's own drones. Pip a Brute into a venting barrel (Chain 5 surf tech) for a free 40. |
| **Bribe the Watch (1×/phase)** | CEO flips a gold coin in a visible 1.2s arc over his head; nearby Police Stations get a "$" badge overlay. | For 8s, all Police Officers within 14 tiles of the coin-arc **switch sides** (gray badges, shoot Sprouts, ignore Lumberjacks). Stations themselves stay loyal. | Kill the CEO (interrupts), leave the radius, or EMP Vine-Net the *station* (stuns its spawns for 2.5s — the taser Body-Cam reboot). | Officers coming off the bribe are **staggered 1.0s** (moral whiplash) — free kills/XP, and each ex-bribed Officer grants 15 ⚡ "back-pay" to the nearest player. |

#### Phase 2 — "Hostile Takeover" (< 50% HP, 2.0s invulnerable channel)

Transition channel: CEO tears off his coat revealing rusted bulldozer plating, sirens rise, **2 Bulldozer Mechs escort-spawn flanking him**, bark B2 fires. Carbon emission stays `+15.0/s` (baseline invariant) — Phase 2's threat is *damage and territory*, not a hidden climate cheat.

| Attack | Telegraph | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- | :--- |
| **Hostile Takeover Escort** | The 2 escort Mechs stay within 6 tiles of the CEO; a rust chain-tether renders between them. | Mechs body-block and charge (standard Mech behavior, `DESIGN.md` §5.2) but **share a damage pool with the tether**: 25% of all damage dealt to the CEO while both Mechs live is redirected to them. EMP Vine-Net stuns Mechs 3.0s and **severs the tether** (redirect off until they physically re-link). | EMP the Mechs (Bio-Engineer / SWAT cryo-nets), or bait Mech charges into Thorn Walls (crush → 20 contact dmg each). | Tether severed = CEO takes **125% damage** for 5s (exposed, unguarded). Kill both Mechs = CEO is **rooted 3s** ("audit paralysis") with a 2× damage amp. |
| **Telegraph Mortar Barrage** | CEO plants his cane; a **2.5s ledger-page flurry** surrounds him; then 9 red-tinted impact diamonds paint the ground in a expanding ring pattern, filling over 1.2s before each shell lands in sequence (inner → outer). | Each shell: `55` AoE (his ranged number — one consistent boss damage language), 1.5-tile radius, leaves brief scorch (+0.3°C local, 3s). Ring pattern means **the safe zones are the seams between diamonds** — readable, dodgeable geometry. | Stand in a seam; knock-surf between seams; or **stand behind an Ancient World Tree / Golden Eco-Shrine — shells cannot target within 1 tile of an Ancient** (the Sacred Oak shelters its children). | If a shell lands **on the CEO's own escort** (bait him with Mech positioning), it deals full 55 to them. Each seam-dodged full ring grants the dodger 10 ⚡ ("hazard pay") — up to 90 ⚡ per barrage for perfect reads. |

**Climax kill (CEO):** at 0 HP he does not die — he **bankrupts**: 1.0s gold-implosion (all drones/siphons die, bribed Officers snap back staggered), drops `150 🪵 + 80 🌿 + 220 ⚡` (existing table) plus a **40% relic roll weighted to Koschei's Ledger**. Global Carbon −180 (existing). Server broadcast B3.

#### Koschei's Ledger 📒 — *Legendary / Rule-Writer (A) — CEO exclusive relic*

| Field | Spec |
| :--- | :--- |
| **Drop source** | CEO kill, 40% roll (Legendary weight inside that roll). |
| **Rule-bending effect** | **You see the Guild's books.** All Lumberjack-faction entities within 20 tiles render their **exact HP, aggro target, and next attack cooldown** to you (client overlay from existing snapshot data — zero new sim state, pure information asymmetry). Additionally, Bribe-Drones and Witch's Tollgates **read you as paid-up**: you are never a siphon or toll target. |
| **Downside / tell** | The ledger demands reconciliation: every 12s you must have **chopped, planted, or damaged something** in the last 12s or the ledger fines you 5 ⚡ (activity pressure — you cannot camp intel). Tell: a floating open ledger with a quill scratching; audible page-flip at 12 tiles. Heat: +2/s — the Guild knows who has the books. |
| **Chain synergy** | **Chain 5 (Piper):** perfect aggro reads = perfect boss delivery. **Chain 8 (Goose):** toll-immunity is the courier's dream. With Koschei's Hollow Needle (Loop 3 §1.1): the man who cannot die now also cannot be robbed — the classic cursed double-relic gamble (both drop on death; you are the juiciest target on the map). |

---

### 1.2 🔥 Mega-Lumberjack — *"the Guild's iron giant"* (4,800 HP)

**Theme:** not a villain, a **machine of the forest gone wrong** — a rusted titan whose furnace *is* the Fever. Phase 1 teaches knockback-surfing (Pillar 1 physics tech as mandatory counterplay); Phase 2 turns him into a walking climate hazard with an exposed weakpoint. He is the only entity whose counter verbs are *movement tech first, DPS second*.

**Spawn drama:** the Mega Alert siren (existing `26.0°C` event) plus a 2s ground-quake channel: screen shake ramps, footstep booms, then the boss **erupts from the ground** at the hottest map quadrant (local Fever weighted) with 6 Brutes (existing wave). Bark B4. Boss HP bar segmented in two.

#### Phase 1 — "The Clear-Cut" (100% → 40% HP)

| Attack | Telegraph | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- | :--- |
| **Sweeping Cleave** | Axe raises 1.0s with a **white arc decal** (140° frontal cone, 4-tile radius) and a whetstone *shiiiing*; the arc flashes once 0.3s before the swing. | `65` (his one damage number) to everything in the cone + heavy **knockback impulse** (6-tick `moveBy` shove, ~6 tiles — standard knock physics, so it is *surfable*). | Walk out, or — the mastery read — **let the edge of the cone hit you and knock-surf** (Loop 2: cancel knockback into a 480 u/s glide with correct timing). Dash cancels the shove entirely. | 1.2s recovery after each cleave: Mega is **stagger-primed** (see Weakpoint below) and takes **+30% melee damage** while the axe is planted. |
| **Knock-Surfable Shockwave** | Axe slams the ground (distinct from cleave: overhead, no cone decal — a **radial ring decal** expanding 0.7s). | Expanding ring (9-tile radius over 0.7s): `35` + knockback to anything the ring *crosses*. The ring is a **physical wave: any player already moving away at ≥ 240 u/s gets carried — surfed — by the wave's own impulse** (additive velocity, Pillar 1's vector law) instead of being hit. | Sprint/jump the timing: match wave direction, ride it. Standing still or sprinting *into* it = full hit. | The wave **fells half-HP trees it crosses** (Domin Chain 4 primer!) and **cracks Bulldozer Mechs and Brutes for 35** — surf *behind* enemy chaff and let his own wave harvest them. Every surfed wave grants 8 ⚡ ("cowabunga bonus", max 24/boss). |
| **Flame Trail (passive)** | Ember tiles glow 0.5s before igniting. | His path ignites ground (existing flame-trail flavor): `8 dmg/s`, +0.2°C/s local Fever per burning tile cluster. | Don't stand behind him; walls don't block the trail but **fire clears Brambles at 2×** (Loop 2 fire-counter language — one rule, everywhere). | Burning tiles **drop Volatile Biomass** where they consume mutant flora (Chain 7 feedstock). A Pyro build deliberately walks the Mega in circles through a Bramble field — he is a Volatile-Biomass thresher. |

#### Phase 2 — "Furnace Overdrive" (< 40% HP, 2.0s invulnerable channel)

Transition: chest grate blasts open, **furnace roar**, bark B5. His internal furnace dumps heat: the **local Fever in a 12-tile radius around him spikes +0.8°C/s until he leaves the area or dies — sustained local Acid Rain (≥ 23.5°C) follows him**. He is now a walking micro-climate (Thermostat Warfare made flesh): the intended counter is to **lure him to cold ground** — over a Ley-Line grid (Chain 1 arcs), near a Golden Eco-Shrine (−6.5/s carbon offset aura), or into a dense wild grove — where the local Fever fights him to a stalemate.

| Element | Telegraph | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- | :--- |
| **Overdrive aura** | Constant orange heat-shimmer dome + ember particles; a visible local-Fever readout floats over the furnace. | Local Acid Rain in his footprint: structures take `2 HP/s` corrosion (event rules applied locally), his own Brute escorts take it too. | Fight him inside your **own** cooled zones (shrine/grid/grove). Ranged-only players fight from outside 12 tiles. | If local Fever around him is pushed **below 22.0°C** (cooling tech out-pacing the furnace), Overdrive **sputters**: his speed drops to `80 u/s` and cleave cooldown doubles for as long as the cold holds. A prepared Eco-Guardian with shrine + TECH-2 cooling arrays can *fridge the boss*. |
| **Weakpoint — Axe-Parry the Cleave** | Phase 2 cleaves keep the 1.0s white arc decal, but the axe head **glows ember-gold during the last 0.3s** (the parry-window tell). | **Melee-chop (E) into the glowing axe head within the 0.3s window = PARRY**: the axe recoils; Mega is **staggered 2.5s** (rooted, furnace vents white steam), takes **2.5× damage** from all sources, and the parrying player gets a free 6-tile knock-impulse *away* (free disengage). | Time the chop into the decal (0.3s window — a genuine skill read, identical input to chopping a tree: zero new verbs). | Miss the parry and you eat the full cleave — the risk is real. 3 successful parries in one fight shatter the axe haft: Mega loses cleave entirely for 10s and bark B6 fires. |
| **Weakpoint — Slam him into Ancients** | Ancient World Trees (GROVE-2, 1,000 HP) visibly **root-glow** when the Mega is within 3 tiles (golden chain light, the Sacred Oak's chain tightening). | **Knockback-impulse the staggered/parried Mega into an Ancient's tile**: the tree's roots seize him — **2.0s full stun + 1,000 damage burst (golden chain-snap)**. Standard knock sources: Razor Dash, Titan Stomp, cryo-net shatter, mortar recoil. | Physics-lawyering (Pillar 1): parry → he's staggered *and rooted in place* → dash-shove him 3 tiles into the glowing Ancient. The intended Phase-2 kill loop, worth ~20% of his HP per slam. | Each Ancient that catches him **cools local Fever −1.5°C** (the chain draws heat from the furnace). Kill the Mega *via* Ancients and the local Acid Rain he created clears instantly. An Ancient used this way is consumed (roots burn out) — you are spending your sequestration for burst: a real Guardian's dilemma. |

**Climax kill (Mega):** he topples **directionally** — a 3.5-tile falling-timber kill zone in his facing direction (telegraphed 1.0s by the groan + lean, `45` dmg + knock to anything in it; the final joke: the world's biggest tree-fell). Then: −300 Carbon (existing), `+600 ⚡` (existing), **guaranteed relic on first death** (Loop 3 frame: Koschei's Hollow Needle or Firebird Feather), and the corpse becomes a **harvestable "Iron Colossus Stump"** (OvergrowthPatch-class node, 5 uses, Lucky Stump roll 25% — Baba Yaga's hut came to see the show). Broadcast B7.

---

## 2. Theatrical Climate Fever Events — 6 Events with Micro-Objectives

**Event frame (all six):** each event now ships with (a) an **entrance beat** (1.5s banner + world audio shift), (b) **at least one interactive micro-objective** — a small, contestable, optional thing worth doing *because of* the event, and (c) a **clutch comeback hook** — a lever that lets losing/tempo-behind players to convert the *crisis itself* into a swing. Global modifiers from `DESIGN.md` §2.5 stay byte-identical; everything below is *additive on top*.

Wire: micro-objective entities reuse existing entity kinds (OvergrowthPatch nodes, Saplings, drones, boss units) with event-scoped flags; new `StepEvents` variants (`LeyNodeCaptured`, `PollenCloudHarvested`, `SmogTowerDestroyed`, `RainshieldRaised`, `ParryStreak`, `EraAverted`) — additive, old clients ignore. All spawning goes through the existing `WaveDirector`/`step.rs` paths (never starves `observe_count` — AGENTS.md §5 invariant 4).

### 2.1 🌸 Gaia Bloom (≤ 16.5°C) — "Leshy's blessing returns"

- **Entrance beat:** all tree canopies shed one synchronized petal pulse (cherry drift, major-chord pad — existing cue, amplified).
- **Micro-objective — Pollen Clouds:** 4–6 drifting golden pollen clouds (3-tile radius, 20s lifetime) wander slowly across the map. Stand inside 2s to **harvest** one: `+15 ⌚→ ⚡ 20` credits and a 10s `+15%` speed petal-trail buff. Contested: only one harvest per cloud, so two farmers *race*. Clouds drift toward the densest grove — the best territory gets the best weather (spatial tension, Diagnosis §1.1).
- **Clutch comeback hook — the Bloom Window:** during Gaia Bloom, **any Sapling planted by a player below 500 total Wood earned this match grows instantly to Young** (Leshy feeds the struggling). A robbed/raided player can restart an economy in one Bloom. Anti-snowball by construction (Pillar 5).
- **Bark/ambient:** `"Leshy murmurs: the forest breathes again."` Kill-feed banter on a Pollen steal: `" stole the last pollen cloud. Rude."`

### 2.2 🌤️ Temperate / Cool (16.5–20.5°C) — "Truce weather"

- **Entrance beat:** crisp `#1c6340` floor return; soft birdsong layer fades in.
- **Micro-objective — Wandering Wildfire Seeds:** baseline weather is the only event with *nothing to fear and nothing free* — by design, it is the **build-and-bargain window** (Chain 8 Goose deliveries only count at full value in Temperate; Ley-Line arcs run at peak efficiency). One gentle objective: **3 Lucky Stump nodes spawn per Temperate period** (the 25% jackpot roll, `LORE.md` §3.3) at contested map thirds — small treasure skirmishes without event pressure.
- **Clutch comeback hook:** a player at `< 30%` of the leader's net worth who harvests any Stump during Temperate gets **double jackpot rewards**. The calm literally pays the wounded.
- **Bark:** `"The Grove is calm. Fortify. Foolish."` (Iron-Tooth war-drums faintly in the far audio field — the next event is always coming.)

### 2.3 🌫️ Smog Haze (20.5–23.5°C) — "The Guild's smoke screen"

- **Entrance beat:** amber-gray vignette closes in (existing), plus 2 slow airship silhouettes cross the sky (client ambient, zero sim cost).
- **Micro-objective — Smog Towers:** 3 **Guild Smog Bellows Towers** (350 HP each, rust chimney) spawn at map power points, each `+1.5/s` carbon while standing (a visible, killable slice of the meter — the abstract number gets a body). Destroying one: **−60 Carbon** (instant `relieve_carbon`) + `40 ⚡` to every contributor within 6 tiles.
- **Tactical twist (visible):** the amber haze **reduces turret and Police vision range by 25%** (matches the Lumberjack `+15%` speed — glass halves both ways). Smog is the *raider's* event: ambushes, Goose heists, Bramble-corridor raids.
- **Clutch comeback hook — Vulture Salvage:** every structure **destroyed by anyone** during Smog Haze drops a salvage crate (`8 🪵 + 5 🌿`) at its rubble — war scavenging. A broke player trailing the pack can make a living off *other people's* burning bases without winning a single fight.
- **Bark:** `"The Iron-Tooth Guild files its emissions report."`

### 2.4 🌿 Acid Rain (23.5–26.0°C) — "Weaponized weather"

- **Entrance beat:** diagonal neon-green rain (existing) + first thunderclap **breaks a random decorative stump** (Baba Yaga's hut flees the storm — lore cameo).
- **Micro-objective — Rainshield Constellation:** 5 **Ley-Crystal nodes** (OvergrowthPatch-class, 200 HP, glowing cyan) spawn across the map. A player who **chops-harvests** one carries a **Rainshield** (60s): no corrosion to self *and a 4-tile umbrella radius* protecting friendly structures from rain corrosion. Competing players can shoot the crystal first (destroy = drops 10 ⚡ crystal shards for the destroyer). Co-operation vs. robbery: every rainfall is a negotiation.
- **Tactical twist:** Wet stacks (Chain 1/6 primer) apply to everyone in the open — Acid Rain is the **Ley-Line and Cryo-Net player's season**. Chain-lightning forks at 2.8× DPS; flash-freeze nets shatter for double. The rain is a *conductive battlefield*, not just a penalty.
- **Clutch comeback hook — Bottled Sky:** 2 **Bottled Acid Cloud** relics (Loop 3 §1.7) spawn at contested points during the first Acid Rain of a match. The losing player who grabs one owns the only on-demand Wet/Poison primer on the map — a tempo grenade in a bottle, refillable only by standing in the rain itself.
- **Bark:** `"The sky itself files a complaint."` (CEO Polluter can spawn in this band — his arrival bark B1 lands *during* thunder, for free drama.)

### 2.5 🪓 Mega-Lumberjack Alert / Iron Giant Alert (26.0–28.5°C) — "The world raid"

- **Entrance beat:** existing crimson pulse + siren, plus the 2s ground-quake channel (§1.2) and B4.
- **Micro-objective — the Public Boss Fight:** the Mega is a **shared-world raid**: his `−300 Carbon / +600 ⚡` payout is **split by contribution share** (damage dealt, parries landed, Ancients used) to *every* participant — including the contribution of "waved him into a rival's base and let their turrets work" (Chain 5 delivery counts via damage attribution). Eco-Guardian bots already cluster during his waves (`DESIGN.md` §5.1) — the event is a temporary server-wide truce by *interest*, not by rule.
- **Tactical twist:** during the Alert, **his Phase-2 Furnace is live from spawn for the local area** if carbon > 750 (a fever-soaked world wakes the furnace early) — thermostat warfare becomes a race to cool the ground *before* he arrives.
- **Clutch comeback hook — the Underdog's Stagger:** any player ranked bottom-half by net worth deals **+25% damage to the Mega** (visible "Avenger" gold pip on their sprite). Irony with purpose: the player the boss wrecked is the one who ends him. Combined with parry windows (2.5×) an underdog's perfect read out-damages the leader's turret camp.
- **Bark:** `"THE IRON GIANT WAKES. All hands. All roots."`

### 2.6 🔥 Climate Catastrophe (≥ 28.5°C) — "The 30-second heist to save the world"

The existing 30s Emergency Cool-Down timer, reframed as the game's **signature clutch moment** — not a fail-state clock but a **heist countdown with a scoreboard**.

- **Entrance beat:** heat shimmer + klaxon (existing) + **all HUD bars pulse red once** + B8. A **top-center shared relay meter** appears: the whole server's cooling contributions, live.
- **Micro-objective — Cooling Ley-Nodes:** the moment Catastrophe triggers, **5 glowing Cooling Ley-Nodes spawn spread across the map** (cyan-gold crystal spires, visible map-wide with beacon pillars). Each supports two clutch verbs:
  - **Capture (30s):** stand adjacent 1.5s to attune, then a 3s channel — you can be interrupted by damage, and enemies *see your channel* (visible, contested, loud — no stealth saving the world).
  - **Plant (20s):** alternatively spend `10 🌿` to **plant** the node into a permanent **Ley-Spring structure** (250 HP, `−3.0/s` carbon for 60s) — the builder's path, vulnerable but compounding.
  - **Either resolution instantly slashes global Carbon by 150** (`relieve_carbon(150.0)` — the headline number, five nodes = −750, one captured node alone can drag Temp under the 28.0°C escape line depending on lag state). Channels and nodes both broadcast on the kill feed.
- **Clutch comeback hooks (stacked, on purpose):**
  1. **Carbon Kill-Relay:** every polluter (Lumberjack/Brute/Mech/boss) slain during the 30s counts **double** toward the escape (`relieve_carbon` doubled for the window only) — Eco-Guardians become the last line, and bottom-half players get the Avenger pip here too.
  2. **The Great Planting:** every Sapling planted during Catastrophe sequesters at **3×** for 60s — farmers who spent the whole match building groves get their moment: the emergency brake is a *forest*.
  3. **Ley-Node conversion:** a player who captures a node keeps a **10s Gaia-Bloom-grade personal aura** (`+3 HP/s, +2 ⚡/s` — §2.1 numbers) — the hero's reward, immediately useful for the next fight.
- **Averted (Temp < 28.0°C):** white-green screen-wide flash (Chain 2's Gaia Surge visual, map-wide), **Era Averted** banner, every contributor who channeled a node, planted ≥ 5 saplings, or killed ≥ 2 polluters in the window gets `+50 ⚡` and an Almanac feat (**"World Saver"**, Loop 3 almanac tie-in). Bark B9 — the server *earned* the happy path.
- **Failed (timer expires):** existing Meteor/Firestorm + Era Reset, unchanged mechanically; theatrically, every Ley-Node detonates harmlessly in blue as the firestorm lands (the springs tried). Broadcast B10. The Era Reset itself is the anti-snowball superweapon — the leader loses the most — so even failure resets the *race*, which is the point.

### 2.7 Event interplay summary (the thermostat round-trip)

| Event | Gives | Takes | Signature comeback lever |
| :--- | :--- | :--- | :--- |
| 🌸 Gaia Bloom | 2× growth, +50% harvest, regen | nothing (reward state) | instant-Young saplings for the poor |
| 🌤️ Temperate | full-value economies, peak Ley-Lines | nothing (baseline) | double Stump jackpots for the wounded |
| 🌫️ Smog Haze | raider cover, salvage economy | 25% vision, solar −25% | Vulture Salvage crates |
| 🌧 Acid Rain | Wet primers, conductive warfare | 2 HP/s corrosion | Rainshields + Bottled Sky relics |
| 🪓 Mega Alert | shared raid payout | a 4,800 HP giant | Avenger pip +25% boss damage |
| 🔥 Catastrophe | the whole toolbox, doubled | the world (if failed) | **Cooling Ley-Nodes: −150 Carbon each** |

---

## 3. Boss Barks, Kill-Feed Banter & Clutch Comeback Broadcasts

**Broadcast contract:** all lines are server-broadcast strings via existing event-feed (`StepEvents` → client feed), 4–8 words, punchy, no localization wall (simple English + emoji). Selection is deterministic: each trigger site rolls `self.rng.next_range(0..N)` over its variant list — golden hash covers it; feed spam capped at 1 boss line / 1.5s. Client renders in the kill/event feed with speaker-colored prefix (🎩 rust-gold, 🔥 ember, 🌲 moss, ⚡ gold).

### 3.1 Boss phase & event barks (B-series)

| ID | Trigger | Line |
| :--- | :--- | :--- |
| B1 | CEO spawns | 🎩 *"Quarterly targets won't hit themselves."* |
| B2 | CEO → Phase 2 | 🎩 *"Fine. We do this the hostile way."* |
| B3 | CEO dies | 🎩 *"Audit… this… later—" 💥* |
| B4 | Mega spawns | 🔥 *"THE GROVE BURNS WELL TONIGHT."* |
| B5 | Mega → Phase 2 | 🔥 *"FURNACE. OVERDRIVE. MORE HEAT."* |
| B6 | Axe haft shattered (3 parries) | 🔥 *"MY AXE! WHO TAUGHT YOU THAT?!"* |
| B7 | Mega dies | 🔥 *"…the oak… remembers…" 🌳💥* |
| B8 | Catastrophe begins | ⚡ *"WORLD FEVER CRITICAL. 30 SECONDS."* |
| B9 | Catastrophe averted | 🌲 *"The Grove breathes. You bought it time."* |
| B10 | Era Reset | 🌲 *"The fire came. Begin again, little ones."* |

### 3.2 Kill-feed banter (player-vs-boss moments, broadcast to all)

| Trigger | Lines (pick 1, deterministic roll) |
| :--- | :--- |
| A player **parries** the Mega's cleave | ⚔️ *"[name] PARRIED THE GIANT'S AXE."* · ⚔️ *"[name] just out-timed a titan."* |
| A player **slams the Mega into an Ancient** | 🌳 *"[name] fed the giant to the Oak."* · 🌳 *"The Sacred Oak thanks [name]."* |
| A player **knock-surfs** a shockwave | 🌊 *"[name] is surfing the shockwave."* · 🌊 *"[name] rode the wave. Cowabunga."* |
| A player's **drone-kill** pays out | 🎩 *"[name] audited a bribe-drone."* |
| A player is **caught siphoned** by a Bribe-Drone | 💸 *"[name] is being audited. Brutally."* |
| **Bribe-the-Watch** flips Officers | 🎩 *"The Watch has accepted a donation."* |
| A **Ley-Node is captured/planted** | ❄️ *"[name] seized a Cooling Ley-Node! −150 SMOKE."* · ❄️ *"[name] planted a Ley-Spring. The fever flinches."* |
| **Smog Tower destroyed** | 🏭 *"[name] toppled a Smog Tower. −60 SMOKE."* |
| **Rainshield** raised | ☂️ *"[name] raised a Rainshield."* |
| Underdog **Avenger pip** activates | ⚡ *"[name] has nothing left to lose."* |
| A player **steals a pollen cloud** at the last instant | 🌸 *"[name] stole that cloud. Cold."* |

### 3.3 Clutch comeback moments (the curated highlight reel)

These are the moments the broadcast system exists to *manufacture and trumpet* — each is a designed, reachable, high-skill-or-high-courage swing worth 15%+ of a match's outcome, and each one is loud:

1. **The Last-Second Ley-Capture:** Catastrophe timer at 4s, no nodes resolved, Temp pinned at 28.6°C — one rooted, channeling, getting-shot-at Sprout finishes a node: −150 Carbon, escape line crossed, screen-wide flash, B9. The single biggest designed dopamine spike in the game.
2. **The Parry Chain:** three consecutive successful axe-parries on the Mega (B6) + stagger-slam into an Ancient = roughly 1,900 burst damage and a local cool-down, all from *reading decals*, not from gear. The mastery moment (Pillar 1/5).
3. **The Boss Delivery Payoff:** knock-surf the staggered Mega through a rival leader's turret line mid-Catastrophe — his Furnace *and* their base are now the same problem; kill-attribute share pays you for the chaos. The Pied-Piper's masterclass (Chain 5).
4. **The Bankrupt Rebuild:** raided to nothing during Smog Haze → vulture three salvage crates → Bloom window plants instant-Young trees → Temperate double-jackpot Stump → back in the match inside two events, without winning a fight. The comeback *path* is a designed route, not luck.
5. **The CEO's Own Barrage:** bait Phase-2 mortar rings so shells land on his escort Mechs — kill the escort via his ordnance, audit-paralysis root, 2× amp, dead CEO in one opening. Counter-knowledge as execution (Pillar 5).

---

## 4. Implementation Contract (for the Rust + client workers)

1. **`crates/sim/src/config.rs`** — one `BOSS_THEATRE_*` block: phase thresholds (`CEO_P2_HP_FRAC = 0.5`, `MEGA_P2_HP_FRAC = 0.4`), channel durations (`PHASE_CHANNEL_SECS = 2.0`), telegraph windows (`CLEAVE_TELEGRAPH_SECS = 1.0`, `PARRY_WINDOW_SECS = 0.3`, `MORTAR_DECAL_SECS = 1.2`), Ley-Node constants (`LEY_NODE_COUNT = 5`, `LEY_NODE_CARBON_RELIEF = 150.0`, `LEY_CHANNEL_SECS = 3.0`), Bark-table line lists (exact strings above).
2. **`entities.rs`** — `phase: u8`, `phase_channel: Option<f32>`, `staggered_ticks: Option<u32>` on boss entities; `rainshield_until`, `avenger: bool` on Sprout; event-node flags on patch-class entities.
3. **`step.rs` / `ai_lumberjacks.rs`** — phase state machines keyed on existing HP thresholds; all knock/parry resolution flows through the existing `moveBy` impulse path in `combat.rs` (never a bespoke shove); all spawns respect `WaveDirector::observe_count` (kill/removal paths decrement — AGENTS.md §5 invariant 4).
4. **`climate.rs`** — only *consumers* change: `relieve_carbon` already exists and is the sole mutation path for Ley-Nodes/Smog Towers/relay doubling. **No changes to the §2.4 formula, thresholds, or catastrophe timer semantics** (Hard Gate 2 + spec-tamper invariant).
5. **`lib.rs` `StepEvents`** — additive variants: `BossPhaseChange`, `BossBark { id }`, `TelegraphPainted { kind, pos, radius, fill_secs }` (client decals render from this — zero sim-side ground-object cost), `ParryLanded`, `LeyNodeCaptured`, `LeySpringPlanted`, `EraAverted`, `ComebackHighlight { kind, player }`. MessagePack + JSON round-trip tests per Hard Gate 1.
6. **Tests:** (a) phase transitions at exact HP; (b) parry window timing (0.3s inclusive bounds, seeded input streams); (c) Ley-Node capture → `carbon == old − 150` clamped; (d) catastrophe relay double-count window; (e) golden determinism hash identical across two worlds; (f) `headless_bot_arena_3000_ticks` still < 2s (boss theatre is O(1)/tick; decals are events, not entities).
7. **Client (`client/js/effects.js`, `feed.js`)** — decal renderer (cone/ring/diamond from `TelegraphPainted`), segmented boss bars, phase-channel invuln shimmer, bark/banter feed with 1.5s rate cap, Catastrophe relay meter, Ley-Node beacons. All juice obeys the 60 FPS renderer budget (decals are canvas shapes, not DOM).
8. **Audio (`client/js/audio.js`)** — whetstone *shiiing* (filtered noise sweep), cash-register *ka-ching* (two square blips), furnace roar (lowpassed sawtooth stack), klaxon→flash-cool cadence for B8→B9, and the petal-pad for Gaia Bloom entrance. Synthesized; no new asset files required.

**Out of scope, explicitly:** no new player verbs, no new HUD elements outside the boss bar + relay meter + feed, no `DESIGN.md`/`SPEC.md` edits (numbers above are additive constants, not spec changes), no non-deterministic timers (all state is ticked in `step.rs`, no threads).
