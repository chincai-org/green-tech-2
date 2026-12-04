# 03 — Collectibles & Assets: Curiosities, Grove Genetics, Cryptids, Hybrids, the Living Almanac & Procedural Presentation

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 3 Synthesis (1-Slot Relics · Mutated Strains · Living Cryptids · Secret Hybrid Evolutions · Persistent Almanac & Trophies · Procedural Canvas/SVG/WebAudio)
**Status:** **Authoritative specification.** Supersedes and folds the four Loop 3 scratch documents (`_scratch/loop3_relics_and_strains.md`, `_scratch/loop3_cryptids_and_almanac.md`, `_scratch/loop3_hybrid_evolutions.md`, `_scratch/loop3_procedural_assets.md`). Where those drafts disagreed, this document is the single source of truth.
**Inputs:** `01-DIAGNOSIS-AND-PILLARS.md` (all 5 Pillars), `02-CHAIN-MECHANICS-AND-MASTERY.md` (momentum law, GDL-1, Chains 1–8, style ranks, bounty heat, death drops), `LORE.md` (luck layer §3, palette canon §4, folklore cast), `crates/sim/src/{config.rs, climate.rs}`, `crates/protocol/src/lib.rs`.
**Feeds:** Loop 4 (client render/audio implementation), Loop 5 (`00-MASTER-SPEC.md`, `05-INTEGRATION-AND-RUBRIC.md`).

**Simulation facts used throughout:** 30 TPS (`DT = 1/30 s`), tile = `64.0 u`, walk `180 u/s`, sprint `320 u/s`, dash `540 u/s`, momentum cap `480 u/s`, friction `0.78`/tick, Flow floor `260 u/s` / 90-tick window, `MORTAR_SAPLING_CHANCE = 0.25`, `SHRINE_CREDITS_PER_SEC = 2.0`, `LUCKY_CRIT_CHANCE = 0.15`, `BLESSED_SAPLING_CHANCE = 0.08`, `STUMP_JACKPOT_CHANCE = 0.25`, `MOMENTUM_FRICTION = 0.78`, `SPEED_BONUS_CAP = +50%`.
**Fever gates (from `ClimateEvent::for_temperature`, binding):** `GaiaBloom ≤ 16.5°C` · `Cool < 20.5` · `SmogHaze < 23.5` · `AcidRain < 26.0` · `MegaLumberjackBoss < 28.5` · `ClimateCatastrophe ≥ 28.5` · Catastrophe escape at `< 28.0°C`. Lore/UI labels: 🌸 Gaia Bloom, 🌤️ Temperate ("Cool" in code), 🌫️ Smog Haze, 🌧️ Acid Rain, 🪓 Iron Giant Alert, 🔥 World Fever Catastrophe. "Local Fever" = the 16-tile-radius micro-climate overlay (±4°C) of `02` §3.3 — not the lagging global meter.

---

## Reconciliation decisions (binding, applied everywhere below)

| Topic | Scratch values | **Unified value** |
| :--- | :--- | :--- |
| **Relic roster** | `relics_and_strains` lists 16 rule-benders; `procedural_assets` draws 16 badges under a *different* set of names (Alatyr Stone, Vasilisa's Doll, Grey Wolf Fang…); `cryptids_and_almanac` counts 12 Almanac relic entries | **16 canonical Curiosities (§1.3 quick-reference order), IDs `relic_01…relic_16`.** The gameplay roster wins; all 16 badge specs are rebound to it (§6.2). The discarded badge concepts' *stat-stick* tooltips ("+40% credit gain", "sprint +12%", "+50% parry window", "+35% chop damage") are **rejected under the No-Stat-Stick law (R1)**. |
| **Strain roster** | Gameplay doc: 10 strains (Ironbark Oak… Weeping Willow); assets doc: 10 render specs under mismatched names (Blessed Golden, Cinderbark, Glowcap Sporeling, Frost Birch, Zmey-Tongue, Crystal Sap, Smokebriar…) | **10 canonical strains (§2.2), IDs `strain_01…strain_10`.** Render specs rebound (§6.3); discarded visuals fold: Crystal Sap's rotating gleam → Golden Ginkgo sparkle, Smokebriar's smog bands → Charcoal Bonsai column, Zmey-Tongue palette → Blood-Alder. |
| **Cryptid roster** | Gameplay doc: 12 (incl. Meteor Crater, Ghost Sapling, Leshy's Shadow); assets doc renders 12 (incl. a guardian-Leshy giant, Grey Wolf, Zmey instead) | **12 canonical cryptids (§3.2), IDs `cryptid_01…cryptid_12`.** The guardian-Leshy render is banked (unused — Leshy stays ambient); Grey Wolf and Zmey render specs are **cut**; Leshy's Shadow renders as the player's own delayed dark silhouette. |
| **Almanac size** | 48 entries = 12 relics + 8 strains + 12 cryptids + 6 fever + 10 combos (self-labeled "12-12-12 symmetry" — arithmetically wrong) | **60 entries = 16 relics + 10 strains + 12 cryptids + 6 fever + 6 hybrids + 10 combos.** Hybrid discoveries are Almanac-recorded by design (H2), so the book gains a `hybrid` category. Trophies #11/#12/#13 thresholds scale 12/24/48 → **15/30/60**. |
| **"Volt-Birch relic"** | Hybrid doc's Vodyanoy Conductor trigger cites a *relic* called Volt-Birch ("stores 1 arc charge when you stand in an Overcharge 3 s") — but Volt-Birch is a *tree strain* | Conductor's trigger relic is **Perun's Lightning Jar (`relic_11`)** — its arc-charge storage ("gain 1 charge from any Ley-Line/electrical hit") is exactly the described passive. Strain↔relic name collision resolved; Volt-Birch is only ever a strain. |
| **Cryptid rewards called "relics"** | Rusalka's Comb, Sirin's Dark Feather, the Duck's Needle described as relic-slot items | They are **Charms** (§3.4): match-scoped inventory items, no relic slot, non-transferable, never death-dropped. **The 16-Curiosity roster is closed; cryptids never mint relics** except the Firebird's molt (below) and Baba Yaga's triad (drawn from the 16). |
| **Firebird Feather drop source** | Relics doc: "Firebird cryptid molt"; cryptids doc: catch rewards Frenzy + 3 Golden Feathers (credit items), no relic | Unified: **catching the Firebird (once per player per match) also drops one Firebird Feather relic at the catch point** (the molt). Golden Feathers remain +10 ⚡ ground drops. |
| **Chain decay vs conversion constants** | Loop 3 scratches scatter δ ∈ [0.5, 0.7] (echo 0.65, chord 0.65, Recital fork 0.7, propagation 0.5→0.25); `02` §3.1 unified hops to `δ = 0.6`, depth 4, self-feed 0.85 | **Two-tier law (R3):** (a) any output that *hops* into another chainable system decays `δ = 0.6` per hop, depth ≤ 4, self-feed 0.85 — Echoing Acorn, Singing Birch chord, Vodyanoy Recital forks, Blight propagation are all normalized to **0.6**; (b) a *single-entry conversion* inside one system (Warden brace `0.55`, EMP siphon `0.55`, Momentum Pickpocket `0.6`, Fever-Fork `0.5`, Mirror bounce `0.6`) keeps its listed constant at depth 0, bounded `[0.5, 0.7]`. |
| **Witch's Toll / Hollow Needle descriptions in hybrid doc** | Hybrid doc re-describes them with different passives (hex-tree; "+15% heat") | Canonical relic specs (§1.2) govern. Turncoat/Apprentice triggers require *holding* the relic as specced; the hex-tree passive becomes the **Apprentice's** Hedge-Witch rule (§4.3.4). |
| **Herald trigger clause** | Hybrid doc: carrying the Feather "waives the Frenzy buff" | Dropped — the Legendary Feather's ember trail and doubled Frenzy (§1.2) are the *intended road* to the SSS trigger; ignition consumes the relic. |
| **Baba Yaga hut stroll / door** | 150 s circuit; "door opens once per player per match"; door requires ≤ 1 active curse | Kept (E1 open question resolved: keep 150 s — she is a destination). |
| **Almanac disconnect forfeiture** | Cryptids doc Q4 leaning | Adopted: combos & cryptid discoveries forfeit on disconnect; **fever-event discoveries persist** (climate observation is not match-bound skill). |
| **Strain-aura overlap (Willow 8 t = `SHRINE_AURA_TILES`)** | Relics doc Q5 leaning | Adopted: no stacking, single worst-conversion rule; the +30% Surge-charge bonus is the sole additive exception, capped at 30%. |

---

## 0. Hard Invariants (the constitution of this spec)

| # | Invariant | Rationale |
| :--- | :--- | :--- |
| R1 | **No Stat-Stick.** Every Curiosity, Strain, Charm, and hybrid must answer *which rule of the game does this bend?* If the answer is "it makes a number bigger," it is rejected. Three legal flavors: **A Rule-Writers** (change a law: cooldowns, ownership, targeting, gravity, time), **B Weird Toys** (new verbs: riding shells, tollgates, chords), **C Cursed Bargains** (power for a price, with a *visible tell* and a *death-drop theft risk*). | Pillar 4; the fix for Diagnosis §1.8 without stat creep. |
| R2 | **Determinism preserved.** All rolls, spawns, procs, and trigger evaluations read the sim's seeded `self.rng` and run inside `step()`; every new state field is covered by `state_hash()`. Zero new client trust surfaces (captures/kills/parries resolved server-side). | Hard Gate 2. |
| R3 | **Two-tier decay law.** Chain hops: `δ = 0.6`, `MAX_CHAIN_DEPTH = 4`, self-feed `0.85` (`02` §3.1 — GDL-1). Entry conversions: per-system constant ∈ `[0.5, 0.7]` at depth 0. No Loop 3 output may multiply income or speed outside `SPEED_BONUS_CAP = +50%` and the momentum caps. | Pillar 2. |
| R4 | **Every cursed bargain has a visible tell, a heat cost, and a death-drop theft loop.** Cursed relics cannot be hot-potato'd away (2 s "Break the Bargain" channel, rooted, interruptible). | Pillar 5. |
| R5 | **Casual invisibility.** No HUD element advertises hybrids, charms, or the Almanac mid-match; the only new in-match UI is player-local (whisper banner, private progress icons, discovery feed line). A 300-hour player who never triggers one sees only rare odd silhouettes. | `02` G7, extended. |
| R6 | **Power is loud.** Cursed relics add +1..+4 heat/s; hybrids, SSS, ember trails, and smoke columns paint minimap tells; every cryptid material reward is bounded and once-per-player-per-match. | `02` G8. |
| R7 | **Anti-P2W orthogonality.** Almanac entries, trophies, and cosmetic unlocks are feat-only, render-only, and SQLite-separated from `profiles` power columns and the shop/ledger. Cosmetic IDs never appear in client→server messages. One-way dataflow. | DESIGN.md anti-P2W stance; Loop 2 §5. |
| R8 | **One writer per system.** Cryptid Director owns all cryptid state; WaveDirector `observe_count` invariants are never bypassed (relic hunters add via targeting overrides, not count hacking). | AGENTS.md §5 SIM_BUG guard. |
| R9 | **60 FPS presentation budget.** Zero new binary assets; all Loop 3 art is procedural Canvas/SVG, all audio is WebAudio synthesis; cached stamps, pooled particles, no `shadowBlur`, no per-frame gradient allocation in hot paths. | Phase 4 hard gate. |
| R10 | **Discoverability, not instruction.** Cryptid spawn predicates are state-based (you *make* them happen); the Almanac never shows recipes; hybrid triggers are evaluated silently server-side. | Pillar 4. |

---

## 1. Leshy's Curiosities — the 16 One-Slot Relics

### 1.1 The Relic Frame (shared rules, implementation contract)

| Rule | Spec |
| :--- | :--- |
| **Slot** | Exactly **1 active relic** per Sprout. Picking up a second swaps instantly (old one drops at your feet, 90 s ground despawn). |
| **Voluntary drop** | Non-cursed relics: instant drop key (`Q`). **Cursed relics require a 2 s "Break the Bargain" channel** (rooted, loud, interruptible by damage). |
| **Death drop** | Always drops on death (`02` §4.3 — killing the holder is the only reliable way to take a relic). Ground despawn 90 s. |
| **Heat (bounty ledger)** | Every cursed relic adds **+1 to +4 heat/s** while carried (per-relic value in §1.3). |
| **Rarity & drop weights** | `Rare 60% / Epic 30% / Legendary 10%` on any relic roll. Drop sources: **Lucky Stump jackpot roll** (25% stump roll has a 20% chance to award a relic *instead of* the 1/4 jackpot; Baba Yaga hut-stumps roll relics at 2× weight per `LORE.md` §1) · **tree-fell** `0.8%` (silver birch trees ~15% of wilds for the Birch Bark) · **Chainsaw Brute kill** `3%` · **CEO Polluter kill** `40%` · **Mega-Lumberjack first death** guaranteed (Hollow Needle) · **Golden Egg delivery** (`+8` credits *or* relic roll, holder's choice — Chain 8 joint) · **Baba Yaga's hut triad** (§3.2 #2) · **Firebird molt** (§3.2 #1) · **mature-harvest bonuses from matching strains** (§2.2 cross-links). |
| **Wire/snapshot** | Additive: `relic: Option<RelicId>` on Sprout snapshot. New `StepEvents`: `RelicPickedUp`, `RelicDropped`, `RelicProc`, `BargainBroken` (+ `StrainCrossBred`, `CryptidEvent`, `AlmanacDiscovery`, `HybridTransformed` from §2–§5). Old clients ignore unknown fields. All constants in one `config.rs` `RELIC_*` block. |
| **HUD** | A small curiosity icon floats above the hotbar center slot with rarity glow (silver / gold-violet `#ffd700`+`#9b59b6` / ember `#ff7b25`). Relic procs render as gold floating text per `LORE.md` §3 juice. Full render spec §6.2. |
| **Determinism tests** | Each relic proc: (a) seeded statistical test ±0.3%, (b) golden determinism hash, (c) `headless_bot_arena_3000_ticks` perf unchanged (all procs O(1)). |

### 1.2 The sixteen Curiosities

Each entry: **Rarity / Class** → **Rule-Bend** (with numbers) → **Downside & Tell** → **Chain joints** (Loop 2 Chains 1–8; see `02` §3).

#### 1.2.1 Koschei's Hollow Needle 🪡 — Legendary / Cursed (C) — `relic_01`
*His death is in the needle. Whoever holds it cannot die — only be bankrupted.*
- **Rule-Bend — Death Refusal.** On lethal damage you do not die: you remain in place with **30% HP, rooted 5 s**, and lose **100% of carried Carbon Credits and 60% of Wood** (the needle takes your fortune, not your life). A carried Golden Egg still drops at full value (Chain 8 unaffected — the egg is not yours to save). One refusal per 30 s; a second lethal hit inside cooldown kills normally.
- **Downside & Tell.** Max HP **halved** while held. Tell: red thread on the finger trailing to a spinning orbiting needle; each refused death audibly *cracks* the needle (5 cracks → relic shatters, gone). Heat **+4/s**. Refusing death spikes heat +80 instantly.
- **Joints.** C5 Piper (tank the Brute smash while knock-surfing — deliver the boss and survive the handoff) · C8 Goose (steal the egg, get "killed" at the doorstep, stay alive to try again) · Turncoat hybrid trigger (§4.3.2).

#### 1.2.2 Firebird Feather 🔥 — Legendary / Cursed (C) — `relic_02`
*The luck drop is the scent of the feather. This is the feather itself.*
- **Rule-Bend — You are a walking torch.** Firebird Frenzy duration **doubled** (10 s → 20 s) for you; your Frenzy drop chance `10% → 20%`. You leave a permanent **ember trail** (2 tiles wide, 4 s): allies in it heal **5 HP/s**, enemies take **8 DPS**, and each **unique burning tile** adds **+0.2°C/s local Fever** (capped at 10 burning tiles — trail laps cannot stack a death spiral; resolves scratch Q1).
- **Downside & Tell.** Your own flora burns: your saplings, Brambles, and Volatile Biomass within 1 tile take **1 HP/s** and can ignite (friendly-fire on your own Chain 3/7 tech). You glow on the minimap at all times (16-tile gold marker). Heat **+3/s**. Tell: golden aura ring + ember trail + phoenix-tail flare.
- **Joints.** C2 Pyro (walk a lap around a rival's tree-line to spike local Fever past 23.5°C and breed spore-blooms on their ground) · C7 Ferment (trail cooks Volatile Biomass without a Ley-Line) · C3 counter (fire clears Brambles at 2× — you are the counter-weapon and its victim) · Herald hybrid trigger (§4.3.3).

#### 1.2.3 Leshy's Compass 🧭 — Epic / Rule-Writer (A) — `relic_03`
*The forest lord guides the lost — and misguides them.*
- **Rule-Bend.** Your minimap is replaced by a single golden needle pointing at the highest-value loot (priority: loose relic > Golden Egg > Most-Wanted bounty > active cryptid > richest Lucky Stump cluster). **+12% move speed only while moving within 30° of the needle direction** (a rule-bend rider, not a stat-stick — off-path you are normal). Lucky Stump jackpot `25% → 40%`.
- **Downside & Tell.** Every 20 s, for exactly 3 s, the needle *lies* — it points at the nearest Lumberjack wave spawn (Leshy cannot resist). The needle floats above your head **readable by enemies**. Heat +1/s. Tell: bobbing brass compass, soft tick-tick.
- **Joints.** C8 Goose (the needle always finds the egg/carrier — the hunter's relic) · C5 Piper (the 3 s lie is free wave-director radar for delivery planning).

#### 1.2.4 Echoing Acorn 🌰 — Rare / Weird Toy (B) — `relic_04`
- **Rule-Bend.** Every ability cast (`Space`) is **echoed once, 1.0 s later, at 0.6× strength** (hop-class decay, R3) — replaying from your *current* position with your *current* aim (re-aimable second cast). Echo costs **10 Energy**; below 10 it fizzles with a spark and stuns you 0.5 s.
- **Downside & Tell.** The echo is loud — a resonant "hooo" audible at 12 tiles, defeating concealment. Echoes count as separate verbs for Eco-Combo rank (mastery rating inflates — itself a readable tell). Heat 0. Tell: ghost-acorn afterimage.
- **Joints.** C3 Terraform (echo a mortar barrage = double-density corridor seeding) · C2 Pyro (echo the Gaia Surge flash-cool: sustained cool) · C4 Domino (echo the felling swing — a second directional crash 1 s later).

#### 1.2.5 Witch's Toll 🚧 — Epic / Cursed (C) / Weird Toy — `relic_05`
*Baba Yaga's bridge has a price. Both directions.*
- **Rule-Bend.** Stand still 1.0 s to plant a **Tollgate Rune Ring** (3-tile radius; lasts until you move 8+ tiles away or 60 s). Any *enemy* crossing is **charged: 15% of their carried Wood/Biomass/Credits teleports to you** + 0.5 s slow. One gate at a time.
- **Downside & Tell.** **Rent:** 1 Carbon Credit every 10 s while held; at 0 credits the witch takes **5 Wood/s** until you Break the Bargain or die. Collections emit a cackle audible at 14 tiles. Heat +2/s. Tell: rotating chicken-leg rune circle + hut-silhouette belt charm.
- **Joints.** C8 Goose (plant the gate on the delivery path — converging hunters pay tribute; the carrier pays 15% of accrued carry-credits) · C3 (Bramble corridor + tollgate = a gauntlet that farms the escape route) · C6 (the 0.5 s toll-slow primes the ≥1-slow freeze requirement) · Apprentice hybrid trigger (§4.3.4).

#### 1.2.6 Hourglass Bark ⏳ — Rare / Rule-Writer (A) — `relic_06`
- **Rule-Bend.** **Your personal time runs fast; your grove's time runs slow.** Your action cooldowns tick at **0.7× duration** (chop 0.5 s → 0.35 s; ability CDs ×0.7; build-place interval ×0.7; Break-Bargain channel 2 s → 1.4 s). Trees you plant grow at **0.5× speed**; buffs on you expire **1.3× faster**.
- **Downside & Tell.** You are a tempo monster who cannot build an economy — a raider relic for a builder pick. Enemies chopping your slow saplings gain **+50% XP** from them. Heat 0 (the cost is built in). Tell: bark-plated skin + sand trickling *upward*.
- **Joints.** C4 Domino (0.35 s chop cadence = twice the cascade setups — *the* Domino relic) · C1 unaffected (turret fire-rate is structural; the bark bends only *your* clock) · Style rank (faster cadence widens the 6 s chain window per verb — SSS-rank chasing).

#### 1.2.7 Bottled Acid Cloud ☠️ — Rare / Weird Toy (B) — `relic_07`
*Weather you can carry.*
- **Rule-Bend.** Throw the bottle (6-tile gravity arc): a 3-tile-radius **acid cloud persists 12 s**, applying **1 Wet + 1 Poison stack/s** to enemies. **Refills only by standing in actual Acid Rain** (3 s per refill — harvest the sky mid-event).
- **Downside & Tell.** The bottle leaks: you trail a faint acid mist dealing **1 HP/s to your own planted flora within 1 tile**. Heat +1/s. Tell: swirling green vial + hissing drips.
- **Joints.** C1 hop 3 (on-demand Wet primer for Ley-Line forks — area denial on your schedule) · C6 (Wet → flash-freeze; LAW players kill for this bottle) · C2 (cloud adds +0.3°C/s local Fever).

#### 1.2.8 Overclocked Chainsaw Tooth ⚙️ — Epic / Cursed (C) — `relic_08`
*You stole the Guild's efficiency. The Guild files a repossession.*
- **Rule-Bend.** **Your chops CLEAVE:** every chop hits all targets in a 1.25-tile melee arc (players, Lumberjacks, trees, structures) at full damage; each additional entity hit yields **+1 Wood**; chops deal **2× damage to structures**.
- **Downside & Tell.** **The personal manhunt:** every Lumberjack wave spawn adds **+1 hunter (Regular-tier, fixed)** that paths only to you (targeting override; `observe_count` untouched — resolves scratch Q2). Guild kills grant **zero loot** while you hold their iron. Heat +3/s. Tell: iron jaw-plate + chainsaw snarl audible at 10 tiles.
- **Joints.** C5 Piper (your hunter is a leash you can knock-surf and deliver into rival bases — a guaranteed escort) · C4 (cleave-fell three half-HP Ancients in one swing — triple cascades) · C8 (hunters ignore the goose-carrier while you hold the tooth — the bodyguard's relic).

#### 1.2.9 Singing Birch Bark 🎵 — Rare / Weird Toy (B) — `relic_09`
- **Rule-Bend.** **Knockback chords.** Every knockback impulse (given or received) within 6 tiles plays a note. **3 distinct notes within 3 s = a Chord:** radial 4-tile shockwave — **60 damage + 0.8-tile `moveBy` shove** on everyone hit, outbound impulse decaying at hop-class **0.6** (R3; shrapnel-sourced chords take the single worst conversion, so one cascade auto-charges at most 3 bounded chords, never 0.6ⁿ stacking).
- **Downside & Tell.** The bark never stops singing: constant tune reveals you at **16 tiles through fog**; minimap note-icon every 5 s; enemies within 6 tiles gain **+10% move speed toward you** (the song lures). Heat 0. Tell: birch-white back patch + floating notes.
- **Joints.** C5 surf (knock-surf through a fight = 3 notes in 2 s = automatic Chord — the surfing build's detonator) · C4 (thorn-shrapnel bursts are 12–18 impulses in radius) · C8 (chase fights are concerts).

#### 1.2.10 Upside-Down Acorn 🙃 — Epic / Rule-Writer (A) — `relic_10`
- **Rule-Bend.** **Your physics is inverted.** (1) Your mortar/thrown projectiles ignore line-of-sight (high inverted arcs over walls). (2) Your melee knockback **PULLS** — enemies dragged 1.5 tiles toward you (a hook). (3) Your own Seed Mortar recoil pushes **you** backward 1 tile per shot (recoil-gliding as movement).
- **Downside & Tell.** Inversion is symmetric: incoming knockback pulls you **into** the attacker — knock-surfing *away* (C5 core defense) is disabled for you, including ally relay surfing (C8). Heat +1/s. Tell: your sprite renders vertically flipped, always; your shadow points the wrong way.
- **Joints.** C4 (the pull-hook drags enemies *into* the aimed fall line) · C3 (over-the-wall mortar seeding behind enemy lines) · C5 (recoil-glide is your only impulse tech — a distinct movement dialect).

#### 1.2.11 Perun's Lightning Jar ⚡ — Legendary / Weird Toy (B) — `relic_11`
- **Rule-Bend.** **Damage taken becomes ammunition.** Stores up to **3 charges**; you gain 1 charge whenever you take a hit from any electrical/Ley-Line source (turret bullet, arc fork, Chain-1 grid zap, boss AoE) — the hit still damages you, but the jar drinks it. **Discharge (`Space`, replaces ability):** a straight 12-tile bolt, **80 damage per charge**, 1 Wet stack per charge to everything struck.
- **Downside & Tell.** At 3 charges the jar leaks **2 HP/s** until discharged (a hot-potato clock) and you take **+15% damage from electrical sources** while storing anything. Heat +2/s at full charge, 0 otherwise. Tell: crackling blue-white jar + arcs to ground + rising electrical hum.
- **Joints.** C1 (deliberately stand in an *enemy* ley-line's forks to farm charges, then discharge through their wet clumps — their own primer forks into them) · C6 (discharge Wet = freeze-bait for SWAT nets) · C2 (discharge in Acid Rain = instant 3-Wet field) · **Vodyanoy Conductor hybrid trigger** (§4.3.1).

#### 1.2.12 Mirror of Vodyanoy 🪞 — Epic / Cursed (C) — `relic_12`
- **Rule-Bend.** **The reflection takes the bullet.** While you carry ≥1 Wet stack, all incoming *projectile* damage is **reflected at 0.6× (entry conversion, max 2 bounces)** to the nearest enemy within 6 tiles; you take only **70%**. Reflections hitting a Wet enemy can re-reflect.
- **Downside & Tell.** Water clings to the keeper: your Wet stacks last **2× as long** — you are perfect freeze-bait for C6 Cryo-Nets (the counter-build exists for you). While Wet you gain no Solar aura benefit. Heat +1/s. Tell: shimmering water-film halo + constant drip.
- **Joints.** C6 (Mirror-holder vs Cryo-Netter is the flagship relic-counter duel) · C1 (reflect arc-forks into the ley-line's own wet clumps) · C7 (enemy slurry goop primes *you* — reflect the follow-up volley).

#### 1.2.13 Yaga's Stupa 🛷 — Epic / Weird Toy (B) — `relic_13`
*Baba Yaga flies in a mortar. Now, so do you.*
- **Rule-Bend.** **Artillery as transport.** Your own Seed Mortar shells are **rideable**: click your in-flight shell to board (16-tile flight, full steering on descent). Dismount on impact with a **1.5-tile AoE: 30 damage + knockback** — you arrive with the seeds. Riders keep relic effects mid-flight (a Firebird trail from the sky is a burning flyover).
- **Downside & Tell.** A seeded **15% chance the shell's direction inverts mid-flight** (deterministic — the same seed always betrays the same flight; masters learn their match's betrayal pattern). You take **25% of your own landing AoE** (7 damage). Heat +1/s while airborne. Tell: whistle + spark trail + minimap arrow (maximally loud).
- **Joints.** C3 (ride-in terraformer — you and 2 sprout-saplings arrive inside their wall-line) · C8 (the *carrier's ally* rides shotgun as air support — the carrier can't use the hotbar, so the stupa is the bodyguard relic, not the thief's) · C5 (surf a mid-air Brute shockwave from the stupa — the 480+ u/s ceiling move).

#### 1.2.14 Domovoi's Hearth-Debt 🏠 — Epic / Cursed (C) — `relic_14`
*The house spirit keeps your home — for rent.*
- **Rule-Bend.** Structures you own **self-repair 2 HP/s** (mid-siege included). Solar Panels gain +25% HP. The Domovoi **auto-collects rubble within 4 tiles of your buildings** (60% of value, matching TECH-2's rate — the relic replaces the pip for non-TECH builds).
- **Downside & Tell.** **The sulk:** if any of your structures is *destroyed*, the Domovoi sulks **60 s** — repairs stop, your build costs +50%, and a crying-wisp icon publicly flags the soft base. Rent: 1 credit / 30 s per structure beyond your first 6. Heat 0. Tell: orbiting wisp + broom particles + hearth-glow on your buildings.
- **Joints.** C1 (repair keeps the series circuit alive — counterplay shifts to burst, not chip) · C5 (rubble auto-collection taxes delivered bosses' wreckage) · C8 (bank shrines under repair survive the smash-and-grab window).

#### 1.2.15 Rusalka's Silk Ribbon 🎀 — Epic / Cursed (C) — `relic_15`
*The drowned maiden wants company. Her ribbon disagrees with your attackers.*
- **Rule-Bend.** **The vengeance tether.** Any enemy who melees you gets **tangled: rooted 1.0 s and dragged 2 tiles toward you** (their aggression inverts — they fall into your space). Works on Lumberjacks (a Brute tangled mid-swing loses its wind-up). Tangle cooldown 3 s per attacker.
- **Downside & Tell.** **The ribbon weeps:** standing still > 3 s roots you 1.5 s and drags you 3 tiles toward the nearest Wet zone (Acid Rain cells, slurry goop, Willow auras). You leave a visible tear-trail (position leak at 10 tiles). Heat +2/s. Tell: pale blue wrist ribbon + lullaby hum + tear-drips.
- **Joints.** C4 (tangle-drag attackers under the aimed fall line — with the Acorn's pull-hook, a full gravity-well build; single worst-conversion applies if pulls intersect) · C6 (thawers get tangled inside the shatter radius) · C5 (the anti-surf relic — a surfing piper who melees you is yanked off the leash).

#### 1.2.16 Kupala's Midnight Fern 🌿 — Legendary / Cursed (C) — `relic_16`
*On Kupala Night the fern blooms for one breath — and it blooms out of you.*
- **Rule-Bend.** **Instant genetics.** Planting a sapling (slot 1) has a **30% chance to bloom directly into a random Mature Strain tree** (uniform roll over §2.2 — skip 18–30 s of growth and the recipe hunt). Your GROVE-pip effects run at **+50% efficacy** (as a rider on the bloom rule; e.g. GROVE-1 growth 3.5 s → 2.9 s effective). Blessed Golden Saplings always bloom into a strain when this procs.
- **Downside & Tell.** Every strain bloom **steals 25 XP** — it can de-level you below an evolution gate and **revoke a class evolution** (never below level 1; a revoked evolution refunds 50% of its pip cost as credits; never mid-ability-cast — resolves scratch Q4). Max HP −10 per bloom (recovers 1 HP/s, floor 40 HP). Heat +3/s. Tell: black fern with a white flower at your shoulder + trackable luminous pollen at 12 tiles.
- **Joints.** C3 (mortar-sprout + fern = 30% chance each seed lands as mature hostile flora) · C2 (fast strain access = fast Volt-Birch/Spore-Cap mutation economies) · **the relic engine recursion** (strains grant relic-drop bonuses: Ginkgo→Acorn, Willow→Ribbon/Mirror, Cherry→Fern — GDL-bounded at the self-feed 0.85).

### 1.3 Relic quick-reference

| # | ID | Relic | Rarity | Class | Rule bent | Heat/s |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| 1 | `relic_01` | Koschei's Hollow Needle | Legendary | Cursed | death → bankruptcy | +4 |
| 2 | `relic_02` | Firebird Feather | Legendary | Cursed | you = weather source | +3 |
| 3 | `relic_03` | Leshy's Compass | Epic | Writer | minimap→needle, on-path speed | +1 |
| 4 | `relic_04` | Echoing Acorn | Rare | Toy | every ability echoes @0.6 | 0 |
| 5 | `relic_05` | Witch's Toll | Epic | Cursed | movement tax ring | +2 |
| 6 | `relic_06` | Hourglass Bark | Rare | Writer | personal cooldown time 0.7× | 0 |
| 7 | `relic_07` | Bottled Acid Cloud | Rare | Toy | weather → throwable | +1 |
| 8 | `relic_08` | Overclocked Chainsaw Tooth | Epic | Cursed | melee cleaves; +1 personal hunter | +3 |
| 9 | `relic_09` | Singing Birch Bark | Rare | Toy | knockbacks build chords | 0 |
| 10 | `relic_10` | Upside-Down Acorn | Epic | Writer | knockback polarity inverted | +1 |
| 11 | `relic_11` | Perun's Lightning Jar | Legendary | Toy | damage taken → stored bolt | +2 (full) |
| 12 | `relic_12` | Mirror of Vodyanoy | Epic | Cursed | projectiles reflect when wet | +1 |
| 13 | `relic_13` | Yaga's Stupa | Epic | Toy | mortar shells rideable | +1 (air) |
| 14 | `relic_14` | Domovoi's Hearth-Debt | Epic | Cursed | structures self-repair; sulk risk | 0 |
| 15 | `relic_15` | Rusalka's Silk Ribbon | Epic | Cursed | melee attackers tangled+dragged | +2 |
| 16 | `relic_16` | Kupala's Midnight Fern | Legendary | Cursed | plants bloom into strains, XP cost | +3 |

Rarity → badge glow (§6.2): Rare silver · Epic gold-violet (`#ffd700` + `#9b59b6`) · Legendary ember (`#ff7b25`). Cursed relics add the `RUST` hue-oscillation aura tell.

---

## 2. Grove Genetics — the 10 Mutated Botanical Strains

### 2.1 The Cross-Breeding Frame (implementation contract)

**Parents** are the two existing flora lines (byte-identical stages per `DESIGN.md` §4): the **Grove line** (Sapling → Young → Mature → Ancient World Tree) and the **Golden line** (Sapling → … → Golden Eco-Shrine), plus any existing strain. Strains cross-breed with base trees, but **strain × strain never yields a strain** — it yields a random *parent* sapling at 0.5× growth speed (a deliberate dud: mutation stacking is structurally impossible; greed wastes the parents).

| Rule | Spec |
| :--- | :--- |
| **Adjacency** | Two **Mature+** parents of *different* lineages within **2.0 tiles** (Chebyshev, center-to-center) form a Breeding Pair. |
| **Seeded chance** | Each pair rolls once per **10 s** of co-existence: `self.rng.next_f64() < 0.06` → cross-breed, **only if the pair-midpoint climate condition is satisfied** (per-recipe, §2.1 table). Deterministic. |
| **Mortar trigger** | A Seed Mortar shell (or Yaga's Stupa landing) that **sprouts within 2 tiles of both parents** skips the roll: **guaranteed instant cross-breed** on sprout (the 25% sprout chance still applies *before* the guaranteed breed — the shell is the pollinator; C3 terraforming doubles as a genetics accelerator). |
| **Fusion** | Both parents consumed; the hybrid sprouts at the pair's midpoint as a **Stage-3-equivalent Strain** with its own HP/yield/aura table (§2.2). Full aura power after **12 s** of rooting. |
| **Caps** | Max **6 live strains per player**, max **3 per 16×16-tile region** (a fourth pair in a saturated region yields the dud). Strain auras never stack with themselves (single worst-conversion rule, R3). |
| **Fire clears flora** | All strains burn at **2×** rate; Charcoal Bonsai is the sole fire-immune strain (it *is* fire). |
| **Events** | `StrainCrossBred { pos, strain }` → client: soil-burst + strain-specific bloom animation + one-shot leitmotif (§6.6 `mutation_hiss` family). |

### 2.1.1 The Cross-Breeding Recipe Table

*(Climate conditions reference local micro-climate Fever — 16-tile-radius local reading, `02` §3.3 — not the lagging global meter.)*

| # | Parent A | Parent B | Climate / Position Condition | → Strain (ID) |
| :-- | :-- | :-- | :-- | :-- |
| 1 | Mature Grove Tree | Mature Grove Tree | `Fever ≥ 26.0°C` (deep World-Fever; spore-bloom or boss-burn territory) | **Ironbark Oak** (`strain_01`) |
| 2 | Mature Grove Tree | Mature Grove Tree | **Gaia Bloom** active locally (local Fever < 18.0°C during the event) | **Gaia Blossom Cherry** (`strain_02`) |
| 3 | Ancient World Tree | Golden Eco-Shrine tree | Any temp; both parents **blessed** (`LORE.md` §3.4) or pair inside a Shrine aura | **Golden Ginkgo** (`strain_03`) |
| 4 | Sapling (any line) | — (single parent) | Sapling within **3 tiles of a Poison Thorn Wall** (yours or an enemy's; mortar-sprouts roll instantly) | **Bramble-Thorn Sapling** (`strain_04`) |
| 5 | Mature Grove Tree | Mature Grove Tree | Pair midpoint within **2 tiles of a Solar Capacitor** or inside a live Ley-Line arc (C1) | **Volt-Birch** (`strain_05`) |
| 6 | Mature Grove Tree | Mature Grove Tree | `Fever ≥ 23.5°C` **and** ≥1 spore-pod within 4 tiles (C2 hop 1 zone) | **Spore-Cap Ash** (`strain_06`) |
| 7 | Mature Grove Tree | Mature Grove Tree | `Fever ≤ 15.0°C` local (post-Gaia-Surge flash-cool or TECH-2 cooling array overlap) | **Frost-Pine** (`strain_07`) |
| 8 | Mature Grove Tree | Young Grove Tree | A **Sprout died within 4 tiles in the last 10 s** (any cause — blood feeds the roots) | **Blood-Alder** (`strain_08`) |
| 9 | Mature Grove Tree | — (single parent, burned) | Parent reduced to ≤20% HP **by fire/CEO burn/Catastrophe**, then survives 10 s smoldering | **Koschei's Charcoal Bonsai** (`strain_09`) |
| 10 | Golden Eco-Shrine tree | Mature Grove Tree | **Acid Rain** active locally (local Fever ≥ 24.0°C during rain) **and** a **Rusalka cryptid** has passed within 8 tiles in the last 30 s (without the cryptid, recipe 10 cannot fire — the rarest) | **Weeping Willow of Rusalka** (`strain_10`) |

*Deliberate asymmetry: recipes 4, 9, 10 break the two-mature-parents pattern (wall-mutation, fire-scar, cryptid-crossing) so three playstyles (terraformer, pyro, cryptid-hunter) each own a private genetics door — discovery is per-style, not one shared grind.*

### 2.2 The Ten Strains

**Building-mutation rules (shared):** each strain's aura (radius per strain) applies its mutation to **friendly, enemy, and neutral buildings alike** — flora does not take sides (consistent with C3's symmetric wall-mutation). A mutated building shows a visible tint/overgrowth overlay. One building takes only its **single nearest** strain's mutation (no stacking). Aura outputs that hop into chains carry hop-class 0.6 decay (R3).

| # | Strain | HP / Yield / Sequester | Aura (tiles) | Building Mutation | Tell (render §6.3) | Counterplay |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| 1 | **Ironbark Oak** 🌳 | 600 · 24 🪵 · 2× | 4 | Structures in aura gain **+40% HP** (bark overgrowth); their build/place interval ×1.5 (the bark grows over your hands too) | slate-grey plated trunk, metallic creak | fire (2× flammable despite the name), mortar the pair pre-fusion; mature-harvest can roll the **Hearth-Debt** relic |
| 2 | **Gaia Blossom Cherry** 🌸 | 300 · 10 🪵 + 4 🌿 · 3× | 6 | **Heals all buildings 1 HP/s**; Eco-Turrets in aura fire healing-pollen bolts at allied Sprouts (5 HP/hit) on 40% of shots (DPS traded for sustain) | pink canopy, drifting petals, soft chime | chop it (300 HP is soft); fire clears the petals 8 s (heal off); mature-harvest can roll the **Midnight Fern** relic |
| 3 | **Golden Ginkgo** ✨ | 450 · 15 🪵 + **+2 ⚡/harvest** · 2× | 5 | Solar Capacitors in aura **+50% Energy/s** (golden photosynthesis); Shrines in aura lay Golden Eggs **25% faster** (45 s → 33.75 s — C8 accelerator) | gold fan-leaves, sparkle motes | the loudest money tree — bounty magnet; burn reverts the sparkle 60 s; mature-harvest can roll the **Upside-Down Acorn** relic |
| 4 | **Bramble-Thorn Sapling** 🌵 | 120 · 8 🌿 (biomass, not wood) · 0.5× | 1.5 | Adjacent Poison Thorn Walls gain **+50% HP and +1 root duration** (0.8 s → 1.2 s) — walls and brambles co-mutate | purple-black thorned canopy, crack-hiss | walk (never sprint); fire 2×; drone/turret snipe (low HP) |
| 5 | **Volt-Birch** ⚡ | 350 · 12 🪵 · 1× | 6 | Every building in aura becomes a **Ley-Line relay node** (C1 arcs can route through buildings — grid redundancy); Eco-Turrets in aura **+10% projectile speed** | white bark with cyan vein-flicker, ozone particles | fire **3×** (deliberately the most burn-vulnerable strain); or kill the tree — routed arcs die with it; mature-harvest can roll the **Lightning Jar** relic |
| 6 | **Spore-Cap Ash** 🍄 | 280 · 6 🪵 + 6 🌿 volatile *(counts as Volatile Biomass, C7)* · **−0.5× (emits +0.3 smoke/s)** | 5 | Walls in aura **grow spore-pods** (C2 hop 1): destroying the wall bursts 3 poison stacks in 2 tiles — demolition becomes a trap; Mortars in aura fire spore-laced shells (+1 poison on AoE hit) | grey canopy with chartreuse fungal caps, bioluminescent dots, pops | fire clears pods instantly; LAW drones sterilize at range; never chop its walls with melee |
| 7 | **Frost-Pine** ❄️ | 400 · 12 🪵 · 1.5× | 5 | Buildings in aura **drag local Fever −0.5°C/s each** (living air-conditioning, stacks with TECH-2 arrays — the Pyro counter, C2 counterplay ②); turrets in aura gain **Cryo-shots** (0.4×/1.0 s slow on hit — mini C6 primer, no freeze) | pale blue needles, frost mist, creaking cold | burn is *weakened* here (wet wood, 1× rate) — counter is the axe (400 HP) or pushing local Fever back over 16°C to stun the aura 10 s |
| 8 | **Blood-Alder** 🩸 | 380 · 12 🪵 + **+10 XP/harvest** · 1× | 4 | Police Stations/Outposts in aura: **drones gain lifesteal** (20% of drone damage heals the nearest allied Sprout); *enemy* buildings in aura get **−15% repair** | dark red bark, red sap drips, low heartbeat drum near enemies | it fed on a death to spawn — deny the recipe by not dying near enemy groves (positioning); fire 2× |
| 9 | **Koschei's Charcoal Bonsai** 🔥 | 500 · 20 🪵 · **−1.0× (emits +1.0 smoke/s — the anti-tree)** · **fire-immune** | 3 | Turrets in aura **+25% fire rate but overheat**: 15% of shots stagger them 0.5 s (C1 hop 2 stacks *once* — saturation rule); all other buildings in aura **lose 5% max HP** (char rot) | black skeletal twisted trunk, ember cracks, smoke column visible at 20 tiles — the most visible object in the game | not fire — melee (500 HP, resists bullets 25%); or exploit the tell (map-wide position mark) |
| 10 | **Weeping Willow of Rusalka** 💧 | 320 · 10 🪵 + 3 🌿 · 2× | **8** (largest aura — `SHRINE_AURA_TILES`) | All buildings in aura gain **water-film**: they count as **Wet** for C1 hop 3 (incoming arc-forks fork *off* them) and take 20% less fire damage; Shrines in aura charge **Gaia Surge 30% faster** (C2 hop 3); SWAT drones in aura fire **cryo-tinted bolts** (0.4× slow) | cascading pale-green fronds, dripping threads, faint lullaby | fire 1.5×; the wet-film also primes *your own* buildings for enemy C1 forks — a double-edged aura by design; mature-harvest can roll the **Ribbon** or **Mirror** relics |

### 2.3 Strain → Chain synergy map & ecology guardrails

| Strain | Feeds (Loop 2) | Countered by |
| :-- | :-- | :-- |
| Ironbark Oak | C1 (panel survivability = grid integrity), Hearth-Debt relic (repair + bark = fort turtle) | fire, pre-fusion mortar snipe |
| Gaia Blossom Cherry | C2 (heal + Surge), Midnight Fern (relic source) | chopping, petal-burn |
| Golden Ginkgo | C8 (egg cadence + income), Lightning Jar / Upside-Down Acorn relic sources, GROVE pip economy | bounty pressure (loud), burn |
| Bramble-Thorn | C3 (the core), C7 (Volatile Biomass source) | walking, fire, LAW sterilization |
| Volt-Birch | C1 (relay redundancy + turret speed), Lightning Jar charge-farming near arcs | fire 3× (deliberately softest) |
| Spore-Cap Ash | C2 (fever-spore loop), C7 (biomass), wall-demolition traps | fire, ranged |
| Frost-Pine | C2 counterplay (anti-Pyro), C6 primer (cryo-shots) | Fever-push stun, axe |
| Blood-Alder | C6 (drone lifesteal policing), XP economy (level-5 rush openers) | positioning discipline |
| Charcoal Bonsai | C2 (deliberate smoke spike — the Pyro's furnace), C5 (aggro bait) | melee, its own giant tell |
| Weeping Willow | C1 (wet-film forks), C2 (fast Surge), C6 (cryo bolts), Ribbon/Mirror relic sources | fire, fork-turnabout (its own primer used against it) |

**Guardrails:**
1. **Sequester ledger stays net-negative for the Guild:** worst case (6 strains × 3× Cherry) bounded by the per-player cap of 6; Charcoal Bonsai is the only net-emitter, capped 1 per player. No composition out-sequesters a single CEO Polluter's +20/s — climate warfare stays deliberate (C2), never passive-win.
2. **Yield ceiling:** best-case farm (Ginkgo ×6) ≈ 102 🪵+⚡ per cycle vs. 6 Ancients at 72 — a ≤1.4× economic edge that costs recipe-hunt time, the cap of 6, map-visible tells, and burn vulnerability. Strains buy *optionality*, not income snowball (Pillar 5).
3. **The dud rule** (strain × strain → base sapling at 0.5× growth) makes mutation stacking structurally impossible.
4. **Determinism:** `strain_crossbreed_determinism_test` — identical forests across two seeded worlds after 10,000 ticks.

---

## 3. Living World Cryptids — 12 Un-Campable Encounters

### 3.1 The Cryptid Director (shared invariants)

A single deterministic **Cryptid Director** in `crates/sim/src/cryptids.rs`, ticked from `step()` after climate and before bot decisions. It owns all cryptid spawn/despawn/routing state and is fully covered by `state_hash()`.

**The 7 anti-camp invariants (hard, testable):**
1. **Max 3 concurrent cryptids** map-wide (`CRYPTID_MAX_ACTIVE = 3`). The world feels alive, never crowded.
2. **Never spawns on players:** the spawn roll re-draws (up to 8 tries, then defers) if the tile is within **20 tiles** of any player.
3. **Spawn is condition-gated, not timer-farmed:** every cryptid has a *state predicate* (Fever band, biome, event, or player behavior). When false, no amount of waiting produces one. You *make* cryptids happen (Pillar 3), you can't queue them.
4. **Dwell leash:** 15–150 s lifetime per kind (`dwell_ticks`), rendered as a fade (alpha ramp + particle shed over the last 10 s). After despawn, a per-kind cooldown floor of **90 s** (`CRYPTID_KIND_COOLDOWN_TICKS = 2700`). Camping a known spawn point is mathematically dead.
5. **Once-per-player-per-match guaranteed reward:** each player gets a given kind's guaranteed reward at most once per match (`cryptid_rewards_claimed: SmallBitSet`, 12 bits, part of the hash). Secondary contacts yield only XP (`CRYPTID_REPXP = 40`) and Almanac/trophy *progress* — never the material reward again. (The anti-farm lock for the whole Charm economy.)
6. **Loud and law-bound:** cryptid-granted combat effects enter the chain ledger at `depth = 0` for the beneficiary only once; no cryptid effect procs another cryptid effect. Buffs stack with player systems under the single-worst-conversion rule (R3) and the `+50%` `SPEED_BONUS_CAP`. No cryptid effect alters Fever bands directly (the Firebird is drawn to heat, she does not make it).
7. **Zero new trust surfaces:** one new `EntityKind::Cryptid(CryptidKind)` variant (additive to the protocol — old clients ignore) + one new `StepEvents::CryptidEvent { kind, phase, pos }`. Captures resolved by server-side melee/interaction checks.

**Director no-op rule:** the director no-ops when zero humans are connected (keeps `headless_bot_arena_3000_ticks` timing stable — resolves the bot-lobby noise question).

**Biome gate (lightweight, deterministic):** `biome_at(x, y)` derived from the world seed (pure position function, no new terrain data). The minimap tints the four regions at ±4% saturation — discoverable by veterans, invisible to new players; this *is* Almanac combo #9's secret.

| Region | Area (200×200 grid) | Flavor |
| :--- | :-- | :-- |
| **Coastal Fringe** | outer 8-tile ring | the ocean of Lukomorye; mist, kelp, Rusalka's shallows |
| **Deep Grove** | center-north quadrant block | old growth, tallest wild trees, the Stag and Leshy's domain |
| **Marsh Hollows** | center-south/east block | soggy peat, Vodyanoy's pools, ferment-rich muck |
| **Ashen Clearings** | center-west block + recent boss-fire scars | burnt stumpland, meteor scars, the Guild's march-path |

### 3.2 The Twelve Cryptids

Each: **Spawn** (predicate) → **Reactive Behavior** (the outplay) → **Guaranteed Reward** (once per match) → **Chains Into**.

#### 1. 🔥 Zhar-Ptitsa (the Firebird) — `cryptid_01`
- **Spawn:** Smog Haze (20.5–23.5°C) or within 5 s of any local Fever ≥ 23.5 (C2's Pyro spike). Deep Grove or Ashen Clearings. Max 1.
- **Behavior:** roosts 20 s on the tallest tree within 16 tiles (telegraph: gold light-shaft + 3-note chime at 24 tiles). Approaches within 8 tiles → flees at **400 u/s** (uncatchable by sprint) — but stops **1.5 s** wherever a tree burned in the last 30 s. Pre-burn a trail (C2), knock-surf off a chasing ally, or herd her: she never flies over Vine/Poison wall lines (treats them as perches — a wall corridor becomes a hand-made aviary). Catch = melee `E` while perched/feeding (fleeing = immune).
- **Reward:** **Firebird's Nest** — full Firebird Frenzy (`LORE.md` §3.2: +35% speed, +50% dmg, 10 s) + **3 Golden Feathers** (ground drops, +10 ⚡ each, magnet radius, 60 s despawn) + **one Firebird Feather relic drops at the catch point** (the molt — the Feather's reliable source; picked up under normal 1-slot rules). Player kills within 10 s of her spawn roll the 10% feather-drop Frenzy for everyone in 16 tiles (she witnesses violence and molts).
- **Chains:** C2 (the arsonist's rebate) · C8 (feathers ≈ a third of an egg-heist for 20 s of prep) · speed soft-cap law applies (Frenzy never an escape button; two Frenzies never stack — refresh only).

#### 2. 🏠 Baba Yaga's Walking Hut — `cryptid_02`
- **Spawn:** during Cool (< 20.5°C — the world must be calm) or first Gaia Bloom. Coastal Fringe corner, **150 s circuit** toward map center at 60 u/s, ignoring players; ambient hut-stumps "wake" as she passes.
- **Behavior:** two verbs. **Knock:** stand within 2 tiles, press `E` — the door opens once per player per match, *only for a player with ≤ 1 active curse*. **Kick:** attacking the hut (leg is ∞ HP) triggers one counter-knockback `KNOCKBACK_DISTANCE × 4` (9.6 tiles) toward map center + a noise ping that summons the wave director. The outplay is restraint.
- **Reward:** **Yaga's Bargain** (modal-of-3, 15 s, movement-locked): pick one of **three Leshy's Curiosities** (drawn from the 16-relic pool, always exactly 1 cursed) — *or* decline for a guaranteed Lucky Stump jackpot roll (your choice of the 4 outcomes). Declining is sometimes correct.
- **Chains:** the only *conditioned* (not random) relic faucet — the rule-bender meta anchors to "keep the Fever cool enough for Baba Yaga to walk" · C2 thermostat payoff · C8 (encumbered egg-carriers can't knock — a cruel taunt mid-heist).

#### 3. 🌊 The Rusalka — `cryptid_03`
- **Spawn:** Acid Rain or Climate Catastrophe only, Coastal Fringe (up to 2 simultaneous). 2 s rising animation (telegraph, no damage).
- **Behavior:** **sings** — a 10-tile ring (water-ripple render, minor-key wail). Players inside are **dragged 30 u/s toward her** (a pull, additive with `v_move` — sprinting *toward* her escape-arc is how you leave; sprinting away is a treadmill). **Break line-of-sight** — any tree or wall between you and her cancels the pull. Solo challenge: stand 8 s inside her ring without touching her (tree-hopping cover dance) → she weeps and gifts.
- **Reward:** **Rusalka's Water-Silk** (Charm): **Wet-priming immunity 90 s** (you gain no Wet stacks in Acid Rain puddles — the C1/C6 primer threat is voided for you). Solo-dancers additionally get **Rusalka's Comb** (Charm): your structures' kill-effects render as water-silk (cosmetic prestige) + brambles gain `WALL_THORN_SLOW_SECS +0.5` (entry conversion, worst-conversion in any chain).
- **Chains:** C1/C6 counter (Wet-immunity is the counter-primer to both wet-chain engines — a meta-weapon in chain-saturated lobbies) · C2 (she exists only in the worst Fever bands — surviving Catastrophe's coast has a prize) · C5 (her wail is noise — bait her ring over a Lumberjack path for pull-aggro redirects).

#### 4. 🪿 Koschei's Duck — `cryptid_04`
- **Spawn:** whenever a **Golden Egg is loose** (C8 trigger) or on a random roll after 3 total Ley-Line grids form anywhere. Any biome.
- **Behavior:** waddles at 90 u/s, ignoring players, **pecking arc nodes**: any Solar Panel with an active ley-line arc it touches loses the *link* (node undamaged) and the duck speeds up +30% per arc eaten. **Greed is the outplay:** it cannot resist a Golden Egg or a 20+ wood ground-drop — drop either in its path and it stops to swallow (2 s, stunned, quack-gulp SFX). Grab = melee `E` during the swallow.
- **Reward:** **The Iron Needle** (Charm, 120 s): all boss-tier enemies (CEO, Mega) you damage take **+15%** (your hits only; depth-0 ledger entry). Plus **+1 Golden Acorn per arc eaten** — the ley-line owner is *compensed for the sabotage, not by it* (anti-grief: the victim profits if they catch the thief).
- **Chains:** C1 (the ley-line's living predator — grids must be defended or baited around) · C8 (egg-carriers can *sacrifice the egg to the duck* — deny-theft, a third resolution branch) · boss economy (the pacifist-turtle opener's answer to the CEO timer).

#### 5. 🧦 The Domovoi — `cryptid_05`
- **Spawn:** moves in unannounced to any player's structure cluster at **≥ 3 structures within 8 tiles** (Police Stations count double). Max 2 map-wide; one per base. Renders only as **a pair of glowing eyes in a structure's shadow**.
- **Behavior:** grades your housekeeping on a hidden contentment meter: **+1** per structure built/repaired, **+1** per offering (drop 5 Biomass in his cluster — a `?` bobbing glyph when hungry), **−2** per structure lost to enemy/boss fire, **−3** if a **cursed relic** is carried within his 8 tiles. Below 0: **mischievous** — 25% chance any structure you place in his cluster spawns 3 tiles off-target (annoying, never lethal).
- **Reward:** at **contentment ≥ 5** — **Domovoi's Hearth-Charm** (Charm): structures in his cluster regen `OUTPOST_REPAIR_PER_SEC / 4` (2 HP/s) for 90 s + **noise damping**: his cluster emits **−1 node** on the C5 piper/noise ledger (the cozy base is the quiet base).
- **Chains:** C5 (the turtle build's anti-noise tech) · C4/base defense (cluster regen materially cheapens holding Groves) · Pillar 4 tension (carrying cursed power *evicts your tenant* — cursed bargains have a visible domestic cost).

#### 6. 🦌 The Albino Stag of Lukomorye — `cryptid_06`
- **Spawn:** Gaia Bloom only (≤ 16.5°C), Deep Grove. 1 s shimmer between two old-growth trees; despawns if no player is within 24 tiles after 15 s (she does not perform for empty rooms).
- **Behavior:** flees **noise**, not proximity — wired directly into the C5 noise ledger: sprinting, chops, gunfire, builds, casts within her **12-tile hearing radius** each send her 6 tiles away at 360 u/s. **The outplay is silence:** walk, no chop, no build — *stalk* her. **Knock-surf impulses are silent** (the physics loophole is the master's route). Catch = `E` touch.
- **Reward:** **Stag's Grace** (Charm, 60 s): silent movement at **+20% walk speed** (216 u/s — still under sprint; worst-conversion with Frenzy, under the +50% cap) + **one perfect Gaia harvest**: your next tree-fell this event yields the `GAIA_HARVEST_BONUS = 0.5` **on top of** any Lucky Crit (multiplicative, flat — raw material, no chain).
- **Chains:** C5 inversion (noise-management mastery has a positive expression) · **combo #10 Silent Grove** (Stag's Grace active while a Ghost Sapling is planted) · Gaia windows become a stalking economy.

#### 7. 🪲 The Golden Beetle Swarm — `cryptid_07`
- **Spawn:** after **3 Lucky Crits by the same player within 30 s** (a hot hand — the forest notices) or during Gaia Bloom, anywhere. **12 beetles** spawn 30+ tiles away and graze wild trees in a loose cloud (~6 tiles spread, 120 u/s between trees).
- **Behavior:** contact = 2 Poison stacks (annoyance-grade). They **avoid felled timber** — the outplay is **herding by harvest**: fell the flank trees and the cloud compresses toward standing wood; trap it against rock/walls and sweep through (each beetle crushed by touch). Master route: a mortar barrage fells 3–4 flank trees at once (mortar *sprouts* are alive, they don't count as timber — mortars herd without herding).
- **Reward:** **each beetle = +1 Golden Acorn** on crush. **Full swarm (12/12)** within the dwell window = **Beetle Husk** (Charm, match-long): `BLESSED_SAPLING_CHANCE 0.08 → 0.16` (golden luck compounds; once per match).
- **Chains:** C3 (mortar-herding makes offensive terraforming a *hunting* tool — dual-use mastery) · blessed-sapling loop (husk-doubled chance + GROVE-1 durations = the golden-grove economy) · economy (12 ⚡ ≈ 80% of a pip, but contested — the herd is visible map-wide).

#### 8. ☄️ Meteorite Crater Seed — `cryptid_08`
- **Spawn:** on Catastrophe **escape** (the moment the `< 28.0°C` clause resolves — the sky answers the near-death of the world) or during Iron Giant Alert in an Ashen Clearing. Fireball streak (2 s, map-wide telegraph) → a **4-tile burning crater** (fire DPS = `CATASTROPHE_FIRESTORM_DPS / 2` = 20, radius decays as the crater cools over 60 s).
- **Behavior:** at the crater's center, a pulsing **Meteor Seed** — unreachable while the crater burns. Digging takes **5 melee chops**, each applying the residual fire DPS to you. Three knowledge routes: (a) wait out the 60 s cool (but the seed's 90 s despawn clock punishes lateness); (b) **flash-cool** — stand in Acid Rain (Wet) or a shrine-dense micro-climate to halve the burn; (c) **Rusalka's Water-Silk** (#3) — tank the dig.
- **Reward:** **the Meteorite Sprout** — a unique strain seed (Grove Genetics): plant once (slot 1 consumed) → grows through all stages in **5 s flat** (it fell from the sky already ancient), sequesters at `TreeStage::AncientWorldTree` rate (−4.0/s) with **half HP** (500). One per player per match.
- **Chains:** C2 finale exam (every pyro/cooling skill converges on a *timed* material test) · strains collectible (excavating a Meteorite Sprout is itself an Almanac-creditable strain discovery — credit binds to the strain category via the unique-seed discovery event) · boss bait (a burning crater is a noise/heat ping — dig under the giant's shadow; loud play, Pillar 5).

#### 9. 👻 The Ghost Sapling — `cryptid_09`
- **Spawn:** **20 s after any death** (player or bot — 24-player lobbies mean a constant supply), at the exact death tile, lifetime 15 s.
- **Behavior:** **visible only to a player standing still** (≥ 1.5 s without movement input): a translucent white sapling shimmer + a faint detuning hum (blind-accessibility audio tell). Move, and it blurs out (unrendered, un-interactable). The outplay is a **placement test under pressure**: standing still in a PvP zone (the death-site is *where the killer is*), plant slot 1 **exactly on the ghost's tile** (64-unit snap; the ghost tile glows faintly once visible).
- **Reward:** your planted sapling becomes a **Blessed Golden Sapling regardless of the 8% roll** (`LORE.md` §3.4 fully applies: ×2 yields, ×2 sequestration, ÷2 stages) + **Ghost Root** (Charm, 60 s): reveals all `OvergrowthPatch` nodes within 20 tiles as `?` glyphs (the jackpot hunt becomes a *guided* jackpot for one player).
- **Chains:** kill-site meta (every kill creates a contested second objective — loot the drop *or* the ghost; a third player can steal both) · Pillar 5 (the snowballer's trail of corpses feeds the comeback economy) · a guaranteed, skill-gated blessing route.

#### 10. 🌑 Leshy's Shadow — `cryptid_10`
- **Spawn:** when Fever first crosses into Gaia Bloom (the guardian stirs when the world is saved) *or* the moment any player achieves their first **A-rank chain** (mastery telemetry tripwire). Spawns 8 tiles behind that player, in their silhouette, at their last evolution stage's shape.
- **Behavior:** **mirrors you at a 2 s delay** — every input you made 2 s ago it makes now: movement, chops, dashes (costing it no Energy; it cannot build or fire projectiles; 200 HP equivalent). Contact damage = `LUCKY_CRIT_MULT × your melee × 0.5`. **The outplay is self-deception:** feed it a mistake — dash toward a wall so it dashes (2 s later) into the same wall-slam; chop a tree so it chops the same tree and eats the Domino fall; sprint through poison corridors you can pre-cure. Its HP is 0 to direct player attacks — only *reflected/momentum* damage lands.
- **Reward:** **Leshy's Whistle** (Charm, one use): **redirect any boss or cryptid** — the target re-aggros to a point of your choosing for 6 s (leash theft, the C5 piper verb as a pocket item). + Leshy speaks (event-feed one-liner — his only direct line: *"Now you have seen yourself. Go gently."*).
- **Chains:** C5 (boss-redirect as an inventory verb) · C4/movement mastery (the final exam of the Physics-Lawyer pillar) · Almanac prestige (shadow-kill is the "Bearded by Leshy" trophy feat, §5.5 #2).

#### 11. 🎵 Sirin, Songbird of Sorrow — `cryptid_11`
- **Spawn:** Smog Haze (the gloaming band), any biome, max 1. Perches 30 s, then relocates 20+ tiles (un-campable — she moves when observed too long).
- **Behavior:** her **song** covers 10 tiles: players inside gain **Sorrow** — Energy regen halved (3.0 → 1.5/s), screen desaturated 60%, minimap dimmed; Sorrow lingers 20 s after leaving. Two counters: (a) **Harmony** — two players on opposite sides of her tree **emote simultaneously** (any emote, 1.5 s overlap) — the interference breaks the song and she flees *gratefully*, dropping two feathers; (b) **solo griefing of grief** — hit her with any **projectile** (she is airborne; melee can't reach): she drops one feather but your Sorrow doubles first (spite).
- **Reward:** **Sirin's Dark Feather** (Charm, harmony route only): **auras cleanse** — Wet and Poison stacks on *allies* within 4 tiles of you tick down at 2× (the support/counter-debuff tool). Solo route: no feather, but the Sorrow-doubling counts as a "dark discovery" (Almanac `cryptid_11` has a **black-ink variant** — the book remembers how you treated her).
- **Chains:** C6/C1 counter-primer economy (Wet-removal is the defensive half of the wet-chain meta — the support build's Charm) · Acid Rain survivability (a defending team can *deny* the Acid-primer fork) · duo mastery (harmony is the game's only *required* two-player interaction — social-secret of the combo list).

#### 12. 🌀 Vodyanoy's Whirlpool — `cryptid_12`
- **Spawn:** Acid Rain (deep-rain local Fever ≥ 24.0°C), Marsh Hollows, max 1. 3 s water-spiral telegraph in the peat (10-tile diameter), lifetime 90 s, collapses with a belch (noise ping).
- **Behavior:** the vortex **pulls everything** — players (40 u/s drag, additive), **projectiles** (curved trajectories within 8 tiles — physics-visible), and structures placed within it **sink** (instant loss — do not build in the marsh during rain). Outplays: (a) **feed it the enemy** — lure Brutes, Dozers, or a Golden-Egg carrier into the spiral (non-boss Lumberjacks drown outright in 3 s; bosses crawl out at half speed); (b) **feed it the slurry** — a thrown Fermented Spore-Slurry (C7) satisfies it instantly; the vortex collapses peacefully and yields the reward at its collapse point.
- **Reward:** **Vodyanoy's Scale** (Charm, 90 s): **Wet-immunity + marsh-walk** (Marsh Hollows tiles cost no slow). Each enemy drowned by your lure = **+2 credits**; boss-drag ×5.
- **Chains:** C7 (a *fourth consumer* of the slurry — the hub chain gains a defensive exit) · C8 (the thief's trap and the owner's counter-theft tool) · C5 (a dragged Brute wave is a *silenced* wave — marsh-luring is the noiseless counter to the Iron-Tooth push).

### 3.3 Cryptid spawn matrix (director tuning table)

| # | Cryptid | Gate predicate | Region | Dwell | Player cap | Material reward (1×/match) |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| 1 | Firebird | SmogHaze OR local ≥ 23.5°C | Grove/Ash | 60 s | 1 | Frenzy + 3 feathers (+30 ⚡) + Feather relic |
| 2 | Baba Yaga's Hut | Cool OR GaiaBloom | Coastal | 150 s | 1 | Relic triad or jackpot |
| 3 | Rusalka | AcidRain/Catastrophe | Coastal | 90 s | 2 | Water-Silk (+ Comb solo) |
| 4 | Koschei's Duck | Egg loose OR 3 grids | Any | 90 s | 1 | Iron Needle + eaten-arc ⚡ |
| 5 | Domovoi | Base ≥ 3 structures | Base-local | ∞ (tenant) | 2 bases | Hearth-Charm |
| 6 | Albino Stag | GaiaBloom | Deep Grove | 45 s | 1 | Stag's Grace |
| 7 | Beetle Swarm | 3 crits/30 s OR Bloom | Any | 75 s | 1 | 12 ⚡ + Husk |
| 8 | Meteor Crater | Catastrophe escape / Iron Giant | Ashen | 90 s | 1 | Meteorite Sprout seed |
| 9 | Ghost Sapling | Any death + 20 s | Death tile | 15 s | ∞ (supply) | Blessed sapling + Ghost Root |
| 10 | Leshy's Shadow | Bloom cross OR first A-chain | Any | 60 s | 1 | Leshy's Whistle |
| 11 | Sirin | SmogHaze | Any | 90 s | 1 | Dark Feather (harmony) |
| 12 | Vodyanoy | AcidRain (deep) | Marsh | 90 s | 1 | Scale + drown ⚡ |

**Director budget check (anti-snowball):** worst-case per-player material take ≈ 30 ⚡ (feathers) + relic value (~20) + 12 ⚡ (beetles) + 5 ⚡ (needle arcs) + 12 ⚡ (drowns) + stray items ≈ **~80 ⚡-equivalent** — under one-and-a-half side-box pips (a single full Goose heist is 30–45). Cryptids are *tempo and knowledge* prizes, not a second tech tree.

### 3.4 Charms (the cryptid reward item class)

Cryptids never mint Curiosities (§0 R1 closed roster) except the Firebird molt and the Yaga triad. All other cryptid rewards are **Charms**: inventory items, no relic slot, non-transferable, never death-dropped, all match-scoped (duration listed). Combat-relevant Charm effects enter the chain ledger at depth 0.

| ID | Charm | Source | Duration | Effect |
| :-- | :-- | :-- | :-- | :-- |
| `charm_01` | Rusalka's Water-Silk | Rusalka | 90 s | Wet-priming immunity |
| `charm_02` | Rusalka's Comb | Rusalka (solo dance) | 60 s | water-silk kill FX + bramble slow +0.5 s (conversion) |
| `charm_03` | The Iron Needle | Koschei's Duck | 120 s | your hits on boss-tiers +15% (depth 0) |
| `charm_04` | Domovoi's Hearth-Charm | Domovoi | 90 s | cluster regen 2 HP/s + −1 noise node |
| `charm_05` | Stag's Grace | Albino Stag | 60 s | silent movement, walk +20%, one perfect Gaia harvest |
| `charm_06` | Beetle Husk | Golden Beetle Swarm | match | Blessed-sapling chance 0.08 → 0.16 |
| `charm_07` | Leshy's Whistle | Leshy's Shadow | one use | redirect any boss/cryptid 6 s |
| `charm_08` | Sirin's Dark Feather | Sirin (harmony) | match | ally Wet/Poison tick-down ×2 in 4 tiles |
| `charm_09` | Vodyanoy's Scale | Vodyanoy | 90 s | Wet-immunity + marsh-walk |
| `charm_10` | Ghost Root | Ghost Sapling | 60 s | reveals OvergrowthPatches within 20 tiles |
| `charm_11` | Meteorite Sprout | Meteor Crater | one use | instant-growth strain seed (slot 1) |
| — | Golden Feather | Firebird | 60 s (ground) | +10 ⚡ on pickup |

---

## 4. Class Hooks & the 6 Secret Hybrid Evolutions ("Chern's Crossbreeds")

Two layers, per the hybrid scratch: (1) **one kinetic/chain hook per existing class** — each of the 9 classes gets exactly one signature interaction with the four circulatory systems (Knock-Surfing, Perfect Bloom, Ley-Lines, Climate Fever); (2) **six secret mid-match hybrid evolutions** — the discovery payoff, each a trade, never an upgrade.

### 4.1 The kinetic/chain hooks (free with the class, H1)

**Line identities:** Guardian = the **Anchor** (momentum enters, it does not leave unchanged). Bio-Engineer = the **Grid** (walking hub of Chains 1/3/7). Stalker = the **Thief** (steals momentum, rhythm, and visibility).

| Tier | Class | Hook (exact rule) | Tell / Counter |
| :-- | :-- | :-- | :-- |
| Lv 5 | 🛡️ Warden | **Rooting Parry:** a hostile impulse landing while input is neutral/opposing ("brace") is *not applied* to momentum; `0.55 × impulse` radiates as a 2-tile shockwave (12 pushes + 10 dmg; entry conversion 0.55). A braced Warden in a brawl is a spiked anvil. | moss-green bark flash / shoot her (projectiles unaffected) |
| Lv 10 | 🌲 Grove Warden | **Anchor Field:** the existing 8-tile +25% armor aura also doubles enemy momentum friction (`0.78 → 0.61`) and lowers the enemy Wall-Slam threshold `240 → 200 u/s`. The grove is a Flow graveyard. | falling-leaf ring / mortar from 16 tiles, bait him out |
| Lv 15 | 👑 Gaia Titan | **Immutable Radiance:** knockback immunity upgraded — incoming hostile impulses convert to a `0.5 ×` *radial* push on enemies within 2.5 tiles (the hit passes through her and shoves everyone). With Anchor Field: bosses slamming her scatter their own escort. | stone-skin shimmer / kite her, kill her grid |
| Lv 5 | ⚙️ Bio-Engineer | **EMP Harvest:** EMP Vine-Net targets bank their pre-stun momentum into the nearest friendly Ley-Line node within 6 tiles as `Energy = 0.55 × (speed/32)` (a 480 u/s demon nets ~8 Energy; entry conversion matching C6 debt math). | copper-green thread snap / break LOS to the grid, kill the node |
| Lv 10 | 🔋 Bio-Architect | **Walking Node:** the Architect *is* a valid ley-line terminal. Overcharge (C1 hop 2) can terminate on her: turrets within 6 tiles fire at overcharge cadence while ≥ 2 Solar nodes live. The base becomes a formation that follows its general. | golden arc terminating at a sprite / she is a 200-HP fuse — snipe her, the chain drops to hop 1 |
| Lv 15 | 💎 Eco-Mogul | **Fever Forking:** during local Fever ≥ 23.5°C, her overcharged turret bullets fork Chain Lightning to 3 targets **without Wet** (Fever substitutes the primer at conversion `0.5`, below hop 3's 0.6). Acid Rain over her grid = area-denial storm. | blue-white map-visible forks / cool the zone or fight dry outside 16 tiles |
| Lv 5 | 🗡️ Raider | **Momentum Pickpocket:** Razor Dash through a target **steals** its momentum: `vel_attacker += 0.6 × vel_victim` (only the stolen component zeroed on the victim). Dashing into a surfer, a recoil-glider, or a fleeing egg-carrier is a theft. | visible speed-streak transfer / bait the dash (8 s CD is the window) |
| Lv 10 | 🏹 Woodland Stalker | **Dart Rhythm:** alternating Seed Darts landed within ±3 ticks of the 12-tick cooldown boundary refresh the Flow 90-tick window (extends Flow's *duration* at range; the 260 u/s floor still applies to movement). | dart streaks sync to the emerald pulse / Cryo-Net's doubled friction breaks the floor regardless |
| Lv 15 | ⚡ Apex Stalker | **Predator's Extension:** sprint-camouflage extends to any tile within 2 tiles of Bramble/mutant flora (C3 corridors = stealth corridors); each **kill verb refreshes Flow to a fresh 90 ticks**. Invisible, fast, self-sustaining. | shimmer against purple Bramble / fire clears Brambles 2× — burn the corridor, the camo dies with it |

**Line-level riders:** Warden's Overgrowth perfect release heals allies (21) and matures saplings at 6 tiles; Titan Stomp's perfect release roots 3.5 s and spawns Bramble-tier saplings; Guardian abilities charge 25% faster inside friendly Resonance Fields; Guardians heal ×1.2 during Gaia Bloom and deal +30% to boss-faction during Iron Giant Alert. Bio structures absorb smog +15% during Smog Haze and photosynthesize +2 Energy/s during Bloom. Stalkers' Seed Darts apply a 0.3 s slow-flicker to enemy ley-lines (overcharge suspends — weak, cheap, spammable disruption); during any climate event the Apex's camo extends to any forest tile. Stalker perfect-releases refund 10 Energy per dash; EMP perfect release widens stun 3.5 s and doubles the first victim's siphon.

**Line identity check (anti-homogenization):** vs Knock-Surfing — Guardian is the anvil, Bio the siphon, Stalker the thief. vs Perfect Bloom — team-rhythm / grid-rhythm / self-rhythm. vs Ley-Lines — beneficiary / the node itself / saboteur. vs Climate Fever — the champion / the thermostat general / the weather ghost. Hard counters: projectiles-and-kiting / snipe-the-node-or-cool-the-zone / fire-the-corridors-and-net-the-rhythm. **No hook changes `WALK_SPEED`/`SPRINT_SPEED` or any `02` constant** — hooks are rules on existing layers; the netcode and determinism gates are untouched by construction.

### 4.2 The secret evolution system (rules for all 6)

The fiction: Leshy keeps six seeds that were never meant to sprout — crossbreeds of the Grove and the things at its edges. They germinate only when a Sprout's *actions* prove they can hold the shape.

1. **Trigger evaluation is server-side** in `step.rs`, after verb/kill resolution and before ability resolution (fixed tick order, `02` §6), reusing the Style-verb event stream. When a trigger completes, the player sees a *whisper* banner only: dark vignette, one line (*"The forest kept a seed for you."*), `Space` to accept, `E` to decline (declining is final for the match).
2. **Transformation consumes the trigger relic** (where required) and **locks the evolution slot**: the hybrid *replaces* the current class tier (Lv 10 trigger → Lv 10-tier stats; Lv 15 → Lv 15-tier). Pips, level, XP, structures unchanged. Mid-match pivot — the cure for Diagnosis §1.8. One transformation per player per match (H5).
3. **The silhouette is the tell:** every hybrid has a distinct sprite silhouette shift (§4.3) visible at any zoom — never mistakable for a base class.
4. **Broadcast rule:** transformation emits an event-feed line *only if* the player is already bounty-visible (`Hunted`+ heat) or SSS-active — otherwise private until witnessed.
5. **Almanac feat on first discovery** (per account, persistent, cosmetic-only: gilded Almanac page + profile sigil — the `hybrid_01…06` entries). Never stat, never shop (H2).
6. **Death rules unchanged** (`02` §4.3): hybrids drop their active relic if any, lose 30% credits, keep pips/level/hybrid. Hybrid persists for the match.
7. **Bot behavior:** bots never *seek* hybrid triggers, but react to hybrid silhouettes — Raider bots gain `+0.3` utility weight to hunt any hybrid (the ecosystem learns to fear the crossbreeds).

### 4.3 The six hybrids

Each: **Trigger → Silhouette → Passive rule-bender → `Space` overhaul → Built-in vulnerability.** All transfers carry conversion/hop decay (R3); all vulnerabilities are knowledge-only counters (H4).

#### 4.3.1 ⚡ Vodyanoy Conductor (Bio-Engineer + Perun's Lightning Jar + Ley-Line Overcharge) — `hybrid_01`
*The water-sprite that got hold of the power line. The river learned to conduct.*
- **Trigger:** Bio-line (Lv 10 Bio-Architect or Lv 15 Eco-Mogul) **holding Perun's Lightning Jar** (`relic_11`, with ≥ 1 stored charge — the jar drinks arcs) **personally terminating a 3-fork Chain Lightning cascade** as Walking Node (§4.1). The moment the third fork lands, the charge sprouts.
- **Silhouette:** leaf-canopy becomes a dripping reed-crown; body water-blue (`#4fa3d1`) with a ripple decal underfoot; momentum trails render as streamlines; stored charge orbits as an orb of lake-light.
- **Passive — The Riverbed Rule:** she *is* a ley-line node (inherits Walking Node) **and** arcs route through her as a series node: any Overcharge within 6 tiles may use her as terminal *or* relay, extending reach 6 tiles per relay. Wet is *her* primer — her arcs apply 1 Wet stack to enemies they pass through. She is Wet-immune.
- **`Space` — Riverbed Recital** (replaces EMP Vine-Net, 15 s CD): release the stored charge as a directed current along an 8-tile line — 45 dmg + Wet 2 to every enemy on the line, chaining fork-to-fork at hop-class **0.6** to enemies within 3 tiles of each other (max 6 targets). Perfect Bloom: the current also heals allies on the line for 27.
- **Vulnerability — Freeze the River:** Cryo effects on her last **2× duration**, and a frozen Conductor **shatters the whole relay chain she carries** — every Overcharge using her drops to hop 1 simultaneously (the fuse is a person). Standing > 8 tiles from any friendly Solar for > 3 s drains her stored charge to zero. Net her mid-Recital; the water-sprite pops and takes her grid with her.

#### 4.3.2 ⛓️ Koschei's Turncoat / Iron-Sapling (Guardian + Hollow Needle + 3 Boss Kills) — `hybrid_02`
*The Warden who hid his death where the Guild keeps its gold — and came back iron-toothed.*
- **Trigger:** Guardian-line (Lv 10 or 15) **holding Koschei's Hollow Needle** (`relic_01`) landing the **killing blow on 3 boss-faction entities** (Bulldozer Mech, CEO Polluter, or Mega-Lumberjack — Brutes don't count) while carrying it; the killing blow must be his own (redirected-boss kills don't feed the trigger — resolves scratch Q2). On the third death-rattle, the needle sinks in and the bark turns to iron (the needle's Death-Refusal passive is consumed and superseded).
- **Silhouette:** riveted rust-iron bark (`#6e3b1f` + `#808080`); canopy reshapes into a blunt iron-mace; a bone-white needle pins the chest, quivering off-cooldown; metallic clang footsteps.
- **Passive — The Deathless Bargain:** the first death each 90 s is *postponed*: the Iron-Sapling uproots into a **Hollow Egg** (immobile, invulnerable, helpless, 2.5 s) and re-sprouts at 50% HP + Energy. Each postponed death pays the toll: `+25` heat and the next egg window lengthens 1 s (geometric escalation 1.0 → 1.2 → 1.44 s — C1-style).
- **`Space` — Turncoat's Truce** (replaces Overgrowth / Titan Stomp, 20 s CD): for 8 s the Iron-Tooth Guild treats him as their own — Lumberjack pathing ignores him, boss aggro forcibly retargets to the nearest *non-Guild* entity (the Pied-Piper verb as a class ability). Meanwhile his grove *rejects* him: his own trees' sequestration inverts (−4/s → +2/s emissions) for the duration.
- **Vulnerability — The Golden Light:** within 8 tiles of an enemy Golden Eco-Shrine aura (or during its Gaia Surge), the Deathless Bargain is **suppressed** and his silhouette is *spotlit* to all players (minimap pulse). The counter is a structure every GROVE-3 player already owns. Secondary: his heat never decays below `Hunted` while transformed — permanently bounty-visible.

#### 4.3.3 🔥 Zhar-Ptitsa Herald (Stalker + Firebird Feather + Flow-State SSS) — `hybrid_03`
*The thief who stole rhythm from the firebird itself. Speed made permanent is speed made public.*
- **Trigger:** Stalker-line (Lv 10 or 15) **holding the Firebird Feather** (`relic_02`) reaching **SSS** (6 distinct style verbs, live chain) — the Feather's ember trail and doubled Frenzy are the intended road. The feather ignites and is consumed; the SSS broadcast becomes the transformation broadcast (the one case where discovery is public, because SSS already is).
- **Silhouette:** swept-back ember-gold crest (`#ff7b25` + `#ffd700`); two ember wing-streaks trail whenever momentum > 200 u/s; the cast shadow gains a faint wing shape at rest.
- **Passive — Emberblood:** while Flow is active, Frenzy's +35% speed applies *permanently* (Flow is the timer; all caps unchanged). Her emerald Flow trail becomes an **ember trail** that ignites Brambles it crosses (C3 counter-language). Kill verbs refresh Flow (inherits Predator's Extension).
- **`Space` — Dawn Crescendo** (replaces Razor Dash / Seed Burst, 10 s CD): a 5-tile arcing leap (clears walls ≤ 2 tiles) landing in a 60-dmg ember burst + local Fever **+1.0°C**. Perfect Bloom: the burst also flash-burns all Bramble/mutant flora in 3 tiles (denying her own cover-tech — pure offense) and refunds 10 Energy.
- **Vulnerability — Rain on the Fire:** during Acid Rain (or any local Wet zone) the ember trail fizzles, Emberblood's speed bonus halves, and **any Cryo hit instantly breaks Flow** (no Thorn-Skip conversion — water kills the fire's rhythm). The most climate-locked class: a thermostat-literate opponent counters her with the weather itself. Her bounty value stays at the SSS 2× while transformed — loud forever.

#### 4.3.4 🧙 Baba Yaga's Apprentice (Bio-Engineer + Witch's Toll + 3 Strains) — `hybrid_04`
*The grid-general who went to the hut at the map's corner and came back with chicken legs and a debt.*
- **Trigger:** Bio-line (Lv 10 or 15) **holding the Witch's Toll** (`relic_05`) while **3 distinct Mutated Strains they caused are alive simultaneously** (e.g. Bramble via C3, fever-bloom via C2, spore-patch via C7 — three *different* strains, forcing genuine cross-chain play). The third strain's first breath ratifies the apprenticeship (the relic is consumed; its rent becomes the compounding debt below).
- **Silhouette:** peaked hut-roof hat (dark shingle-blue `#3b4a5a`); root-feet become chicken-claw stilts (2-part leg overlay, strutting at walk speed — the most recognizable silhouette in the game); a mortar-and-pestle floats at her hip.
- **Passive — The Hedge-Witch Rule:** (a) *mutant flora within 6 tiles obeys her*: enemy-owned Brambles and spore-pods in her aura flip ownership to her (they rooted in her hex — the counter-weapon to C3 spam); she may **hex a tree** (target + pay 10 Biomass): hexed trees drop Volatile Biomass at 1.5× rate; (b) *planting becomes ranged*: slot 1–5 placement may be **thrown** on a 6-tile gravity arc (the slurry-toss geometry) — she landscapes from the tree line, never entering the killbox.
- **`Space` — Hut Stride** (replaces EMP Vine-Net, 12 s CD): 3 s of striding — chicken legs at sprint × 1.25, **root- and snare-immune**, trampling for 25 dmg and destroying any Vine Snare or spore-pod she steps on. Perfect Bloom: hut-stomp (45 AoE + 6-tick stagger, ×1.5 → 67). Cackle = 3-note detuned arpeggio audible at 16 tiles.
- **Vulnerability — The Toll Compounds:** every 30 s she auto-pays Baba Yaga 10 Biomass — or, at zero biomass, **10% max HP** (the debt collected in flesh). Dying *in debt* adds +3 s respawn delay and **drops the debt as a Witch's Toll relic on the ground for anyone** (the creditor repossesses). Secondary: Chainsaw Brutes carry +0.5 utility weight against her (the Guild remembers whose iron bit whom).

#### 4.3.5 ⛈️ Perun's Storm-Warden (Guardian + Acid Rain Parry Streak — no relic) — `hybrid_05`
*The anvil who caught seven of the sky's own arrows and was handed the axe.*
- **Trigger:** Guardian-line (Lv 10 or 15, **no relic — the only pure-skill hybrid**) parrying **7 projectiles during a single Acid Rain event** (7 successful Axe-Parries, `02` §2.2, with no more than 2 consecutive whiffs in the streak; drops to 5-with-zero-whiffs if events prove rare in testing). The eighth bolt he'd have parried *stops mid-air* and becomes the axe.
- **Silhouette:** storm-slate bark (`#5a6570`); flattened oak-crest canopy; a **lightning axe** (blue-white `#cfe8ff`/`#ffffff`) replaces the wood-axe, crackling per swing; static motes orbit him during rain.
- **Passive — The Sky Answers:** during any rain-adjacent state (Acid Rain, Wet on self, or local Fever ≥ 23.5°C), his parries fork `0.6×` lightning to the 2 nearest enemies within 5 tiles (parry *is* offense), and the parry window widens `5 → 7 ticks`. Wet-immune. Outside wet states: dormant (window 5, no forks).
- **`Space` — Perun's Judgment** (replaces Overgrowth / Titan Stomp, 16 s CD): hurl the axe on a 10-tile parabola; on impact a **thunderstrike** — 70 AoE dmg, every **Wet** enemy within 8 tiles takes 0.6× chain lightning, and the strike **flash-cools local Fever −1.5°C** (the first *defensive* thermostat weapon — strictly weaker than Gaia Surge's −6°C; it can end a C2 pyro's engine or deny a Catastrophe's edge). Perfect Bloom: cooldown refunds to 8 s.
- **Vulnerability — Grounded:** standing on/within 2 tiles of any **enemy ley-line node or Resonance Field interior**, his forks arc into the grid instead (harmless discharge) and Judgment's chain radius halves — a Bio-Engineer's Solar placement is a literal grounding rod. The counter is the most common building in the game. Secondary: permanent +25% boss aggro pull (thunder draws the big things).

#### 4.3.6 🌑 Chernobog's Blight-Root (any Lv 15 + Catastrophe + Poison Thorn Chain) — `hybrid_06`
*The black god's seed under the blackest sky. Whatever the class was, the blight remembers only the poison.*
- **Trigger:** **any Lv 15 class** (Gaia Titan, Eco-Mogul, or Apex Stalker — the only cross-line hybrid) who, while the **World Fever Catastrophe** is live, completes a **5-hop Poison Thorn Chain**: 5 *distinct* entities poisoned by his poison sources (thorn walls, Domino shrapnel, spore-pods, Bramble roots) within one 6 s Style-chain window. A private black-bud icon marks each hop. The fifth victim's exhale is the invocation.
- **Silhouette:** void-umber bark (`#1a1424`) with nightshade-purple canopy veins (`#5d2a6b`); a local **dimming vignette** (2-tile light-bleed — a hole in the world's light); root-feet trail black motes.
- **Passive — The Blight Ledger:** poison stacks he applies **stop decaying** (cap 6 stacks/victim as always) and **propagate on death**: a victim dying with ≥ 3 stacks spreads stacks at hop-class **0.6** to enemies within 3 tiles (a second propagation hop at 0.36, floor ends it at depth 4 — epidemic, never pandemic). Poison-immune; heals 0.5× each poison tick dealt to enemies within 6 tiles. Outside climate events the Ledger is dormant.
- **`Space` — Black Blossom** (replaces the class `Space`, 14 s CD): detonate the Ledger — every poisoned victim takes `12 × stacks` (max 72) immediately, and **Blight-Root tendril fields** sprout at 3 chosen victims' positions (2-tile zones, 6 s: 0.4-slow + 1 poison/s). Zero live stacks = no effect — the Blossom is only as strong as the epidemic already running. Perfect Bloom: tendrils root instead of slow.
- **Vulnerability — Gaia's Verdict:** any **Gaia Bloom event** or Golden Shrine **Gaia Surge** instantly cleanses every stack he owns, *stuns him 1.0 s*, and burns him 15% max HP (the light scourges the dark — the most common positive event in a healthy match is his kryptonite; keeping the world cold *protects* him, the exact opposite thermostat interest of everyone else, which is the point). Secondary: his presence adds **+0.1°C/s local Fever** — the blight worsens the sky that birthed it (self-endangering by existence, Pillar 5).

### 4.4 Hybrid interaction & counter matrix

| ↓ hard-counter → | Conductor | Turncoat | Herald | Apprentice | Storm-Warden | Blight-Root |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| **Conductor** | — | arcs ignore the faction flip | wet-forks the fast | flips her spore-pods | **grounds his forks (lethal)** | dries the tendril fields |
| **Turncoat** | her grids *shoot* him | — | boss-retarget crushes her trail | Truce steals her Brute escorts | Truce retargets the boss off him | boss-retarget into the plague |
| **Herald** | **Crescendo melts — she burns wet nodes** | melt his iron (Fever +1/burst) | — | ignite her hexed groves | his rain kills her Flow | **burn the blight** (Bramble-clear language) |
| **Apprentice** | hex his nodes → Volatile on his grid | iron wards hexes (immune) | **snare-immune stride through her corridors** | — | rain powers him | aura-flips his propagation pods |
| **Storm-Warden** | **freeze + shatter her whole chain** | Judgment breaks his Truce | **rain ends her Flow (hard)** | trample her snares, cool her Fever | — | **flash-cool ends Catastrophe = his dormancy** |
| **Blight-Root** | poison his grid nodes | plague persists through the egg | poison halts her speed (cap pressure) | distinct stacks coexist | stacks tick during his rain (he wants the storm) | — |

No hybrid is uncounterable; every hard counter is a *different* knowledge axis (temperature, structure placement, faction timing, flora ownership). Intended rock-paper-scissors: **Storm-Warden > Herald > Apprentice/Terraform > Conductor > Storm-Warden** (grounding), with Turncoat and Blight-Root as the wildcard/attrition pair that punish *ecosystem* play rather than dueling.

---

## 5. Leshy's Living Almanac — the Persistent Discovery Book

> **Implementation status: shipped.** `crates/server/migrations/002_almanac.sql` seeds the 60 entries verbatim per §5.3 (trophies, `mastery_matches`, `grove_rank` — schema matches the spec); `GET /api/almanac` serves `AlmanacEntryDto`/`TrophyDto`; `client/js/almanac.js` implements `AlmanacStore` + the modal tab + `#discovery-toast`. The planned Open-World Secret Quests extension (5 shrine quests, 5 secret trophies in a separate `SECRET_TROPHY_IDS` list, Talisman Echo) lives in `06-LESHY-QUESTS-AND-EXPANSION.md` and deliberately does **not** extend the 60-entry book or the 16-trophy count. The planned Almanac reward surface — the 60-bit `almanac_mask: u64` (join-time DB load + mid-match unlock on `AlmanacDiscovery`), one bounded permanent mini-buff per entry under the Blessing Band caps, and the Blessings pill/rollup UI — is specified in `08-ALMANAC-BLESSINGS-AND-MECHANICS.md` (supplemental to this §5; the "no entry grants stats" law is amended there to *bounded, feat-only, non-purchasable* stats).

### 5.1 Concept, tone & non-negotiables

A **per-account, SQLite-backed discovery book** — Leshy's own journal, **60 entries**. Every secret in the game (relic names, strain behaviors, cryptid natures, fever deep-mechanics, hybrid forms, the 10 secret combos) lives here as a *discovery*, never a tooltip. It is the answer to Diagnosis §1.8: the game finally *remembers what you've found*. Expected completion for a dedicated player: **60–120 matches** (one new discovery per ~1.5 matches average; boom periods during Fever swings).

**Non-negotiables (law):**
- **No purchasable entry. No entry grants stats. No entry affects MMR.** Orthogonal to the shop schema and `profiles` power columns — separate tables, separate code path, cosmetic return only.
- **Server-authoritative discovery only.** Discoveries are detected in the deterministic sim (`StepEvents::AlmanacDiscovery { player_id, entry_id }` at the exact tick a condition resolves) and flushed post-match. A client can never claim a discovery. Disconnect forfeiture: combos & cryptid discoveries forfeit; **fever-event discoveries persist** (adopted reconciliation).
- **Bots don't discover.** Bots *can* trigger spawn conditions (the living world doesn't care who warmed it up), but credit binds to the human whose telemetry satisfied the condition. No feat is achievable in a private/solo lobby (`match_key` must reference a standard 24-slot instance).

### 5.2 The 60 entries

| Category | Count | IDs | Notes |
| :-- | :-- | :-- | :-- |
| **Relics** | 16 | `relic_01…relic_16` | the 16 Curiosities (§1.3) — discovered by first pickup *and first witnessing* (being killed by one counts) |
| **Strains** | 10 | `strain_01…strain_10` | the 10 strains (§2.2) — discovered by causing the cross-breed or harvesting a strain you didn't cause |
| **Cryptids** | 12 | `cryptid_01…cryptid_12` | the twelve (§3.2); `cryptid_11` (Sirin) carries the black-ink dark variant for the spite route |
| **Fever Events** | 6 | `fever_01…fever_06` | Gaia Bloom, Temperate, Smog Haze, Acid Rain, Iron Giant Alert, World Fever Catastrophe — each unlocks on *deep* engagement (Acid Rain's entry requires the Wet-primer chain, not mere survival) |
| **Hybrids** | 6 | `hybrid_01…hybrid_06` | the six crossbreeds (§4.3) — discovered by transforming *or* killing one |
| **Secret Combos** | 10 | `combo_01…combo_10` | the 8 Loop-2 chains (discovered by *executing* them) + **#9 Biome Reader** (visit all 4 regions in one match) + **#10 Silent Grove** (Stag's Grace active while a Ghost Sapling is planted) |
| **Total** | **60** | | 16+10+12+6+6+10 — the scratch's "48 / 12-12-12" was both miscounted and superseded by the canonical 16/10 rosters plus the hybrid category |

A 100% book is the "Leshy's Confidant" trophy (§5.5 #13).

### 5.3 SQLite schema (additive migration `002_almanac.sql`)

```sql
-- Leshy's Living Almanac — discovery book (cosmetic/feat layer ONLY;
-- orthogonal to profiles power columns and the shop/ledger schema).

CREATE TABLE IF NOT EXISTS almanac_entries (
    entry_id  TEXT PRIMARY KEY,           -- 'cryptid_05', 'combo_09', 'hybrid_01'
    category  TEXT NOT NULL CHECK (category IN ('relic','strain','cryptid','fever','hybrid','combo')),
    slot      INTEGER NOT NULL            -- display order within category (1-based)
);

CREATE TABLE IF NOT EXISTS almanac_discoveries (
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    entry_id    TEXT    NOT NULL REFERENCES almanac_entries(entry_id),
    discovered_at INTEGER NOT NULL,       -- unix ms
    match_key   TEXT,                     -- server match instance id, audit trail
    PRIMARY KEY (user_id, entry_id)
);

CREATE TABLE IF NOT EXISTS almanac_trophies (
    user_id   INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    trophy_id TEXT    NOT NULL,           -- 'trophy_ember_wing' (16 total, §5.5)
    earned_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, trophy_id)
);

CREATE INDEX IF NOT EXISTS idx_almanac_disc_user ON almanac_discoveries(user_id);
CREATE INDEX IF NOT EXISTS idx_almanac_troph_user ON almanac_trophies(user_id);
```

**Data flow:** sim emits `AlmanacDiscovery` → server accumulates the per-match discovery set (deterministic, replayable) → on match end, batch `INSERT OR IGNORE` → new-trophy check (pure SQL over lifetime counts) → next-session `GET /api/almanac` returns `{ entries: [...], trophies: [...] }` (cosmetic flags only). **No in-match network cost:** in-match discovery feedback is client-local (the sim event is already in the player's snapshot stream).

### 5.4 "???" silhouettes & clue delivery (the anti-spoiler contract)

Three render states per entry — the Almanac never shows a checklist:

1. **Veiled** (undiscovered, no contact): a pure black silhouette of the subject, name `???`, **no clue**. A field journal half-full of shadows — the emotional hook is the gap.
2. **Teased** (near-miss — condition *touched* but not resolved): the silhouette gains one eye-glint/detail and a **one-line riddle** — flavor, never mechanics. Examples: Firebird (she fled): *"Something gold outran the sprinter. It stops only where something burned."* Stag (spooked): *"Lukomorye's white walker hears everything but the patient."* Combo 6 (statue shattered by the enemy, not you): *"The frost keeps books. Someone else closed the account."* **Hard rule: no riddle contains a number, a key name, a threshold, or an input verb** — riddles speak in world-logic, teaching the game's internal physics language rather than its hotkeys. Tease rate capped: one tease per entry per match.
3. **Discovered:** full color art, true name, Leshy's own 2–3 line first-person journal paragraph, and a **replay vignette** — a 3-second deterministic mini-replay thumbnail of *your actual discovery moment* (free; it's already in the telemetry). The book becomes a personal history, not an encyclopedia.

**Testable invariants:** discovery conditions are never displayed, even after discovery (the vignette is the only "how", and it's yours); lobby broadcast is minimal (event-feed one-liner on first-in-lobby discoveries only — names the cryptid, never the method); clue text is data (`almanac_entries` extension in the client asset bundle), not code.

### 5.5 The 16 non-P2W mastery trophies

Every trophy is **feat-only** (deterministic sim telemetry → lifetime SQL count), every unlock is **client-render-only** (overlays, particles, trails, titles, silhouettes). Zero sim stat creep, zero shop presence, zero MMR influence. One-way cosmetic dataflow (R7).

| # | Trophy | Feat (lifetime unless noted) | Cosmetic Unlock | Type |
| :-- | :-- | :-- | :-- | :-- |
| 1 | **Ember-Wing** | Catch the Firebird **10×** | ember-wing trail — sprint/dash leaves falling ember particles (`#ff7b25`→`#ffd700`) | Trail |
| 2 | **Bearded by Leshy** | Defeat Leshy's Shadow **5×** | glowing lichen beard — moss-green luminous beard overlay, drifts 2 px in wind | Overlay |
| 3 | **Crowned in White** | Catch the Albino Stag **10×** | antler crown — white antler headgear; sheds blossom motes during Gaia Bloom | Headgear |
| 4 | **The Drowned Ledger** | Drown **25** enemies or **1 egg-carrier** in the whirlpool | whirlpool kill-effect — kills spiral-collapse into a water ring | Kill FX |
| 5 | **Deathless Debtor** | Catch Koschei's Duck **5×** | needle-pin sigil + title *"Deathless Debtor"* | Title+sigil |
| 6 | **House-Guest** | Earn the Hearth-Charm **10×** | hearth-glow halo — warm `#ffb347` radial aura at your own base | Aura |
| 7 | **Choirbreaker** | Break Sirin's song via Harmony **10×** | dark-feather cape — 3 trailing black feathers + harmony duet chime | Cape |
| 8 | **Grave-Gardener** | Plant on **50** Ghost Saplings | spectral sapling — your slot-1 plants render with a ghost outline pre-blessing-roll | Tree variant |
| 9 | **Star-Seeder** | Excavate **10** Meteorite Seeds | meteor-glow tree — alternate Mature silhouette with falling-star mote trail | Tree variant |
| 10 | **Beetle-Baron** | Capture **5** full swarms (12/12) | beetle-shell drone — iridescent gold-green chitin on your drones | Drone skin |
| 11 | **First Quill** | Discover **15** Almanac entries | title *"First Quill of Lukomorye"* + quill sigil by the book icon | Title+sigil |
| 12 | **Half-Wise** | Discover **30** entries | gilded page-border on the Almanac modal + title *"Half-Wise"* | UI+title |
| 13 | **Leshy's Confidant** | Discover **60/60** entries | alternate evolution silhouettes — prestige redraws of all 3 class-evolution Sprout forms (bark-plated / mycelial-crowned / shadow-woven; same hitbox, same frame-count) + title *"Leshy's Confidant"* | Silhouettes+title |
| 14 | **Combo Cartographer** | Discover all **10** Secret Combos | cartographer's frame — hand-drawn ink parchment minimap border; rank flash renders in ink-splatter | UI+FX |
| 15 | **Naturalist's Vow** | Resolve **6 different cryptids in one match** with **0 player kills** | moss-cloak skin — living-moss Sprout skin, camouflaged (visual only) in Deep Grove tint | Skin |
| 16 | **Fortune's Favorite** | Roll **100** Lucky Stump jackpots (`LORE.md` §3.3) | title *"Fortune's Favorite"* + gold `?` halo — the bobbing glyph follows you 3 s after any jackpot | Title+FX |

Balance note on #15: "6 cryptids, zero kills" is the pacifist-mastery capstone — requires Cold→Bloom→Rain Fever swings or a full match's patience, deliberately harder than the kill-route equivalents; the reward is flavor-only (the sim does not know the skin exists). Feats involving bot-cryptids credit only human-resolved telemetry.

---

## 6. Procedural Asset Specification (Canvas 2D / SVG / WebAudio)

Zero-dependency, zero-download: every visual is Canvas 2D path drawing or inline SVG; every sound is `AudioContext` synthesis. **No PNG/MP3 additions** — the only existing assets (`client/assets/img/*.png`, `assets/audio/footstep.mp3`) remain untouched. Exact, implementation-ready parameters for `renderer.js`, `particles.js`, `hud.js`, and `audio.js`.

### 6.1 Global conventions

**Rendering model:** all coordinates are CSS pixels in world space (1 tile = `64.0 u`), matching `Renderer.worldToScreen()`. Entity draw sizes follow `TREE_SZ` scaling (Sapling 24 → Ancient 76). DPR already scales the backing store (clamped 1..=2). `TICK = 33.33 ms`; animation phases in seconds, driven by `performance.now()`.

**Shared core palette (extends `LORE.md` §4 — never re-defined per asset):**

| Token | Hex | Use |
| :-- | :-- | :-- |
| `FOREST` | `#1c6340` | ground base (unchanged) |
| `GOLD` | `#ffd700` | luck, relics, SSS, Firebird feather |
| `EMBER` | `#ff7b25` | Firebird accent, fever, cursed glow |
| `IRON` | `#808080` | Guild metal |
| `RUST` | `#6e3b1f` | cursed relics, Guild rust |
| `MOSS` | `#4a7c2f` | Leshy green, mutated-foliage base |
| `WHITE_FLASH` | `#ffffff` | parry frame, bloom petal, surge flash |

**Composite-mode rules:** `ctx.globalCompositeOperation = "lighter"` only inside small local save/restore blocks, and only for relic ground auras, bioluminescent dots, ember ribbons, ley arcs, parry flash, SSS aura, shockwave rings. **Never** for full-screen fills. Glow recipe (no `shadowBlur` — a 60 FPS killer): draw the shape **3×** at `globalAlpha` 1.0 / 0.45 / 0.18 with stroke widths `w`, `w×2.4`, `w×5` in `lighter` mode ("poor-man's bloom"); every spec below that says `glow(w)` means exactly this.

**Cache static art:** all 16 relic badges, 10 strain mini-canopies (per stage size), and 12 cryptid body stamps are drawn once to offscreen canvases (`document.createElement("canvas")`, 2× size, `drawImage` scaled down) in a lazy `Atlas` map (`renderer.js` private `_relicAtlas`, `_strainAtlas`, `_cryptidAtlas`). Live per-frame code draws only the cached stamp + animated overlays.

**Particle budget (extends the `particles.js` pool, POOL_SIZE 512).** New `PARTICLE_STYLES`:

```js
relicGlint: { color: "#ffd700", gravity: 40,  life: 0.8, size: 2,   flicker: true },
emberRibbon:{ color: "#ff7b25", gravity: -25, life: 0.6, size: 3,   flicker: true },
spore:      { color: "#40e0d0", gravity: -35, life: 2.2, size: 2.5, flicker: true },
windRibbon: { color: "#2ecc71", gravity: 0,   life: 0.5, size: 3,   streak: true },
barkShard:  { color: "#4a3728", gravity: 420, life: 0.9, size: 4 },
paleBirch:  { color: "#e8f0e6", gravity: 300, life: 1.0, size: 3 },
crackle:    { color: "#fff7ae", gravity: 0,   life: 0.15, size: 2,  streak: true },
feather:    { color: "#ffd700", gravity: 25,  life: 2.4, size: 5,   flicker: true },
```

Flow-State ribbon hard cap: **< 30 live particles** (`02` Layer-4 mandate).

**SVG usage rule:** inline SVG only where DOM/CSS already exists — HUD badge slots (side-box tooltips, Almanac modal entries, kill-feed icons). One `<svg viewBox="0 0 24 24">` per badge with path data matching the Canvas geometry (one source of truth, drawn twice; hand-written `d` strings in a `hud.js` `relicSvgPaths` table). In-world rendering is **always Canvas**.

### 6.2 The 16 relic badges ("Leshy's Curiosities", 24×24 specs)

**Shared badge plate (all 16):** rounded-rect `x=1,y=1,w=22,h=22,r=5`, fill `rgba(20,32,24,0.85)`, stroke `accent` 1.5 px. The silhouette below draws on the plate. All strokes 2 px unless noted; `cx=12, cy=12`. Rarity glow: Rare silver · Epic `GOLD`+`#9b59b6` · Legendary `EMBER`.

**Ground-drop state (shared by all 16):**
- **Aura:** radius `r(t) = 26 + 4·sin(2π·t/1.2)` px, `lighter`, radial gradient centered on the badge: stops `0: rgba(accent,0.55)`, `0.6: rgba(accent,0.18)`, `1: rgba(accent,0)`. Cursed relics (RUST accents) additionally emit 1 `smoke` particle / 0.5 s (the visible heat tell) and their aura hue oscillates `accent → RUST` (3 s lerp loop).
- **Bob:** stamp translateY `3·sin(2π·t/1.6)` px. **Glint:** every 2.0 s, a 4-point spark star at a random badge corner.
- **Ownership ring:** the holder shows a 3 px `accent` ring arc (240°) at their feet, rotating 1 rev / 4 s — the hot-potato tell for bounty hunters.

| # | Relic (ID) | Accent | Silhouette (draw instructions) | Cursed |
| :-- | :-- | :-- | :-- | :-- |
| 1 | Hollow Needle (`relic_01`) | `#6e3b1f` | Needle: line `(12,20)→(12,4)` stroke `#c0c0c0` 1.5 px; eye ellipse at `(12,19)` rx2 ry3 stroke-only. Egg outline behind: ellipse `cx12 cy12 rx8 ry10` stroke `RUST` 1.5 px, no fill (needle-in-egg). Red thread: small arc `(12,21)` r3 stroke `#a02020` 1 px. | ✔ |
| 2 | Firebird Feather (`relic_02`) | `#ff7b25` | Quill: line `(12,21)→(12,8)` stroke `#8a5a2b` 2.5 px. Plume: `moveTo(12,8) quadraticCurveTo(7,6,12,3) quadraticCurveTo(17,6,12,8)` fill `EMBER`. Inner glow line `(12,18)→(12,6)` stroke `GOLD` 1 px, `lighter`. | ✔ |
| 3 | Leshy's Compass (`relic_03`) | `#daa520` | Compass body: circle `arc(12,12,7)` fill `rgba(20,32,24,0.9)` stroke `#daa520` 2 px. Cardinal ticks: 4 short lines at N/E/S/W, 1.5 px. Needle: line `(12,12)→(16,6)` stroke `GOLD` 1.5 px with `#fff8c9` 0.5 px core, `lighter` — bob ±2° at 0.8 Hz. | |
| 4 | Echoing Acorn (`relic_04`) | `#4a7c2f` | Acorn: body ellipse `(12,15)` rx5 ry6 fill `#8a5a2b`; cap arc `(12,10)` r5 π..2π fill `MOSS`. Ghost echo: same two shapes offset `(15,9)`, stroke-only `MOSS` 1 px, `globalAlpha 0.4` (the afterimage tell). | |
| 5 | Witch's Toll (`relic_05`) | `#6e3b1f` | Tollgate rune ring: circle `arc(12,12,6)` stroke `RUST` 2 px; 3 chicken-claw tick marks on the ring (short 2-px angled strokes at 0°, 120°, 240°). Center coin: `arc(12,12,2)` fill `GOLD`, `lighter`. Ring rotates 1 rev/4 s. | ✔ |
| 6 | Hourglass Bark (`relic_06`) | `#4a3728` | Hourglass: two triangles tip-to-tip — `moveTo(7,5) lineTo(17,5) lineTo(12,12) fill` and mirrored below, fill `rgba(74,55,40,0.85)` stroke `#4a3728`. Sand: 2 dots **above** the top bulb (rising — the inversion tell), fill `#fff2b3` 1 px, `lighter`, drifting up 2 px loop. | |
| 7 | Bottled Acid Cloud (`relic_07`) | `#7cfc00` | Vial: `roundRect(9,7,6,12,2)` fill `rgba(124,252,0,0.2)` stroke `#9ad14a` 1.5 px. Swirling acid: fill `roundRect(10,12,4,6,1)` `#7cfc00` with 1 rotating lighter swirl line inside. Cork `rect(10,4,4,3)` fill `#8a5a2b`. Leak drip: 1 `spore`-style green particle / 3 s. | |
| 8 | Chainsaw Tooth (`relic_08`) | `#808080` | Molar with saw-edge: crown `roundRect(6,10,12,6,2)` fill `IRON`; 4 zigzag teeth along the crown top edge (2 px triangles); two roots: lines `(9,16)→(9,21)`, `(15,16)→(15,21)` stroke `IRON` 3 px; inner crack line `(12,10)→(12,15)` stroke `RUST` 1.5 px. | ✔ |
| 9 | Singing Birch Bark (`relic_09`) | `#e8f0e6` | Birch patch: `roundRect(5,7,14,12,2)` fill `#e8f0e6`; 3 dark dashes (`#3a3a3a` 2×1 rects) at y=10/13/16. Floating note: `♪` 8 px `MOSS` text at `(18,5)`, bob ±1 px at 1 Hz (Almanac/SVG only — Canvas draws a 2-note glyph as two dots + stem lines). | |
| 10 | Upside-Down Acorn (`relic_10`) | `#9acd32` | Acorn drawn vertically **flipped**: cap arc `(12,17)` r5 0..π fill `#9acd32`; body ellipse `(12,10)` rx5 ry6 fill `#8a5a2b` (point up). Shadow arc drawn **above** the badge: `arc(12,3,4, π, 2π)` stroke `rgba(0,0,0,0.4)` 1 px (the wrong-way shadow tell). | |
| 11 | Lightning Jar (`relic_11`) | `#cfe8ff` | Jar: `roundRect(8,7,8,11,2)` fill `rgba(207,232,255,0.25)` stroke `#cfe8ff` 1.5 px. 3 charge pips inside as lightning zigzags: `moveTo(10,13) lineTo(11.5,11) lineTo(10.5,10)`-style, 3 stacked, stroke `WHITE_FLASH` 1 px, `lighter`, flicker `0.6+0.4·sin(2π·t/0.2)`. Arcs to ground: 2 short 0.5 px `lighter` strokes from jar base. | |
| 12 | Mirror of Vodyanoy (`relic_12`) | `#7fd4d9` | Hand mirror: circle `arc(12,9,5)` fill `rgba(127,212,217,0.35)` stroke `#7fd4d9` 2 px; handle line `(12,14)→(12,20)` stroke `#8a5a2b` 2 px. Water-film sheen: arc `arc(10.5,7.5,2.5, π, 1.6π)` stroke `WHITE_FLASH` 1 px, `lighter`. Drip: 1 water `spore` particle / 3 s. | ✔ |
| 13 | Yaga's Stupa (`relic_13`) | `#8a5a2b` | Mortar: bowl arc `arc(12,14,6, 0, π)` fill `#8a5a2b` stroke `#5a3a1a` 1.5 px. Pestle: line `(14,6)→(11,13)` stroke `#d4a373` 2.5 px with rounded cap. Spark trail: 2 `crackle` particles at the pestle tip / 2 s. | |
| 14 | Hearth-Debt (`relic_14`) | `#ff4500` | Ember blob: `arc(12,13,5)` fill `#ff4500`, `lighter`; inner white-hot core `arc(12,13,2)` fill `#ffe4b3`, `lighter`; hearth-stone: `arc(12,20,4, π, 2π)` stroke `IRON` 1.5 px. Tiny broom: line `(17,16)→(21,19)` stroke `#8a5a2b` 1.5 px. Flicker alpha `0.8+0.2·sin(2π·t/0.3)`. | ✔ |
| 15 | Silk Ribbon (`relic_15`) | `#7fd4d9` | Ribbon bow: two loops — `moveTo(12,10) quadraticCurveTo(6,5,8,11) quadraticCurveTo(11,13,12,10)` and mirrored, fill `rgba(127,212,217,0.6)` stroke `#7fd4d9` 1.5 px; two trailing tails: quadratic lines to `(9,20)` / `(15,20)` stroke 1.5 px, sway ±1 px at 1.2 Hz. Tear-drip: 1 water particle / 4 s. | ✔ |
| 16 | Midnight Fern (`relic_16`) | `#5d2a6b` | Fern frond: stem line `(12,21)→(12,7)` stroke `#1a1424` 2 px; 4 opposite pinnae strokes (short curved lines at y=10/13/16/19, 1.5 px, `#5d2a6b`). Flower: 5 tiny petals at `(12,6)`, `rx1.5 ry2.5` fill `#ffffff`; center dot `arc(12,6,1)` fill `GOLD` (the one bright thing on the black fern). | ✔ |

**SVG variant:** same geometry, wrapped as `<svg viewBox="0 0 24 24" width="24" height="24"><path d="…" fill="ACCENT"/></svg>`, generated by the `hud.js` `relicSvgPaths` table. Kill-feed and Almanac entries clone the same node.

**Perf:** 16 cached stamps (24×24 @2× ≈ 3 KB GPU each). Aura = 1 radial gradient per visible drop, created per-frame only for viewport drops (typically 0–3).

### 6.3 The 10 strain renders

Rendering slot: the tree draw path gains a `strain` field (protocol bitfield). Strain = cached **canopy overlay stamp** + optional **bark replacement** + per-frame FX ≤ 14 primitives. Base trunk geometry stays the legacy `tree.png`/procedural trunk. Shared trunk draw (when strain replaces the PNG): `roundRect(-4·s, -8·s, 8·s, 16·s, 2)` bark color, `s = TREE_SZ[stage]/56`.

Canopy stamps cached per stage size (5 sizes × 10 strains = 50 stamps ≤ 76×76 px). Budget: 40 strained trees on screen ≈ 40 stamps + ~120 tiny primitives < 2 ms/frame.

| # | Strain (ID) | Bark / Canopy hex | Canopy shape | Signature FX |
| :-- | :-- | :-- | :-- | :-- |
| 1 | Ironbark Oak (`strain_01`) | `#5a6a7a` / `#3a5f4a` | Standard canopy; **metallic highlights**: 3 vertical trunk strokes (`x=-2s,0,+2s`) stroke `#b8c4d0` 1.5 px `lighter`, each with a 1 px `#e8f0ff` core; iron rib arc over canopy top, stroke `#b8c4d0` 2 px | Chop spark: `crackle` particles instead of `wood`; metallic ring audio variant |
| 2 | Gaia Blossom Cherry (`strain_02`) | `#8a5a2b` / `#ffb7c5` | Standard canopy ellipse fill `#ffb7c5`, drifting petals: 2 petal particles (small `#ffb7c5` ellipses, gravity 20) / s | Soft chime loop at 8 tiles; heal pollen: tiny `#ffd9b3` motes fall from canopy 1 / 2 s |
| 3 | Golden Ginkgo (`strain_03`) | `#b8860b` / `#ffd700` | Fan-leaf canopy: 5 overlapping fan wedges; fill `GOLD` alpha 0.9, `glow(w=3)`; rotating gleam line through center (`rotate(t·0.8)`) stroke `#fff2b3` 1 px `lighter` | 2 `relicGlint` particles / s; yield ring on harvest; `✨` glyph above while Sapling |
| 4 | Bramble-Thorn (`strain_04`) | `#2a0a3a` / `#4a148c` | Spiky star: 8-point star polygon `r_outer 0.55·sz, r_inner 0.28·sz`, rotated 22.5°; fill `#4a148c`, stroke `#7b2fbf` 1.5 px; 6 outward thorn triangles 4 px fill `#1a0526` | Rooted victims: 3 vine curves gripping feet (quadratic arcs, `#4a148c` 2 px); mutation = one-shot 400 ms canopy cross-fade + 6 `crackle` in `#7b2fbf` (the audible crack-hiss pairs with §6.6 `mutation_hiss`) |
| 5 | Volt-Birch (`strain_05`) | `#e8f0e6` / `#d8e8e0` | Standard canopy; white bark with **cyan vein-flicker**: 3 trunk lightning-strokes (Bramble-style zigzags) stroke `#40e0d0` 1.5 px `lighter`, flicker `0.6+0.4·sin(2π·t/0.15)`; canopy edge stroke `#40e0d0` 1 px | 1 `crackle` particle at a random vein / s; ozone wisp: 1 `spore`-tinted `#40e0d0` particle / 2 s |
| 6 | Spore-Cap Ash (`strain_06`) | `#2e5b1f` / `#1e7a4a` | 3 overlapping circles (r `0.3·sz`) at 120° spacing, fill `#1e7a4a`; fungal caps: 3 chartreuse `#9acd32` cap arcs on top | **Bioluminescent spore dots:** 12 dots at golden-angle positions `θ_i = i·137.5°`, radius `0.35·sz`, `arc(r=2)` fill `#40e0d0` `lighter`, phase-staggered twinkle `0.5+0.5·sin(2π·t/2+i)`; 1 `spore` particle / 1.5 s (rises); pop = 6 `crackle` in `#9acd32` |
| 7 | Frost-Pine (`strain_07`) | `#e8f0e6` / `#a8d8ea` | Needle canopy: standard ellipse but stroke `#e8f0e6` 2 px, fill `rgba(168,216,234,0.55)` (translucent ice); trunk bark `#e8f0e6` with 2 short `#3a3a3a` 1 px eye-mark scars | Chill dust: 1 `paleBirch` particle / 3 s; frost mist: faint `rgba(168,216,234,0.15)` radial under canopy; creaking-cold audio variant |
| 8 | Blood-Alder (`strain_08`) | `#5a1a0a` / `#a02020` | Standard canopy, fill `#a02020` alpha 0.85, dark-red bark with 3 vertical sap-drip strokes `#a02020` 2 px | Red sap drips: 1 `#a02020` drop particle / 2 s; low heartbeat drum pulse (audio §6.6) when enemies within 6 tiles; canopy alpha breathes with the beat |
| 9 | Charcoal Bonsai (`strain_09`) | `#1a1a1a` / `#3a2a1a` | Jagged 6-point star (sagging: outer vertices droop +4 px), fill `#3a2a1a`; **smog shading**: 3 horizontal `rgba(85,85,85,0.4)` 3-px bands across canopy; soot drips: 2 short `#1a1a1a` strokes from canopy bottom | **Ember cracks:** 3 lightning-shaped trunk strokes, `EMBER` 1.5 px `lighter`, flicker `0.6+0.4·sin(2π·t/0.25)`; 1 `emberRibbon` / 2 s; permanent smoke column: 1 `smoke` particle / 1 s (visible at 20 tiles — the map-wide tell) |
| 10 | Weeping Willow (`strain_10`) | `#3a5f4a` / `#7fd4d9` | **Weeping canopy:** ellipse `rx 0.5·sz, ry 0.3·sz` at top; 7 weeping curves from the ellipse bottom edge, each `quadraticCurveTo(x+0.08·sz, 0.35·sz, x+0.02·sz·sway, 0.7·sz)`, `sway = sin(2π·t/3+i)` — the whole tree sways like hair underwater. Stroke `#7fd4d9` 2 px, no fill | 1 water `spore` particle / 2 s; **wet zone ring** `arc r=64` stroke `rgba(0,206,209,0.25)` 1 px; faint lullaby audio loop at 8 tiles |

### 6.4 The 12 cryptid renders

**Supplemental procedural art (as-built, in the same budget):** the two boss-faction specialists render through the `renderer.js` `LJ` tint/aura table — `PyroSawyer: [1.15, "#e25822", "#ff4500"]` (wildfire contractor, Scorch Bolt tracers + spinning Boss Sawblades) and `ShieldHarvester: [1.5, "#4a7089", "#38b6ff"]` (armored plate + shield ring, slam windup) — and the Power Core pickups render as procedural orbs via `CORE_STYLE` (gold `Overdrive` / cyan `ShieldCell` / violet `TeslaCharge`: orb + glow + ring per kind, plus the golden racing-chevron `_overdriveAura` on a buffed Sprout). Zero binary assets (R9-compliant).

Cryptids are roaming, un-campable entities rendered entirely procedurally. All have: cached body stamp, procedural animation where noted, a 24 px `???` nameplate glyph until first sighting, and a `rgba(0,0,0,0.25)` filled ellipse shadow under feet (`rx = 0.4·w`). **"???" undiscovered state:** until the local player has *seen* the cryptid within 900 px (Almanac flag), it renders as its cached silhouette in pure silhouette (`fill #0e2418`, no accents) — encouraging discovery without spoilers.

| # | Cryptid (ID) | Size (w×h) | Palette | Body + animation spec |
| :-- | :-- | :-- | :-- | :-- |
| 1 | Firebird (`cryptid_01`) | 56×40 | `GOLD`, `EMBER`, `#fff2b3` | Plump bird: ellipse body `rx26 ry16` fill `GOLD`; head `arc` r8 fill `EMBER`; 3 trailing tail feathers (quadratics, stroke `EMBER` 4/3/2 px, `lighter`). Wings: 2 arcs stroke `#fff2b3` 3 px, flap ±25° at `sin(2π·t/0.5)`. **Ember ribbons (mandated):** 2 `emberRibbon` + 1 `feather` particle / 100 ms, drifting back and down, feathers fluttering. Aura: `glow(6)` `GOLD` pulsing `0.5+0.5·sin(2π·t/1.0)`. |
| 2 | Baba Yaga's Hut (`cryptid_02`) | 72×84 | `#8a5a2b`, `#5a3a1a`, `#2e8b57` | Hut box `roundRect(-30,-70,60,46,4)` fill `#8a5a2b`, 4 plank lines; roof triangle fill `#5a3a1a`; window `arc(0,-58,6, π, 2π)` fill `#ffb7c5` `lighter`; chimney with 1 `smoke` / s. **Chicken-leg walk cycle:** two legs, hips `(±16,-24)`; knee/foot by 2-bone IK toward `foot_x = hip_x + 10·sin(2π·(t/1.6+phase))`, `foot_y = max(0, -8·|sin|)`; legs = `#d4a373` 5 px thigh / 3 px shin; feet = 3 splayed 2-px toes; phases alternate 0/0.5. Hut creaks ±1.5° at `sin(2π·t/3.3)`. |
| 3 | Rusalka (`cryptid_03`) | 36×56 | `#7fd4d9`, `#3a5f4a` | Emerging-from-water: torso ellipse fill `#7fd4d9` alpha 0.8; **hair = weeping curves** (7 strands, `#3a5f4a`→`#7fd4d9` gradient strokes 2 px, sway — same recipe as Willow). Water line: 3-segment wavy quadratic stroke at her waist, amplitude 2 px, `t/1.2` phase. Sings: `♪` glyph 10 px `#7fd4d9` floating up every 4 s. Ring: concentric water-ripple arcs expanding 0→10 tiles. |
| 4 | Koschei's Duck (`cryptid_04`) | 40×32 | `#f5f5f0`, `#daa520` | Duck: body ellipse `rx16 ry10` fill `#f5f5f0`; head `arc` r6; bill triangle `EMBER`. Fleeing: 3 trailing horizontal streaks `rgba(218,165,32,0.4)` 2 px. Eat animation: bill rotates +20° (150 ms) + 3 `crackle` in `GOLD` at the arc node; distended-neck scale 1.2× while swallowing. |
| 5 | Domovoi (`cryptid_05`) | 20×20 | `#d4a373`, `MOSS` | Tiny house-spirit: round head `arc` r7 fill `#d4a373`, beard 2 px `MOSS` mini-strands, 1 px eyes. **In-world render = a pair of glowing eyes in a structure's shadow** (2 `#ffb347` 2-px dots, blink 100 ms every 5 s); the full body renders only in the Almanac modal. Idle: rocks ±4° `sin(2π·t/2.4)`. Hungry: `?` glyph bobs above the eyes. |
| 6 | Albino Stag (`cryptid_06`) | 64×64 | `#f5f5f0`, `#e8e8e8`, `#ffd700` | Body ellipse `rx24 ry13` fill `#f5f5f0`; neck quadratic to small head + snout; 4 spindly 2-px legs, trot gait `rotate ±18°` about each hip at `sin(2π·t/0.8+i·π/2)`. **Antlers:** two mirrored branching structures (main beam quadratic + 4 tines each at 45°), stroke `#e8e8e8` 2 px with 1 px `#ffffff` core `lighter`; small `GOLD` nose dot. Fading hoofprints: 4 tiny `#e8e8e8` alpha-0.3 dots, life 4 s. |
| 7 | Golden Beetle Swarm (`cryptid_07`) | 60×36 | `GOLD`, `#b8860b` | **Swarm = 12 beetles**, each 8×6 px: ellipse `rx4 ry3` fill `GOLD` stroke `#b8860b` 0.5 px, wing-line 1 px `#fff2b3` `lighter`. Positions: boid-style offsets `pos_i = center + (r_i·cos(θ_i+t·ω_i), …)`, `r_i = 8..28`, `ω_i = 1.5..3 rad/s` — deterministic per-beetle constants, no per-frame RNG. Wing shimmer alpha `0.7+0.3·sin(2π·t/0.15+i)`. Ground glint trail: 1 `relicGlint` / 0.5 s. |
| 8 | Meteorite Crater (`cryptid_08`) | crater 4 tiles | `EMBER`, `#3a2a1a`, `GOLD` | Fireball: streaking 2 s line-trail `EMBER` `lighter` (map-wide telegraph). Crater: radial ember gradient disc (radius decays as it cools, 60 s), crack ring of 8 jagged `#3a2a1a` strokes; burning = 2 `emberRibbon` + 1 `smoke` / s. Center: pulsing **Meteor Seed** — `GOLD` orb `glow(4)`, pulse `0.6+0.4·sin(2π·t/0.8)`; each dig-chop emits 4 `barkShard` + 1 `crackle`. |
| 9 | Ghost Sapling (`cryptid_09`) | 24×24 | `#e8f0e6` | **Visibility rule (client):** rendered only for the local player while their input is still ≥ 1.5 s (sim sends `ghost_visible_to` in the snapshot); translucent white sapling: standard sapling silhouette fill `rgba(232,240,230,0.5)`, `glow(2)` `#e8f0e6`; faint hum glyph (audio §6.6 pitch-detune proximity tell); the ghost tile glows faintly (1 px `#e8f0e6` tile outline) once visible. Blur-out transition: 200 ms alpha ramp. |
| 10 | Leshy's Shadow (`cryptid_10`) | player-size | `#0e2418`, `MOSS` | **The mirror:** renders as the target player's own sprite (their stage's shape) drawn in silhouette — fill `#0e2418`, 1 px `MOSS` outline, alpha 0.75 — replaying their position/animation from **2 s ago** (a 60-sample ring buffer of their snapshot states, already in the interpolation layer). Damage flashes ripple the outline `MOSS`→`WHITE_FLASH`. Kill: dissolve into 8 drifting `MOSS` motes + the Leshy one-liner in the feed. |
| 11 | Sirin (`cryptid_11`) | 44×52 | `#3a2a5a`, `#7b2fbf` | Woman's head + bird body: body ellipse fill `#3a2a5a`; wing arcs stroke `#7b2fbf` 3 px (slow flap 0.8 Hz); 3 long tail feathers, `EMBER`-tipped. Halo of dusk: `glow(4)` `#7b2fbf`. Song: 10-tile desaturation overlay `rgba(58,42,90,0.15)` + `♪` glyphs rising; black-ink variant (spite route discovery) renders tail feathers in `#1a1a1a`. |
| 12 | Vodyanoy (`cryptid_12`) | 40×40 (vortex 10 tiles) | `#2f6d4f`, `#a8d8ea` | Frog-faced water spirit: squat body ellipse `rx16 ry13` fill `#2f6d4f`, belly `#a8d8ea` inset; crown of 3 `MOSS` reed strokes; blinking eye bumps. **Whirlpool:** 3-spiral water telegraph (rotating quadratic arcs, `rgba(168,216,234,0.4)` 2 px, spin 1 rev/1.5 s); active vortex: 5 concentric collapsing arcs + 2 `spore` particles / s; collapse: expanding ring + belch (noise ping glyph). |

**Perf:** all cryptids are viewport-rare (≤ 3 by design). Walk/IK math is closed-form (no per-frame allocations; scratch objects reused). Particle emissions rate-limited per cryptid as listed.

### 6.5 Kinetic / Chain VFX (Loop 2 systems' presentation layer)

**Flow-State wind ribbon (Layer 4):** last 10 local-player positions (50 ms sampling, ring buffer) drawn as a ribbon polyline — per segment `i`: `lineWidth = 6·(1−i/10)`, color `rgba(46,204,113, 0.35·(1−i/10))`, round caps, `lighter`, offset perpendicular by `4·sin(2π·t/0.25+i·0.6)` (the ribbon waves). ≤ 30 live `windRibbon` particles additionally, spawned 1 / 80 ms only while speed > 260 u/s. Entry burst: 8 `windRibbon` in a 60° cone + one-petal flash.

**Ley-Line crackling arc (C1):** idle arc between two Solar nodes — 3-segment jagged polyline, midpoints perturbed perpendicular `±6·sin(2π·t/0.15)`; stroke `GOLD` 2 px core + `glow(2)`; nodes = `GOLD` filled circles r4 with glow. Crackle every 0.4 s ± rand: one segment re-randomizes ±4 px + a `crackle` particle. **Hop-count intensity:** stroke alpha hop1 `0.5` / hop2 `0.75` / hop3 `1.0` + double stroke. **Decay is visible:** forked Chain-Lightning forks get thinner — `lineWidth 2 → 1.4 → 0.9` per generation, alpha `1.0 → 0.6 → 0.36`. Charge-up tell: golden shrine ring fills over 2 s (`arc` 0→2π·progress, `GOLD` 4 px, r48).

**Domino Timber (C4):** telegraph (36 ticks / 1.2 s) — trunk rotates away from chop axis `θ = 6°·(t/1.2)` + 3 `crackle` at the base + tilting ground shadow (ellipse under the fall line, `rx` 20→64·progress, `rgba(0,0,0,0.18)`). Fall (9 ticks / 0.3 s): trunk stamp rotates 6°→90° with `easeInQuad`. Impact: expanding ellipse ring r 0→96 over 250 ms, stroke `#a0522d` 3 px, `lighter`; 10 `barkShard` + 6 `wood` particles in a 180° fan; screen shake 4 px / 180 ms; 4 `smoke` dust. Cascade: the next tree enters telegraph instantly; each hop's ring alpha ×0.6 (visible δ).

**Axe-Parry (§2.2):** white flash frame — one frame only: the sprout sprite overdrawn with a `WHITE_FLASH` fill over its bounding box at alpha 0.85 `lighter` (never two frames). Spark star at the deflection point: 4-point star (radii 6/1.5), `WHITE_FLASH`, `lighter`, scales 1.0→1.8 over 120 ms; 6 `crackle` radially. Deflected projectile: existing tracer style in `WHITE_FLASH` at 2× streak length for its first 200 ms — the ownership flip must be unmistakable. Whiff: no flash, no star (the contrast *is* the timing lesson).

**SSS "Leshy's Avatar" aura:** 3 concentric rotating rune rings (radii 22/28/34 px, each `arc` 300° with 4 gaps), stroke `GOLD` 2/1.5/1 px, `lighter`, rotating ±0.5/±0.8/±1.2 rad/s alternating, alpha pulsing `0.7+0.3·sin(2π·t/1.5)`. Minimap broadcast: the SSS player's dot gains a `GOLD` pulsing halo (r 3→7, 1 Hz) — visible to everyone, always. 2 `relicGlint` particles / s orbiting (angular). Exit: rings collapse inward over 300 ms + soft chime-down — quiet except the fade.

### 6.6 Procedural WebAudio synth recipes

All extend `audio.js`, using the existing `_osc(type, freq, start, dur, gain, freqEnd)` and `_noise(start, dur, gain, filterFreq)` helpers, plus **one new helper** (bandpass + Q — the lowpass-only `_noise` cannot do metallic clang / crackle):

```js
// Bandpass variant for metallic clang / lightning crackle.
_noiseBP(start, dur, gain, freq, q = 8, freqEnd = null) {
  if (!this.ctx || !this.enabled) return;
  const src = this.ctx.createBufferSource(); src.buffer = this._noiseBuffer();
  const f = this.ctx.createBiquadFilter();
  f.type = "bandpass"; f.Q.value = q;
  f.frequency.setValueAtTime(freq, start);
  if (freqEnd != null) f.frequency.exponentialRampToValueAtTime(Math.max(1, freqEnd), start + dur);
  const g = this.ctx.createGain();
  g.gain.setValueAtTime(gain, start);
  g.gain.exponentialRampToValueAtTime(0.001, start + dur);
  src.connect(f).connect(g).connect(this.master);
  const off = Math.random() * Math.max(0, 0.5 - dur);
  src.start(start, off, dur); src.stop(start + dur);
}
```

All cues route through `master` (existing 0.35 gain + compressor, ratio 6) — no clipping risk when cues overlap.

**Perfect Bloom — harmonic bell chime** (pure, cuts through the mix without loudness): `sine` 1318.5 Hz (E6, 550 ms, gain 0.28) + detuned inharmonic partial 1318.5×2.76 (300 ms, 0.10) + `sine` 1975.5 Hz (B6, +50 ms offset, 450 ms, 0.16) + `_noiseBP(t, 0.04, 0.08, 4000, 12)` attack transient. Static frequencies — bells do not glide.

**Axe-Parry — clang + deflection whoosh** (`≈380 ms`): (a) `_noiseBP(t, 0.06, 0.55, 2600, 14)` strike + `_noiseBP(t+0.02, 0.10, 0.30, 3600, 18)` ring body + `square` 1450→1420 Hz (120 ms, 0.20) metallic droop; (b) `_noiseBP(t+0.06, 0.28, 0.40, 500, 2.5, 3200)` wide-Q rising sweep (doppler-ish); (c) `sine` 880→1244.5 Hz (+100 ms, 140 ms, 0.14) return ping. Whiff variant: existing `chop` cue only.

**Knock-Surf — Doppler wind-rush** (`≈400 ms`): `_noiseBP(t, 0.40, 0.50, 2200, 3, 400)` down-sweeping pass-by + `_noise(t, 0.35, 0.35, 700)` air pillow + `sine` 160→70 Hz (200 ms, 0.30) sub whump + `triangle` 2400→900 Hz (+250 ms, 120 ms, 0.08) shear shimmer.

**Chain Lightning — crackle burst** (audible δ, the `02` mandate): (a) 3 staggered high-Q ticks — `_noiseBP(t+{0,0.03,0.07}, 0.05, 0.45−i·0.1, 5200−i·1400, 16)`; (b) pitch-stepped saw ladder `[1800, 1350, 1012]` (×0.75/step, 90 ms each, gain 0.16, ramp ×0.6); (c) sub `sine` 90→45 Hz (160 ms, 0.28). **Fork generations:** multiply saw start-freq by `0.75^g` and gain `0.8^g` at the call site — audio decays like the visual δ.

**Relic discovery / Almanac unlock — Slavic minor-to-major** (`≈1.1 s`, D minor → D major resolution): `triangle` rise [293.66, 349.23, 440] (90 ms spacing, 280 ms, 0.20) → `triangle` 369.99 (F#4 pivot, +300 ms, 220 ms, 0.16) → bright resolve [587.33, 739.99, 880] (+420 ms, 340 ms, 0.22) → `sine` 1174.66 D6 sparkle tail (+720 ms, 400 ms, 0.10) + `_noiseBP(+420 ms, 0.06, 0.06, 6000, 12)` shimmer. Almanac variant: gain ×0.8 + one extra `sine` 146.83 (D3) pedal.

**Firebird Cry** (a lone golden animal across the map): detuned `sawtooth` pair 620/626 → 1900/1938 Hz (550 ms, 0.18/0.12 — the 6 Hz beat is the vibrato; no LFO node) + `triangle` echo 1240→2100 Hz (+650 ms, 400 ms, 0.10) + `_noiseBP(t, 0.30, 0.10, 1800, 2, 800)` ember breath. Distance attenuation at call site: `gain × clamp(1 − dist/2000, 0.15, 1)`.

**SSS fanfare — "Leshy's Avatar"** (map-wide ascension, brief): ascending stacked fifths `[146.83, 220, 293.66, 440, 587.33]` (90 ms steps), each `sawtooth` (300 ms, 0.18) + `triangle` ×2 octave (240 ms, 0.12); shimmer `_noiseBP(+450 ms, 0.08, 0.20, 7000, 10)` + `sine` 2349.3 D7 bell tail (+450 ms, 500 ms, 0.10); `sine` 73.42→58.27 sub swell (800 ms, 0.32). **Exit cue** `sss_end`: the fanfare in reverse, quieter (gain ≤ 0.12) — "ascension collapsing."

**Supporting micro-cues (Loop 3 glue):**

| Cue | Recipe (exact) | Trigger |
| :-- | :-- | :-- |
| `mutation_hiss` | `_noiseBP(t, 0.30, 0.25, 2400, 9, 900)` + `sawtooth` 160→60 Hz (180 ms, 0.10) | Bramble mutation crack-hiss; strain cross-breed bloom (per-strain pitch offsets: +15% Ironbark, −20% Willow) |
| `strain_bloom` | `relic` cue variant at gain ×0.6, pitch ×1.1 | `StrainCrossBred` event (per-strain leitmotif family) |
| `domino_creak` | `_noiseBP(t, 0.12, 0.30, 700, 6, 400)` + `square` 120→90 Hz (100 ms, 0.15) | 1.2 s telegraph |
| `domino_impact` | `_noise(t, 0.25, 0.60, 500)` + `sine` 70→34 Hz (300 ms, 0.40) + `_noiseBP(+0.02, 0.08, 0.30, 2000, 4)` | trunk hits ground (shake-synced) |
| `relic_drop` | `triangle` 392→261.63 Hz (180 ms, 0.20) G4→C4 thunk + `_noise(t, 0.08, 0.18, 1200)` | relic drops on death (hot-potato tell) |
| `cryptid_cry` | Sirin motif: `triangle` 440→415.3 (300 ms, 0.12) then `triangle` 523.25→493.88 (+350 ms, 400 ms, 0.10) — two falling minor-3rds | rare ambient |
| `ghost_hum` | continuous local `sine` ~220 Hz, detune `+ (1 − dist/12 tiles) × 60` cents | Ghost Sapling proximity (the blind-accessibility tell) |
| `hut_creak` | `domino_creak` at pitch ×0.6, 2-creak pattern | Baba Yaga's hut pass |
| `hybrid_whisper` | `sine` 146.83 (D2 pedal, 1.2 s, 0.14) + `triangle` 440→369.99 (falling, 600 ms, 0.08) | the private hybrid-transform banner |

### 6.7 Integration map & performance budget

| Asset family | Renderer | Particles | HUD/DOM | Audio |
| :-- | :-- | :-- | :-- | :-- |
| Relic badges + drop aura | `renderer.js` `_relicAtlas` stamps + §6.2 aura in entity pass | `relicGlint`, `smoke` (cursed) | `hud.js` `relicSvgPaths` for tooltips/kill-feed; Almanac modal | `relic`, `relic_drop` |
| Tree strains | strain overlay stamps in the tree draw path | `spore`, `emberRibbon`, `paleBirch`, `relicGlint`, `smoke` | side-box tooltip strain names | `mutation_hiss`, `strain_bloom` |
| Cryptids | cryptid draw branch in `_entities` (silhouette until discovered) | per-cryptid rates (§6.4) | Almanac discovery entries (SVG) | `firebird`, `cryptid_cry`, `ghost_hum`, `hut_creak` |
| Charms & hybrid silhouettes | status-glyph + silhouette overlay layers | per-effect | private progress icons only (R5) | `hybrid_whisper` |
| Flow-State ribbon | ring-buffer polyline in the local-player overlay | `windRibbon` (≤30) | combo-rank badge (`02` §1 HUD) | `bloom` on entry |
| Ley-Line arcs | node-pair polyline + node dots | `crackle` | minimap ley overlay | `chainlightning` (forks) |
| Domino Timber | telegraph rotation + shadow + falling trunk + shockwave | `barkShard`, `wood`, `smoke`, shake | — | `domino_creak`, `domino_impact` |
| Axe-Parry | 1-frame white flash + spark star + white tracer | `crackle` | — | `parry` |
| SSS aura | 3 rotating rune rings + minimap halo | `relicGlint` (orbital) | broadcast in kill/event feed | `sss`, `sss_end` |

**Verification hooks:** every cue call flows through `T.recordAudioCue` for telemetry; add the cue names above to the allowlist so the headless playtest harness can assert they fire.

**60 FPS contract:** cached stamps (16 relic + 50 strain-stage + 12 cryptid) < 300 KB GPU, built lazily on first draw. Per-frame worst case (3 cryptids + 40 strained trees + 1 ley grid + SSS + ribbon) ≈ 500 path primitives + ≤ 60 live new-style particles — profiled target **< 3 ms/frame** on the headless 1280×720 Chromium rig. Zero allocations per frame in hot paths (ring buffers, scratch objects, cached gradients per accent color). No `shadowBlur`, no per-frame `createRadialGradient` for static glows (only the ≤ 3 visible relic drops), no full-screen `lighter`.

---

## 7. Wire, protocol & sim integration (for the Rust worker, Loop 4/5)

1. **`crates/protocol`**: `RelicId` (16-value enum), `StrainId` (10), `CryptidKind` (12), `HybridKind` (6), `CharmId` — all additive. `EntityKind::Cryptid(CryptidKind)`. New `StepEvents`: `RelicPickedUp`, `RelicDropped`, `RelicProc`, `BargainBroken`, `StrainCrossBred`, `CryptidEvent { kind, phase, pos }`, `AlmanacDiscovery { player_id, entry_id }`, `HybridTransformed { player, kind }`. Serde round-trip tests (JSON + MsgPack) per Hard Gate 1.
2. **`crates/sim/src/entities.rs`**: `relic: Option<RelicId>`, `charm: Option<CharmId>` + expiry ticks, `hybrid: Option<HybridKind>`, `hybrid_cooldowns`, per-hybrid counters (`brace_converted`, `egg_until`, `debt_biomass`, `poison_chain_progress: u8`, `parry_streak: u8`), `cryptid_rewards_claimed: SmallBitset`. All `Option`/small-int fields — snapshot cost ≤ 6 bytes/player.
3. **`crates/sim/src/config.rs`**: every constant above in `RELIC_*`, `STRAIN_*`, `CRYPTID_*`, `HYBRID_*`, `ALMANAC_*` blocks — single source of truth, no client-side magic numbers.
4. **`crates/sim/src/cryptids.rs`** (new): the Cryptid Director, ticked from `step()` after climate, before bot decisions. All state hashed. Director no-ops with zero humans connected.
5. **`step.rs` ordering**: relic procs → cryptid director → strain breeding rolls (10 s cadence, capped pair scans) → hybrid trigger evaluation (after verb/kill resolution, before ability resolution) — all inside the fixed tick order of `02` §6.
6. **`crates/server`**: `002_almanac.sql` migration; `GET /api/almanac`; post-match batch `INSERT OR IGNORE`; trophy checks as pure SQL. No in-match Almanac traffic.
7. **Client**: `renderer.js` atlases + draw branches; `hud.js` `relicSvgPaths` + Almanac modal; `audio.js` `_noiseBP` + cue table; `particles.js` new styles. Zero build step.

---

## 8. Acceptance criteria & test hooks (what "done" means)

> **Implementation status: landed.** The almanac/cryptid/strain/hybrid sim + protocol suites referenced above ship in `crates/sim/src/tests.rs` and `crates/protocol/src/lib.rs` (incl. `test_power_core_and_secondary_power_variants` for the supplemental kinds). The follow-on persistence-wiring fixes (missing `AlmanacDiscovery` emission sites, lifetime counters, jackpot counting) are specced in `06-LESHY-QUESTS-AND-EXPANSION.md` §6.

1. **Relics (16):** every Curiosity specifies Name/ID, Rarity + drop source, exact rule-bend with numbers, cursed downside + visible tell, and ≥ 1 named Loop 2 chain joint — §1.2/§1.3. Zero stat-sticks audited (the +12% compass speed and +50% GROVE efficacy are riders on rule-bends, never standalone).
2. **Strains (10):** every strain has a recipe (parents + climate/position condition) and a **building mutation** with numbers — §2.1/§2.2. Determinism: `strain_crossbreed_determinism_test` (identical forests, 10k ticks).
3. **Cryptids (12):** every cryptid satisfies the 7 anti-camp invariants — §3.1/§3.2. Budget: per-match per-player take ≤ ~80 ⚡-equivalent; all combat effects ledger-bound and speed-capped.
4. **Hybrids (6):** every hybrid has Trigger, Silhouette, Passive rule-bender, `Space` overhaul, Built-in vulnerability; every transfer declares its conversion/hop decay (R3); hooks cover all 9 base classes — §4.
5. **Almanac (60):** additive schema, orthogonal to power/shop columns, server-authoritative, bot-blind; "???" clue contract (no numeric/mechanical leaks, capped tease rate); 16 trophies feat-only, render-only, one-way cosmetic dataflow — §5.
6. **Assets:** all 16 badges, 10 strain renders, 12 cryptid renders, VFX, and audio recipes are exact and procedural (zero new binary assets); 60 FPS budget §6.7 holds.
7. **Sim tests to port into `crates/sim/src/tests.rs`:** per-relic seeded statistical tests (±0.3%); `cryptid_max_active_le_3` over a 10k-tick arena; `cryptid_once_per_player_reward_lock` (second resolution = XP only); `cryptid_spawn_never_on_players`; `hybrid_trigger_deterministic` (same seed ⇒ same transformation tick); `vodyanoy_freeze_shatters_chain`; `turncoat_egg_suppressed_by_shrine`; `herald_flow_breaks_on_cryo`; `apprentice_debt_drops_relic`; `stormwarden_grounded_by_enemy_node`; `blight_root_gaia_cleanses`; `blight_propagation_decays_to_floor`; `headless_bot_arena_3000_ticks` perf unchanged (all procs O(1), capped pair scans, director no-op in bot-only lobbies); golden determinism hash extended over all new state.

---

## Appendix A — Unified ID ledger (single source of truth)

| Family | Count | IDs |
| :-- | :-- | :-- |
| Relics | 16 | `relic_01` Koschei's Hollow Needle · `relic_02` Firebird Feather · `relic_03` Leshy's Compass · `relic_04` Echoing Acorn · `relic_05` Witch's Toll · `relic_06` Hourglass Bark · `relic_07` Bottled Acid Cloud · `relic_08` Overclocked Chainsaw Tooth · `relic_09` Singing Birch Bark · `relic_10` Upside-Down Acorn · `relic_11` Perun's Lightning Jar · `relic_12` Mirror of Vodyanoy · `relic_13` Yaga's Stupa · `relic_14` Domovoi's Hearth-Debt · `relic_15` Rusalka's Silk Ribbon · `relic_16` Kupala's Midnight Fern |
| Strains | 10 | `strain_01` Ironbark Oak · `strain_02` Gaia Blossom Cherry · `strain_03` Golden Ginkgo · `strain_04` Bramble-Thorn Sapling · `strain_05` Volt-Birch · `strain_06` Spore-Cap Ash · `strain_07` Frost-Pine · `strain_08` Blood-Alder · `strain_09` Koschei's Charcoal Bonsai · `strain_10` Weeping Willow of Rusalka |
| Cryptids | 12 | `cryptid_01` Zhar-Ptitsa (Firebird) · `cryptid_02` Baba Yaga's Walking Hut · `cryptid_03` The Rusalka · `cryptid_04` Koschei's Duck · `cryptid_05` The Domovoi · `cryptid_06` Albino Stag of Lukomorye · `cryptid_07` Golden Beetle Swarm · `cryptid_08` Meteorite Crater Seed · `cryptid_09` The Ghost Sapling · `cryptid_10` Leshy's Shadow · `cryptid_11` Sirin, Songbird of Sorrow · `cryptid_12` Vodyanoy's Whirlpool |
| Hybrids | 6 | `hybrid_01` Vodyanoy Conductor · `hybrid_02` Koschei's Turncoat (Iron-Sapling) · `hybrid_03` Zhar-Ptitsa Herald · `hybrid_04` Baba Yaga's Apprentice · `hybrid_05` Perun's Storm-Warden · `hybrid_06` Chernobog's Blight-Root |
| Charms | 11 | `charm_01…charm_11` per §3.4 |
| Fever events | 6 | `fever_01` Gaia Bloom · `fever_02` Temperate · `fever_03` Smog Haze · `fever_04` Acid Rain · `fever_05` Iron Giant Alert · `fever_06` World Fever Catastrophe |
| Secret combos | 10 | `combo_01…combo_08` = Loop 2 Chains 1–8 · `combo_09` Biome Reader · `combo_10` Silent Grove |
| Trophies | 16 | `trophy_ember_wing`, `trophy_bearded_by_leshy`, … per §5.5 (trophy_id slugs from the table) |
| Almanac total | **60** | 16 + 10 + 12 + 6 + 6 + 10 |
| Boss-faction specialists (supplemental) | 2 | `EntityKind::PyroSawyer` (kind hash 19) · `EntityKind::ShieldHarvester` (kind hash 20) — both `is_lumberjack_faction()`, neither `is_boss()` |
| Power Core kinds (supplemental) | 3 | `PowerCoreKind::{Overdrive, ShieldCell, TeslaCharge}` — `EntityKind::PowerCore(kind)` hashes from base `1100 + kind` (neutral pickup: non-faction, non-boss, non-structure) |

**Tuning ledger (conversions & caps, for the Loop 5 balance critic):** Warden brace 0.55 · EMP siphon 0.55 (matches C6 debt) · Fever-Fork conversion 0.5 · Momentum Pickpocket 0.6 · Recital fork hop 0.6, max 6 · Turncoat egg escalation +1 s geometric · Herald speed = Frenzy +35% gated on Flow, caps unchanged · Apprentice debt 10 biomass/30 s, flesh fallback 10% HP · Storm-Warden parry fork 0.6 ×2 targets · Judgment flash-cool −1.5°C (vs Gaia Surge −6°C — strictly weaker) · Blight propagation 0.6 per hop, depth 4 floor · Black Blossom 12 × stacks (max 72) · Mirror bounce 0.6, max 2 · Echoing Acorn echo 0.6 · Chord shove hop 0.6 · ember-trail Fever +0.2°C/s per unique burning tile, cap 10 · cryptid budget ~80 ⚡ · strain farm ceiling ≤ 1.4× · Almanac 60 entries, 60–120 matches to complete.

## Appendix B — Resolved & open questions

**Resolved in synthesis (adopted leanings, now binding):** ember-trail Fever per unique burning tile capped 10 (relics Q1) · personal hunter fixed Regular-tier (Q2) · Willow recipe kept rare, relax to Acid-Rain-only if playtests show < 1 per 50 matches (Q3) · Fern de-leveling allowed with 50% pip refund, never mid-cast (Q4) · Willow/Shrine aura non-stacking with the 30% Surge-charge exception (Q5) · hut stroll 150 s kept (cryptids Q1) · Shadow mirrors movement/chop/dash only, never emotes (Q2) · director no-ops in bot-only lobbies (Q3) · disconnect forfeiture split: combos/cryptids forfeit, fever persists (Q4) · Turncoat killing blow must be his own (hybrid Q2) · Herald keeps SSS 2× bounty forever (Q3) · Chernobog stays the only cross-line hybrid (Q4).

**Escalated to Loop 5 (flagged, not decided here):**
1. Storm-Warden's 7-parry streak: is Acid Rain frequent enough per match, or should a rain-adjacent state count? (Leaning: keep strict — rarest of the six; fallback 5-with-zero-whiffs already specced.)
2. Bot hunt-weight +0.3 on hybrids needs playtest tuning against `lumberjacks_killed > 10` in the headless arena.
3. Whether cryptid "dark discovery" black-ink variants (Sirin spite route) should extend to other cryptids.
4. Almanac completion pacing (60–120 matches) needs post-implementation telemetry; the tease-rate cap may need per-category tuning.
5. Whether the Meteorite Sprout's instant-growth (5 s) needs a smoke-emission rider to keep the sequester ledger honest when planted by a Blight-Root player during Catastrophe.
