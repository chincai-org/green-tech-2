# Loop 2 — 8 Signature Chainable Mechanic Combos ("Legal Exploits") & The Geometric Decay Law

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 2 (Chainable Mechanics & Skill Ceiling)
**Status:** Draft for fold into `02-CHAIN-MECHANICS-AND-MASTERY.md`
**Feeds:** Pillar 2 (Recursive Engine), Pillar 3 (Thermostat Warfare), Pillar 5 (Anti-Snowball)

---

## 0. Design Philosophy: What a "Legal Exploit" Is

A **Legal Exploit** is a chain the game *permits* but never *teaches*. Each one is:

- **Discovered, not instructed.** The chain's first hop is always visible physics (an arc of lightning, a knocked-back brute, a sapling sprouting where a mortar shell landed). The *link* between hops is only in the player's head.
- **Legal by construction.** It uses only sanctioned rules — no glitch, no desync, no bug. It is "exploiting" the *letter* of the ecosystem's law, like tax law, not the code.
- **Loud.** Every chain has a **Visible Tell** (Pillar 5): it lights up, hums, trails, or stinks. A master running a chain is a walking bounty target.
- **Bounded by arithmetic, not nerfs.** The **Geometric Decay Law** (§1) guarantees no chain compounds infinitely. We never hotfix a fun chain to death; we let geometry do the balancing.
- **Counterable.** Every chain has a **Counterplay** that a *knowing* opponent can execute — usually cheap, always skill-based. The exploit is only an exploit against the ignorant.

**Contract for every chain below (all 8 follow this schema):**
`Trigger → Intermediate Hops → Payoff → Decay Factor (0.5×–0.7×) → Visible Tell → Counterplay`

Constants referenced (from `crates/sim/src/config.rs` / `climate.rs`): `SOLAR_AURA_TILES = 6.0`, `MORTAR_SAPLING_CHANCE = 0.25`, Acid Rain threshold `24.0°C` (local Fever spike target `23.5°C+`), Gaia Bloom `< 18.0°C`, Cryo slow `0.40× / 1.5s`, `SHRINE_AURA_TILES = 8.0`.

---

## 1. The Geometric Decay Law

> **LAW (GDL-1):** *Any quantity — damage, heal, energy, slow, harvest multiplier, aggro, credit income — that passes from one chain hop to the next is multiplied by a decay factor `δ ∈ [0.5, 0.7]` before being applied. Total output of a chain of `n` hops is bounded by:*
>
> `Output(n) = Output₀ · δⁿ⁻¹`  →  **`Output(∞) = 0`**
>
> *A 1st-order payoff of 100 becomes 60 → 36 → 21.6 → 12.96 → 7.78 (at δ = 0.6). Chains get you a burst, never a perpetual-motion machine.*

### 1.1 Why a *geometric* law and not a flat cap

- **Flat caps kill creativity at the boundary.** Players slam into a hard wall and stop experimenting. Geometric decay lets a theoretical 15-hop chain *exist* (worth 0.6¹⁴ ≈ 0.8% of the first hop's value) while making it obviously not worth the effort past hop 4–5. The skill ceiling is where *players* decide the chain stops paying, not where the code stops them.
- **It is diegetic.** Every hop in a physical/energy system loses energy — heat, friction, scattering. The decay *is* the physics. We render it: arcs get dimmer, shrapnel gets slower, lightning forks get thinner, slowed enemies get paler blue. **The player can literally see δ.**
- **It is one number per chain, tunable in one line.** Balancing a chain means sliding `δ` between 0.5 (aggressively decaying) and 0.7 (dangerously efficient). Never rebalance 12 constants again.

### 1.2 The three binding rules (implementation contract)

1. **Hops count transfers, not actions.** A Solar chain that boosts fire rate (hop 1), whose bullets arc lightning (hop 2), whose lightning applies wet (hop 3) counts 3 hops of decay *on the chainable component only* (the lightning damage), not on the turret's base DPS. Base systems always pay full price; **only the emergent echo decays.**
2. **δ never stacks multiplicatively with itself in the same hop.** If two chains intersect at one moment (lightning hits a poisoned, slowed target), take the *single worst applicable δ*, not δ². Otherwise intersections feel randomly terrible and players learn to never cross chains — the opposite of our goal.
3. **Global floor: no chain hop may apply less than 1 effective point of anything.** Trivially small numbers create noise, not choices. Below the floor, the chain *ends* (visibly: the arc fizzles with a spark particle).

### 1.3 Anti-runaway corollaries (GDL-C)

- **Corollary C1 (Feedback Interrupt):** Any chain whose output would *refuel its own trigger* (e.g., energy gain feeding the Solar grid that fired the arc) applies an extra `δ_env = 0.85` per full cycle. Self-feeding loops decay faster than feeding loops. You can prime a pump, you cannot build a waterfall.
- **Corollary C2 (Loudness Scales):** Chain output above 150% of the base system's value paints the actor on the **Bounty Board** and emits an aggro ping to the nearest Lumberjack wave director (`observe_count` stays untouched — this is a targeting hint, not a spawn hack). Power attracts the Iron-Tooth. (Pillar 5.)
- **Corollary C3 (Positional Supply Lines):** Chains that depend on geometry (Solar ley-lines, Grove auras, wall adjacency) are bounded by the *physical fragility of the nodes*: destroy one Solar in the arc and the chain breaks at that hop. The counter is always "shoot the glowing thing."

---

## 2. The 8 Signature Chains

### Chain 1 — The Ley-Line Overcharge (TECH + LAW) ⚡

**Concept:** Base-building becomes circuit design. Solars within 6 tiles arc visible lightning; the grid overclocks turrets; wet targets fork the damage onward.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Place a 2nd Solar Capacitor within `SOLAR_AURA_TILES = 6.0` tiles of another. A golden energy arc (bezier lightning with idle flicker) snaps between them. |
| **Hop 1** | **Grid Formed (2 Solars):** Arc conducts +1 shared Energy/s between panels (energy pools, not duplicates) and both panels gain `+15%` smog absorption. Tell: constant hum + arc flicker. |
| **Hop 2** | **Overcharge (3+ Solars chained, or 2 Solars + 1 Eco-Turret / Police Station terminating the line):** The terminal defensive structure's **fire rate doubles** (`interval × 0.5`) while ≥3 nodes stay alive and within 6 tiles each. Turret barrel glows white-hot with heat shimmer. |
| **Hop 3** | **Arc Discharge (LAW synergy):** An Overcharged turret bullet that strikes a target carrying the **Wet** status (standing in Acid Rain, Gaia Bloom mist, or Cryo-shatter puddles) forks **Chain Lightning** to up to 3 nearest enemies within 5 tiles, at `δ = 0.6×` per fork — i.e. fork damage `0.6 ×` bullet damage, and *each subsequent fork decays again*. Wet status is consumed on fork. |
| **Payoff** | A 5-node ley-line with a Police Station terminal during Acid Rain: doubled laser cadence + 3-target forks at 60% damage = ~2.8× effective DPS *against wet clumps only*. It is an area-denial engine, not a single-target buff. |
| **Decay Factor** | `δ = 0.6` (arc fork). Grid fire-rate doubling applies once, never per extra Solar (hop 2 saturates at 3 nodes; panels 4–5 only add redundancy, i.e. survivability — deliberately making greedy overbuild a *defense* choice, not a DPS choice). |
| **Visible Tell** | Golden arcs across the base, white-hot turret barrels, a rising electrical hum in the audio mix, and forked mini-lightning on every hit. At night/tinted events the base looks like a Tesla coil. **Bounty ping (C2) fires at 4+ nodes.** |
| **Counterplay** | ① **Shoot the middle panel:** Ley-line is a *series* circuit — destroy one node and both halves drop back to hop 1 or 0. Panels are only `220 HP`. ② **Don't fight in the rain:** stay dry and hop 3 never triggers; force the engagement away from their grid. ③ **Seed-Mortar the grid:** mortar AoE (2 tiles) clips clustered panels; a Bramble Sapling (Chain 3) sprouting inside the line reroutes their own chain into rooted chaos. ④ A Koschei's-Duck-class cryptid will *eat one arc node and flee* — living-world counter (Loop 3). |

---

### Chain 2 — The Pyro-Sequester Paradox (Thermostat Exploit) 🌡️🔥

**Concept:** Weaponize the climate *deliberately*: burn the world to bait the boss, then flash-cool it at the perfect moment to bank a 4× harvest. Arsonist arson-investigator combo in one Sprout.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Spike **local Fever**: burning Biomass at a Cursed Relic brazier, letting Brutes chainsaw a dense rival tree-line, or *failing to trim* your own overgrown grove pushes the local micro-climate past **23.5°C** (global may still read cooler — micro-climates use a 16-tile radius local ± up to 4°C overlay on the global lag). |
| **Hop 1** | **Fever Bloom:** At local `≥ 23.5°C`, moisture + heat breeds **Mutant Spore Blooms**: fungal patches on wood that spawn volatile spore-pods. Spore-pod burst = small poison AoE + **Fever +0.5°C** locally (self-feeding, so C1's `δ_env = 0.85` applies each cycle — the fever spike plateaus, it cannot run to Catastrophe alone). |
| **Hop 2** | **Bait the Iron-Tooth:** Lumberjack pathing gains a heat/destroyable-biomass weighting at Fever — Brutes and the CEO Polluter drift toward the *hottest, densest* flammable area. A Pyro player deliberately parks Fever over a **rival's** base; the wave director's next Brute/Mech spawn targets *their* turret line. |
| **Hop 3** | **Flash-Cool (the heist):** While the enemy base is being chewed, pop a **Golden Eco-Shrine's active: Gaia Surge** (new active on the shrine, gated by GROVE pips) — instant local `-6°C` in an 8-tile aura + Gaia Bloom rains for 5s. Temperature slams from 23.5°C to < 18°C: **Gaia Bloom** triggers in your zone. |
| **Payoff** | **4× harvest yield** on all wood/biomass gathered inside the flash-cooled Bloom aura for its 5s window — a burst of roughly 20–40 wood-equivalents if pre-positioned (trees already chopped to half, shrine at center, route planned). *Plus* whatever the boss stole from your rival's corpse of a base (lootable rubble, Chain 5). |
| **Decay Factor** | `δ = 0.6` on the *income* chain: the 4× harvest applies to the first tree, 2.4× to the second tree chopped within the window, 1.44× on the third (harvest multiplier decays per consecutive harvest inside one Bloom — reward the *tightest* routing, not AFK-in-aura). The Fever side decays via C1 (`0.85` per spore cycle). |
| **Visible Tell** | Local heat **shimmer + orange-red vignette** on-screen for anyone inside the Fever zone; spore-pods glow sickly chartreuse and pop audibly; the Gaia Surge itself is a screen-wide white-green flash visible across a quarter of the map. The counter-window is the tell itself: rivals *see the shrine charging* (a golden ring fills over 2s before Surge fires). |
| **Counterplay** | ① **Kill the shrine before the Surge completes** (2s channel, shrine is loud and glowing — it's a 400+ HP structure, but Brutes are *already in the area eating things*). ② **Cold-War denial:** a rival Eco-Turret with TECH2 cooling arrays drags local Fever down 1°C/s, poising the paradox. ③ **Don't take the bait:** at 23.5°C the *defender* can see their own Fever vignette and preemptively evacuate/repair or *deliberately stay cold* by not over-planting dense flammable groves near their turret line (structural counter: interleave Fire-Break clearings). ④ **Reflect the boss:** knock-surf a Brute (Chain 5 tech) *back at the Pyro's* own shrine. |

---

### Chain 3 — The Offensive Terraforming Loop (Mortar → Grove → Vine) 🌱➡️🧱

**Concept:** Combat *is* landscaping. Every mortar shell is a seed; every seed near a wall becomes a trap; every trap feeds your economy. You fight over ground the fight itself is growing.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Seed Mortar shell lands on **open ground or on a wild/young tree** — the existing `MORTAR_SAPLING_CHANCE = 0.25` sprouting rule, now *visible and aimable* (shell trailing green motes, sprout erupts with a soil-spray burst 0.5s after impact). |
| **Hop 1** | **Overcharged Sprout:** If the mortar is inside a Ley-Line (Chain 1 hop 2) or GROVE-2 aura at fire time, chance rolls `0.25 → 1.00` and the shell sprouts **two** saplings (clump). |
| **Hop 2** | **Bramble Mutation:** Any Sapling within **3 tiles of a Poison Thorn Wall** (yours or an enemy's — walls mutate whoever's flora is nearby) instantly mutates into a **Bramble Sapling**: dark-purple bark, thorned canopy. |
| **Hop 3** | **Rooted Aggression:** Bramble Saplings are *hostile flora*: any enemy (or Lumberjack) that attacks, chops, or sprints within 1.5 tiles gets **rooted 0.8s + 1 poison stack**. Chopping a Bramble yields *biomass* instead of wood (feeding Chains 4/7). Bramble Saplings mature into Bramble Trees that spit thorns at Lumberjacks autonomously. |
| **Payoff** | Denial + economy: a 4-shell barrage behind an enemy's own wall-line converts their safe harvesting corridor into a rooted, poison-ticking no-man's-land — while the biomass they must now chop out of it *feeds your* chains. Territory painted by ballistics. |
| **Decay Factor** | `δ = 0.5` on *ecological* output: each generation of sprouted flora passes `0.5×` of its mutation charge — a Bramble Sapling sprouted *from* a Bramble Tree's own thorn-spit is a half-strength Bramble (0.4s root, 60% thorn damage), so corridors can't endlessly self-seed into an impassable map. AoE sprout pairs each carry 0.7× strength. |
| **Visible Tell** | Mortar shells trail green motes when charged; Bramble mutation is an audible *crack-hiss* + purple-black color shift visible at range; rooted victims show thorn-vines gripping their feet. Enemy groves literally turn purple in front of them — the terraforming is the taunt. |
| **Counterplay** | ① **Burn the corridor:** any fire/Fever source (Chain 2 tech, Brute AoE) clears Brambles at `2×` speed (dry tinder). ② **Wall placement discipline:** don't build Thorn Walls adjacent to wild tree lines — the mutation is symmetric, your own wall can be hijacked into *their* Bramble farm. ③ **Ranged cleanup:** Police drone lasers and turret bullets pop saplings in one hit (they're `20–35 HP`) — a LAW-heavy rival sterilizes the ground. ④ **Walk, don't sprint:** roots only grab sprinters and attackers — walk out (deliberate anti-speed-demon, Pillar 5). |

---

### Chain 4 — The Domino Timber Cascade (Ancient → Vine → Shrapnel → Overgrowth) 🌳💥

**Concept:** One axe swing detonates into a base-wrecking chain reaction — the "physics goblin" signature moment that makes kill-cam clips.

| Field | Spec |
| :--- | :--- |
| **Trigger** | An **Ancient World Tree** (or Golden Shrine's tree) falls — final chop, mortar kill, or Brute smash — and its 2-tile-wide trunk crashes onto a **Vine/Thorn Wall** (deliberately planted in the fall line; the falling-tree direction is aimed by which side the killing blow lands on — a real felling-skill mini-game, mirrored from the reference game's feel). |
| **Hop 1** | **Wall Shatter:** The impact shatters the wall into a **360° thorn shrapnel burst**: 12–18 physical shards, 2-tile radius, each shard `0.5 × wall-remaining-HP / 10` damage + knockback impulse `moveBy` (so the burst *throws* everyone). |
| **Hop 2** | **Mass Poison:** Every sharded target gains a **Poison stack** per shard hit (stacks decay 1/2s). Poisoned targets emit green drips — visible contamination state, the *wet-like primer* for Chains 1/7. |
| **Hop 3** | **Bio-Engineer Overgrowth (EVOLUTION synergy):** A player evolved to **Bio-Engineer** (GROVE-3 class path) standing in the cascade converts each nearby poison stack tick into `0.6×` healing for *themselves and allied flora* — and each healed Sapling within 8 tiles gains +1 instant growth stage. The cascade waters your own grove. |
| **Payoff** | A single felling in a contested wall-line: ~80–140 AoE damage, 6+ poison stacks on a clumped push, a knocked-back scatter that breaks their formation into your turret arcs, and your wall of saplings instantly maturing into tree cover. Defensive economy built out of their aggression. |
| **Decay Factor** | `δ = 0.6`: shard damage → poison stack (0.6× shard) → Overgrowth heal (0.6× the tick) → growth-stage bonus (0.6× the heal, floored at 1 point per C1 floor rule — then the chain visibly *fizzles* with a green spark). One tree, one cascade, one wave of echo. |
| **Visible Tell** | The falling tree has a full 1.2s telegraph (cracking sound, canopy shake, directional lean); the wall glows deep green as it "charges" the cascade; shards are visible white-green splinters with trails; Bio-Engineer heal aura is a pulsing verdant ring. Anyone who knows the game is already *sprinting* at the crack sound. |
| **Counterplay** | ① **Dodge the fall line** (1.2s is generous — this is a skill gate, not a hitbox trap). ② **Don't clump behind your own walls** vs. a Bio-Engineer with an Ancient nearby — formation discipline. ③ **Chop the wall first**: the cascade needs *both* components; a LAW drone or turret strips the Vine Wall safely from range. ④ **Ranged felling denial:** kill the Ancient's last HP with a mortar bullet instead of melee and the fall direction is random (no aim) — denies the aimed setup. |

---

### Chain 5 — The Guild-Bribe / Pied-Piper Exploit (Boss Kiting) 🐀👑

**Concept:** You can't kill the CEO, but you can *deliver* him. Aggro manipulation as a weapon; the boss is a slow, 3000-HP missile you aim at other people.

| Field | Spec |
| :--- | :--- |
| **Trigger** | Generate **Noise**: structure-spam (5+ builds in 8s), Cursed Relics' active curses, or deliberately leaving flammable stockpiles burning — all emit an aggro ping on the wave director's targeting layer (visible to the piper as a widening red ripple in their audio/haptics, and *audible* to everyone as literal noise). |
| **Hop 1** | **Contract the Wave:** The next Chainsaw Brute / Mech / CEO Polluter spawn weights toward the noisiest flammable sector — which you have sited on the *approach path* to a rival's base. |
| **Hop 2** | **Knock-Surf the Handoff:** Stand in the path; when the Brute's AoE smash winds up (1s tell), **Dash INTO the shockwave** at the right tick — the `moveBy` impulse *adds* to your velocity instead of knocking you back (Physics-Lawyer move #3 from Pillar 1). You knock-surf at 480+ u/s, and critically the **boss re-targets whatever you surf past** — you're dragging a wrecking ball on a leash. |
| **Hop 3** | **Surf-by Delivery + Rubble Looting:** The Brute/CEO's smash lands on *their* turret line / walls; destroyed structures drop **lootable rubble piles** (wood + biomass + a chance of Carbon Credit shards) that *anyone* — including you, arriving at 480 u/s — can grab first. |
| **Payoff** | Their turret grid deleted by their own wave budget; you extract 30–80 wood-equivalent + credits from the rubble; the boss (still alive, still aggroed *there*) keeps chewing. Tempo theft, zero risk of the kill-credit — the ultimate non-combat PvP. |
| **Decay Factor** | `δ = 0.65` on **aggro persistence**: every 2s the piper isn't re-emitting noise or in smash range, the boss's lock on the delivered target decays 35% per tick-window — by ~6s it re-evaluates to the *actually* loudest source (which might be the smashed base's alarms — usually is: a nice emergent self-sustain, but C1 applies so it settles, not loops). Rubble value also decays `0.7×/10s` — loot fast or the forest reclaims it. |
| **Visible Tell** | Pied-Piping is *extremely* loud: the noise ripple is a visible expanding red ring from your structures; the boss has a golden tether-line to its current lock-on target visible to all; rubble glows amber. Rivals *see the leash being handed to them*. |
| **Counterplay** | ① **Silence the piper:** kill or mortar the noise sources (spammed structures are cheap HP). ② **Break the leash:** stand still and quiet — the 35% decay window is short; hugging a Solar grid's hum can even *mask* your own noise signature (inverting Chain 1's tell into camouflage, at 1 node only). ③ **Feed the boss back:** LAW players can Cryo-net the Brute mid-surf (Chain 6) to root *it*, and the tether snaps to the frozen noisiest target — the piper. ④ **Rubble tax:** a defending Eco-Turret auto-collects rubble in its radius before looters arrive (TECH-2 pip). |

---

### Chain 6 — The Cryo-Net Debt Prison (LAW + Cryo economy) ❄️⛓️

**Concept (original #1, Energy + Cryo + Carbon Credits):** SWAT drones' cryo-nets don't just slow — they *freeze and hold* targets in a debt of kinetic energy that the LAW player can later spend. Cold as a battery; crime as a business.

| Field | Spec |
| :--- | :--- |
| **Trigger** | A SWAT drone (LAW-1 upgrade path) fires a **Cryo-Net** at a target already carrying ≥1 **Wet or Poison stack** (primed by Chains 1/2/4). Netted targets take the existing `CRYO_SLOW_FRACTION 0.40 / 1.5s` — but on a *primed* target the net **flash-freezes**: full 1.5s **root** instead of slow, and their *momentum at freeze-time* is banked. |
| **Hop 1** | **Kinetic Debt Ledger:** Each frozen target's banked momentum (speed × mass, Lumberjacks are heavy) is credited to the LAW player's Cryo Capacitor: a **momentum-debt meter** shown as frost-runes filling on their Police Station. |
| **Hop 2** | **Cold Judgment (the spend):** The LAW player triggers **Cold Judgment** — all stored debt converts at `δ = 0.55×` into: (a) a radial **shatter-burst** from the frozen statue (re-applying the momentum as a radial shove to everyone near the statue — including the frozen victim's allies who came to help), and (b) **Carbon Credits** at a flat exchange (debt × 0.55 / 10, max ~12 credits per full capacitor, hard-capped). Lumberjack kinetic debt pays *double* credits (heavy criminals). |
| **Hop 3** | **Credit Funnel:** Those Carbon Credits are exactly the currency of the 3×3 side-box tech pips — the LAW player is literally **funding their tech tree by policing the battlefield**: freeze a Brute (Chain 5 synergy: a frozen Brute's tether debt *pays out to the netter*, punishing Pied-Pipers), shatter it, buy LAW-2, stronger nets... |
| **Payoff** | Area control + snowball-legal economy: a skilled netter in a hot lane banks 8–12 credits/min *from other people's violence*, not their own farming — the pacifist-capitalist build. |
| **Decay Factor** | `δ = 0.55` (momentum→damage/credit conversion); the tech-funnel hop applies C1's `δ_env = 0.85` because the credits *refuel the netting apparatus itself* — the prison funds itself at 85% efficiency per cycle, so a fully self-sustaining net economy takes ~4–5 warm-up cycles and never escapes the ceiling. |
| **Visible Tell** | Frozen statues are obvious (ice-blue, motionless, cracking sounds); the LAW player's station accumulates *visible frost-rune lights* (a public meter of how dangerous their judgment burst is); the shatter has a 0.8s frost-then-crack telegraph. **C2 bounty ping at 3 simultaneous frozen statues.** |
| **Counterplay** | ① **Don't fight wet near a SWAT grid** (the primer chain is the counter-weapon — dry players are only slowed, never frozen). ② **Shatter-safe spread:** allies approaching a frozen statue see the frost runes *on the statue charging* and must stay out of the burst radius — the victim's rescue is a positioning test. ③ **Free the frozen:** melee attacks on a frozen ally thaw them instantly (taking the shard hit yourself — a heroic trade). ④ **Kill the ledger:** the meter lives on the Police Station — destroy it and the debt (both the burst and credits) is *refunded to the frozen victims as a thaw burst against the station's own allies*. Poetic. |

---

### Chain 7 — The Biomass Fermentation Bomb (GROVE + Energy + Mutant Flora) 🧫🔥

**Concept (original #2, Biomass + Energy + Grove):** Biomass is usually a niche gate — here it becomes a volatile fuel you *cook*. Ferment overgrown biomass in a Ley-Line-charged grove, and harvest it as a rolling bio-detonation.

| Field | Spec |
| :--- | :--- |
| **Trigger** | A **Bramble Sapling / mutant grove patch** (from Chain 3, or naturally in Fever zones, Chain 2) is chopped → yields **Volatile Biomass** (distinct purple dripping icon, does NOT stack past 10 units — inventory pressure is part of the design). |
| **Hop 1** | **Fermentation:** Stand with Volatile Biomass inside a **Ley-Line grid's aura** (Chain 1, ≥2 Solars) or a Shrine aura: the charge "cooks" the biomass over 8s into **Fermented Spore-Slurry** (one visible 3-slot cooking rig floats above the player — they are a walking chemical weapon and look it). |
| **Hop 2** | **The Toss:** Throwing the Slurry (E-throw, 6-tile arc, gravity) creates a **Bloom-Boom**: a 3-tile Gaia-Bloom-grade spore explosion that (a) applies 3 Wet + 2 Poison stacks, (b) *sprouts 2 Bramble Saplings* (Chain 3 loop closes), and (c) dumps raw **Energy** (10 units, at `δ = 0.65×` → 6.5) into any Solar the goop splashes — bio-battery tech. |
| **Hop 3** | **Grove Cascade:** The Wet stacks prime Cryo-freeze (Chain 6) or Ley-Line arcs (Chain 1 hop 3); the fresh Brambles prime the Terraforming loop; the energy burst can instantly re-fire the mortar that sprouts more saplings... the Bomb is the **hub chain** — the deliberate "everything connects here" node of the whole circulatory system. |
| **Payoff** | One 8-second cook + one throw = AoE debuff field + territory seeding + grid refuel + primers for two other chains. It's the combo-currency of the game: low raw damage (~35), massive *optionality*. |
| **Decay Factor** | `δ = 0.65` across every outbound hop (energy, stacks, sprout strength — all 0.65×). Volatile Biomass itself *decays in inventory*: unfermented units rot at 1/10s (δ = 0.7 inventory decay), so you cannot hoard the trigger — cook or lose it. This rot **smells**: audible/visible green stink lines — Pillar 5 tell built into the resource itself. |
| **Visible Tell** | Cooking rig glow + burbling audio (very audible, 8s of loud "I'm doing something"); thrown slurry is a huge purple gob with a trail; the Bloom-Boom is a chartreuse flash visible map-wide; a carrying player drips visibly and *anyone who's died to it once* knows the drip on sight. |
| **Counterplay** | ① **Interrupt the cook:** any damage to the cook-chef cancels fermentation and *drops the volatile biomass on the ground* (now it's a lootable hazard for both sides — hit them, steal it, or leave it to rot). ② **Cleanse the goop:** fire/Fever clears spore-fields (consistent with Chain 3's fire counter — one counter-language for all flora tech). ③ **Don't clump on the drip**: the throw is 6 tiles, gravity-arc, aimable-dodgeable; it's a grenade with a lob, not hitscan. ④ **Bounty:** C2 fires hard — carrying fermented slurry pings the board (a walking objective). |

---

### Chain 8 — The Golden Goose Ransom (Shrine Economy + Credits + Kidnap) 🪿💰

**Concept (original #3, Carbon Credits + Shrine + movement tech):** The Golden Eco-Shrine doesn't just passively print credits (`SHRINE_CREDITS_PER_SEC = 2.0`) — it can be **stolen mid-egg-lay**. High-speed "Goose-carrying" heists where the *slowest, most exposed* player on the map becomes the richest target: a self-baling anti-snowball machine disguised as a heist minigame.

| Field | Spec |
| :--- | :--- |
| **Trigger** | A Golden Shrine's **Golden Egg** timer completes (every 45s of alive-uptime, shrine announces with a triple chime + a golden egg physically appears *on top* of the shrine). First player to touch the egg picks it up — **including enemies of the shrine's owner.** |
| **Hop 1** | **The Goose Carry:** The egg-carrier gains `+2 credits/2s` while carrying (the goose keeps laying — but the *owner* gets nothing). Carrier is **encumbered**: walk-speed only (no sprint, no dash — knock-surf *impulses still work*, which is the skill loophole: Physics-Lawyers move #2), and cannot build or use the hotbar. They're a slow loud vault with legs. |
| **Hop 2** | **The Ransom Split:** If the carrier delivers the egg to *their own* shrine/portal, they bank the accumulated credits **+ a 15-credit bonus**. If the carrier is killed, the egg drops at 100% value *and* drops their **Cursed Relic / 20% of their carried wood** (death-loot, Pillar 5: dying costs tempo, never pips). If the *original owner* kills the thief, they reclaim the egg *plus the thief's accrued carry-credits* — theft has a real downside, it's a bet, not a free lunch. |
| **Hop 3** | **The Goose Chase (recursive):** While a goose is loose, the kill-feed runs a public **Ransom Banner**; killing the carrier is worth a Bounty Board payout in Carbon Credits. Multiple players converge; knockback surfing, Cryo-nets (root the slow carrier — trivially), Bramble corridors (Chain 3 — routes pre-seeded by whoever planned ahead *yesterday*) all become chase tech. The egg's 4-minute despawn timer forces engagement. |
| **Payoff** | Up to ~30–45 credits for a successful full-map heist (a side-box pip and a half — meaningful, not game-winning) + the *opponent's* 2/s income shut off for the entire carry (tempo damage worth more than the credits). |
| **Decay Factor** | `δ = 0.6` on **carry accrual**: credits-per-second while carrying compounds as 2 → 1.2 → 0.72 across each 15s carry-window (running *far* pays less than running *smart* — nearby delivery beats greed). Egg value on drop decays `0.7×/30s` on the ground (fights over it must resolve fast, no camping). The Ransom Bounty itself decays `0.5×/minute` (the chase window is the first two minutes, then the world moves on). |
| **Visible Tell** | Everything: triple chime map-wide, golden egg sparkle, the carrier glows gold with a **trail of golden feathers** (visible at 16 tiles), Ransom Banner in the kill-feed, an on-screen compass marker for *all players* pointing at the carrier. This chain is a deliberate **spotlight mechanic** — being the goose is being the ball. |
| **Counterplay** | ① Root/nets/brambles trivially catch a walk-speed carrier (every slow in the game hard-counters it — the counter is *cheap on purpose*, the skill is the thief's routing and body-blocking allies). ② **Bodyguard surfing:** the thief's team can knock-surf *the thief* along (impulses work) — a relay race; counter-counter is killing the surfers, which their team wants anyway. It's a team-fight generator. ③ **Deny your own egg:** owners can smash their own egg for its flat value (sacrifice the bonus to prevent theft — a real decision every 45s in a losing lane). ④ Hide your shrine? Shrines are always minimap-visible — you can't. That's the point. |

---

## 3. Cross-Chain Interaction Matrix (the "Circulatory" view)

The whole system is designed so chains *feed* each other at defined joints (each joint applies the single worst δ, per GDL-1 rule 2):

| Chain ↓ feeds → | 1 Ley-Line | 2 Pyro | 3 Terraform | 4 Domino | 5 Piper | 6 Cryo-Net | 7 Ferment | 8 Goose |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1 Ley-Line** | — | heat from arcs +Fever | Overcharged mortar sprouts | — | arc noise pings aggro | — | **cooks Slurry** | energy zaps carrier |
| **2 Pyro** | Acid Rain = **wet primer** | — | Fever breeds mutants | burns Brambles | **bait wave director** | wet = freeze primer | Fever zones drop Volatile | — |
| **3 Terraform** | Ley-line node sabotage | Brambles are fuel | — | saplings feed Overgrowth | Bramble corridors snare chase | roots carrier | **Bramble = Volatile source** | seeded escape routes |
| **4 Domino** | — | falling trees = local heat | instant-growth on Saplings | — | scattered foes re-aggro | poison primer for nets | poison ticks → Wet? no: Wet from Gaia mist | — |
| **5 Piper** | noise masking (1 node) | — | — | boss smash fells trees | — | **net freezes boss = leash theft** | Brutes smash cooking rigs | bosses chase golden carrier |
| **6 Cryo-Net** | shatter energy → Solar | — | — | shatter = mini-domino | net the piper | — | freeze the chef mid-cook | **net the carrier** |
| **7 Ferment** | goop refuels Solar | spores +Fever | **sprouts Brambles** | — | — | goop = Wet primer | — | goop slows chasers |
| **8 Goose** | credits → TECH pips | credits → GROVE pips | — | — | — | credits → LAW pips | — | — |

**Design intent:** no chain is an island, but no two chains *require* each other. The matrix is upside (mastery), never gate (accessibility). A new player uses zero chains and still plays the 3-second surface promise; a master plays the matrix.

## 4. Decay Factors at a Glance (tuning table)

| Chain | δ (core) | Extra C1 self-feed δ | Why this value |
| :--- | :--- | :--- | :--- |
| 1 Ley-Line | 0.60 | 0.85 (energy→grid) | Forks must feel free but never out-DPS aimed fire |
| 2 Pyro | 0.60 | 0.85 (spore→fever) | 4×→2.4×→1.44× rewards 3-tree routing precision |
| 3 Terraform | 0.50 | — | Ecological spread must be the *slowest* chain (map integrity) |
| 4 Domino | 0.60 | — | One cascade, one echo wave — clip-length, not war-length |
| 5 Piper | 0.65 | 0.85 (alarm sustain) | Leash must hold ~6s: enough to deliver, not to enslave |
| 6 Cryo-Net | 0.55 | 0.85 (credits→nets) | Credits hard-capped; 0.55 keeps shatter sub-lethal |
| 7 Ferment | 0.65 | — (inventory rot 0.7 instead) | Hub chain: efficient connectors, weak payloads |
| 8 Goose | 0.60 | — (bounty 0.5, egg-drop 0.7) | Smart routing > greedy distance; chase resolves in ~2min |

## 5. Acceptance Criteria for Loop 2 (what "done" means)

1. Every chain's Trigger, Hops, Payoff, δ, Tell, and Counterplay specified (✓ above).
2. Every δ ∈ [0.5, 0.7] with self-feed corollary 0.85 applied where output refuels trigger (✓ §4).
3. Every Tell has a *renderable* expression (arc, vignette, feather trail, frost rune) — no "hidden state" tells (✓ §2).
4. Every Counterplay is executable by a *weaker* player with knowledge only (no counter requires a pip investment) (✓ §2).
5. Sim-test hooks identified: each chain must get a `crates/sim` deterministic test asserting the decay bound holds at hop 5 (output ≤ 7.8% of base) and the tell flag is set (→ integration in Loop 5's `00-MASTER-SPEC.md`).

## 6. Open Questions for Loop 2 Review

- **Q1:** Should Wet stacks from Gaia Bloom *mist* (Chain 1 hop 3 primer) apply globally during Bloom, or only in the 8-tile aura? (Leaning: aura-only, keeps Bloom a positive event for its owner.)
- **Q2:** Chain 8's encumbrance bans dash — is knock-surf-by-ally too strong as a workaround? (Leaning: keep it; it costs two players and is counterable by killing the surfer.)
- **Q3:** Does Chain 2's local micro-climate (±4°C overlay) need its own minimap heat layer, or is the vignette enough? (Leaning: vignette + minimap heat blob only when |Δ| ≥ 2°C, to preserve sneaky pyro play.)
