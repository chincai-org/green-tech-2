# Loop 3 — Living World Cryptids & Leshy's Living Almanac

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 3 (Collectibles, Mutated Flora, Living Cryptids — Part 1 of 2)
**Status:** Draft for fold into `03-COLLECTIBLES-AND-ASSETS.md`
**Feeds:** Pillar 4 (Living Collectibles & Rule-Benders), Pillar 2 (Recursive Engine), Pillar 5 (Anti-Snowball & Counter-Knowledge)
**Parent docs:** `01-DIAGNOSIS-AND-PILLARS.md` §3.4, `LORE.md` (Fever labels, Firebird, Baba Yaga, Leshy, Koschei), `loop2_chain_engines.md` (Chains 1–8, GDL-1), `loop2_competitive_mastery.md` §5 (feat-only cosmetics, "earned clean").

**Scope split for Loop 3:** this scratch covers (A) the 12 roaming **Cryptids** + the shared **Cryptid Director** and (B) the persistent **Leshy's Living Almanac** (48 entries + 16 non-P2W trophies). Relic *rules* and mutated Strain *stat blocks* are enumerated as Almanac entry-IDs only here; their full specs live in the sibling Loop 3 scratch (`loop3_relics_strains.md`, parallel doc).

Constants cited inline are real: `TICK_RATE = 30`, `TILE_SIZE = 64.0`, `GRID = 200×200`, Fever thresholds `for_temperature()` (`GaiaBloom ≤ 16.5°C`, `Cool < 20.5`, `SmogHaze < 23.5`, `AcidRain < 26.0`, `MegaLumberjackBoss < 28.5`, `ClimateCatastrophe ≥ 28.5`), `SPRINT_SPEED = 320`, `WALK_SPEED = 180`, soft-cap onset `C = 480` u/s (loop2 §2.1), `MORTAR_SAPLING_CHANCE = 0.25`, `SHRINE_CREDITS_PER_SEC = 2.0`, `OVERGROWTH_BIOMASS_YIELD = 15`, `LUCKY_CRIT_CHANCE = 0.15`, `BLESSED_SAPLING_CHANCE = 0.08`, `STUMP_JACKPOT_CHANCE = 0.25`.

---

## A. Living World Cryptids — 12 Un-Campable Encounters

### A.0 The Cryptid Director (shared invariants — one new system, twelve payloads)

A single deterministic **Cryptid Director** lives in `crates/sim/src/cryptids.rs`, ticked from `step()` after climate and before bot decisions. It owns *all* cryptid spawn/despawn/routing state and is fully covered by `state_hash()` (golden determinism extends automatically).

**The 7 anti-camp invariants (hard, testable):**

1. **Max 3 concurrent cryptids** map-wide (`CRYPTID_MAX_ACTIVE = 3`). The world feels alive, never crowded; encounters stay special.
2. **Never spawns on players:** spawn roll re-draws (up to 8 tries, then defers) if the chosen tile is within **20 tiles** of any player. No spawn-camping, no instant first-touch.
3. **Spawn is condition-gated, not timer-farmed:** every cryptid has a *state predicate* (Fever band, biome, event, or player behavior — e.g. "a Golden Egg is loose"). When the predicate is false, no amount of waiting produces one. You *make* cryptids happen (Pillar 3 synergy), you can't queue them.
4. **Dwell leash:** every cryptid has a **60–120 s** lifetime (`dwell_ticks`), visible as it "fades" (alpha ramp + particle shed over the last 10 s). After despawn, a **cooldown floor of 90 s** (per cryptid kind, `CRYPTID_KIND_COOLDOWN_TICKS = 2700`) before that kind may spawn again. Camping a known spawn point for a repeat is mathematically dead: the world RNG re-rolls position and the kind cooldown blocks re-runs.
5. **Once-per-player-per-match guaranteed reward:** each player gets the *guaranteed* reward from a given cryptid kind **at most once per match** (`cryptid_rewards_claimed: SmallBitset` on the sim, 12 bits, part of the hash). Secondary contacts yield only XP (`CRYPTID_REPXP = 40`) and Almanac/trophy *progress* — never the material reward again. This is the anti-farm lock for the whole economy below.
6. **Loud and law-bound:** every cryptid obeys GDL-1. Cryptid-granted combat effects enter the chain ledger at `depth = 0` *for the beneficiary only once*; no cryptid effect may proc another cryptid effect. Cryptid buffs stack with player systems using the **single-worst-δ** rule (loop2 §1.2 rule 2) and the `+50%` `SPEED_BONUS_CAP` from `LORE.md §3`.
7. **Zero new trust surfaces:** cryptids are sim entities (one new `EntityKind::Cryptid(CryptidKind)` variant, additive to the protocol — old clients ignore), announced to the client through existing snapshot/entity streams + one new `StepEvents::CryptidEvent { kind, phase, pos }` variant. Server never trusts client claims of capture; resolution is server-side melee/interaction checks.

**Biome gate (lightweight, deterministic):** the uniform map gains a *cosmetic-logic* region overlay — `biome_at(x, y)` derived from the world seed (pure position function, no new terrain data, no render cost for un-affected tiles):

| Region | Area (of the 200×200 grid) | Flavor |
| :--- | :--- | :--- |
| **Coastal Fringe** | outer 8-tile ring | The ocean of Lukomorye; mist, kelp, Rusalka's shallows |
| **Deep Grove** | center-north quadrant block | Old growth, tallest wild trees, the Stag and Leshy's domain |
| **Marsh Hollows** | center-south/east block | Soggy peat, Vodyanoy's pools, ferment-rich muck |
| **Ashen Clearings** | center-west block + any recent boss-fire scars | Burnt stumpland, meteor scars, the Guild's march-path |

The minimap tints these four regions at ±4% saturation (below the "noticeable" threshold for new players, discoverable for veterans) — the biome layer *is* an Almanac-adjacent secret (see Combo #9, §B.1).

---

### A.1 The Twelve Cryptids

Format per cryptid: **Spawn Condition** (climate/biome/behavior) → **Reactive Behavior** (how players outplay/catch/trigger) → **Guaranteed Reward** (once per player per match) → **Chains Into** (combat/economy joints, with decay factor where relevant).

---

#### 1. 🔥 Zhar-Ptitsa (The Firebird) — *the golden goose that already exists in the luck layer*

| Field | Spec |
| :--- | :--- |
| **Spawn** | During **Smog Haze** (Fever 20.5–23.5°C) or **within 5 s of any local Fever ≥ 23.5** (Chain 2's Pyro spike) — drawn to heat like a moth. Deep Grove or Ashen Clearings. Max 1 alive. |
| **Reactive Behavior** | She **roosts 20 s** on the tallest tree within 16 tiles of the roll point (perch telegraphed by a gold light-shaft + 3-note chime, audible 24 tiles). If any player *approaches* within 8 tiles, she flees along a curved path at **400 u/s** (un-catchable by sprint: 320) — but she is a *bird of appetite*: she stops for **1.5 s** at any spot where a tree burned within the last 30 s. **The outplay:** pre-burn a trail (Pyro tech, Chain 2) or knock-surf off a chasing ally to cross her perch radius before the flee timer; or herd her — the Firebird never flies over **Vine/Poison walls** (she treats 2-tile wall lines as perches and must land), so a wall corridor built at spawn-time becomes a hand-made aviary. Catch = melee `E` while she is perched/feeding (fleeing = immune). |
| **Guaranteed Reward** | **Firebird's Nest:** immediately grants the full **Firebird Frenzy** buff (`LORE.md §3.2`: +35% speed, +50% dmg, 10 s) + **3 Golden Feathers** ground-drops (each = +10 Carbon Credits on pickup, magnet radius, 60 s despawn). Any *player kill* within 10 s of her spawn also rolls the existing 10% feather drop *for everyone in the 16-tile vicinity* — the Firebird witnesses violence and molts. |
| **Chains Into** | **Pyro (C2):** she is the payoff for deliberate Fever-spiking — the arsonist's rebate. **Goose (C8):** feathers ≈ a third of an egg-heist for 20 s of prep — fast, contested economy. **Combat:** her Frenzy feeds the Rush opener (loop2 §4) but enters the speed soft-cap law (`C = 480`, `S = 0.25`) — never an escape button. Decay: feathers' credit value is flat (raw material, exempt per loop2 §6 of balance math), but frenzy stacking with Frenzy-from-luck applies worst-δ — a player cannot hold two Frenzies (second application only refreshes the timer). |

---

#### 2. 🏠 Baba Yaga's Walking Hut — *the door that opens for the polite*

| Field | Spec |
| :--- | :--- |
| **Spawn** | During **Cool** (Fever < 20.5°C — the world must be calm) or the first **Gaia Bloom**. Spawns at a Coastal Fringe corner and **strolls a slow 150 s circuit** toward map center at 60 u/s, ignoring all players. Its stumps (the ambient `LORE.md §1` hut stumps) visibly "wake" (rotate to face the walking hut) as it passes. |
| **Reactive Behavior** | Two verbs only. **Knock:** stand within 2 tiles and press `E` — the door opens *once per player per match*. **Kick:** attacking the hut (it has no HP bar; the leg is `∞` HP) triggers a **single counter-knockback**: `KNOCKBACK_DISTANCE × 4` impulse (9.6 tiles) toward map center + C2-style noise ping that summons the wave director's attention. Kicking is the troll's trap — hilarious, loud, punished. The outplay is restraint: the hut *never* fights, but the door only opens for a player with **≤ 1 active curse** on them (relic curses counted) — the cursed must shed or wait. |
| **Guaranteed Reward** | **Yaga's Bargain** (a modal-of-3 choice, 15 s, movement locked): pick one of **three Leshy's Curiosities relics** (drawn from the relic pool, always including exactly 1 cursed) — *or* decline for a guaranteed **Lucky Stump jackpot roll** (`LORE.md §3.3`, your choice of the 4 outcomes). Declining is sometimes correct (bargains are cursed-adjacent by design). |
| **Chains Into** | **Relic economy (Pillar 4):** the hut is the only *reliable* (conditioned, not random) relic faucet in the game — the entire rule-bender meta anchors to "keep the Fever cool enough for Baba Yaga to walk." **Thermostat (C2):** cooling the world has a material payoff beyond harvest multipliers. **Goose (C8):** egg-carriers cannot knock (encumbered) — a walking hut is a cruel taunt to a thief mid-heist. |

---

#### 3. 🌊 The Rusalka — *the siren of the shallows*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **Acid Rain** or **Climate Catastrophe** only, in the Coastal Fringe (up to 2 simultaneous). Rises from the water-line with a 2 s rising animation (visual telegraph, no damage during rise). |
| **Reactive Behavior** | She **sings** — a 10-tile radius ring (rendered as concentric water-ripples, audible as a minor-key wail). Players inside are **dragged** 30 u/s toward her (not a slow — a *pull*, additive with `v_move`, so sprinting *toward* her escape-arc is how you leave, sprinting *away* is a treadmill — the classic Rusalka inversion). The outplay: **break line-of-sight** — any tree or wall between you and her cancels the pull (the forest protects its children — pure Leshy doctrine). Skilled players also use the drag *deliberately*: she pulls you across marsh water faster than walking. Solo outplay challenge: **stand 8 s inside her ring without touching her** (tree-hopping cover dance) → she weeps and gifts. |
| **Guaranteed Reward** | **Rusalka's Water-Silk:** an inventory item (not a relic — no slot cost) granting **Wet-priming immunity** for 90 s (you may stand in Acid Rain puddles without gaining Wet stacks — the Chain 1/6 primer threat is voided for you). Solo-dancers additionally get **Rusalka's Comb** (a relic: on-holder, their Structure kill-effects render as water-silk — pure cosmetic prestige with one real edge: their structures gain `WALL_THORN_SLOW_SECS +0.5` on brambles only, δ-applied as worst-δ in any chain). |
| **Chains Into** | **Ley-Line (C1) / Cryo-Net (C6) counter:** Wet-immunity is the counter-*primer* to the two dominant wet-based chain engines — the Rusalka's gift is a meta-weapon in chain-saturated lobbies. **Thermostat (C2):** she exists only in the *worst* Fever bands — surviving the Catastrophe's coast has a prize. **Piper (C5):** her wail is noise — a clever player can *bait her ring over a path* where Lumberjacks will path, adding pull-noise aggro redirects. |

---

#### 4. 🪿 Koschei's Duck — *the ley-line eating glitch in the world's egg*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **Whenever a Golden Egg is loose** (Chain 8 trigger, any shrine's egg timer) — the duck *smells golden nests* — or on a random roll after 3 total Ley-Line grids form anywhere (the iron needle hates golden threads). Any biome. |
| **Reactive Behavior** | Waddles at 90 u/s, ignoring players, **pecking arc nodes**: any Solar Panel with an active ley-line arc it touches loses that arc (node undamaged — the *link* is eaten) and the duck speeds up +30% per arc eaten. Catching it by chase is hopeless; **greed is the outplay**: the duck cannot resist a **Golden Egg or a 20+ wood ground-drop** — drop either in its path and it stops to swallow (2 s, stunned, "quack-gulp" SFX, distended-neck animation). Grab = melee `E` during the swallow. (Chain 1's counterplay ④ from loop2 is *this duck* — the ley-line's living counter is a butterball.) |
| **Guaranteed Reward** | **The Needle:** a unique relic-equivalent item — for 120 s, all **boss-tier enemies** (CEO, Mega) you damage take `+15%` (your hits only, enters chain ledger at depth 0, decays with worst-δ). Plus the duck coughs up **+1 Golden Acorn per arc it ate** — the ley-line owner is *compensated for the sabotage, not by it* (anti-grief design: the victim profits if they catch the thief). |
| **Chains Into** | **Ley-Line (C1):** the duck is the ley-line's natural predator — grids must be defended or baited around, making hop-1 of the strongest chain *alive* rather than passive. **Goose (C8):** egg-carrying heisters can *sacrifice the egg to the duck* to vanish the objective (deny-theft — a third resolution branch to Chain 8's split). **Boss economy:** the Needle is the pacifist-turtle opener's answer to the CEO timer (loop2 §4.2). |

---

#### 5. 🧦 The Domovoi — *the tenant who keeps your base*

| Field | Spec |
| :--- | :--- |
| **Spawn** | Moves in — unannounced — into any player's structure cluster the moment it reaches **≥ 3 structures** within 8 tiles (he prefers hearths: Police Stations count double). Max 2 domovoi map-wide; one per base. Invisible except as **a pair of glowing eyes in the structure's shadow** (cosmetic glyph — no new entity render cost; he lives *on* the base, not in the world). |
| **Reactive Behavior** | He **grades your housekeeping** on a hidden contentment meter: **+1** per structure built/repaired, **+1** per offering (drop 5 Biomass within his cluster — a `?` bobbing glyph appears over his eyes when hungry), **−2** per structure lost to enemy/boss fire, **−3** if a **cursed relic** is carried within his 8 tiles (domovoi hate the Guild's iron). Below 0 contentment he turns **mischievous**: 25% chance any structure you place within his cluster spawns 3 tiles off-target (annoying, never lethal). The outplay is simply *being a good grove-keeper* — the domovoi is a base-play rhythm test, not a chase. |
| **Guaranteed Reward** | At **contentment ≥ 5**, the eyes glow warm and he grants **Domovoi's Hearth-Charm**: structures in his cluster gain `OUTPOST_REPAIR_PER_SEC / 4` (2 HP/s) regen for 90 s + **noise damping** — his cluster emits **−1 node** on the Chain 5 piper/noise ledger (the cozy base is the quiet base). |
| **Chains Into** | **Piper (C5):** hearth-charm damping is the turtle build's piper-tech — the anti-noise counterplay loop2 §2 Chain 5 needed. **Domino (C4) / base defense economy:** 2 HP/s cluster regen makes `BIO_BUILD_COST_FACTOR = 0.8` Groves materially cheaper to hold (rebuild pressure ↓). **Relic tension (Pillar 4):** carrying cursed power *evicts your tenant* — cursed bargains now have a visible domestic cost. |

---

#### 6. 🦌 The Albino Stag of Lukomorye — *the silence test*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **Gaia Bloom** only (Fever ≤ 16.5°C), Deep Grove. Materializes from between two old-growth trees with a 1 s shimmer (you *can* miss her — she despawns if no player is within 24 tiles after 15 s; she does not perform for empty rooms). |
| **Reactive Behavior** | She flees from **noise**, not proximity — wired directly into the Chain 5 noise ledger: sprinting footsteps, chops, gunfire, structure-builds, ability casts within her **12-tile hearing radius** each send her 6 tiles away at 360 u/s. **The outplay is silence:** walk (180 u/s, silent), no chop, no attack, no build — *stalk* her. Vinyanov veterans will notice: **knock-surf impulses are silent** (loop2's physics loophole is *the master's route* — a silent ally-shove closes the last 6 tiles without spooking her). Catch = `E` touch. |
| **Guaranteed Reward** | **Stag's Grace:** 60 s of **silent movement at +20% walk speed** (216 u/s — still under sprint; speed bonuses capped per `SPEED_BONUS_CAP` interactions, taken worst-δ with Frenzy) + **one perfect Gaia harvest:** your next tree-fell this event yields the `GAIA_HARVEST_BONUS = 0.5` **on top of** any Lucky Crit (multiplicative, flat — raw material, no chain). |
| **Chains Into** | **Piper (C5) inversion:** the entire noise system has a *positive* mastery expression — the player who learned noise-management for leashing bosses reuses it for the Stag. **Ghost Sapling (#9) combo:** Stag's Grace + Ghost Sapling visibility (which requires standing still — see #9) are the two halves of the **Silent Grove** secret combo (B.1 Combo #10). **Economy:** Gaia windows become a stalking economy, not just a harvest multiplier. |

---

#### 7. 🪲 The Golden Beetle Swarm — *the huntable jackpot*

| Field | Spec |
| :--- | :--- |
| **Spawn** | After **3 Lucky Crits by the same player within 30 s** (a "hot hand" — the forest notices) or during Gaia Bloom, anywhere. A swarm of **12 beetles** spawns 30+ tiles from the lucky player and begins grazing wild trees in a loose cloud (spreads across ~6 tiles, moves 120 u/s between trees). |
| **Reactive Behavior** | Contact with a beetle = 2 Poison stacks (they bite, `WALL_POISON_DAMAGE_PER_SEC`-grade annoyance, not lethal). They **avoid felled timber** (dead wood is dead to them) — the outplay is **herding by harvest**: fell the trees on the swarm's flank and the cloud compresses toward standing wood. Trap the compressed cloud against rock formations / walls; then sweep **through** them (each beetle caught by touch = crushed). The master route: a **Seed-Mortar barrage** fells 3–4 flanking trees at once (`MORTAR_SAPLING_CHANCE` sprouts are *alive*, they don't count as timber — mortars herd without herding). |
| **Guaranteed Reward** | **Each beetle = +1 Golden Acorn** (credit) on crush. **Full swarm (12/12) captured within the dwell window** = **Beetle Husk** (match-long: your `BLESSED_SAPLING_CHANCE` 0.08 → **0.16** — the golden luck compounds, once per match). |
| **Chains Into** | **Grove (C3)/Terraform:** mortar-herding turns the offensive terraforming chain into a *hunting* tool — dual-use mastery. **Blessed Sapling loop (`LORE.md §3.4`):** husk-doubled blessing chance + GROVE Pip 1 durations = the golden-grove economy build. **Economy:** 12 credits ≈ 80% of a pip, but *contested and skilled* — the herd is visible map-wide (gold sparkle cloud) and anyone can crash it. |

---

#### 8. ☄️ Meteorite Crater Seed — *the fever race*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **On Catastrophe escape** (the moment the `28.0°C` escape clause resolves, `CATASTROPHE_ESCAPE_TEMP_C`) — the sky answers the near-death of the world — or during **MegaLumberjackBoss** alert in an Ashen Clearing. A fireball streaks (2 s, map-wide telegraph) and impacts: a **4-tile burning crater** (fire DPS = `CATASTROPHE_FIRESTORM_DPS/2` = 20, radius decays as the crater cools over 60 s). |
| **Reactive Behavior** | At the crater's center: a pulsing **Meteor Seed** (the reward), unreachable while the crater burns. **Digging** it out takes **5 melee chops** at the crater floor — each chop taken *inside* the cooling radius applies the residual fire DPS to you. The outplay is **thermostat warfare at its purest**: (a) wait out the 60 s natural cool (but the seed's 90 s despawn clock means waiting costs you the window if you're late), (b) **flash-cool** it — stand in Acid Rain (Wet) or trigger local cooling (Chain 2's reverse gear: shrine-dense micro-climate pulls local Fever down) to halve the burn, or (c) **Rusalka's Water-Silk** (#3): Wet-immunity lets you tank the dig. All three routes are *knowledge routes*. |
| **Guaranteed Reward** | **The Meteorite Sprout** — a unique **Strain** seed (Grove Genetics, Pillar 4): plant once (slot 1 consumed) → grows through all stages in **5 s flat** (it fell from the sky already ancient), sequesters at `TreeStage::AncientWorldTree` rate (−4.0/s) but with **half HP** (500). One seed per player per match. |
| **Chains Into** | **Thermostat (C2):** the crater is Chain 2's finale exam — every pyro/cooling skill converges on a *timed* material test. **Strains collectible:** first Meteorite Sprout auto-discovers Almanac Strain entry S-08 (§B.1). **Boss bait:** a burning crater is a C2 noise/heat ping — Mega-Lumberjacks path *toward* it; dig under the giant's shadow (deliberate bait-and-dig, Pillar 5's loud play). |

---

#### 9. 👻 The Ghost Sapling — *the graveyard economy*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **20 s after any death** (player or bot — 24-player lobbies mean a constant supply), at the exact death tile, **lifetime 15 s**. |
| **Reactive Behavior** | The ghost is **visible only to a player standing still** (≥ 1.5 s without movement input — the classic "stand still to see the spirits"): a translucent white sapling shimmer with a faint hum (audio tell for the blind-accessibility route: pitch-shifting detune when you're close). Move, and it *blurs out* (still there, just unrendered and un-interactable). The outplay is a **placement test under pressure**: while standing still (a sitting duck in a PvP zone — the death-site is *where the killer is*), plant slot 1 **exactly on the ghost's tile** (64-unit tile snap; a ghost tile glows faintly once visible). |
| **Guaranteed Reward** | Your planted sapling becomes a **Blessed Golden Sapling regardless of the 8% roll** (`LORE.md §3.4` rules fully apply — ×2 yields, ×2 sequestration, ÷2 stages) + **Ghost Root** (inventory item, 60 s): reveals all `OvergrowthPatch` nodes within 20 tiles as `?` glyphs (the `LORE.md §3.3` jackpot hunt becomes a *guided* jackpot for one player). |
| **Chains Into** | **Kill-site meta:** every kill creates a *contested second objective* — the killer must choose between looting the drop (loud, moving) and the ghost (silent, still); a third player can steal the ghost while both fight. Death sites become tri-hotzones — Pillar 5's anti-snowball: the snowballer's trail of corpses feeds the comeback economy of everyone behind them. **Blessed Sapling loop:** a guaranteed blessing route (skill-gated, once per match). |

---

#### 10. 🌑 Leshy's Shadow — *the mirror boss*

| Field | Spec |
| :--- | :--- |
| **Spawn** | When **Fever first crosses into Gaia Bloom** (the guardian stirs when the world is saved) *or* the moment any player achieves their first **A-rank chain** of the match (mastery telemetry tripwire — loop2 §1.6's chain detection). Spawns 8 tiles behind that player, in their silhouette, at their last evolution stage's shape. |
| **Reactive Behavior** | It **mirrors you at a 2 s delay**: every input you made 2 s ago, it makes now — your movement path, your chops, your dashes (dash cost it no energy: it has none; it cannot build or fire projectiles — pure movement/chop mirror, 200 HP equivalent). It deals contact damage = `LUCKY_CRIT_MULT × your melee` × 0.5 on touch. **The outplay is self-deception:** since it copies your past, you **feed it a mistake** — dash *toward* a wall so it dashes (2 s later) into the same wall at `RAZOR_DASH` speeds and takes the wall-slam; chop a tree so it chops the same tree and eats the Domino fall; sprint through poison-wall corridors you can pre-cure. Killing it by *your own reflected violence* is the only kill (its HP is 0 to direct player attacks — your axe passes through it; only reflected/momentum damage lands). |
| **Guaranteed Reward** | **Leshy's Whistle** (one-use item): **redirect any boss or cryptid** — the target re-aggros to a point of your choosing for 6 s (leash theft, Chain 5's piper tech as a pocket item). + Leshy **speaks** (event-feed one-liner — his only direct line to a living player: *"Now you have seen yourself. Go gently."*). |
| **Chains Into** | **Piper (C5):** the whistle is the piper chain in your pocket — boss-redirect as an *inventory verb* (objective_score telemetry, loop2 §5.3). **Domino (C4) / movement mastery:** the shadow is the final exam of the whole Physics-Lawyer pillar — you must know your own tech well enough to weaponize it *against a copy of yourself*. **Almanac prestige:** shadow-kill is the trophy feat for the Lichen Beard (§C.2, #2). |

---

#### 11. 🎵 Sirin, Songbird of Sorrow — *the grief that sings*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **Smog Haze** (Fever 20.5–23.5 — the gloaming band), any biome, max 1. Perches on a wild tree for 30 s at a time, then relocates 20+ tiles (un-campable by design: she is sorrow, she moves when observed too long). |
| **Reactive Behavior** | Her **song** covers 10 tiles: players inside gain the **Sorrow** debuff — Energy regen halved (`ENERGY_REGEN_PER_SEC` 3.0 → 1.5), screen desaturated 60%, minimap dimmed. Sorrow is *not* removed by leaving the radius (it lingers 20 s — grief follows you). **Two counters:** (a) **Harmony** — two players stand on opposite sides of her tree and **emote simultaneously** (any emote, 1.5 s overlap window); the interference pattern breaks the song and she flees *gratefully*, dropping two feathers; (b) **solo griefing of grief** — hit her with any **projectile** (seed dart, turret bullet, mortar — she is airborne, melee can't reach); she drops one feather but the Sorrow on you doubles first (spite). |
| **Guaranteed Reward** | **Sirin's Dark Feather** (harmony route only): a relic-slot item — **auras cleanse**: Wet and Poison stacks on *allies* within 4 ticks of you tick down at 2× (support/counter-debuff economy). Solo route: feather-less, but Sorrow's doubling counts as an Almanac "dark discovery" (entry C-11 has a *black-ink variant* — the Almanac remembers how you treated her). |
| **Chains Into** | **Cryo-Net (C6) / Ley-Line (C1) counter-primer economy:** Wet-removal is the defensive half of the wet-chain meta — Sirin's feather is the *support build's* relic (loop2 §4.3's Geometer/turtle archetypes). **Acid Rain survivability:** cleansed Wet means the Acid-primer fork (Chain 1 hop 3) can be *denied* by a defending team. **Duo mastery:** the harmony mechanic is the game's only *required* two-player interaction — the social-secret of the combo list (B.1 #7). |

---

#### 12. 🌀 Vodyanoy's Whirlpool — *the marsh that eats*

| Field | Spec |
| :--- | :--- |
| **Spawn** | **Acid Rain** (Fever ≥ 24 band), Marsh Hollows, max 1. Forms with a 3 s water-spiral telegraph in the peat (10-tile diameter), lifetime 90 s, then collapses with a belch (noise ping). |
| **Reactive Behavior** | The vortex **pulls everything** — players (40 u/s drag, additive), **projectiles** (curved trajectories — aimed fire within 8 tiles bends; a physics-visible demonstration of the pull), and structures placed within it sink (instant loss of the structure — do not build in the marsh during rain, rookie). **The outplays:** (a) **feed it the enemy** — lure Brutes, Dozers, or a Golden-Egg carrier into the spiral (it drowns non-boss Lumberjacks outright in 3 s of submersion; bosses are dragged but crawl out at half speed); (b) **feed it the slurry** — a thrown **Fermented Spore-Slurry** (Chain 7) satisfies it instantly (the marsh loves a good ferment): the vortex collapses peacefully, and its collapse point yields the reward. |
| **Guaranteed Reward** | **Vodyanoy's Scale** (90 s, inventory): **Wet-immunity** + **marsh-walk** (Marsh Hollows tiles cost you no slow — you are the marsh's friend). Each enemy drowned by your lure = **+2 credits** (double `KILL_XP_LUMBERJACK`-adjacent credit; boss-drag ×5). |
| **Chains Into** | **Ferment (C7):** the whirlpool is a *fourth consumer* of the slurry (after Solar-goop refuel) — the hub chain gains a defensive exit. **Goose (C8):** the vortex is the thief's trap and the owner's counter-theft tool (egg-carriers walk-speed through a 10-tile pull = heist over). **Piper (C5)/wave director:** a dragged Brute wave is a *silenced* wave — marsh-luring is the noiseless counter to the Iron-Tooth push. |

---

### A.2 Cryptid spawn matrix (director tuning table)

| # | Cryptid | Gate predicate | Region | Dwell | Player cap | Material reward (1×/match) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Firebird | SmogHaze OR local ≥23.5°C | Grove/Ash | 60 s | 1 | Frenzy + 3 feathers (+30 ⚡) |
| 2 | Baba Yaga's Hut | Cool OR GaiaBloom | Coastal | 150 s | 1 | Relic choice or jackpot |
| 3 | Rusalka | AcidRain/Catastrophe | Coastal | 90 s | 2 | Water-Silk (+ Comb solo) |
| 4 | Koschei's Duck | Egg loose OR 3 grids | Any | 90 s | 1 | Needle + eaten-arc ⚡ |
| 5 | Domovoi | Base ≥3 structures | Base-local | ∞ (tenant) | 2 bases | Hearth-Charm |
| 6 | Albino Stag | GaiaBloom | Deep Grove | 45 s | 1 | Stag's Grace |
| 7 | Beetle Swarm | 3 crits/30 s OR Bloom | Any | 75 s | 1 | 12 ⚡ + Husk |
| 8 | Meteor Crater | Catastrophe escape / Mega | Ashen | 90 s | 1 | Meteorite Strain seed |
| 9 | Ghost Sapling | Any death +20 s | Death tile | 15 s | ∞ (supply) | Blessed sapling + Ghost Root |
| 10 | Leshy's Shadow | Bloom cross OR first A-chain | Any | 60 s | 1 | Leshy's Whistle |
| 11 | Sirin | SmogHaze | Any | 90 s | 1 | Dark Feather (harmony) |
| 12 | Vodyanoy | AcidRain | Marsh | 90 s | 1 | Scale + drown ⚡ |

**Director budget check (anti-snowball):** worst-case per-player material take from cryptids in one match ≈ 30 + ~20 (relic value) + 12 + 5 (needle arcs) + 12 ⚡ + stray items ≈ **~80 ⚡-equivalent** — under one pip-and-a-half of the side-box (compare: a single full Goose heist is 30–45). Cryptids are *tempo and knowledge* prizes, not a second tech tree. All combat effects enter the chain ledger (GDL-1) and the `+50%` speed cap; no cryptid effect may alter Fever bands directly (the Firebird is drawn to heat, she does not make it).

---

## B. Leshy's Living Almanac — the Persistent Discovery Book

### B.0 Concept & tone

A **per-account, SQLite-backed discovery book** (Leshy's own journal) with **48 entries**. It is *the* long-term retention artifact: every secret in the game — relic names, strain behaviors, cryptid natures, fever deep-mechanics, the 10 secret combos — lives here as a *discovery*, never as a tooltip. The Almanac is the answer to Diagnosis §1.8 (*zero discovery*): the game finally *remembers what you've found*.

**Non-negotiables (from loop2 §5.1, restated as law):**
- **No purchasable entry. No entry grants stats. No entry affects MMR.** The Almanac is orthogonal to the shop schema and the `profiles.unlocked_pips_json` power columns — separate tables, separate code path, cosmetic-return only.
- **Server-authoritative discovery only.** Discoveries are detected in the deterministic sim (the *event* is sim-side; the *record* is server-side) and flushed post-match. A client can never claim a discovery; a disconnected rage-quit forfeits the match's discoveries (clean-hands integrity — "Almanac feats must be earned clean").
- **Bots don't discover.** Bot-driven discoveries (a bot stumbling into a Ghost Sapling plant) do not credit any account; bots *can* trigger spawn conditions (a bot's lucky crits still summon the swarm — the living world doesn't care who warmed it up), but the credit binds to the human whose telemetry satisfied the condition.

### B.1 The 48 entries

| Category | Count | IDs | Examples (full relics/strains specs in the sibling Loop 3 doc) |
| :--- | :--- | :--- | :--- |
| **Relics** | 12 | `relic_01` … `relic_12` | Baba Yaga's relic triads, cursed bargains, Rusalka's Comb, Sirin's Dark Feather, the Whistle, the Needle, the Husk, 5 ground-relics (Curiosity family) |
| **Strains** | 8 | `strain_01` … `strain_08` | Bramble, Meteorite Sprout (S-08), Ferment-line strains, Grove Genetics cross-breeds |
| **Cryptids** | 12 | `cryptid_01` … `cryptid_12` | The twelve above (C-11 carries the black-ink dark variant) |
| **Fever Events** | 6 | `fever_01` … `fever_06` | Gaia Bloom, Temperate, Smog Haze, Acid Rain, Iron Giant Alert, World Fever Catastrophe — each entry unlocks on *deep* engagement (e.g. Acid Rain's entry requires the Wet-primer chain, not mere survival) |
| **Secret Combos** | 10 | `combo_01` … `combo_10` | The 8 Loop-2 chains (discovered by *executing* them, not reading them) + **#9 Biome Reader** (visit all 4 regions in one match — the biome secret) + **#10 Silent Grove** (Stag's Grace active while a Ghost Sapling is planted) |

**Total: 48.** Number is deliberate: 12-12-12 symmetry across Relics/Strains/Cryptids + 6 + 10 (Fever = the given baseline, Combos = the mastery cap). A 100%-complete book is the "Leshy's Confidant" trophy (§C.2 #13) — expected to take a dedicated player **60–120 matches** (one new discovery per ~1.5 matches average; boom periods during Fever swings).

### B.2 SQLite schema (additive migration `002_almanac.sql`)

```sql
-- Leshy's Living Almanac — discovery book (cosmetic/feat layer ONLY;
-- orthogonal to profiles power columns and the shop/ledger schema).

CREATE TABLE IF NOT EXISTS almanac_entries (
    entry_id  TEXT PRIMARY KEY,           -- 'cryptid_05', 'combo_09', 'strain_08'
    category  TEXT NOT NULL CHECK (category IN ('relic','strain','cryptid','fever','combo')),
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
    trophy_id TEXT    NOT NULL,           -- 'trophy_ember_wing' (16 total, §C.2)
    earned_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, trophy_id)
);

CREATE INDEX IF NOT EXISTS idx_almanac_disc_user ON almanac_discoveries(user_id);
CREATE INDEX IF NOT EXISTS idx_almanac_troph_user ON almanac_trophies(user_id);
```

**Data flow:** `crates/sim` emits `StepEvents::AlmanacDiscovery { player_id, entry_id }` when a condition fires (e.g. the exact tick a cryptid resolution succeeds) → server accumulates per-match discovery set (deterministic, replayable) → on match end, batch `INSERT OR IGNORE` into `almanac_discoveries` → new-trophy check (pure SQL over lifetime counts) → next-session client pull `GET /api/almanac` returns `{ entries: [...], trophies: [...] }` (cosmetic flags only). **No in-match network cost:** discovery feedback in-match is client-local (the sim event is already in the snapshot stream the player receives).

### B.3 "???" silhouettes & clue delivery (the anti-spoiler contract)

The Almanac never shows a checklist. Three render states per entry:

1. **Veiled (default, undiscovered, no contact):** a **pure black silhouette** of the subject (cryptid shape, relic icon shape, combo-glyph), name `???`, and **no clue**. The book looks like a field journal half-full of shadows — the emotional hook is the *gap*.
2. **Teased (near-miss — condition *touched* but not resolved):** the silhouette gains **one eye-glint / one detail** and a **one-line riddle** — flavor text, never mechanics. Examples:
   - Firebird (near-miss: she fled from you): *"Something gold outran the sprinter. It stops only where something burned."*
   - Stag (near-miss: you spooked her): *"Lukomorye's white walker hears everything but the patient."*
   - Combo 6 Cryo-Net (near-miss: frozen statue shattered by the enemy, not you): *"The frost keeps books. Someone else closed the account."*
   - **Hard rule: no riddle contains a number, a key name, a threshold, or an input verb.** Numbers and verbs are the wiki-checklist leak; riddles speak in *world-logic* ("where something burned", "hears everything"), which teaches the game's internal physics language rather than its hotkeys.
3. **Discovered:** full color art, true name, Leshy's own journal paragraph (2–3 lines of first-person lore), and a **replay vignette**: a 3-second deterministic mini-replay thumbnail of *your actual discovery moment* (the snapshot pos/event — free, it's already in the telemetry). The book becomes a personal history, not an encyclopedia.

**Anti-spoiler invariants (testable):**
- Discovery conditions are **never displayed, even after discovery** — a completed entry shows *that you found it and what it meant*, not the recipe (the replay vignette is the only "how", and it's *yours*).
- **Lobby broadcast is minimal:** event-feed one-liner on first-in-lobby discoveries ("A Sprout glimpsed the Firebird.") — names the cryptid, never the method. Later discoveries broadcast nothing (no spam, no leaderboard-izing secrets).
- **Near-miss tease rate is capped:** one tease per entry per match (no drip-feeding riddles every 10 s; griefing the Firebird 6× teaches nothing the 1st flight didn't).
- Clue text is data (`almanac_entries` extension in the client asset bundle), not code — the riddles are authored content, reviewable in one file.

---

## C. 16 Non-P2W Mastery Trophies & Cosmetic Prestige Unlocks

**The hard line, restated:** every trophy is **feat-only** (deterministic sim telemetry → lifetime SQL count), every unlock is **client-render-only** (sprite overlays, particles, trails, titles, silhouette variants). **Zero sim stat creep, zero shop presence, zero MMR influence.** The sim emits the feat event; the *unlock* is a `profiles`-adjacent cosmetic flag consumed by the renderer — the sim literally cannot read it back (one-way dataflow, enforced by the protocol: cosmetic IDs never appear in client→server messages except equip-slots that already exist for shop cosmetics — same pipeline, different gate).

### C.2 The sixteen

| # | Trophy | Feat (exact, lifetime unless noted) | Cosmetic Unlock | Type |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **Ember-Wing** | Catch the Firebird **10** times | **Ember-wing trail** — sprint/dash leaves falling ember particles (`#ff7b25`→`#ffd700` gradient) | Trail |
| 2 | **Bearded by Leshy** | Defeat Leshy's Shadow **5** times | **Glowing lichen beard** — moss-green luminous beard overlay on any Sprout skin, drifts 2 px in "wind" | Overlay |
| 3 | **Crowned in White** | Catch the Albino Stag **10** times | **Antler crown** — white antlers headgear; antlers shed blossom motes during Gaia Bloom | Headgear |
| 4 | **The Drowned Ledger** | Drown **25** enemies or **1 egg-carrier** in Vodyanoy's whirlpool | **Whirlpool kill-effect** — your kills spiral-collapse into a water ring | Kill FX |
| 5 | **Deathless Debtor** | Catch Koschei's Duck **5** times | **Needle-pin sigil** + title *"Deathless Debtor"* | Title+sigil |
| 6 | **House-Guest** | Earn the Domovoi's Hearth-Charm **10** times | **Hearth-glow halo** — warm `#ffb347` radial aura on your Sprout at your own base | Aura |
| 7 | **Choirbreaker** | Break Sirin's song via Harmony **10** times | **Dark-feather cape** — 3 trailing black feathers; +harmony duet chime with any emote-spam partner | Cape |
| 8 | **Grave-Gardener** | Plant on **50** Ghost Saplings | **Spectral sapling** — your slot-1 plants render with a faint ghost-outline pre-blessing roll | Tree variant |
| 9 | **Star-Seeder** | Excavate **10** Meteorite Seeds | **Meteor-glow tree** — alternate Mature-tree silhouette with falling-star mote trail | Tree variant |
| 10 | **Beetle-Baron** | Capture **5** full beetle swarms (12/12) | **Beetle-shell drone** — your Grove-Warden/Warden-police drones get iridescent gold-green chitin | Drone skin |
| 11 | **First Quill** | Discover **12** Almanac entries | Title *"First Quill of Lukomorye"* + quill sigil by the Almanac book icon | Title+sigil |
| 12 | **Half-Wise** | Discover **24** Almanac entries | **Gilded page-border** on the Almanac modal + title *"Half-Wise"* | UI+title |
| 13 | **Leshy's Confidant** | Discover **48/48** entries | **Alternate evolution silhouettes** — prestige re-draws of all 3 class-evolution Sprout forms (Warden/Bio-Engineer/Stalker: bark-plated, mycelial-crowned, shadow-woven variants — same hitbox, same frame-count, purely redrawn sprites) + title *"Leshy's Confidant"* | Silhouettes+title |
| 14 | **Combo Cartographer** | Discover all **10** Secret Combos | **Cartographer's frame** — your minimap gets a hand-drawn-ink parchment border; your chain-combo rank flash renders in ink-splatter | UI+FX |
| 15 | **Naturalist's Vow** | Resolve **6 different cryptids in a single match** with **0 player kills** | **Moss-cloak skin** — full Sprout skin of living moss; stands perfectly camouflaged (visual only) in Deep Grove biome tint | Skin |
| 16 | **Fortune's Favorite** | Roll **100** Lucky Stump jackpots (`LORE.md §3.3`) | Title *"Fortune's Favorite"* + **gold `?` halo** — the bobbing `?` glyph follows *you* for 3 s after any jackpot (the lucky one is marked) | Title+FX |

**Balance note on #15:** "6 different cryptids in one match, zero kills" is the pacifist-mastery capstone — it requires Cold→Bloom→Rain Fever swings or a full match's patience, deliberately *harder* than the kill-route equivalents, and its reward (camouflage) is flavor-only (no hitbox/stealth effect — the sim does not know the skin exists).

**Trophy telemetry integrity:** all 16 feats are server-side lifetime counts over `almanac_discoveries` + match summary tables (loop2 §5.3's pipeline). Feats involving bot-cryptids credit only human-resolved telemetry. No feat is achievable in a private/solo lobby (match_key must reference a standard 24-slot lobby instance).

---

## D. Acceptance criteria for Loop 3 (what "done" means for this doc's scope)

1. All 12 cryptids specified with Spawn / Reactive / Guaranteed Reward / Chain-joints, each satisfying the 7 anti-camp invariants (§A.0) — ✓ above.
2. Cryptid material economy bounded: per-match per-player take ≤ ~80 ⚡-equivalent, all combat effects ledger-bound and speed-capped (GDL-1, `SPEED_BONUS_CAP`) — ✓ §A.2 budget check.
3. Every cryptid has a *knowledge-based* outplay executable by a pip-less player (Pillar 5: counterplay costs knowledge, not investment) — ✓ each Reactive row.
4. Almanac schema additive (`002_almanac.sql`), orthogonal to power/shop columns, server-authoritative, bot-blind — ✓ §B.2.
5. 48 entries enumerated across 5 categories with IDs — ✓ §B.1.
6. "???" clue contract: veiled/teased/discovered states, no numeric/mechanical leaks, capped tease rate — ✓ §B.3.
7. 16 trophies: feat-only, render-only, zero stat/MMR/shop coupling, one-way cosmetic dataflow — ✓ §C.
8. Sim test hooks for Loop 5: (a) determinism hash covers cryptid director state; (b) `CRYPTID_MAX_ACTIVE ≤ 3` asserted over a 10k-tick bot arena; (c) once-per-player reward lock asserted (second resolution yields XP only); (d) almanac discovery events replay-identical across two worlds.

## E. Open questions for Loop 3 review

- **Q1:** Is 150 s too long for Baba Yaga's Hut stroll in a ~15-minute match rhythm? (Leaning: keep — she's a *destination*, and map-relative travel time is the cost.)
- **Q2:** Should the Shadow (#10) mirror emotes too (emote-spam fake-outs)? (Leaning: no — emotes are the social channel, not a combat verb; keep the mirror to movement/chop/dash.)
- **Q3:** Do Golden Beetle swarm spawns (hot-hand trigger) need suppression in bot-only lobbies for headless benchmark noise? (Leaning: yes — director no-ops when zero humans connected, keeps `headless_bot_arena_3000_ticks` timing stable.)
- **Q4:** Almanac discovery on disconnect forfeiture — is match-must-complete too harsh for the `.io` drop-in crowd? (Leaning: keep forfeiture for *combos* and cryptids, but allow fever-event discoveries to persist on disconnect — climate observation isn't match-bound skill.)
