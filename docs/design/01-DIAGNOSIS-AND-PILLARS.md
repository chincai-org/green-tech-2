# 01 — Brutal Diagnosis, Core Fun Thesis & The 5 Pillars of Secret Mastery

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)  
**Phase:** Loop 1 Synthesis (Codebase Audit + Mastery Research + Collectibles Research)  
**Status:** Complete — Feeds Loop 2 (Chainable Mechanics & Skill Ceiling) — **implemented (M1–M4 landed, plus the supplemental milestone: Secondary Powers `[R]`, Power Cores, Guild Specialists, spatial audio)**

---

## 1. Executive Diagnosis: Why It Currently Feels Like "Shape With No Fun"

The current codebase (`crates/sim`, `crates/server`, `client/`) is an impressive, deterministic 30 TPS engine with 24-player lobbies, 5 hotbar buildings, 9 tech pips, 6 climate events, and Slavic eco-folklore flavor (`LORE.md`). Yet playing it feels emotionally flat. Why?

**Because the game has all the organs of an `.io` game, but no circulatory system.** Every subsystem is balanced in isolation with flat, linear constants:

1. **Wait-Then-Harvest Core Loop:** Plant a 2-wood sapling, wait 6–24 seconds, hold `E`. With 750 wild trees on a huge `200×200` map, there is no spatial tension, no timing skill, and no reason to fight over territory.
2. **Flat HP-Race Combat:** Melee is "stand within `1.25` tiles and hold `E` on a `0.5s` cooldown." Projectiles (`900–1100 u/s` over `10–16` tiles) are effectively hitscan. No aim-leading, no parry/deflect, no momentum scaling, no combo payoff.
3. **Spectator Climate Meter:** Global Temperature lags Carbon at `α = 0.04` (taking minutes to visibly shift), and one player's entire tree farm (`-5/s`) is drowned out by 23 bots and `+20/s` bosses. The marquee global mechanic feels disconnected from individual agency.
4. **Calendar-Driven PvE Escalation:** Brutes spawn at 2 minutes, Mechs at 5, CEO every 4 — regardless of what players are doing.
5. **Resource Abundance Kills Choices:** Starting with `120` Wood / `40` Biomass and rapid passive income removes build-order tradeoffs.
6. **Zero-Stakes PvP & Passive Bots:** 23 utility-AI bots retreat at `<30% HP`, respawns take `3s`, and death drops nothing meaningful.
7. **Siloed Subsystems:** Energy rarely binds, Biomass is a niche gate, Luck (`LORE.md §3`) is a slot machine bolted onto harvesting rather than a decision engine, and Climate Events mostly tint the screen.
8. **Zero Discovery or Mid-Match Pivot:** Uniform map, linear stat-pip tree, no hidden recipes, no rule-bending toys, no living world encounters.

---

## 2. The Core Fun Thesis

> **Surface Promise (3 Seconds):** *"I'm a cute Sprout. Green = mine, gray = Iron-Tooth enemy. Press `1` to plant, `E` to chop, `2–5` to build a base, `Space` to dash/blast."*  
> **Secret Reality (300 Hours):** *"Lukomorye is a lawful, interconnected physics-and-alchemy sandbox where knockback, projectiles, climate fever, mutated flora, and cursed relics chain together into absurd, skill-expressive engines—and every engine has a visible tell and a lethal counter."*

We do **not** add bloat or tutorial walls. Instead, we turn the **6 latent hooks already in `crates/sim`** into an interconnected **circulatory system**:

| Existing Hook in `crates/sim` | Current State | New "Circulatory" Role |
| :--- | :--- | :--- |
| `moveBy` Knockback Impulse (`combat.rs`) | 6-tick forced shove, negated by Dash | **Physics-Lawyer Movement Tech:** Additive velocity, knockback-surfing, mortar recoil-gliding, wall-slam crits |
| Seed Mortar Sapling Sprouting (`config.rs`) | 25% flat chance on hit | **Offensive Terraforming:** Combat literally grows contested forests, cover, and trap corridors |
| Climate Thresholds & `relieve_carbon` (`climate.rs`) | Slow global background timer | **Tactical Thermostat Warfare:** Local micro-climates + deliberate Fever-spiking & Flash-Cooling combos |
| Cryo/Thorn Slow Economy (`combat.rs`) | Isolated 1.0–1.5s slows | **Combo Primer & Kite Engine:** Slowed targets take shatter/proc chains; Dash breaks slows *into* speed bursts |
| Solar Energy Grid & Positional Auras (`config.rs`) | Flat +Energy/s & +15% speed | **Ley-Line Base Architecture:** Exposed power nodes that chain-overcharge turrets, shrines, and abilities |
| Deterministic Luck Layer (`LORE.md §3`) | Random harvest bonus | **Informed Risk-Reward & Relics:** Contested Lucky Stumps, 1-slot rule-bending Relics, visible cursed bounties |
| Lineage secondary power (`step.rs` `perform_use_secondary_power`) | *(absent pre-supplement)* | **Mid-cooldown combat verb feeding the combo-verb registry and turret overclock:** Thorn Lance / Arc Bolt / Gale Chakram (`[R]`, `20⚡ · 7 s CD`, `02` §2.5) |
| Boss-faction harvesters (`EntityKind::{PyroSawyer, ShieldHarvester}`) | *(absent pre-supplement)* | **Power Core drop economy (Overdrive / ShieldCell / TeslaCharge)** making boss skirmishes self-funding — kill the specialist, collect the core, punish the next boss faster |

---

## 3. The 5 Pillars of Secret Mastery & Fun

1. **The Physics Lawyer (Movement & Kinetic Tech):** A 5-layer movement stack (*Walk/Sprint → Rhythm-Hop → Knock-Surfing → Grove-Glide Build-Canceling → Flow-State Chaining*) emerging from one clean vector-impulse law — plus the `[R]` Secondary Power as part of the movement/combat verb set (a mid-cooldown lineage verb: Thorn Lance roots sprinters, Arc Bolt punishes clumps, Gale Chakram punishes corridors).
2. **The Recursive Engine (Chainable "Legal Exploits"):** Every system's output can feed another system's input (*Tree → Energy → Ability → Mortar → Sapling → Aura*), bounded by geometric decay (`0.5×–0.7×` per hop, never infinite) and physical supply-chain vulnerabilities.
3. **Thermostat Warfare (Weaponized Climate & Fever):** Players don't just *endure* Smog Haze, Acid Rain, or Gaia Bloom — they **manipulate** local and global Fever to trigger mutant blooms, camouflage poison traps, bait Mega-Lumberjacks into rival bases, or flash-cool for 4× harvest spikes.
4. **Living Collectibles & Rule-Benders (Novelty Without Stat-Stick Creep):**
   - *Leshy's Curiosities* (1-slot in-match Relics that rewrite rules or offer cursed bargains, dropped on death).
   - *Grove Genetics* (cross-bred Mutated Tree Strains that alter surrounding structures).
   - *Living Cryptids* (un-campable roaming Slavic entities like the Firebird, Koschei's Duck, Rusalka, Baba Yaga's Hut).
   - *Leshy's Almanac* (persistent, non-P2W discovery book & feat-only cosmetic prestige).
   - *Power Core drops* (bounded, contestable, TTL-despawned living-world loot spilled by the Guild specialists — Pillar 5 contestability in the PvE economy).
5. **Anti-Snowball & Counter-Knowledge (Secretly Competitive):** Power is loud and self-endangering. Cursed relics and 3-pip engines paint visible tells and attract bounties + Boss aggro; invisible Vine Snares hard-counter reckless 480 u/s speed-demons; dying drops tempo/loot, not permanent match pips.

---

## 4. The 5-Loop Design & Specification Workflow

- **Loop 1 (Done):** Codebase Audit, Genre Mastery Research, Collectibles Research → `01-DIAGNOSIS-AND-PILLARS.md`
- **Loop 2 (Next):** Emergent Mechanics, Chainable "Exploits", Combat/Movement Tech & Competitive Balance → `02-CHAIN-MECHANICS-AND-MASTERY.md`
- **Loop 3:** Collectibles, Mutated Flora, Living Cryptids, Hybrid Evolutions & Procedural Visual/Audio Asset Specs → `03-COLLECTIBLES-AND-ASSETS.md`
- **Loop 4:** Deep Slavic Eco-Lore, Theatrical Bosses/Climate Events, Environmental Narrative & Diegetic Juice → `04-LORE-EVENTS-AND-JUICE.md`
- **Loop 5:** Rust/Client Technical Integration Spec, Master Index & Adversarial Milestone Critic Review → `00-MASTER-SPEC.md` + `05-INTEGRATION-AND-RUBRIC.md`
