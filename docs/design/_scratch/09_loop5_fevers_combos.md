# Loop 5 Scratch — Fevers & Combos as World-Event & Hidden-Mastery Quests

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 5 (Open-World Quest Layer) — scratch input for `06-LESHY-QUESTS-AND-EXPANSION.md` expansion
**Status:** Draft
**Feeds:** Pillar 3 (Thermostat Warfare), Pillar 4 (Living Collectibles), Pillar 5 (Anti-Snowball & Counter-Knowledge)
**Reads as prerequisites:** `client/js/almanac.js` (fever_01–fever_06, combo_01–combo_10 — exact wire IDs), Loop 2 scratch (`loop2_chain_engines.md` Chains 1–8), Loop 3 scratch (`loop3_relics_and_strains.md` relics/strains, `loop3_cryptids_and_almanac.md` cryptids, `loop3_hybrid_evolutions.md` hybrids), Loop 4 scratch (`loop4_events_and_bosses.md` §2 Fever events, `loop4_lore_codex.md` map props), `06-LESHY-QUESTS-AND-EXPANSION.md` (Q1–Q10 quest frame).

**Design law for this whole document — the "Weather Is a Door" rule:**
> The 6 Fevers and 10 Combos already exist as Almanac telemetry (`fever_seen`, `combo_seen`). This layer adds **no new mechanics and no new buttons** — each entry becomes a *world-state secret quest*: a multi-beat, map-spanning deed that only opens while its Fever is live or its Chain conditions hold, discovered by players who read the world instead of the HUD. Every quest obeys the 06-doc quest laws: **no quest markers, no tutorial text** (riddles and codex murmur only), **one discovery credit per player per match** (`AlmanacDiscovery` exactly once), **blessings are rule-flavored nudges ≤ +12%, biome- or faction-gated, and survive death**. Elden-Ring style means: the world tells you quietly, the map says nothing, and finishing it feels like you got away with something.

**The expanded map (scratch proposal, feeds `06` §1 map overlay):** the 200×200 world gains named *settlement regions* — pure position-derived zones like the existing `biome_at(seed, tx, ty)` gate, no new terrain data. Six anchor places recur throughout this doc:

| Place | Position (seed-derived zone) | One-line identity |
| :--- | :--- | :--- |
| **The Root-Market** | map center, on Leshy's chain-heart | The neutral bazaar of stumps and haggling — Baba Yaga's storefront when her hut is parked. |
| **Sadko's Wharf** | north coastal rim (Q-1 Drowned Bell country) | A drowned fishing town; the tide keeps its ledgers. |
| **The Sunken Salt-Flats** | southeast CoastalFringe lowland | A pre-war salt basin; rust, brine, and buried inscriptions. |
| **Bell-Foundry Row** | east Ashen Clearings | A Guild-company town built around the great smokestacks — the valve district. |
| **The Lantern Cape** | northwest coastal spit | A dead lighthouse on a cliff; the last light Leshy's chain still reaches. |
| **The Quiet Commons** | Deep Grove interior | A chapel-town of moss rings and bell posts; where the Sprout faithful sit still. |

All six are **cosmetic/quest zones only** — the sim treats them as existing tiles; quests read "is the player standing in zone X while state Y holds" exactly like the Q-4 attunement scan (1 Hz, cached per player).

---

## PART I — THE SIX FEVERS AS WORLD-STATE SECRET QUESTS

*Wire IDs and names are exactly `client/js/almanac.js` `FEVERS`. Each quest below layers on the Loop 4 §2 Fever event already running; it converts "witness the weather" into "the weather opened a door — walk through it."*

---

### fever_01 — Gaia Bloom · *The Cathedral Root*

**Almanac tease (unchanged):** *"Leshy, tall as a cathedral, walks the grove. Memorize what winning looks like."*

**Quest title:** **The Cathedral Beneath the Market**

**The door:** When Gaia Bloom (≤ 16.5°C) goes live, Leshy walks the map — and **where his footfall shadow crosses the Root-Market's central stump-ring, a Cathedral-Root hatch unseals**: a faint golden seam splits the moss in a 3-tile ring around the market heart, visible only while the Bloom holds. No event feed line, no ping. Players who memorized the codex ("the chain does not count; the chain *remembers*") go looking.

**The deed (3 beats):**
1. **Witness the seam** — stand inside the 3-tile ring while the Bloom is live (the Q-2-style commune beat, 2 s hold, rooted).
2. **Feed the root a memory** — while standing in the seam, plant a **Gaia Blossom Cherry sapling** (strain_02) *inside Leshy's Chair-Ring moss circles* (`loop4_lore_codex.md` §3.4) — the cathedral root drinks the petal-fall and the seam widens to a stair-decal (visual only; no hole in the tile grid).
3. **Ring the market bell** — during the Bloom's final 30 s (the event's fade window), an NPC-less bell-post in the Root-Market tolls once for every Cherry in the ring. **3 tolls** opens the vault: a one-per-match **Cathedral Rootcache** drops at the seam — `Talisman Echo`-grade blessing **"Cathedral Heart"**: your Saplings planted within any settlement zone grow at **+12%** rate for the match (Q6-legal: settlement-gated, ≤ +12%, survives death).

**Why it's a quest, not a buff:** the Bloom window is short and contested; the Cherry strain must be cross-bred (Loop 3 §2 table: Gaia Bloom local + Mature Grove Tree) *before* the next Bloom arrives. It's a build-order commitment, not a weather visit.

**Cross-links:** **Gaia Blossom Cherry** (strain_02 — the key and the offering) · **Kupala's Midnight Fern** (relic_16 — its Legendary roll is weighted inside the Rootcache; the cathedral blooms at "the hour nobody names") · **Echoing Acorn** (relic_04 — holding it doubles the bell-tolls heard: 3 tolls from 2 Cherries; the acorn "falls twice," the bell rings twice) · **Leshy's Shadow** (cryptid_10 — if the Shadow is trailing you when you open the vault, it *bows* once: a codex-only line, no telemetry).

---

### fever_02 — Temperate Grove · *The Truce Ledger*

**Almanac tease (unchanged):** *"The world, holding its breath. Historians will call this the good part."*

**Quest title:** **The Ledger of the Good Part**

**The door:** Temperate weather (16.5–20.5°C) is the "nothing happens" band — which is exactly the trick. During any Temperate period, **the Root-Market posts a visible-but-wordless Ledger Stone**: a moss-covered slab where neutral factions have, per the codex, kept a record of *every truce ever kept*. The quest is invisible to anyone expecting action: it asks you to be boring on purpose.

**The deed (3 beats):**
1. **Sit for the count** — stand within the Ledger Stone's 2-tile aura with **zero combat actions** (no chop, no attack, no build) for **20 continuous seconds** during Temperate. The Stone's moss glyphs light one by one — a counting ritual. Any damage taken or dealt resets the count (the Sirin problem: one voice feeds the sorrow; here, one act of war closes the book).
2. **Bring the neutral party a witness** — while the glyphs are lit, **Baba Yaga's Walking Hut** (cryptid_02) must pass within 8 tiles of the market (she patrols the quiet corners — Temperate is *her* window per the codex). Her chicken-tracks glow gold through the stone: the market stamps the entry.
3. **Sign it** — pay the Hut's price: drop **5 🪵 + 5 🌿 into the Ledger Stone** (a voluntary sacrifice — the exact inverse of every Guild toll sign on the map, which only ever *take*). The Stone closes; blessing **"Truce-Keeper"**: for the remainder of the match, **Lumberjack waves that spawn while you stand inside any settlement zone skip you as a target for their first 6 s** (faction- and zone-gated, no stat change — Lumberjacks respect the signature, then resume work).

**Why it matters competitively:** it's the only quest that makes *Temperate* — the dead band — worth planning around. Bots never do it (bots don't discover, per 06 §"Bots don't discover"), so a human who banks Truce-Keeper mid-match walks into the next Smog wave with a 6-second head start on every contested objective.

**Cross-links:** **Baba Yaga's Walking Hut** (cryptid_02 — the required witness; her Scrapyard-Market doctrine *is* the quest's fiction) · **Domovoi's Hearth-Debt** (relic_14 — holders skip the 5/5 payment; the housekeeper vouches for you, "warmth billed by the hour" applied as credit) · **Sirin, Songbird of Sorrow** (cryptid_11 — if Sirin is perched within 12 tiles during the 20 s sit, the glyph count requires *double* duration but the blessing upgrades: her song endorses a deeper truce — one voice feeds it, and you out-still her).

---

### fever_03 — Koschei's Smog · *The Valve Ledger*

**Almanac tease (unchanged):** *"The Guild's furnaces on the horizon, billing by the lungful."*

**Quest title:** **The Smokestack Confession**

**The door:** During Smog Haze (20.5–23.5°C), Bell-Foundry Row's three great **smokestacks each expose a rusted valve wheel** at their base (re-skinned Smog Bellows Tower hit-points from Loop 4 §2.3 — the existing 350 HP towers, now given the valve prop). Anyone can smash a tower (the public micro-objective). The *quest* is to **not** smash it.

**The deed (3 beats):**
1. **Sabotage, don't destroy** — bring each of the 3 valves to **below 50% HP without killing it** (the meter-reader's skill test: precise, patient damage; mortars and Domino shrapnel disqualify the beat — overkill pops the tower). A valve at 50% begins to **hiss visibly**: amber vapor leaks sideways instead of up.
2. **Read the ledger in the leak** — the three hissing valves vent a sideways smoke-plume each; the plumes are angled. Standing where **all three plumes visually cross** (a single 2-tile triangle point on Foundry Row — different every seed, since valve angles are seed-derived) reveals, written in the settled soot on the ground, **Koschei's off-book ledger**: the secret record of what the Guild *actually* bills Lukomorye (codex fiction: the smoke is currency being minted; this is the mint's private account).
3. **File the complaint** — stand on the soot-inscription and **chop any Guild Propaganda Banner** (`loop4_lore_codex.md` §3.4 — the "SMOKE IS PROSPERITY" pennants) while holding the inscription's knowledge: the banner's drop ("1 wood and one lie") becomes evidence. The ledger closes; **−60 Carbon fires once** (the same `relieve_carbon` as one tower kill — you chose the quiet route, same public payoff, zero noise), and the reader gains **"Auditor's Eye"**: for the match, **Guild banner and toll-sign props render their true invoice text** to you only (client-only overlay of existing props — pure information asymmetry, the Rule-Writer flavor without the relic).

**Why it's Elden-Ring-shaped:** the whole chain is *readable from the world* (plume geometry, soot text, banner positions), never from UI. A player who brute-forces towers never sees it; a player who watches the smoke like weather does.

**Cross-links:** **Koschei's Charcoal Bonsai** (strain_09 — planting one at the plume-crossing point stabilizes the soot inscription for 60 s: "the smoke never quite lands," except on its own kind) · **Bottled Acid Cloud** (relic_07 — pouring the bottle's rain on the inscription *washes it away* but weights the next relic roll toward Legendary: evidence destroyed, sky compensated) · **Sirin** (cryptid_11 — she perches on the middle valve during Smog, the gloaming band being hers; her presence marks which valve is the *keystone* of the plume triangle — the sorrow-bird always knows where the lie is thickest).

---

### fever_04 — Acid Rain · *The Salt-Flats Inscription*

**Almanac tease (unchanged):** *"The sky files a complaint in green."*

**Quest title:** **What the Rust Was Hiding**

**The door:** Acid Rain (23.5–26.0°C) corrodes everything — and in the **Sunken Salt-Flats**, it dissolves the rust crust on the basin's **buried pre-war machinery**. While the rain holds, three **half-sunken iron plates** in the Flats shed their rust in real time (a slow 45 s dissolve, one plate per salt terrace, west to east). What's underneath: **inscriptions** — the old surveyor's marks of the forest that stood before the Flats were Flats.

**The deed (3 beats):**
1. **Read each plate before it heals** — reach each exposed inscription during its **15 s readable window** (the rain re-crusts rust between showers; the windows are staggered so no single camping spot covers two). Standing in the plate's 2-tile aura during the window banks one *surveyor mark* (3 total).
2. **Bring the marks to the water** — carry the banked marks (a held-state, like the Goose carry's quiet cousin — no encumbrance, just a glowing surveyor's stake above your head, visible to all: you are carrying *the map's memory* and everyone can see it) to **Sadko's Wharf** and the **Drowned Bell of Sadko** (Q-1 shrine, `tx 20..180, ty 3..7` — the quest deliberately routes you through the existing shrine network).
3. **Pay the tide** — while the Acid Rain still holds globally, ring the Drowned Bell with all three marks banked (Q-1's own riddles already speak the language: "the sea keeps every bell it swallows"). The tide gives back what it took: blessing **"Salt-Surveyor"** — the **minimap biome tint saturates to full** for you alone for the rest of the match (the secret of `combo_09`'s biome layer, gifted early: you *see* the seven grove-regions while others squint at ±4%). This is a deliberate cross-quest key — Salt-Surveyor makes Biome Reader's walk half-blind no longer, and that is the point: mastery quests feed each other.

**Why the rain matters:** the plates only dissolve under real Acid Rain — and the *Bottled Acid Cloud* relic (relic_07) can **pre-dissolve one plate on demand** (pour it early, bank one mark before the weather arrives). Relic holders get tempo; everyone else waits for the sky. Thermostat Warfare, quest-flavored.

**Cross-links:** **Mirror of Vodyanoy** (relic_12 — holding it at the third plate shows the inscription's reflection *un-reversed* a beat early: the "instant late, on purpose" mirror, inverted into an aid) · **Weeping Willow of Rusalka** (strain_10 — a Willow planted on the Wharf's rim while paying the tide adds a fourth, bonus surveyor mark from the water itself: "give it something worth mourning," and you did) · **Rusalka** (cryptid_03 — her cover-break rule is the quest's hazard: her song drags hardest at the Flats' open ground during rain; the surveyor's walk is a Rusalka-gauntlet by construction).

---

### fever_05 — Iron Giant Alert · *The Evacuated Armory*

**Almanac tease (unchanged):** *"The siren. The horizon stands up. All roots, all hands."*

**Quest title:** **The Bell-Foundry's Empty Vault**

**The door:** When the Mega-Lumberjack erupts (≥ 26.0°C alert), **Bell-Foundry Row evacuates**: the Guild town's shutters slam (cosmetic tile tint), its Lumberjack garrison marches out to escort the Mega — and the town's **Armory Vault door stands unguarded** for exactly as long as the boss lives. A world-raid that empties a company town of its company. The codex joke writes itself: the Guild's severance plan is real, and it's behind the biggest door in Lukomorye.

**The deed (3 beats):**
1. **Cross the evacuation** — reach the Armory door at Foundry Row's center while the Mega is alive (the walk itself is the quest's first boss: the Mega's furnace aura, his Brute escort, and three routed garrison squads all stand between you and the door).
2. **The bell puzzle** — the vault is sealed by the town's **foundry bell**: a 4-bell post row, each bell marked with a Guild rank glyph (contractor, enforcer, heavy equipment, management — the org chart from the codex). The bells must be rung in the order of **who the Mega actually is** — and the answer is *not* on any sign: it's in the codex line "the Mega-Lumberjack is the repo man for the whole forest" — i.e., **the bells of everyone he repossesses, rung lowest rank to highest, with management's bell rung *last and twice*** (the doubled toll is the invoice stamp). Wrong order: the bells toll flat, a 20 s reset, and **the noise spikes your heat on the bounty ledger** — the vault fights back by making you loud.
3. **Repossess the repossession** — the vault opens once per boss lifetime: a **Weapon-Grade Rootcache** — the match's single guaranteed **Epic-or-better relic roll** plus **"Bell-Voice"** blessing: for the rest of the match, **your Pied-Piper noise (Chain 5) carries 12% farther** while the siren weather holds (faction- and weather-gated: you learned the town's bells; now the town's panic obeys you).

**Why it's a trap by design:** the vault's timer is *the boss's HP bar*. Rivals can deliberately heal-free the Mega (feed it, defend it) to keep the town guarded longer — or rush-kill it to slam the vault shut before you finish the puzzle. The quest is a PvP stage disguised as a heist, exactly the Pillar-5 anti-snowball shape: the richest vault on the map is only open while the whole map is on fire.

**Cross-links:** **Overclocked Chainsaw Tooth** (relic_08 — its "Guild work song hum" is the puzzle's metronome: with the Tooth held, the bells' correct order *hums itself* faintly as you pass them — the stolen tool remembers the shop) · **Koschei's Turncoat / Iron-Sapling** (hybrid_02 — an accepted Iron-Sapling may ring management's bell *in your stead* without noise: "some seeds sprout in armor," and the vault trusts armor) · **Perun's Storm Stone** (Q-4 shrine — standing your ground through the Mega's shockwave at the bell-post satisfies Q-4's third riddle *and* the vault's stillness check simultaneously: two quest systems, one read).

---

### fever_06 — World Fever Catastrophe · *The Audit Bell's Two Verdicts*

**Almanac tease (unchanged):** *"The klaxon is not an alarm — it is an audit bell."*

**Quest title:** **Truce or Reckoning**

**The door:** At Catastrophe (≥ 28.5°C), the 30-second klaxon sounds — and per the codex, it is an **audit bell**: Perun clearing his throat at the whole ledger at once. During those 30 seconds (and only then), the **Quiet Commons' great chapel bell** — the one Leshy's faithful built — can be rung by *any* player who reaches it. This is the only quest in the game with a **binary, server-wide outcome**: the quest is not "finish the checklist," it is "choose which verdict the audit records."

**The deed (the fork):**
- **The Truce bell:** ring the chapel bell in the Commons while **carrying zero cursed relics** and **heat ≤ 5** on the bounty ledger. If Catastrophe is subsequently averted (Cooling Ley-Nodes captured, the Loop 4 §2.6 route) while the Truce-ring stands: the world's fever breaks with **+50 bonus ⚡ to every player who dealt zero player damage in the 30 s window** — the audit found *nobody guilty*, and Perun's meteor becomes mere weather. One credit, one blessing: **"Verdict: Clean"** — the match-end Almanac stamps a gold seal on fever_06 (cosmetic trophy credit; the SSS-combo community will hunt it as a style flex).
- **The Reckoning bell:** ring the *same* bell while **carrying any cursed relic** (or with heat ≥ 20). The audit is told the truth: *somebody here is guilty*. The Catastrophe window's stakes double — Cooling Ley-Nodes now drop **two** relic-grade Rootcaches on capture, but player-on-player damage during the window **pays out at 150% bounty** for both killer and victim's ledger. If the world survives a Reckoning-rung Catastrophe, the ringer alone gains **"Verdict: Debt"**: for the rest of the match, all Guild tolls and Witch's Tollgates (relic_05) read them as *paid-up* — Koschei respects a confessed debtor more than a hidden one.

**Why binary:** it's the only Fever quest that changes *other players'* outcomes, not just your own — a social set-piece in a 30-second window. The Truce demands you arrive at the apocalypse poor and peaceful (dumping cursed relics on purpose — the 2 s "Break the Bargain" channel, rooted, while the world burns); the Reckoning demands you arrive *rich in sin*. Both are Elden-Ring endings, and the bell doesn't judge which you choose.

**Cross-links:** **Firebird Feather** (relic_02 — the feather's "the fire remembers you" tell disqualifies the Truce ring even at zero other curses: the fire is a witness; carrying it into the chapel rings Reckoning by default) · **Leshy's Compass** (relic_03 — during the 30 s window it points at the Commons chapel bell instead of "what the forest misses most": the guardian's last want is a verdict) · **Chernobog's Blight-Root** (hybrid_06 — a Blight-Root evolved player hears the Reckoning bell as a *duet*: both verdicts offered at once, and their choice is recorded in the Almanac either way — "a root that ate a shadow" gets a shadow's ballot) · **Zhar-Ptitsa Herald** (hybrid_03 — if the Herald is alive at the window, the firebird physically lands on the chapel roof and the Truce bell requires zero cursed relics *including those held by teammates within 12 tiles* — the messenger checks everyone's pockets).

---

## PART II — THE TEN COMBOS AS ENVIRONMENTAL MASTERY & DISCOVERY QUESTS

*Wire IDs and names are exactly `client/js/almanac.js` `COMBOS`. Chains 1–8 (combo_01–08) keep their Loop 2 combat engines untouched; each gains a **Mastery Deed** — a map-spanning environmental expression that converts "executed the chain N times" into "the world remembers where you did it." The two Secret Combos (combo_09, combo_10) become full discovery pilgrimages. All discovery credits remain the existing one-per-player-per-match `combo_seen` bits.*

---

### combo_01 — Chain 1, The Ley-Line · *Mastery Deed: The Lighthouse Wires*

**Quest title:** **Light for the Lantern Cape**

**The engine (unchanged, Loop 2 §2):** Solar/Wind grid Overcharge → Arc Discharge forking on Wet targets. `combo_01` still credits on first full-chain execution.

**The Deed:** The **Lantern Cape lighthouse** has been dark since the war began (codex prop: the last light Leshy's chain still reaches). Its lens is intact; its *power* is gone. **Wire a Ley-Line to it:** during any weather, build a Ley-Line grid whose arc-geometry (Loop 2 §2 "Resonance shapes") **terminates at the Cape tile** — specifically, an Overcharge that fires while **two of its turret bullets fork across open water within the Cape's 8-tile coastal ring** (the arcs themselves are the cable-layers; the fork is the current jumping the gap). Three such water-forking Overcharges at the Cape **relight the lens**: a map-visible slow gold sweep from the northwest spit, once per match.

**What the light pays:** the sweep illuminates — for 60 s — every **prop secret in its beam's path** (chicken-track trails, the Duck's Ponds, Leshy's Chair Rings, soot inscriptions): the lighthouse is a *discovery engine*, not a damage tool. And the lighter gains **"Lamplighter"**: your Ley-Line grids render on *rivals'* minimaps as forest-green instead of grid-gold for 5 s after each Overcharge — the Guild's targeting scopes lose you; the forest doesn't (rule-nudge, information-tier, no numbers).

**Cross-links:** **Volt-Birch** (strain_05 — one Volt-Birch planted on the Cape's cliff base counts as a grid node for the wiring beat: "do not shelter beneath it" now has a strategic exception) · **Perun's Lightning Jar** (relic_11 — the jar can *seed* one water-fork on demand: the thunder god's missing tithe, spent on a lighthouse he apparently likes) · **Vodyanoy Conductor** (hybrid_01 — an accepted Conductor may stand in the surf at the Cape and conduct the fork themselves once: "when water and storm agree on a courier," the courier lights lamps).

---

### combo_02 — Chain 2, The Gaia Surge · *Mastery Deed: The Bloom Procession*

**Quest title:** **Walk the Blessing Down the Road**

**The engine (unchanged, Loop 2 §2):** the Pyro-Sequester thermostat loop — burn local, bloom local, harvest the temperature swing.

**The Deed:** Gaia Bloom is a *local* state (Loop 4's bloom windows) — and local blooms **drift**: the deed is to **carry one from settlement to settlement**. Start any local Bloom at the Root-Market, then **walk it east along the settlement spine** (Root-Market → Bell-Foundry Row → Sunken Salt-Flats) without letting the local Fever leave the 16.5°C band at your position — re-sequestering as you go (planting, shrine auras, cold ground: the whole Chain 2 toolbox as a *moving hearth*). **Keep a local Bloom alive at your feet for 90 continuous seconds while crossing all three zones** and the Bloom **processes**: petals (visual only) fall along the entire walked road for the rest of the match — a gold-pink trail every player sees, marking where a Surge-master walked. First processor banks the deed.

**What the procession pays:** **"Bloom-Bearer"** — during any future local Bloom, harvest yields read their **+50% event bonus at the *edge* of the bloom radius** for you (position-mastery: you learned where a bloom is softest; a 12%-tier positional nudge, bloom-gated). The petal-road itself becomes the match's prettiest signal line — free wayfinding for teammates, free bait for ambushers. Both by design.

**Cross-links:** **Gaia Blossom Cherry** (strain_02 — Cherry petals in your column extend the procession's grace window by 15 s: the tree that heals buildings heals a parade) · **Firebird Feather** (relic_02 — carrying the feather makes the procession *flare* at Foundry Row: one involuntary local +0.5°C pulse you must re-sequester through; the fire audits your thermostat mastery mid-walk) · **Albino Stag** (cryptid_06 — the Stag will pace the procession at 10 tiles for as long as it runs: "she hears everything but the patient," and a 90-second sequestering walk is the quietest loud thing in Lukomorye).

---

### combo_03 — Chain 3, The Cryo Net · *Mastery Deed: The Winter Court*

**Quest title:** **Set the Table for the Whirlpool**

**The engine (unchanged, Loop 2 §2):** Cryo-Net primed freeze → Kinetic Debt Ledger → shatter payout, the LAW economy of cold.

**The Deed:** Vodyanoy's Whirlpool (cryptid_12) pulls at everything — and the Winter Court is held *in* it. During any weather, **flash-freeze (primed net) three Lumberjack-faction targets and shatter each while they stand within the Whirlpool's pull radius** — the vortex becomes your shatter-chamber, the debt-prison's cells literally set in his court. The Whirlpool, fed three frozen-and-shattered debts, **stills for 30 s** (calm water, map-visible: the Vodyanoy has adjourned) and the LAW player who set the table gains **"Court Adjourned"**: their Cryo Capacitor **holds banked momentum debt across death** for the rest of the match (the standard reset rule, waived once — a rule-bend, not a number).

**Why the Whirlpool:** it's the map's most hostile utility — everyone else routes *around* it. The Cryo mastery quest routes *through* it, converting the game's oldest hazard into the debt economy's bank vault. "Feed it wisely, not bravely" — the codex line is the quest's entire design doc.

**Cross-links:** **Mirror of Vodyanoy** (relic_12 — holding the Mirror while the court sits shows each frozen target's banked momentum value *before* the shatter: the reflection runs an instant late, so you see the debt land twice — pick your richest cell) · **Frost-Pine** (strain_07 — a Frost-Pine planted on the Whirlpool's rim pre-primes Wet for the first net of each freeze: "the cold is polite about it," and courtesy is +1 free priming) · **Vodyanoy Conductor** (hybrid_01 — an accepted Conductor may bank *one* of the three debts personally instead of via net: the courier knows the court's schedule).

---

### combo_04 — Chain 4, Domino Timber · *Mastery Deed: The Chasm Bridge & the Watchtower Gallows*

**Quest title:** **Fell It Where It's Needed**

**The engine (unchanged, Loop 2 §2):** half-HP tree → vine-pin → shrapnel → Overgrowth cascade, `δ = 0.6` per echo.

**The Deed (two named variants, either banks the deed — mastery is mastery):**
- **The Chasm Bridge:** the **Salt-Flats basin's north edge** is a 6-tile chasm-trench (existing water tiles, quest-framed). **Cascade-fell trees across it** such that **three falling trunks in one cascade cross the trench in sequence** — each falling trunk becomes a 20 s walkable bridge-log (knock physics repurposed: the fall *is* the build). Three logs from one cascade = a full crossing: you bridged a chasm with the forest's own collapse timing. The bridge is *public* (anyone may cross; the builder is anonymous — your mastery becomes infrastructure, the .io-civics flex).
- **The Watchtower Gallows:** Bell-Foundry Row's tallest **Guild watchtower** (a permanent quest prop, 600 HP, otherwise inert scenery) stands over the propaganda banners. **Domino-cascade a full route into it** — the tower's fall **crushes every banner in its collapse cone** (each drops its "one lie") and, if the Mega-Lumberjack or any Brute stands in the cone, they take the tower's full fall-damage as one AoE (a deliberately staged Domino payoff: the engineer's boss-killer, planned a minute in advance).

**What it pays:** **"Timberwright"** — your cascades' echo waves (Loop 2's shrapnel echoes) no longer decay on the *first* fork when the cascade crosses water (δ 0.6 → 0.85 for hop 1, water-crossing only — the log-bridge lesson learned: wood carries force *over* water better than through it).

**Cross-links:** **Hourglass Bark** (relic_06 — the bark's rising-sand tell marks which trees in the cascade are half-HP: "the tree does not explain itself," but it does keep excellent time) · **Ironbark Oak** (strain_01 — an Ironbark felled across the chasm makes a *permanent* (rest-of-match) log-bridge: metallurgized wood, one crossing, no decay — the expensive bridge for the rich builder) · **Golden Beetle Swarm** (cryptid_07 — herded by felled timber: a cascade deliberately routed through beetle country herds the swarm across your new bridge, seeding the far side — the two cryptic systems meet on your carpentry).

---

### combo_05 — Chain 5, The Pied Piper · *Mastery Deed: The Doorstep Delivery*

**Quest title:** **Someone Else's Doorbell**

**The engine (unchanged, Loop 2 §2):** noise-economy aggro leash; kite the boss; hand it to the loud and the unwary. Visible tether, loud rings, rubble tax.

**The Deed:** deliver the leash to a *named address*. **Pied-Pipe a Chainsaw Brute (or the Mega itself) into one of:** (a) **a rival's Golden Eco-Shrine toll-ground** — the goose economy's sanctum — where the shrine's own defense turret-line turns the boss into a credit-fountain for *you*, the leash-holder, at δ 0.6 of turret damage; or (b) **the Vodyanoy's Whirlpool** — feeding the piper's package to the court that eats deliveries; or (c) **a cryptid's lair tile** (Hut, Stag's grove, Sirin's perch) — where the cryptid's own reaction rules (the Hut's door, the Stag's flight, Sirin's song) engage the boss. **One boss, one named address, leash held the entire delivery:** the deed banks at the handoff moment.

**What it pays:** **"Bell-Ringer"** — your Pied-Piper tether line renders *faded to rivals* (60% opacity) for the first 4 s of each leash: the delivery boy learned to be quiet about it. Information-tier only; the loud-ring counter-tells stay fully intact (Pillar 5: counter-knowledge survives; the * initiating* player just gains a shorter tell — the skill-reward, not a stealth nerf to counterplay).

**Cross-links:** **Witch's Toll** (relic_05 — "her gate has no fence, only a price": a Toll-holder may pay the leash through a Tollgate, and the boss *itself* pays the toll — the gate bills whoever is loudest, and the loudest is always the delivery) · **Yaga's Stupa** (relic_13 — feed the Stupa the delivery instead of a lair: "grinds what you feed it" — a piped Brute ground in the stupa yields double debt-payout but the noise aggros the *Hut*: the riskiest address on the list) · **YagaApprentice / Baba Yaga's Apprentice** (hybrid_04 — an accepted Apprentice can designate the Hut's current position as the delivery address remotely: "the interview is survival," and this is the graduate's homework) · **Koschei's Ledger** (Loop 4 CEO relic — ledger-holders read the boss's aggro target exactly, making them the perfect *recipient*: the quest inverts, and delivering to a Ledger-holder is the mastery player's cruelest joke).

---

### combo_06 — Chain 6, The Wet Primer · *Mastery Deed: The Rainmaking Route*

**Quest title:** **Weather, on Schedule**

**The engine (unchanged, Loop 2 §2):** Wet-status priming from rain, mist, and cryo puddles — the conductive battlefield's fuel line.

**The Deed:** Wet primer is usually *opportunistic* (you prime where the weather already is). The mastery quest makes it a **courier run**: during a single Acid Rain event, **carry one Wet primer from each of the four map quarters to the Root-Market center** — the primer travels as a held status that must not dry (a visible droplet-halo above your head decaying over 45 s; entering a new rain-cell, a Gaia mist pocket, or a cryo-shatter puddle refreshes it). Four primers banked at the Market's center **weld them into a Rain-Maker's Sigil** (cosmetic ground-decal, once per match): for the next **120 s**, the sigil's 4-tile radius counts as *rain-cell terrain for Wet-priming only* (no damage, no corrosion — a dry-day rain-shrine: your Ley-Line arcs fork and your cryo-nets prime off it).

**Why it's hard:** the 45 s decay forces route-planning *through* weather cells — the quest is literally a read of the whole climate map at speed. Sprint-speed vs. the encumbrance of caution; the thermometer as a racetrack.

**What it pays:** **"Rainmaker"** — your personal Wet-apply radius on primed targets widens 1 tile (positional nudge, 12%-tier, Wet-gated) — and every future sigil you weld lasts 180 s. The Rainmaker's Market sigil becomes a *public* duel-site: conductive ground in the neutral zone, the whole server's chain-lightning players drawn to one fountain.

**Cross-links:** **Bottled Acid Cloud** (relic_07 — the bottle refreshes a decaying primer anywhere: "a rainy day, kept in a bottle," finally in its element — the courier's canteen) · **Mirror of Vodyanoy** (relic_12 — the mirror's lagging reflection shows the primer's decay halo one beat behind: precise refresh timing for holders only) · **Vodyanoy's Whirlpool** (cryptid_12 — the Whirlpool counts as a rain-cell for refresh: the map's oldest water hazard is the Rainmaker's best refill station).

---

### combo_07 — Chain 7, The Bramble Corridor · *Mastery Deed: The Toll-Garden Between Towns*

**Quest title:** **The Forest Grows Toll Booths**

**The engine (unchanged, Loop 2 §2):** Terraforming loop's vines and Brambles as grown infrastructure — routes pre-seeded by whoever planned ahead.

**The Deed:** grow a **living road**: a continuous Bramble-and-Vine corridor **at least 24 tiles long, connecting two named settlements** (any pair: Root-Market ↔ Foundry Row, Wharf ↔ Quiet Commons, Cape ↔ Flats — the seed decides which pair has viable terrain). The corridor must survive **one full Lumberjack wave passing through it** without a gap opening (the wave is the road's structural inspection: they *will* try to clear-cut your toll road; Bramble-Thorn Saplings' grip and vine re-roots are your maintenance budget). A corridor that holds through a wave **flowers**: thorn-blossom decal, map-visible to all, once per match, builder anonymous (public infrastructure again — the .io-civics thread).

**What it pays:** **"Toll-Gardener"** — enemies struck *into* your corridor's thorns by knockback (your own or anyone's) now deposit **1 🌿 to the corridor's builder on each thorn-strike** regardless of distance (the toll booth, finally honest — the forest's ledger versus the Guild's: they leave signs demanding 5 ⚡; yours quietly skims biomass). Rival players may chop the corridor (Pillar 5: infrastructure is contested — the wave tested it, players will too).

**Cross-links:** **Bramble-Thorn Sapling** (strain_04 — the corridor's spine; thorn-grip synergy is the whole quest) · **Rusalka's Silk Ribbon** (relic_15 — a Ribbon-holder walking the finished corridor leaves one *thread-gate*: the next enemy to pass is slowed 0.6× for 1.5 s, "a threat with lace on it") · **Chernobog's Blight-Root** (hybrid_06 — a Blight-Root player's corridor variant swaps toll-biomass for poison-stacks: the same road, a different ledger, both legal mastery).

---

### combo_08 — Chain 8, The Golden Goose · *Mastery Deed: The Calm-Weather Round Trip*

**Quest title:** **Full Value, Both Ways**

**The engine (unchanged, Loop 2 §2):** egg-steal heist; encumbered carry; public ransom banner; 4-minute despawn; full value only in Temperate.

**The Deed:** the Goose economy rewards one delivery. Mastery asks for the **round trip**: **steal the egg, deliver it for full value in Temperate, then — within the same Temperate period — steal and deliver a second egg** (any shrine's; the map usually grants 2+ shrines). Two full-value deliveries inside one calm window, by the same courier, with the Ransom Banner broadcasting your name the whole time. The world's most-wanted, twice, in the only weather that pays full price — the deed banks on the second *delivery*, not the steal.

**What it pays:** **"Master Courier"** — for the rest of the match, your egg-carry encumbrance permits **sprint on Ley-Line grid tiles** (the grids you or allies lit carry you — Chain 1 × Chain 8, the courier network finally paying its electric bill; grid-gated, 12%-tier speed tier, no other carry change). Deliberate cross-chain mastery reward: the two economies of calm weather, welded.

**Cross-links:** **Koschei's Hollow Needle** (relic_01 — the needle's death-refusal is the courier's insurance: "bank nothing but stay alive to try again" is *this quest's* business model, written one loop earlier) · **Witch's Toll** (relic_05 — Tollgates read the courier as paid: the relic's entire cursed point, finally at its intended job) · **Koschei's Duck** (cryptid_04 — the Duck spawns *when eggs are loose* and cannot resist golden bait: a Master Courier's second steal may be Duck-intercepted — the round trip's final exam is outsmarting the needle's own hide-and-seek champion with bait) · **Zhar-Ptitsa** (cryptid_01 — the firebird flees the swift and rests where things burned: a courier carrying through a burnt clearing gets one firebird-scry — the next egg's shrine revealed: the luck layer, legible to the calm).

---

### combo_09 — Secret Combo, Biome Reader · *The Pilgrimage of the Unspoiled Blossom*

**Quest title:** **Carry Spring Across the Whole Forest**

**The existing secret (06 §):** visit all biome bits → `combo_09` fires. It stays exactly as wired (the 4-bit `biomes_visited` 1 Hz scan is untouched — this deed is the *quest narrative laid over the telemetry*, and the Secret-Combo flag keeps it hidden from the Almanac grid until earned).

**The Deed (the mastery expression):** biome-visiting is passive; the pilgrimage is active. During a single **Gaia Bloom**, harvest a **Gaia Cherry blossom** (one petal-item, cosmetic carry — the unspoiled blossom; it wilts if you take **any fire damage**: the Mega's flame trail, Pyro-Sawyer scorch bolts, burning tiles — the whole fire-faction is the exam). **Carry the unspoiled blossom through all seven grove-regions** (the 4 wire biomes + the 3 quest-zone overlays: CoastalFringe, Deep Grove, Ashen Clearings, the Flats, plus Root-Market, Foundry Row, Quiet Commons — "walk the whole forest in one walk"), **ending at the Root-Market**, where — if the blossom is still fresh — it is planted in the market's Chair-Ring and **flowers map-visible** (the one gold-pink point the whole server can see at once: someone walked spring across Lukomorye without letting it burn).

**What it pays:** the standard `combo_09` secret credit, plus — blossom intact — **"Spring-Reader"**: your `biomes_visited` bits now render as a small 7-leaf rosette on your Almanac profile (persistent, cosmetic, the mastery's receipt) and the minimap's biome tint saturates +2% *for teammates within 8 tiles* of you (a walking atlas — positional, information-tier, ≤ 12%-class).

**Cross-links:** **Gaia Blossom Cherry** (strain_02 — the blossom's source and its own best guardian: a planted Cherry in your path heals 1 HP/s, the anti-fire margin a pilgrim plans around) · **Firebird Feather** (relic_02 — carrying the feather makes the blossom *smolder-cursed*: wilt threshold tightens to any fire damage *within 2 tiles* — the fire remembers you, and it remembers what you carry; the feather-holder's pilgrimage is Elite-tier) · **Zhar-Ptitsa / Zhar-Ptitsa Herald** (cryptid_01 / hybrid_03 — the firebird *flees the swift*: a pilgrim who walks (never sprints) within 10 tiles of Zhar-Ptitsa is not scorched but *blessed* — one free fire-immunity pulse; the Phoenix-endorses-couriers rule, and the Herald hybrid may grant the same once per match) · **Salt-Surveyor** (fever_04's blessing — the quest-loop handshake: seeing the regions is half the walk).

---

### combo_10 — Secret Combo, Silent Grove · *The Vigil Beside the Ghost*

**Quest title:** **Grace, Held Perfectly Still, While the Bell Tolls**

**The existing secret (06 § / Loop 3):** Stag's Grace active while a Ghost Sapling is planted → `combo_10`. Untouched telemetry.

**The Deed (the mastery expression):** the Ghost Sapling shows itself only to those standing perfectly still — and the Quiet Commons has a **bell-post that tolls on the hour** (every 120 real seconds, a slow single toll, the town's clock). The vigil: **stand beside a Ghost Sapling — planted on a Commons moss Chair-Ring, in the Deep Groves' stillness — through one full bell-toll, at zero input, with Stag's Grace active, while a Lumberjack wave is within 12 tiles of the Commons** (the wave's proximity is the stillness exam: everything in your body wants to run, and the Almanac's tease is the instruction — *"Grace, held perfectly still, beside a ghost"*). The wave may pass *through* you and must not be engaged; the Stag's Grace evasion carry is the survival verb, not fighting. One toll, one vigil, zero inputs.

**What it pays:** the standard `combo_10` secret credit, plus — vigil held — **"Bell-Still"**: for the rest of the match, **your first 2 s of standing still after any sprint grants instant Stag-tier stillness** (the grace comes faster to those who practiced; stillness-gated, ≤ 12%-tier timing nudge). And the Ghost Sapling you kept vigil beside **bloom-roots**: its Ghost Root drop (Loop 3's reward) is doubled for you — the graveyard economy pays its best mourner.

**Cross-links:** **Albino Stag** (cryptid_06 — the Stag paces the vigil at 10 tiles; "she hears everything but the patient" is the quest's whole text; if the Stag herself beds down during your vigil, the blessing's duration doubles — the forest's rarest sign of approval) · **Leshy's Compass** (relic_03 — during the vigil it points at *you*: "what the forest misses most" is someone finally sitting still) · **Kupala's Midnight Fern** (relic_16 — a Fern-holder's vigil may be kept at "the hour nobody names" (the bell's *second*, silent toll, audible only to them): an alternate, spookier completion path, and the two paths are both legal mastery — the almanac records the deed, not the hour) · **Sirin** (cryptid_11 — her two-voices-break rule is the vigil's hazard: if Sirin sings within 12 tiles, the bell-toll is *doubled* and the vigil requires two still tolls — sorrow testing grace, the two secrets contesting the same quiet).

---

## PART III — CROSS-LINK LEDGER (acceptance map)

Every Relic / Strain / Cryptid / Hybrid referenced above, and the entries that touch it (the "subtle cross-links" requirement — 2–3 per entry, bidirectionally listed for review):

| Entity | ID | Referenced by |
| :--- | :--- | :--- |
| Koschei's Hollow Needle | relic_01 | combo_08 |
| Firebird Feather | relic_02 | fever_06, combo_02, combo_09 |
| Leshy's Compass | relic_03 | fever_06, combo_10 |
| Echoing Acorn | relic_04 | fever_01 |
| Witch's Toll | relic_05 | fever_06, combo_05, combo_08 |
| Hourglass Bark | relic_06 | combo_04 |
| Bottled Acid Cloud | relic_07 | fever_03, fever_04, combo_06 |
| Overclocked Chainsaw Tooth | relic_08 | fever_05 |
| Mirror of Vodyanoy | relic_12 | fever_04, combo_03, combo_06 |
| Yaga's Stupa | relic_13 | combo_05 |
| Domovoi's Hearth-Debt | relic_14 | fever_02 |
| Rusalka's Silk Ribbon | relic_15 | combo_07 |
| Kupala's Midnight Fern | relic_16 | fever_01, combo_10 |
| Ironbark Oak | strain_01 | combo_04 |
| Gaia Blossom Cherry | strain_02 | fever_01, combo_02, combo_09 |
| Bramble-Thorn Sapling | strain_04 | combo_07 |
| Volt-Birch | strain_05 | combo_01 |
| Frost-Pine | strain_07 | combo_03 |
| Weeping Willow of Rusalka | strain_10 | fever_04 |
| Koschei's Charcoal Bonsai | strain_09 | fever_03 |
| Zhar-Ptitsa | cryptid_01 | combo_08, combo_09 |
| Baba Yaga's Walking Hut | cryptid_02 | fever_02 |
| Rusalka | cryptid_03 | fever_04 |
| Koschei's Duck | cryptid_04 | combo_08 |
| Albino Stag | cryptid_06 | combo_02, combo_10 |
| Sirin | cryptid_11 | fever_02, fever_03, combo_10 |
| Vodyanoy's Whirlpool | cryptid_12 | combo_03, combo_05, combo_06 |
| Ghost Sapling | cryptid_09 | combo_10 |
| Leshy's Shadow | cryptid_10 | fever_01 |
| Vodyanoy Conductor | hybrid_01 | combo_01, combo_03 |
| Koschei's Turncoat (Iron-Sapling) | hybrid_02 | fever_05 |
| Zhar-Ptitsa Herald | hybrid_03 | fever_06, combo_09 |
| Baba Yaga's Apprentice | hybrid_04 | combo_05 |
| Chernobog's Blight-Root | hybrid_06 | fever_06, combo_07 |

**Loop-closure notes for the review pass:**
1. **Zero wire changes proposed.** All 16 quests ride existing telemetry (`fever_seen`, `combo_seen`, `biomes_visited`) and the 06-doc `AlmanacDiscovery` once-per-player rule. New blessings (Cathedral Heart, Truce-Keeper, Auditor's Eye, Salt-Surveyor, Bell-Voice, Verdict: Clean/Debt, Lamplighter, Bloom-Bearer, Court Adjourned, Timberwright, Bell-Ringer, Rainmaker, Toll-Gardener, Master Courier, Spring-Reader, Bell-Still) follow the Q6 law: ≤ +12%, gated, death-surviving, one per quest — and would join the `CharmId`-band blessing table in `06` if adopted.
2. **The six settlement zones** (Root-Market, Sadko's Wharf, Sunken Salt-Flats, Bell-Foundry Row, Lantern Cape, Quiet Commons) are the one genuinely new proposal: seed-derived position zones in the `biome_at` pattern, zero terrain data, cosmetic + quest-scan only.
3. **Pillar 5 check:** every quest has a public, contested, or rival-visible element (the petal-road, the petal-blossom point, the bell choice, the Ransom Banner round trip, the chasm bridge's anonymity) — no private power farms.
4. **Three-Tell inheritance (Loop 4 law):** no quest asks for unavoidable damage; every hazard beat (Rusalka's song, Sirin's duet, the wave through the vigil, the Mega-crossed evacuation) has an existing counter verb (Stag's Grace, cover, stillness, knock-surfing).

*Colophon (in the codex's voice, because this doc is going to be read by the same Almanac that renders it):*
*"Six weathers, ten deeds, one forest that keeps score in blossoms and bells. The audit bell thanks you for your custom. The ghost sapling, as ever, is not available for comment."*
