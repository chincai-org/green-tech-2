# Loop 2 — The Secretly Masterable & Competitive Layer

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Input:** `docs/design/01-DIAGNOSIS-AND-PILLARS.md` (Pillars 4 & 5)
**Status:** Draft — Feeds `02-CHAIN-MECHANICS-AND-MASTERY.md`
**Design role:** Senior Competitive Game Designer
**Golden rule inherited from Pillar 5:** *Power is loud and self-endangering; mastery is invisible until it detonates.* Every system below has a visible tell and a lethal counter.

---

## 0. Design Intent — "The .io Game That Hides a Fighting Game"

Casual players (`< 5` hours) must never feel the systems below. They see: a cute Sprout, chop, plant, build, level up, kill Lumberjacks, buy a skin. The HUD they know stays **pixel-identical**.

Competitive players (`50+` hours) discover a second game: an eco-chaining movement fighter with build orders, territory geometry, bounty economies, and an MMR-lite ladder that never sells power.

**The one-sentence pitch:** *"Combo ranks in the corner, ley-lines in the ground, bounties on your head, and a match summary that tells you exactly why you lost."*

All multiplier math is anchored to existing sim constants (`XP_PLANT: 18`, `XP_HARVEST: 35`, `XP_KILL_SPROUT: 100`, `KILL_XP_VICTIM_PROGRESS_FRACTION: 0.25`, 30 TPS) so this doc compiles against the real economy, not a fantasy one.

---

## 1. The Hidden Style Layer — Eco-Combo Rank (`D → C → B → A → S → SSS`)

### 1.1 What counts as a "verb"

A **Style Verb** is any discrete, *deliberate* game action that has a skill-checking timing or aiming component. Passive income, standing in an aura, or holding `E` on the same tree twice does **not** count. The verb registry (extensible per class evolution):

| Tier | Verbs |
| :--- | :--- |
| **Harvest** | `Chop` (melee connect on tree/structure), `Crit-Chop` (Lucky crit), `Mortar-Hit` (seed mortar direct impact on enemy or terrain), `Domino` (tree/structure collapse that damages ≥ 1 other entity) |
| **Move** | `Grove-Glide` (build-cancel momentum, Pillar 1), `Knock-Surf` (riding an impulse > 2 tiles), `Wall-Slam` (knockback target into geometry, crit) |
| **Defend** | `Parry` (deflect a projectile within its final 150 ms window — Pillar 1 combat tech), `Slow-Cleanse` (Dash out of Cryo/Thorn slow) |
| **Control** | `Snare-Catch` (enemy enters your Vine Snare), `Fever-Bait` (climate event triggers while ≥ 1 enemy is inside your local micro-climate zone) |
| **Payoff** | `Kill` (PvP or boss/Lumberjack elite), `Boss-Redirect` (boss pathing changes target due to your aggro action) |

### 1.2 The 6-second chain window

- Landing a new verb starts/refreshs a **6.0 s** chain window (180 ticks at 30 TPS). The window is generous for casual flow, tight enough that two Chops on the way somewhere don't accidentally rank you up.
- **Distinct-verb requirement:** repeats of the *same* verb within one chain extend the timer but **do not increase chain count** (they add a tiny `+0.02×` "rhythm bonus" instead, capped at `+0.1×`). This forces *diversity* of play — the point of Pillar 2's recursive engines — rather than spam.
- Chain length `N` = number of distinct verbs since the window opened. Multiplier:

```
multiplier = 1.0 + 0.15 * N_distinct   (hard-capped at 3.0×)
rank        = D (N=1) → C (2) → B (3) → A (4) → S (5) → SSS (6, all distinct)
```

| Rank | N | Multiplier | Threshold to *show* UI |
| :--- | :--- | :--- | :--- |
| D | 1 | 1.00× | never shown |
| C | 2 | 1.15× | never shown |
| B | 3 | 1.30× | **corner badge fades in** |
| A | 4 | 1.60× | badge + soft chime (WebAudio, 6 dB under SFX bus) |
| S | 5 | 2.20× | badge + thin emerald ring around the Sprout's feet |
| SSS | 6 | 3.00× | broadcast (see 1.5) |

### 1.3 What the multiplier applies to

- **XP** on kill/harvest/build/plant gains earned *while the multiplier is live* (server-authoritative, part of the 30 TPS snapshot so it's deterministic and anti-cheat-proof).
- **Carbon Credit ticks** granted during the window.
- It does **not** apply to: Wood/Biomass drops (raw material stays flat — no infinite-resource engines), cosmetic drops, or Almanac feats (those must be earned "clean" for prestige integrity, Pillar 4).

### 1.4 The casual-invisibility rule (UI spec)

- The combo badge lives at the **bottom-right corner** (`140×44 px` zone), the only HUD quadrant with no existing element at 1280×720 — zero bounding-box overlap with the 9 protected HUD elements in the playtest gate.
- It renders **nothing below B**. A new player can play 50 hours and never see it.
- At B it is a small muted-wood corner badge: rank letter + `×1.30` + a hairline 6 s drain bar. No numbers fly out of enemies, no screen flash, no audio until A.
- **Settings escape hatch:** "Style Meter: Full / Minimal / Off" in the Options modal. Minimal shows only S+; Off is identical to sub-B behavior. This protects streamers and accessibility (motion/ADHD sensitivity) without hiding the mechanic from learners who *want* it.

### 1.5 SSS — "LESHY'S AVATAR"

- Reaching SSS (6 distinct verbs, live chain) triggers a **map-wide broadcast** in the kill/event feed: `⚡ {Player} became Leshy's Avatar` — this is the self-endangering tell mandated by Pillar 5.
- **Aura:** a faint golden-emerald aura (particle shader pass on the Sprout sprite, ≤ 15% screen-space coverage, no bloom on low settings). Visible to all players — it is a *beacon*, not a flex. lasts until the chain breaks.
- **Bounty value doubled:** while SSS-active, the player's head is worth **2× bounty** (see §3) and bosses gain a `+25%` aggro pull toward them. The Avatar is hunted the moment they ascend. Counterplay: bait an SSS player into over-extending into a Vine Snare (they are mid-chain, committed, and speed-stacked).
- Chain break conditions: window expiry, death, or being `Slow-Cleanse`-denied (a successful parry *against* the Avatar drops them one rank — parries are the anti-style weapon, mirroring fighting-game counter-hits).
- Match-level cap: max 3 SSS broadcasts per player per match for the feed (spam protection), but multiplier mechanics run unbounded.

### 1.6 Server-side determinism note

The full verb chain (verb id, tick, actor) is computed in `crates/sim` as part of the authoritative tick — the client badge is a *projection* of server state, never client-declared. Chain state serializes into the existing snapshot struct (1 byte rank + 2 bytes chain timer), so the golden determinism test and headless arena keep passing with chain logic active.

---

## 2. Territory Resonance & Ley-Line Geometry

### 2.1 Thesis: *where*, not *how much*

Diagnosis §1.1 identified the disease: a 200×200 map with 750 trees and zero spatial tension. The cure is not more buildings — it is **geometric bonuses** that make `5` well-placed structures out-perform `25` scattered ones, and that are **readable on the minimap** so fights concentrate at meaningful ground.

Ley-lines are a *derived* layer: the tile grid already exists; ley-lines are simply a function of structure adjacency patterns. No new map generation, no new resource — pure rules on existing entity placement, fully deterministic.

### 2.2 Resonance shapes (launch set)

| Shape | Buildings | Effect (radius in tiles) | Counterplay tell |
| :--- | :--- | :--- | :--- |
| **Solar Triangle** | 3 Solar Panels, vertices ≤ 18 tiles apart, near-equilateral (each angle ≥ 50°) | **Resonance Field:** interior tiles get `+60%` energy regen and `+1` overcharge stack on turrets. Interiors glow faintly on the owner's screen only | Enemy sees a faint "wire" outline between panels when within 12 tiles |
| **Killbox Choke** | Vine-Wall line + Cryo-Police + Poison-Tree within 6 tiles, covering a corridor ≤ 3 tiles wide | Slow-stack synergy: Cryo slow refreshes Vine snare, Poison DoT `×2` on snared targets. Effective corridor DPS ≈ 2.4× sum of parts | Chokepoints are static and visible — mortars and Domino tree-collapses crack them from range |
| **Grove Ring** | ≥ 6 trees of any stage planted in a ring ≤ 10 tiles across, containing a Shrine or Solar | Interior trees gain `+1` growth stage advance and `+20%` harvest crit chance; interior is a **camouflage zone** during Smog Haze/Gaia Bloom (Pillar 3 link) | Ring trees sway in a synchronized pattern — observant raiders spot it |
| **Mortar Spider Web** | 2+ Seed Mortars within 8 tiles of each other | Volley sync: alternating fire creates walking sapling-sprout barriers (offensive terraforming from Pillar 2) | Mortars have always-visible firing arcs |
| **Bastion Cross** | Eco-Turret at the center of a 4-wall cross | Turret gains `360°` arc but `−25%` range | Big, loud, invite for boss-baiting |

### 2.3 Rules that keep geometry honest

1. **Overlap decay (Pillar 2's law):** two intersecting Resonance Fields take the better one; effects never stack across the *same* shape. Multiplier of absurdity comes from chaining *different* shapes, not duplicating one.
2. **Exposed power nodes:** every Resonance Field's *weakest* vertex is highlighted on the enemy's minimap as a pulsing node — destroy that one building and the whole field collapses. This is the loud-power tell (Pillar 5) and creates dive targets instead of grind targets.
3. **Soft cap, not hard cap:** the 4th+ instance of any one shape type gets `0.5×` effect (matching chain-decay constants), so spamming Solar Triangles plateaus — you must *diversify*.
4. **Anti-wall-fun rule:** no resonance shape may fully enclose a spawn point or map-edge choke; the tile-occupancy index (already in `crates/sim`) rejects the last placement with a diegetic "the forest refuses" shimmer.

### 2.4 Minimap as the competitive canvas

The existing 200×200 minimap gains an optional "Ley" overlay (toggle `L`, default ON for players above level 15 account-wide, OFF below — invisibility for casuals again):
- Your resonance shapes: soft emerald fills.
- *Enemy* shapes: only visible when a node is inside your current viewport or a teammate/you damaged any vertex in the last 10 s. No free wall-hack intel; scouting is a verb.

### 2.5 Why this fixes the diagnosis

- Spatial tension: forests, chokes, and triangles are worth fighting *over* — the map stops being uniform wallpaper.
- Snowball damper: geometry is legible and fragile (one weak vertex), so the leader's engine is visible and raidable; the mechanic that makes you strong paints the target on you.
- It reuses the positional auras already latent in `config.rs` (Solar grid, speed auras) — the "circulatory system" upgrade, not a new organ.

---

## 3. High-Stakes Bounty & Extraction Tension

### 3.1 Death drops (the extraction economy)

On death, a Sprout drops as shiny ground loot (data-driven from existing entity inventory — no new persistence):

| Dropped | Kept |
| :--- | :--- |
| **30%** of carried Carbon Credits | Remaining 70% Carbon |
| **Your active Relic** (Leshy's Curiosities, Pillar 4 — always drops, 1-slot) | — |
| **40%** of Wood & Biomass (as glinting bundles, magnet radius 1.5 tiles, despawn 45 s) | Remaining 60% Wood/Biomass |
| — | **All 3×3 Tech Pips** — permanent for the match |
| — | Structures, planted trees, class evolution, XP/level |

**Design rationale:** the diagnosis says death currently costs nothing (`3s` respawn, zero drop). But full loot-drop would be brutal for casual `.io` flow. The split is the answer: *tempo and pocket economy are at stake; the strategic build (pips, base, level) never resets.* A death is a raid opportunity for the killer and a setback, not an erase. Respawn stays fast (3 s) so the pace never becomes battle-royale-campy — the tension comes from the *loot on the ground*, not from spectating.

- Loot bundles are FFA (anyone, including bots, can grab). If the victim returns within 45 s, their own bundles glow brighter to them (sentimental magnetism, `2.0` tile radius) — the "run-back" micro-drama from extraction games, compressed into `.io` timescales.
- The Relic drop is the crucial theft loop: relics are the rule-benders, and killing their holder is the only way to take one. This is the engine of the bounty economy.

### 3.2 "Koschei's Most Wanted" — dynamic bounty escalation

A single server-side bounty ledger (deterministic, in `crates/sim`), visible on the existing **Bounty Board** UI:

- **Bounty value accrues from heat, not kills alone.** Heat sources:
  - Killing the current top-3 leader or any SSS-active player: `+heat` large.
  - Holding a **cursed relic** (Pillar 4's cursed bargains): `+heat` per second while carried.
  - Destroying an enemy Resonance node: `+heat` medium (raiders get painted).
  - Redirecting a boss into a rival base (Boss-Redirect verb): `+heat` large, delayed 10 s (sabotage tell).
- **The pulse:** any player whose heat crosses the tier thresholds gets a **minimap pulse** — a slow crimson ripple emanating from their last known position, updating every 3 s. It is *approximate* (± 6 tiles) so hunted players can juke, and hunters must actually scout. (Tell + counter-tell, Pillar 5.)
- **Escalation tiers:** `Wanted (50 heat) → Hunted (150) → Koschei's Most Wanted (400)`. Most Wanted adds: `+1` Lumberjack wave slot that paths to *you* (the world itself joins the manhunt — PvE as a PvP pressure tool), and your bounty is claimable by anyone (bots included — the 24-player lobby's Farmer/Raider AI gets a `bounty_priority` target override).
- **Claiming:** killer receives the bounty in Carbon Credits (modified by their live combo multiplier — chaining into a bounty kill is the S-rank money play). Dying to PvE while Most Wanted scatters the bounty to the ground as bundles — everyone converges on the drop.
- **Decay:** heat decays `−10%/min` when idle; bounty tiers never affect stats, HP, or income — *only visibility and targeting*. No player is ever stat-weakened for playing well (anti-frustration) and never stat-boosted (anti-P2W symmetry: bounties are intel, not power).

### 3.3 Extraction tension without an extraction mode

There is no "extract and leave" — `.io` lobbies are continuous. The *tension* is carried by three compressed loops instead:

1. **Micro-extraction (every 30–90 s):** "I'm carrying 300 Carbon + the Firebird Feather — do I bank it at my Grove Ring shrine (deposit = safe, converts to pips) or push for one more kill?" Shrines become bank/commit decision points — this is the *real* extraction decision, repeating.
2. **Bounty banking:** claiming a big bounty spikes *your* heat; you must choose to spend it immediately (tempo) or walk it home (risk).
3. **Relic hot-potato:** cursed relics escalate heat over time — holding the rule-bender is a countdown to being hunted, a built-in decay so no one sits on power.

---

## 4. Speed-Evolution & Build-Order Optimization (Competitive Openers)

Class evolution gates exist at levels 5/10/15 (per `DESIGN.md`); the following openers are *timing routes* to those gates, expressed in match minutes. These are intended to be discovered, shared, and countered — the mind-game layer. All numbers are anchored: level 5 costs ≈ 900 XP cumulative (from existing XP table), which at `1.0×` multiplier means ~ 8 min of casual play — but the openers below accelerate via multiplier & resonance math to hit it in **~2:15**. That gap *is* the reward for mastery.

### 4.1 Opener A — *2:15 Level 5 Stalker Rush* (aggression)

- **0:00–0:30:** Sprint to the nearest dense wild-tree cluster (≥ 8 trees within 6 tiles — scout during spawn slide-in). **Crit-Chop rhythm:** tap `E` on the 0.5 s cooldown boundary, aiming crits (Lucky layer) — `Chop → Crit-Chop` counts as 2 distinct verbs immediately.
- **0:30–1:00:** `Chop → Grove-Glide` between trees (build-cancel the free sapling to convert chop momentum into travel — Pillar 1): chain stays live while you *reposition*. First `B` badge ≈ 0:45. Bank 12 Wood.
- **1:00–1:45:** Place a **Vine Snare** on the contested tree cluster's exit (killbox-lite, one building). Lumberjack wave spawns → `Chop → Knock-Surf` a Lumberjack into your snare → `Snare-Catch` → `Kill`: 4-verb chain, A-rank, `1.6×` on `XP_KILL_LUMBERJACK: 65` → 104 XP per jack.
- **1:45–2:15:** Two jack kills + harvest chain hits 900 XP → **Level 5 class evolution** before the first Brute wave. You are now an apex predator while the lobby is still farming saplings.
- **Weakness (counter-build):** zero base, zero pips, nothing banked. A single Vine Snare reversal (their snare, your rush) or an early parry-capable player deletes you — and you drop 40% Wood + no relic, at 2:15. High risk, high tempo.

### 4.2 Opener B — *Eco-Turtle Ley-Line* (economy/positioning)

- **0:00–1:30:** Walk (don't sprint — energy conservation) to a **pre-scouted triple-point**: a map choke near a wild forest with equilateral-eligible flat ground. Plant 6 trees ring first (Grove Ring: crit harvest +`20%`), chop inside it.
- **1:30–3:00:** Triangle the 3 Solars (Resonance Field: `+60%` energy) → overcharged Eco-Turret at the field's *strong* vertex; hide the weak vertex inside the Grove Ring camouflage.
- **3:00–5:00:** First **GROVE pip**, bank Carbon at the shrine every 60 s (extraction micro-loop), let Gaia Bloom mutate the ring (Pillar 3), and spike local Fever to bait the 5:00 Bulldozer Mech *toward the choke you've killboxed* — `Boss-Redirect` verb, big heat, but the Mech dies in your killbox → `XP_KILL_BULLDOZER: 400 × multiplier`.
- **5:00–8:00:** Level 10 mid-evolution with 5+ pips. Convert economy lead into LAW-branch bounty hunting (your resonance intel makes you the best bounty tracker on the map).
- **Weakness:** loses tempo races to Stalker Rushers (they hit Level 5 at 2:15 while you're Level 3); relies on opponents not mortar-sniping the exposed Solar vertex.

### 4.3 Opener C — *Fever-Surfing Raider* (climate gamble, Pillar 3 hybrid)

- **0:00–2:00:** Minimal econ: chop only what's needed for 1 Seed Mortar + 1 Solar. Spend the early game **deliberately spiking local Fever** (harvest-burning, boss-baiting) to force an early Smog Haze / Acid Rain.
- **2:00–4:00:** During the event: Grove Ring *camouflage* on your cluster → you're invisible to casuals; `Fever-Bait` (enemy inside your fever zone when the event triggers) is a distinct verb. Acid Rain slows everyone *but* you (Dash slow-cleanse) → your effective speed advantage is `1.5×` the lobby's during the 20 s window. Raid 2–3 farms with `Mortar-Hit → Domino` tree-collapse chains (A/S rank with only 4 verb types — the budget SSS).
- **4:00+:** Spend stolen Carbon on TECH pips, pivot to Bastion Cross + bounty claiming.
- **Weakness:** the gamble — if the climate event rolls late or rolls Cool instead, you've banked nothing and are the *least* equipped player at 4:00. Deep mastery of Pillar 3's thermostat is a prerequisite; it's the highest-skill, highest-variance opener.

### 4.4 The RPS mind-game

| | Stalker | Turtle | Raider |
| :--- | :--- | :--- | :--- |
| **Stalker** | — | *loses late, wins early: dive the weak Solar vertex* | *snare-bait the speed-demon (Vine counter to 480 u/s, Pillar 5)* |
| **Turtle** | out-scales, must survive to 8:00 | — | *killbox the camouflaged raider's known cluster; resonance intel reveals Fever farms* |
| **Raider** | melts the unguarded Turtle economy | countered by prepared geometry | — |

No dominant opener: each has a prepared counter that punishes the *predictable* version — the skill is in timing your pivot between openers mid-match (Diagnosis §1.8's "no mid-match pivot" cured).

### 4.5 Speed-Evolution pressure valve

To keep sub-2:30 evolutions from trivially snowballing (Pillar 5): early evolution (before 4:00) grants the class's **abilities** but delays its **stat upgrades** until 4:00 — "juvenile morph." Rushers get tools, not raw power. The turtle's late evolution arrives fully-formed. Tempo vs. completeness, always a trade.

---

## 5. Post-Match Mastery Telemetry & Skill Rating (MMR-lite)

### 5.1 Philosophy

- **Non-P2W, hard line:** MMR and badges derive *only* from in-match telemetry. No purchasable affects rating. Cosmetics are Almanac-feat-gated (Pillar 4) and orthogonal.
- **Rating is for match quality, not flexing:** hidden number, visible *band* only.

### 5.2 The rating: `Grove Rank` (MMR-lite)

- Per-match performance score (not just win/kill — that would reward snowball stomping):

```
match_score =
    0.25 * placement_percentile
  + 0.20 * (peak_combo_rank / SSS)
  + 0.20 * carbon_efficiency      (credits earned per minute, normalized vs lobby)
  + 0.15 * territory_score        (resonance fields held at match end, decay-weighted)
  + 0.10 * objective_score        (bosses redirected/deflected, bounties claimed)
  + 0.10 * survival_integrity     (deaths weighted vs time alive & heat carried)
```

- Grove Rank bands (hidden Elo, visible band): **Seedling → Sapling → Young Grove → Ancient Grove → Leshy's Chosen → Leshy's Avatar (top 0.5%)**. Bands gate *nothing* except a queue-weighting preference for similar bands (lobby of 24 makes soft matchmaking viable) and band-frame cosmetics at band *exit* only (a reward for the climb, not for holding).
- Expected visible telemetry for the ladder-curious: band + trend arrow on the profile modal. Never the raw number (tilt-prevention, and discourages smurf-accounting math).

### 5.3 Match-summary stats (the "why you lost" screen)

The end-of-match summary gains a **Mastery tab** (post-match only — zero in-match HUD cost):

| Stat | Definition | What it teaches |
| :--- | :--- | :--- |
| **Peak Flow Speed** | Highest chain multiplier sustained for ≥ 3 s | Your movement/verb rhythm ceiling |
| **Longest Chain** | Max distinct-verb chain (e.g., `Chop→Glide→Parry→Mortar→Domino→Kill`) with a replayable 6 s clip scrubber | *Exactly* which verb broke your chain — the single best teaching tool in the game |
| **Carbon Swung** | Total Carbon earned × lost via drops/bounties claimed against you | Extraction discipline |
| **Relics Stolen** | Relics taken from player kills (not ground spawns) | Aggression efficiency |
| **Bosses Redirected** | Boss pathing changes caused by your actions | Systemic play, not just dueling |
| Resonance Map | Heatmap of where your structures *were* when resonance was active vs. when it collapsed | Geometry quality, not quantity |

Each stat is shown with a **lobby-percentile bar** ("Longest Chain: 4 — better than 71% of this lobby") — the mastery loop closes because every loss comes with a labeled, actionable gap.

### 5.4 Competitive badges (all telemetry-earned, zero store presence)

- `**Chain Weaver**` — one SSS chain in a match (wooden → gilded variants at 10 / 100 / 1000 total).
- `**Geometer**` — held 3 simultaneous resonance shapes for 60 s.
- `**Koschei's Bane**` — claimed a Most Wanted bounty.
- `**Thermostat**` — triggered 3 deliberate climate events in one match.
- `**Clean Hands**` — top-3 placement with zero player kills (turtle prestige: proving the pacifist route is real).
- Badges display as small corner sigils on the end screen and profile only — never in-match (casual-invisibility invariant holds to the last frame).

### 5.5 Anti-abuse notes

- Chain/verb detection is server-side (§1.6); client can't fabricate telemetry.
- Bots count toward verb *practice* but grant reduced percentile weight — padding chains on AI farms won't rank you vs. the human quartile.
- All telemetry flows through the existing deterministic snapshot pipeline → SQLite (`profiles`) post-match; no new trust boundary, no new anti-cheat surface.

---

## 6. Acceptance Hooks for Loop 5 Integration Spec

1. Combo rank field in snapshot protocol (1 byte) + verb event feed server→client (only for the local player + SSS broadcasts).
2. Ley-line overlay minimap layer, viewport-gated enemy reveal.
3. Ground-loot bundle entity + magnet radius + despawn; bounty ledger in sim state (deterministic hash inputs).
4. Grove Rank & Mastery tab read from match-summary persistence (`ledger`/`profiles` extension — no P2W column ever references the shop schema).
5. Playtest-gate HUD audit: confirm the new corner badge zone has zero overlap with the 9 protected elements at 1280×720, and sub-B rendering is fully empty.

**Open questions escalated to Loop 2 synthesis:** exact verb→input mapping per class evolution (needs Pillar 1 movement stack final constants); cursed-relic heat rates (needs Pillar 4 relic list); opener timings need post-implementation playtest recalibration against real XP curves.
