# 00 — Executive Master Specification & 5-Loop Design Bible

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Role:** Master index, executive synthesis, and binding cross-reference for the entire design corpus.
**Status:** **Authoritative (synced to the as-built code).** This document is the executive layer; the four numbered specs below it are the implementation layer. Where this document and a numbered spec disagree on a *number*, the numbered spec wins. Where they disagree on *direction*, this document wins. Loop 2–4 core content has shipped (M1–M4 plus the supplemental milestone: Secondary Powers `[R]`, Power Cores, Guild Specialists, spatial audio); the open extensions are the Open-World Secret Quests & Talisman Blessings expansion (`06-LESHY-QUESTS-AND-EXPANSION.md`) and the Wandering NPCs & World Secrets layer (`07-WANDERING-NPCS-AND-WORLD-SECRETS.md`: the Mossbound Pilgrim, the Hollowed Watchman optional duel boss, minimap Site-of-Grace pins, Grove Resonance, spawn grace, and Almanac visibility polish).
**Readership:** Product/lead review (Parts 1, 2, 4, 6), Rust & client implementers (Parts 3, 5, 6), the Adversarial Milestone Critic (all of it).

---

## Part 1 — Executive Vision: From ".io Chore" to a Secretly Masterable Sandbox

### 1.1 The problem in one sentence

The current `green-tech-2` codebase is a competent, deterministic 30 TPS `.io` engine with **all the organs and no circulatory system**: wait-then-harvest economy, flat HP-race melee, a spectator climate meter, calendar-driven PvE, resource abundance, zero-stakes PvP, siloed subsystems, and zero discovery (`01-DIAGNOSIS-AND-PILLARS.md` §1). It *works* and it does not *delight*.

### 1.2 The transformation, in one sentence each

| Before (flat chore) | After (secret masterable sandbox) |
| :--- | :--- |
| Knockback is a 6-tick displacement overwrite. | One additive momentum law (`0.78` friction, `480` channel cap, `640` asymptote) produces a 5-layer movement stack — Sprout Flow — from knock-surfing to Flow State (`02` §1). |
| Plant → wait → hold `E`. | Trees are *chain fuel and circuit nodes*: cross-bred into 10 rule-bending strains, sprouted by mortar shells, arranged into ley-lines, dominos, and micro-climate machines (`02` §3, `03` §2). |
| Climate is a slow global tint. | Climate is a **weapon**: local Fever micro-climates (±4°C, 16-tile radius), deliberate fever-spiking, flash-cooling for 4× harvest, and baiting the Iron-Tooth into rival bases (`02` §3.3, `04` Part 2). |
| 9 linear stat pips. | **No stat sticks, ever.** 16 one-slot rule-bending Curiosities, 12 un-campable cryptids, 6 secret hybrid evolutions, and a 60-entry persistent Almanac — all rule-writers, weird toys, or cursed bargains (`03` §1–§5). |
| Power = level + gear. | Power is **loud**: 3-pip engines paint tells, chain output above 150% paints the Bounty Board, cursed relics emit heat/s, SSS broadcast makes you map-famous — and hunted (`02` §3.1.2, §4.1.5). |
| Death costs 3 seconds. | Death is an **extraction economy**: relics drop, bounty loot spills, tempo bleeds — dying is *interesting* and killing a master is *profitable* (`02` §4.3). |
| Nothing remembers anything. | Leshy's Living Almanac remembers every discovery, feat-earned and never purchasable; a completed book is *the* prestige (`03` §5). |

### 1.3 The identity statement

> **Lukomorye's Last Grove is a lawful physics-and-alchemy sandbox disguised as a cute .io game, where every mechanic has a visible tell, every engine has a lethal counter, every secret is discovered rather than taught, and the lore — Koschei's Ledger versus Leshy's Chain, *arithmetic versus memory* — is the load-bearing fiction that makes the systems feel like a world instead of a spreadsheet.** (`04` §1.1)

The competitive soul is a fighting game hidden inside an eco-game: combo ranks in the corner, ley-lines in the ground, bounties on your head, and a match summary that tells you exactly why you lost (`02` §4).

---

## Part 2 — The 5-Loop Design & Specification Workflow

### 2.1 The pipeline (what was executed, in order)

Each loop was a **synthesis pass** — audit + research + reconciliation of scratch drafts into one authoritative document — feeding the next loop rather than parallel-drafting it. Conflicts were resolved *at the moment of ingestion*, which is why every downstream doc cites one spelling per concept.

| Loop | Title | Inputs | Output artifact | Key questions answered |
| :--- | :--- | :--- | :--- | :--- |
| **1 — Diagnosis & Research** | Codebase audit + genre mastery research + collectibles research | `crates/sim`, `LORE.md`, `DESIGN.md`, `.io` genre study | `01-DIAGNOSIS-AND-PILLARS.md` | Why does it feel flat? What is the core fun thesis? What are the 6 latent hooks? What are the 5 Pillars? |
| **2 — Kinetic/Chain Mastery** | Emergent mechanics, "legal exploits", competitive balance | Pillars 1, 2, 5; `combat.rs`/`config.rs` audit | `02-CHAIN-MECHANICS-AND-MASTERY.md` | The momentum law (G1), the Geometric Decay Law (GDL-1), the 8 signature chains, the hidden style layer, anti-snowball valves, 10 sim acceptance tests. |
| **3 — Collectibles/Assets** | Relics, strains, cryptids, hybrids, Almanac, procedural art/audio | `01`+`02` invariants; `LORE.md` cast; Loop 3 scratch drafts | `03-COLLECTIBLES-AND-ASSETS.md` | The No-Stat-Stick law (R1); canonical 16/10/12/6/60 rosters; reconciliation ledger; Canvas/SVG/WebAudio specs; SQLite `002_almanac.sql`. |
| **4 — Lore/Bosses/Juice** | Deep Slavic lore, theatrical bosses, interactive climate, diegetic HUD | `LORE.md`, `01`–`03`, measured `client/` geometry | `04-LORE-EVENTS-AND-JUICE.md` | The Lore Law and Three-Tell Rule; 2 multi-phase boss overhauls; 6 interactive Fever events; barks, kill-feed wit, juice choreography, 3-second onboarding. |
| **5 — Integration & Adversarial Review** | Everything above | `01`–`04` | **`00-MASTER-SPEC.md` (this file)** + `05-INTEGRATION-AND-RUBRIC.md` | Cross-reference matrix, invariants ledger, implementation order, acceptance rubric for the Milestone Critic. |

### 2.2 The artifact map (single source of truth per topic)

| Topic | Authoritative section |
| :--- | :--- |
| Diagnosis, fun thesis, 5 Pillars | `01` §1–§4 |
| Momentum law, movement stack, traps | `02` §1 |
| Combat verbs (Bloom Window, Parry, Wall-Slam, Domino) | `02` §2 |
| Geometric Decay Law + Chain Ledger | `02` §3.1 |
| The 8 signature chains | `02` §3.2–§3.9 |
| Style ranks, territory resonance, bounties, MMR-lite | `02` §4 |
| Balance guardrails, anti-snowball valves, acceptance tests | `02` §5 |
| 16 Curiosities (relics) | `03` §1 |
| 10 Mutated Strains + cross-breed recipes | `03` §2 |
| 12 Cryptids + Cryptid Director + Charms | `03` §3 |
| 6 Hybrid Evolutions | `03` §4 |
| Almanac (60 entries) + trophies + schema | `03` §5 |
| Almanac Blessings: the 60-bit `almanac_mask` architecture, per-entry mini-buffs & Blessings UI | `08-ALMANAC-BLESSINGS-AND-MECHANICS.md` (supplemental to `03` §5) |
| Open-World Secret Quests, Talisman Blessings & secret trophies | `06-LESHY-QUESTS-AND-EXPANSION.md` (supplemental to `03`) |
| Wandering World NPCs (Mossbound Pilgrim, Hollowed Watchman duel), Site-of-Grace minimap pins, Grove Resonance, spawn grace, Almanac visibility polish | `07-WANDERING-NPCS-AND-WORLD-SECRETS.md` (supplemental to `03`/`06`) |
| Procedural art/audio specs + performance budget | `03` §6–§7 |
| Lore codex, voice bible, five powers | `04` Part 1 |
| Boss phase frames (CEO, Mega-Lumberjack) | `04` Part 2 §2 |
| 6 interactive Fever events | `04` Part 2 §2.3 |
| Barks, kill-feed wit, comeback moments | `04` Part 3 |
| Diegetic HUD, juice choreography, onboarding ladder | `04` Part 4 |
| Unified ID ledger | `03` Appendix A (binding) |

**Writing rule honored throughout:** one spelling per concept, one authority per system (Cryptid Director owns cryptids; WaveDirector `observe_count` is never bypassed — R8 / AGENTS.md SIM_BUG guard).

---

## Part 3 — Complete System Cross-Reference Matrix

### 3.1 The inventory (canonical counts)

| System | Count | IDs | Authority |
| :--- | :--- | :--- | :--- |
| Movement Tech (Sprout Flow layers) | 5 layers + 2 named traps | Walk/Sprint · Grove-Glide · Knock-Surf/Recoil-Glide · Thorn-Skip/Dash-Break · Flow State; Vine Snares, Cryo-Nets | `02` §1 |
| Chain Engines ("Legal Exploits") | 8 | Ley-Line Overcharge · Pyro-Sequester Paradox · Offensive Terraforming · Domino Timber Cascade · Guild-Bribe/Pied-Piper · Cryo-Net Debt Prison · Biomass Fermentation Bomb · Golden Goose Ransom | `02` §3 |
| Relics (Leshy's Curiosities) | 16 | `relic_01`–`relic_16` | `03` §1 |
| Mutated Strains | 10 | `strain_01`–`strain_10` | `03` §2 |
| Cryptids | 12 | `cryptid_01`–`cryptid_12` | `03` §3 |
| Hybrid Evolutions | 6 | `hybrid_01`–`hybrid_06` | `03` §4 |
| Almanac Entries | 60 | 16+10+12+6+6+10 across six categories | `03` §5.2 |
| Multi-Phase Bosses | 2 | CEO Polluter (2,800 HP) · Mega-Lumberjack (4,800 HP) | `04` §2.1–§2.2 |
| Boss-Faction Specialists | 2 | `PyroSawyer` (Scorch Bolt + BossSawblade barrage) · `ShieldHarvester` (slam windup; Power Core drops) | `04` §2.4 (supplemental) |
| Power Core Pickups | 3 kinds | `Overdrive` (+35% attack rate, 8 s) · `ShieldCell` (+80 shield) · `TeslaCharge` (+50 energy, cooldown reset) | `02` §4.6 (supplemental) |
| Secondary Powers (`[R]`) | 3 lineage verbs | Thorn Lance (Guardian) · Arc Bolt (Bio) · Gale Chakram (Stalker) — `20⚡ · 7 s CD` | `02` §2.5 (supplemental) |
| Open-World Secret Quests | 5 shrines | Drowned Bell · Antler Gate · Ash Kiln · Storm Stone · Weeping Font (5 secret trophies + Talisman Echo) | `06-LESHY-QUESTS-AND-EXPANSION.md` (planned) |
| Wandering World NPCs | 2 | Mossbound Pilgrim (shrine-circuit wanderer, Pilgrim's Tithe) · Hollowed Watchman (1,400 HP optional duel boss, 120 s respawn) + Site-of-Grace pins, Grove Resonance, spawn grace | `07-WANDERING-NPCS-AND-WORLD-SECRETS.md` (supplemental, planned) |
| Almanac Blessings | 60 bits | 60-bit `almanac_mask: u64` on `Player` (join-time DB load + mid-match unlock on `AlmanacDiscovery`) · 60 per-entry bounded permanent mini-buffs clamped by the Blessing Band caps · Almanac modal Blessing pills + Active Blessings rollup | `08-ALMANAC-BLESSINGS-AND-MECHANICS.md` (supplemental to `03` §5, planned) |
| Climate (Fever) Events | 6 | Gaia Bloom · Temperate · Smog Haze · Acid Rain · Iron Giant Alert · World Fever Catastrophe | `04` §2.3 |

### 3.2 How the systems interlock (the circulatory map)

Every system is simultaneously a **producer** (feeds other systems), a **consumer** (is fed), and a **loud target** (attracts counters). The arrows below are the arteries:

```
 Movement Tech ──feeds──▶ Chain Engines ──feed──▶ Style Rank / Bounty Heat
      ▲   │                    │  ▲                    │
      │   │                    │  │                    ▼
 traps │  ▼                    ▼  │              Boss aggro / cryptid
 (hard)│  Terraforming   Wet/Fever primers         interest
      │  └──▶ Strains ──mutate──▶ Buildings ──▶ Ley-Lines ──▶ Wet forks
      │        │  ▲                (C1)              (C1 hop 3)
      │        │  └── climate-conditional recipes ──┐
      │        ▼                                   │
      │   Relics ──bend the rules of──▶ everything ▀│▀
      │        │                                   │
      │        └── trigger ──▶ Hybrid Evolutions ──┘
      │                          │
      └── counters ──▶ all of the above (Binned Trap Law, fire, "shoot the node")
 Fever Events ──gate──▶ strain recipes, chain primers, boss waves, Almanac feats
 Cryptids ──drop──▶ relics (Firebird molt, Yaga triad) + charms + Almanac entries
 Bosses ──phase-gate on──▶ Fever thresholds; ──drop──▶ legendary relics (40%/guaranteed)
 Almanac ──records──▶ discoveries from every system; ──grants──▶ trophies only
```

### 3.3 The cross-reference matrix (row feeds column → authority cell)

Reading: the **row system's output is an input to the column system**; the cell cites where the joint is specified.

| ↓ Feeds → | Movement Tech | 8 Chains | 16 Relics | 10 Strains | 12 Cryptids | 6 Hybrids | 60 Almanac | 2 Bosses | 6 Fever Events |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Movement Tech** | — | Flow/Surf/Dash-Break are style verbs & chain delivery (`02` §4.1) | Feather trail = speed+heat engine; Hourglass tempo (`03` §1.2) | — | knock-surf the Firebird catch; Domovoi rubs (`03` §3) | Herald needs Flow-State SSS (`03` §4.3.3) | combo entries require verbs (`03` §5.2) | Wall-Slam/Dash are boss punish verbs (`04` §2) | Dash-break converts Acid Rain slows (`02` §1.6) |
| **8 Chains** | impulses from ricochets/surfs (`02` §1.2) | cross-chain matrix (`02` §3.10) | each relic cites its chain joints (`03` §1.2) | strains cite chains fed (`03` §2.3) | Duck eats ley-line nodes (C1 counter) | Conductor = C1 + Jar; Apprentice = Toll + C6/C7 (`03` §4.3) | 10 combo entries = the chains themselves (`03` §5.2) | C5 Piper kites bosses; phase-gate exploits (`02` §3.6) | C2 = thermostat warfare; C1 needs Wet; C6 needs rain (`02` §3.3–3.7) |
| **16 Relics** | Compass speed rider; Toll slow (`03` §1.2) | per-relic "Joints" (`03` §1.2) | — | mature-harvest roll sources cross-linked (`03` §2.2) | Feather = Firebird molt; Yaga triad (`03` §1.1) | 5 of 6 hybrids triggered by holding relics (`03` §4.2) | 16 relic entries (`03` §5.2) | CEO 40% / Mega guaranteed drops (`03` §1.1) | Needle/Hollow-Needle economics on Catastrophe heists (`03` §1.2.1) |
| **10 Strains** | Bramble corridors vs Flow demons | C1 relays (Volt-Birch), C2 furnace (Bonsai), C7 volatile (Spore-Cap) (`03` §2.3) | strain harvests roll relics (`03` §2.2) | — | Willow needs a Rusalka pass (recipe 10) (`03` §2.1.1) | Apprentice needs 3 strains (`03` §4.3.4) | 10 strain entries (`03` §5.2) | Ironbark +40% HP vs boss AoE; Bonsai = aggro bait | recipes gated on local Fever (`03` §2.1.1) |
| **12 Cryptids** | Stag's Grace speed; Hut rides (`03` §3.2) | Duck = C1 node-eater counter (`03` §3.2) | molt & triad drop sources (`03` §1.1) | Rusalka gate for Willow (`03` §2.1.1) | — | Feather relic → Herald chain start (`03` §4.3.3) | 12 cryptid entries (`03` §5.2) | Firebird baits Brute waves (living counter) | Meteorite seeds local Fever spikes (`03` §3.2) |
| **6 Hybrids** | Herald Flow; Apprentice snare-immune stride (`03` §4.3) | each hybrid *is* a mastered chain (`03` §4) | trigger relics consumed/held (`03` §4.2) | hex-tree = Apprentice rule (`03` §4.3.4) | — | — | 6 hybrid entries (`03` §5.2) | Storm-Warden's brace vs boss rain; Turncoat boss-kill trigger (`03` §4.3) | Blight-Root needs Catastrophe; Storm-Warden ends it (`03` §4.3) |
| **2 Bosses** | slam impulses (420 u/s) surfable (`02` §1.2) | C5 Piper; phase punish windows (`04` §2) | drops (`03` §1.1) | Ironbark tanking; Bonsai baiting (`03` §2.2) | Firebird/hut redirect aggro (`03` §3) | Turncoat 3-boss-kill trigger (`03` §4.3.2) | boss feats / kill feed (`04` Part 3) | — | phase-2 channels during events; Alert event spawns the Mega (`04` §2.2–2.3) |
| **6 Fever Events** | acid slows → Thorn-Skip (`02` §1.6) | C1 hop 3 Wet; C2 the whole event round-trip (`04` §2.3.7) | Acid Cloud refills in rain (`03` §1.2.7) | recipe gates (`03` §2.1.1) | cryptid spawn predicates are state-based (`03` §3.1) | Blight-Root/Storm-Warden gates (`03` §4.3) | 6 fever entries, deep-engagement only (`03` §5.2) | boss wave weighting at Fever (`04` §2) | — |

**Closure property:** every row also appears as a *counter* somewhere — traps counter movement, fire counters strains, "shoot the node" counters chains, parries counter style, cryptids counter ley-lines, fever-push counters Frost-Pine. The matrix has no uncounterable cell.

**Supplemental arteries (as-built):** Power Cores close a boss-fight → buff loop — the Shield-Harvester/Pyro-Sawyer specialists drop timed `PowerCore` pickups (`Overdrive` speed/attack buff, `ShieldCell` shield, `TeslaCharge` overclock reset), so winning a specialist skirmish funds the next boss punish; the drops are TTL-despawned (25 s) and ground-anchored, making them bounded, contestable loot (Pillar 5). Secondary Powers `[R]` are a mid-cooldown combat verb that feeds the Eco-Combo distinct-verb registry (`chains.rs`): Thorn Lance roots (counters sprint), Arc Bolt punishes clumps (chain lightning to ≤ 3 enemies + overclocks your turrets/stations), Gale Chakram punishes corridors (returning disc, dual-pass hits, 1.5 s Overdrive).

### 3.4 Deterministic spine

All of the above runs on one spine: `crates/sim` at 30 TPS, seeded `self.rng` for every roll/spawn/proc, integer tick windows, `state_hash()` covering every new field, WaveDirector `observe_count` accounting untouched, and the golden determinism + headless 24-bot arena tests as the hard gates (G2/R2; AGENTS.md Hard Gate 2). As-built, the `EntityKind` enum carries 25 variants including `Cryptid(CryptidKind)`, `PyroSawyer`, `ShieldHarvester`, and `PowerCore(PowerCoreKind)` (`crates/protocol/src/lib.rs`).

---

## Part 4 — The "3-Second Surface vs 300-Hour Depth" Player Journey

### 4.1 The two promises

> **3-second surface:** *"I'm a cute Sprout. Green = mine, gray = Iron-Tooth enemy. Press `1` to plant, `E` to chop, `2–5` to build a base, `Space` to dash."* — The intro card stays ultra-minimal (`04` §4.6.1, the existing `intro.js` contract is law); the words "eco-warrior," "sustainability," and "climate change" never appear in client copy; bars read SMOKE and FEVER (`04` §1.0).
>
> **300-hour secret:** *"Lukomorye is a lawful, interconnected physics-and-alchemy sandbox where knockback, projectiles, climate fever, mutated flora, and cursed relics chain into absurd, skill-expressive engines — and every engine has a visible tell and a lethal counter."* (`01` §2)

### 4.2 The depth-reveal ladder

Casual invisibility is law (G7/R5): below 5 hours a player sees **pixel-identical HUD**; competitive systems render nothing below rank B. Depth arrives via world-space cues, never tutorials:

| Stage (playtime) | What the player experiences | What is secretly happening |
| :--- | :--- | :--- |
| **0–3 s** | Intro card: plant, chop, build, dash. | The whole visible verb set. Nothing is hidden *from* them; everything is hidden *beyond* them. |
| **0–5 h (Casual)** | Chopping, planting, leveling, killing Lumberjacks, buying a skin. Combo badge silent (D/C never render). Odd silhouettes on the horizon. | They are already producing momentum, wet primers, and fever — the world reacts to them; they just haven't *read* it yet. |
| **5–20 h (Curious)** | A sapling sprouts where their mortar landed. A laser shove *carried* them. A golden arc hums between their Solars. A purple tree they never planted heals their walls. | First accidental Legal Exploit hops. Environmental cues invite experimentation (`04` §4.6.2). The Almanac records the first discovery. |
| **20–60 h (Practicing)** | They chain two hops on purpose. Rank B badge appears. They learn the 1-tick surf window, the 6-tick plant buffer, the 0.6 "tax." | Style verbs, chain ledger, territory geometry, and openers A/B/C become conscious tools (`02` §4.4). |
| **60–150 h (Mastering)** | Ley-line circuit bases. Flash-cool heists during rival Catastrophes. Strain recipe hunts. First hybrid transformation. | They run engines at ~1.6× practical ceiling, paint themselves on the Bounty Board doing it, and learn the counters by *being countered* (Pillar 5). |
| **150–300 h (Completing)** | SSS "Leshy's Avatar" broadcasts. Killing other masters for their relics. Almanac completion, the 16 feat trophies, Grove Rank MMR-lite. | The extraction economy, hybrid RPS (Storm-Warden > Herald > Apprentice > Conductor > Storm-Warden; Turncoat/Blight-Root wildcards, `03` §4.4), and Almanac prestige — the fighting game behind the eco game. |

### 4.3 Why this works

1. **The first hop of every chain is visible physics**; only the *link* lives in the player's head (`02` §3.0). No tutorial walls, no tooltips doing the discovering.
2. **Every system pays rent:** power is loud (G8/R6), depth is self-advertising through tells, and mastery is self-endangering — the ladder *wants* to be climbed and *punishes* camping at the top.
3. **Geometry, not nerfs, does the balancing** (`δ = 0.6`, Part 5): the depth ceiling is mathematically capped, so the 300-hour player is 1.5–2× a masher, never 3× — deep enough to matter, shallow enough to counter.
4. **The book remembers** (`03` §5): the journey is persistent and per-account, which is what converts hours into identity.

---

## Part 5 — Non-Negotiable Design Invariants

These are the constitution. Every implementation PR, balance patch, and asset is checked against them; the numbered specs elaborate each, but none may contradict them.

| # | Invariant | Statement | Elaborated in | Test/enforcement hook |
| :--- | :--- | :--- | :--- | :--- |
| **M1** | **No Stat Sticks** | Every collectible must answer *which rule does this bend?* Legal classes only: **A** Rule-Writers, **B** Weird Toys, **C** Cursed Bargains. "It makes a number bigger" is rejected on sight. Loop 3's reconciliation explicitly deleted discarded draft stat-stick tooltips. | `03` R1, §1 | Review gate: every relic/strain/charm/hybrid entry carries a Rule-Bend field; no numeric buff without a rule change or price. |
| **M2** | **Geometric Decay `δ = 0.6`** | Any quantity hopping between chain systems decays `×0.6` per hop, terminates at `MAX_CHAIN_DEPTH = 4` (analytic ceiling `2.0625×`, practical mastered ceiling ≈ `1.6×`), self-feeding loops add `δ_env = 0.85`/cycle, one chain ≤ 85% of a target's max HP. Entry conversions inside a single system keep per-system constants ∈ `[0.5, 0.7]` at depth 0 (two-tier law R3). | `02` §3.1 (GDL-1 + GDL-C), `03` R3 | `crates/sim/src/tests.rs` asserts: chain ceiling, dedup rules, depth-4 cap, `chain_id` uniqueness; golden hash covers the Chain Ledger. |
| **M3** | **Loud Power / Anti-Snowball** | Power is visible and dangerous to hold: chain output >150% of base → Bounty Board paint + aggro ping (C2); cursed relics emit +1..+4 heat/s; SSS is a map-wide beacon with doubled bounty and +25% boss aggro. Valves: structure biomass upkeep, Shrine Vulnerability Pulse, Carbon Inertia escalation, underdog comeback math. | `02` G8, §3.1.2, §4.1.5, §5.5; `03` R4, R6 | Bounty/heat fields in snapshot + state hash; acceptance tests for valve arithmetic. |
| **M4** | **Zero HUD Overlap** | All HUD additions (combo badge bottom-right, relic slot, discovery toast, SKILL + POWER hotbar slots) live in the only free quadrant or non-blocking surfaces; zero bounding-box collisions across the 12 harness-audited selectors (9 original + `#combo-badge`, `#relic-slot`, `#discovery-toast`), at both 1280×720 and 1024×768; the mastery HUD renders nothing below B. | `02` G7 §4.1.4; `03` R5; `04` §4.1–§4.4 | Playtest gate HUD overlap audit (`[HUD_OVERLAP]` blocker, AGENTS.md §5.3) — the shipped `client/style.css` header documents the 12 audited selectors and the hotbar's 7×56 px slots in the same reserved 416 px footprint. |
| **M5** | **100% Determinism** | Every roll, proc, spawn, and window is integer-tick, seeded `self.rng`, server-authoritative, inside `step()`, and covered by `state_hash()`. Zero client trust surfaces (parries, captures, kills resolved in sim). No wall-clock anywhere. | `02` G2, §5.8; `03` R2; AGENTS.md Hard Gate 2 | `golden_determinism_test` (1,000 ticks, identical hashes) + `headless_bot_arena_3000_ticks` (>1,500 TPS, bounds asserts). |
| **M6** | **One Momentum Law, Soft Caps** | Knockback, dash, recoil, and wind are one additive impulse channel: friction `0.78`/tick, channel cap `480 u/s`, composed soft cap (`0.25` slope, `640` asymptote); dash is the only writer of `540`. Masters are at most ~3.6× a walker. | `02` G1, G4, §1.2 | Speed-stack audit table in `02` §1.2 becomes sim asserts; `[NETCODE_BUG]` walk/sprint parity check. |
| **M7** | **Every Tech Has a Tell and a Counter** | No uncounterable mechanic: visible tells (G3), the Binned Trap Law for speed demons, "shoot the node" for geometry chains, parries as the anti-style weapon, fire as the anti-flora, fever-push as the anti-Frost. | `02` G3, §1.7; `03` §2.3; `04` Three-Tell Rule | Adversarial review checklist; the cross-matrix closure property (Part 3.3). |
| **M8** | **No P2W / Cosmetic Orthogonality** | Almanac, trophies, ratings, and badges derive only from in-match telemetry; cosmetic IDs never enter client→server messages; SQLite separation from power columns and the shop/ledger. | `02` G6, §4.5; `03` R7 | Schema audit (one-way dataflow); no feat achievable in private lobbies. |
| **M9** | **Performance Budget** | Zero new binary assets; all new art is procedural Canvas/SVG, all audio WebAudio synthesis; cached stamps, pooled particles, no `shadowBlur`, no per-frame gradient allocation; hit-stop hard cap 4 frames / 300 ms. As-built: the SKILL/POWER hotbar slot icons and the Power Core pickup orbs (gold/cyan/violet `CORE_STYLE`) are procedural — compliant. | `03` R9, §6; `04` §4.5 | 60 FPS playtest gate; Phase 4 hard gate. |
| **M10** | **Spec Integrity** | `DESIGN.md`/`SPEC.md` are immutable; lore is display copy only (the Lore Law); boss theatre is *additive on top of the golden baseline*, never a baseline edit. | `04` preamble; AGENTS.md §5.6 | Playtest-gate spec-tampering blocker. |

---

## Part 6 — Acceptance, Open Risks & Next Steps

### 6.1 How to verify this document delivered

1. **Traceability:** every count in Part 3.1 matches its authority section (16/8/16/10/12/6/60/2/6) — spot-checkable against `03` Appendix A's unified ID ledger.
2. **Invariant coverage:** M1–M10 each cite spec sections and a test/gate hook.
3. **No new numbers:** this document introduces zero mechanics or constants not already specified in `01`–`04`; it only indexes and synthesizes.
4. **Adversarial review:** `05-INTEGRATION-AND-RUBRIC.md` (Loop 5 companion) turns Part 3 and Part 5 into the critic's checklist.

### 6.2 Residual risks (carried, not new)

- **Tuning risk:** GDL-1's "felt ≈ math" band (`0.6`) is validated by reasoning, not playtests yet — the 10 sim acceptance tests in `02` §5 are the mitigation.
- ~~**Almanac schema / boss theatre / cryptid director risk**~~ — **resolved (shipped):** `crates/server/migrations/002_almanac.sql` (60 seeded entries, trophies, `mastery_matches`, `grove_rank`), `crates/sim/src/boss_theatre.rs` (phase machines, telegraph emission, barks, fever pockets), and `crates/sim/src/cryptids.rs` (the director) are live in the codebase.
- **Scope risk:** the corpus is large (16+10+12+6/60 rosters); the shipped supplemental milestone (Secondary Powers, Power Cores, Guild Specialists, spatial audio) plus the planned `06` expansion (5 shrines, secret trophies, Talisman Echo) and the `07` Wandering NPCs layer (Pilgrim, Watchman duel, Site-of-Grace pins, Grove Resonance, spawn grace, Almanac polish) must stay sequenced into shippable slices without silently cutting canonical rosters.
- **Onboarding risk:** casual invisibility depends on tells reading as *mysterious* rather than *broken*; `04` §4.6's environmental-cue list is the guard.
- **Open questions** live in `03` Appendix B; anything unresolved there is not blocked on this document. The `05` §2.2 legacy-`Knockback` retention divergence (both `knockback` and `momentum` coexist on `EntityBody::Sprout`) is recorded there and is a code decision, not a docs fix.

### 6.3 Recommended next step

Produce `05-INTEGRATION-AND-RUBRIC.md`: the Rust/client implementation order (momentum law → chain ledger → climate micro-climates → relic frame → strains → cryptid director → almanac migration → boss theatre → client juice), the wire/protocol deltas in one table, and the Adversarial Milestone Critic rubric derived directly from Part 3.3 and Part 5. That step shipped (`05` is authoritative and the M1–M4 roadmap landed); the forward-looking companion is `06-LESHY-QUESTS-AND-EXPANSION.md` — the Open-World Secret Quests & Talisman Blessings expansion (5 seed-stable shrines, `[F]` commune, 3-stage riddle quests, match-scoped Quest Blessings, 5 secret trophies, cross-match Talisman Echo, and the Almanac persistence wiring fixes) that extends `03`'s collectible corpus without touching the 60-entry book. The follow-on Loop 7 layer is `07-WANDERING-NPCS-AND-WORLD-SECRETS.md` — the living-world supplement (Mossbound Pilgrim pilgrimage + Tithe, Hollowed Watchman secret duel, per-viewer-gated minimap Site-of-Grace pins, Grove Resonance passive, 5-second spawn grace, and Almanac visibility polish: the top-10% Leshy's Avatar band, veiled `"???"` entries, and the Shrine Discovery ledger) that binds to `06`'s shrine/commune/almanac idioms without touching the 60-entry book.

---

## Part 7 — Binding Adversarial Critic Errata (Loop 5 Review)

The Tier-3 Adversarial Milestone Critic (`tokenharbor/deepseek-v4.1-flash`) audited `01`–`04` and identified 5 high-leverage loopholes. These **5 Binding Errata** override any conflicting wording in `02`–`04` during implementation:

1. **Hostile-Only Triggers for Style, Flow & Thorn-Skip (Kills Corner-Shadowboxing):**
   - Own Spike Walls, own Weeping Willow slow pools, and own Mortar recoil **must never increment `Eco-Combo` rank or grant `Flow State` / `Thorn-Skip` energy refunds** (physical recoil still moves you, but does not farm style or economy multipliers).
   - `Eco-Combo` escalation requires a **hostile source OR active threat proximity (`≤ 10` tiles of an enemy Sprout, Lumberjack, or Boss)**.
2. **Shimmering Stealth + `0.35s` Snap Telegraph on Vine Snares (Honors Three-Tell Rule):**
   - Replace "fully invisible" Vine Snares with **Shimmering Stealth**: enemies within `3.5` tiles (or moving at Walk speed `≤ 180 u/s`) see a faint disturbed-earth shimmer.
   - Stepping on a snare triggers a `0.35s` audio/visual *snap* windup before the root locks. High-speed `480 u/s` surfers still get caught cleanly, while observant slow players can spot and bait traps.
3. **Local Micro-Fever Zones & Anti-Polluter Catastrophe Justice (Kills Thermostat Hostage):**
   - Separate **Local Fever Pockets** (`18`-tile radius around heavy polluters/Chernobog/Mortar spam, driving local Acid Rain & Spore Blooms) from **Global Carbon**.
   - `Climate Catastrophe` firestorms prioritize the **highest-carbon-emitting bases first** (never lowest-carbon farmers), turning the Thermostat into an anti-polluter justice mechanic.
4. **Two-Tier Phased Shipping (`M1 Kinetic Spine` → `M2 Collectible Toybox`):**
   - **M1 (The Fun Spine):** Momentum Law (`Knock-Surf`, `Grove-Glide`), `Axe-Parry` (`0.22s` / 7-tick window for WebSocket RTT tolerance), `Domino Timber`, `Eco-Combo Rank`, Multi-Phase Bosses, and Top 3 Chains (`Ley-Line`, `Domino`, `Pied-Piper`). Must playtest as addictive *on its own* before M2.
   - **M2 (The Toybox):** Roll out Relics, Strains, Cryptids, and the 60-entry Almanac in staged waves once M1 is visually legible at `1280×720`.
5. **4-Layer Visual Priority & Chunk Density Cap (Prevents Neon Soup & A* Thrashing):**
   - Strict `renderer.js` render order: **`Telegraphs > Threats > Player > Juice`**. Boss/projectile telegraphs render *above* all `lighter` additive auras; mute/dim ally Ley-Line & Flow trails during active combat.
   - Enforce a **Sapling density cap per `5×5` tile chunk** so `Offensive Terraforming` + `Echoing Acorn` cannot lock lanes or cause `pathfind.rs` A* thrashing.

---

*End of Master Spec. The forest remembers.*
