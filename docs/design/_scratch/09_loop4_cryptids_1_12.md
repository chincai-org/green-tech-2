# Loop 4 Scratch — Cryptid Encounter Quests 01–12: The Twelve Interviews

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 4 (Living-World Encounter Quests — narrative layer over the Loop 3 Cryptid Director)
**Status:** Draft for fold into `04-LORE-EVENTS-AND-JUICE.md` §Cryptids and `06-LESHY-QUESTS-AND-EXPANSION.md`
**Feeds:** Pillar 4 (Living Collectibles), Pillar 2 (Recursive Engine), the Open-World Secret Quests layer (`06-LESHY-QUESTS-AND-EXPANSION.md`), Almanac C-01…C-12 entry flavor, event-feed copy.
**Reads as prerequisites:** `loop3_cryptids_and_almanac.md` §A.0–§A.2 (the Cryptid Director, spawn gates, guaranteed rewards), `loop4_lore_codex.md` §0 (the voice of Lukomorye), `LORE.md` (cast).
**Hard inheritance:** these quests are the *narrative skin and staging* of the twelve encounters Loop 3 already specced. No new entity kinds, no new protocol surfaces, no new numeric constants beyond stage-count and window timers owned by the Cryptid Director's per-kind quest state (additive, hash-covered, invisible to old clients). Where this doc says "reward," the reward is the Loop 3 guaranteed reward unless a *new* secret gift is named — and every new gift obeys the Loop 3 budget check (~80 ⚡-equivalent cap) and GDL-1.

---

## 0. What an "Encounter Quest" is (the shared contract)

Each of the twelve cryptids carries a **multi-stage quest** the way a villager carries a rumor: nothing is marked, nothing is queued, nothing appears in any tracker. The quest *is* the encounter.

1. **One unique interaction grammar per cryptid.** Twelve cryptids, twelve verbs. No two quests use the same input family. Tracking, bargaining, weaving, outwitting, housekeeping, listening, choreography, invoice-settling, exhausted-following, self-confrontation, rhythm antiphony, and judgment-feeding. If a reviewer can describe two of these quests with the same verb, the design has failed.
2. **3–4 cryptic stages per quest**, always in this shape: **Trace** (how you first notice — a sign, not a marker) → **Approach** (the trust-test, confrontation, or riddle) → **Resolution** (the correct act, which is never "walk up and press E") → **Secret Gift** (where named, a world-shift beyond the material reward).
3. **Nothing is explained.** Every stage is legible through world-signs (footprints, smoke shapes, song cadence, floating debris) — never text instructions. The only text is one *First Whisper* line in the event feed when the Trace stage begins, written in the grandmother-voice of `loop4_lore_codex.md` §0.
4. **Two outcomes, both world-visible.** Solved and angered each write a small, permanent-for-the-match change onto nearby towns, weather, or other quests (the **Dynamic World Reaction**). Cryptids do not have HP bars; they have *opinions about you*.
5. **Cross-links are structural, not decorative.** Each quest names 2–3 Relics, Strains, Hybrids, Fevers, or Combos that its stages touch, so the discovery web of the Almanac reads as one organism.
6. **Anti-camp and anti-farm are inherited**, not restated: once-per-player-per-match material rewards, kind cooldowns, dwell leashes, and max-3-concurrent all come from the Loop 3 Director. A quest re-run grants progress and XP only.

Stage-count summary table is at the end (§14). All quest copy lines below are final display copy candidates.

---

## 1. 🔥 `cryptid_01` — Zhar-Ptitsa (Firebird)
### *The Quest of the Cold Pyre* — grammar: **forensic ash-footprint tracking**

> *First Whisper:* "Something golden walked out of the fire, dearie. Barefoot. On coals."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | After any burned town in the Ashen Clearings cools (Smog Haze scars, boss-fire), faint **gold-on-ash footprints** appear, walking widdershins away from the ruin. Each print stays visible 10 s *after you first see it* — the trail closes behind your eyes like water. Sprinting near a print "seals" it instantly (her footprints hate haste); only walk-pace reading keeps the trail alive. |
| **2 — Approach** | The trail runs 30–40 tiles and ends at a **cold pyre**: a spot where something burned, but the ash is *white*, not grey — a place the fire did not finish. Nothing else is there. No bird. The player must realize the pyre is an invitation. |
| **3 — Resolution** | Rekindle the cold pyre: drop **10 wood** on the white ash and ignite it (any fire source — Pyro tech, a burning neighbor tile, a Meteor Crater's edge). She descends to warm herself **for the one who lit it** — not for whoever stands nearest. Then the discipline test: **face away from her** for her full 10 s roost. She lays a feather on the pyre for "the one who warms without grabbing." Look at her, or grab during the roost, and she is gone. |
| **4 — Secret Gift** | If you lit the pyre with wood *felled from the same burned town* (the fire's own children), the ash remembers: the pyre stays warm the rest of the match as a **hearth of hers** — any ally standing in it gains the Firebird Frenzy's speed half (no damage half) once per player. The town's fire, forgiven and repurposed. |

**Dynamic World Reaction**
- *Solved:* every burned town within 20 tiles **scabs over in green** — wild saplings sprout on the burn scars at triple the normal rate for 3 min. The Firebird's perch light-shaft lingers as a landmark (visible 24 tiles — a social signal for other players to go find the trail).
- *Angered (grabbed/looked):* she flees shrieking and **every residual fire in the region burns 25% longer and hotter** for 2 min — the Firebird does not make heat, but she stops *pardoning* it. Mega-Lumberjack pathing biases toward the offended pyre.

**Cross-links**
- **relic_02 Firebird Feather** — the pyre is the lore-source of the feather relic; carrying it while lighting the cold pyre makes the roost timer 15 s (she lingers for her own plumage).
- **hybrid_03 Zhar-Ptitsa Herald** — solving this quest *is* the hidden unlock predicate the Loop 3 hybrid doc gates the Herald on ("the firebird chooses a messenger").
- **fever_03 Koschei's Smog / strain_09 Charcoal Bonsai** — plant a Charcoal Bonsai on a solved cold pyre and its smoke falls *toward* the ground instead of rising (a cosmetic-only tell that the town's debt is settled; ties the strain's "smoke never quite lands" tease to the quest).

---

## 2. 🏠 `cryptid_02` — Baba Yaga's Walking Hut
### *The Quest of the Polite Hand* — grammar: **multi-settlement offering-bowl bargaining**

> *First Whisper:* "A house is walking the coast road. It knocked on a town that didn't deserve it. Tidy up before it reaches yours."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | As the hut strolls its Cool-weather circuit (Loop 3 §A.1 #2), settlements it has passed show signs: **chicken-foot prints in the mud at the gate**, and the town's fence posts all leaning *the same direction* — the direction she went. Reading the lean tells you where she'll be in 60 s. |
| **2 — Approach** | The hut pauses 30 s at whichever settlement currently holds the **largest structure cluster**. While she pauses, a **cauldron-stump offering bowl** appears at that town's gate. Her chimney smoke rises in shapes — the request. **Spiral** = she wants Biomass. **Ladder** = she wants Wood. **Ring** = she wants something *cursed* (a cursed relic from your inventory, temporarily surrendered — she eats the curse off it and hands the relic back). |
| **3 — Resolution** | Place the correct offering in the bowl *before the pause ends*. Correct: the hut rotates until **its door faces you** — an invitation. Wrong: she walks on, and never pauses at *any settlement you own* for the rest of the match. She has a list, and you are now on it, in ink. |
| **4 — Secret Gift** | Knock politely (the ≤1-curse rule is Loop 3's). Inside: Yaga's Bargain, unchanged. The secret: **decline the bargain three times in one match** (three correct offerings, three refusals) and on the third she laughs and drops **Yaga's Toll already paid** — the relic_05 gate-cost is pre-settled for you: for the rest of the match, any gate, door, or toll in the Lukomorye layer opens free. She rewards the only player who came to give, not to take. |

**Dynamic World Reaction**
- *Solved:* every settlement she paused at gains the **Swept State** for 4 min — structure repair rate +, and her strolling track becomes a **safe corridor** 6 tiles wide (Lumberjack pathing treats her leg prints as wall). The whole map can see where she walked by where the wave refuses to follow.
- *Angered (kicked — Loop 3's counter-knock, or a wrong offering):* the noise ping stands, plus her route *reverses through your territory specifically*, kicking up aggro in your biome on the way out. The towns she had favored keep the Swept State; yours does not get visited again.

**Cross-links**
- **relic_13 Yaga's Stupa** — feed the Stupa her chimney-smoke request *item* instead of the bowl and the smoke shapes double (two requests, double reward weight) — the Stupa is her kitchen utensil.
- **relic_05 Witch's Toll** — the triple-decline secret directly settles the Toll; the two items are one economy.
- **combo_08 Goose Run** — an egg-carrier cannot make offerings (encumbered hands, Loop 3), making the hut a cruel mid-heist taunt and a *post-heist* laundering stop: decline a bargain, pay no gate toll on the way out.

---

## 3. 🌊 `cryptid_03` — The Rusalka
### *The Quest of the Braided Strand* — grammar: **stringing footing across water without entering it**

> *First Whisper:* "A green ribbon caught on your ankle at the shore. It wasn't lying there. It was *waiting*."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | Walking the Coastal Fringe during Acid Rain, a **strand of water-silk** catches on the player's leg — silently, no pickup prompt. You are now carrying her grief: the strand trails behind you visibly, 2 tiles of green light, and *she begins to follow the strand*. Wherever you stand near water, the water rises a little. |
| **2 — Approach** | Her song drags (Loop 3). But the quest is not to resist her — it is to find **what she mourns**: one specific drowned tree in the shallows, visibly older and deeper than the rest (a Weeping Willow silhouette under the waterline, strain_10's ghost). The strand on your leg tightens and points as you near it. |
| **3 — Resolution** | She cannot walk ashore — she has no footing. The rite: plant **three saplings in a line from the shore toward her drowned tree**, each one closer to it. As each takes root, she takes one step up the line (a heartbreaking slow walk, 4 s per step, the drag-pull suspends — she is busy hoping). If any of the three saplings is chopped, burned, or killed while she is mid-line, she sinks *and the Sorrow debuff lands on the whole coast for 60 s*. |
| **4 — Secret Gift** | When she steps ashore onto your third tree, she kneels, unbraids the silk from your leg herself, and leaves **half of it** — Rusalka's Silk Ribbon (relic_15). The other half she braids into the willow. The drowned tree rises one stage: it is no longer drowned, merely *wet and old*. |

**Dynamic World Reaction**
- *Solved:* the coastal water within 16 tiles **turns clear** — the mist lifts, and **Wet cannot be primed in that zone for 3 min** (combo_06's local denial; she calms the water that drowned her). Players can see the drowned-willows from shore now — the coast becomes the safest beautiful place in a rain match.
- *Angered (attacked her, or felled her willow):* her grief screams — a noise ping *plus* her pull radius doubles for 90 s, and the coastal fog thickens so heavily the minimap's coastal ring dims for everyone.

**Cross-links**
- **relic_15 Silk Ribbon** — the quest is the ribbon's origin; the relic's "threat with lace on it" quip is now literally earned.
- **strain_10 Weeping Willow of Rusalka** — willows planted in the calm zone after solving grow one stage faster (she tends the grief-trees).
- **combo_06 Wet Primer** — the calm-water zone is the defensive counter to the dominant wet-chain meta, in exactly the way Loop 3's Water-Silk item is the *personal* counter; one lobby-scale, one pocket-scale.

---

## 4. 🪿 `cryptid_04` — Koschei's Duck
### *The Quest of Three Ponds* — grammar: **outwitting a shell-game across decoy ponds**

> *First Whisper:* "Three ponds are lying to you, dearie. One of them is honest. It's the fat one."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | Hollow **eggshell fragments** appear in the Marsh Hollows mud — a nest was hatched, or robbed. Fragments always appear in sets of three, each set pointing to a triangle of three ponds. Following the triangle is the quest's map: no marker, just shells. |
| **2 — Approach** | All three ponds show an identical **duck silhouette** on their surface. Two are reflections of nothing — decoys woven from light. The test: throw a **20+ wood ground-drop** (or a Golden Egg, for the desperate) into each pond in turn. A false pond swallows the offering with **no ripple at all** — the tell is the *absence* of physics. The true pond: the duck surfaces and swallows it with the quack-gulp. Each offering spent on a false pond is bait gone — bring three, or be clever. |
| **3 — Resolution** | Bait the true duck **twice**. First swallow: it dives, taking your offering, and resurfaces at one of the other ponds — the triangle rotates, the shells re-shuffle. Second swallow at the new true pond: it is distended and slow (Loop 3's stun window). Grab = melee `E` during the swallow. Outwitted, not out-run — chasing it is hopeless by design (90 u/s plus +30% per eaten ley arc). |
| **4 — Secret Gift** | In its crop: the **Hollow Needle** (relic_01) and the eaten-arc compensation (Loop 3). The secret: check the ponds in **widdershins order** around the shell-triangle (the direction Koschei's own ledger is wound, per the lore codex's chain-vs-ledger cosmology) and the true pond is *always* the third one checked — the decoys cannot lie to a player who reads the winding. A knowledge shortcut for the second and third duck of a match. |

**Dynamic World Reaction**
- *Solved:* every ley arc on the map **hums for 30 s** — all arc nodes ping simultaneously on the minimap. A free, whole-map audit of Chain 1 for every player, triggered by one person's patience. The duck's kind-cooldown begins, and the eggs are safe until it resets.
- *Angered (wasted all your bait on decoys, or let it eat 3+ arcs):* the duck gains its speed stack unbounded for the rest of its dwell and the ley owner's grid bleeds visibly (arcs flicker gold-then-dead). The wave director does not care, but every Chain 1 player now has a *personal enemy waddling around*, and they all know whose fault it was.

**Cross-links**
- **relic_01 Hollow Needle** — the needle-in-the-duck is the fairy tale honored literally; carrying it thereafter makes the *next* duck's triangle spawn nearer you (the hare is you).
- **combo_01 Ley-Line** — the duck is the living predator of the strongest chain; the quest is Chain 1's counterplay made narrative.
- **combo_08 Goose Run** — an egg-carrier can *sacrifice the egg* to the true pond to vanish the objective (the deny-theft branch) — but to a *false* pond, the egg just sits on the surface, glowing, on the marsh, in the rain, for everyone to see.

---

## 5. 🧦 `cryptid_05` — The Domovoi
### *The Quest of the Ruined Cottage* — grammar: **housekeeping — literal cleanup of a haunted home**

> *First Whisper:* "There's a cottage in the old grove where the windows breathe. Nobody lives there. That's the problem. Somebody *should*."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | A pre-placed **ruined cottage** (an abandoned structure cluster seeded in the Deep Grove per world-seed) is dormant all match. During **Gaia Bloom**, its windows glow faintly and *breathe* (slow alpha pulse). Nothing else marks it. Discovery is a matter of walking the deep woods during the calm. |
| **2 — Approach** | Inside: **litter**. Guild refuse — chainsaw shavings, oil-sludge puddles, torn invoice scraps — as ground objects. Ten of them. Picking up sludge bare-*rooted* applies Poison stacks (the mess bites back); carrying **Biomass** in inventory lets you scoop safely (hands full of good earth, the grandmother solution). |
| **3 — Resolution** | Carry all litter to the **compost mound** outside the cottage door. With the floor clear, the **hearth** relights itself. The final act: leave **5 Biomass on the hearth** as an offering. Not food — *rent*. He moves in on the spot: the glowing eyes appear in the cottage shadow. |
| **4 — Secret Gift** | A solved cottage becomes his forever — and **he adopts**: if you own ≥3 structures anywhere, one pair of eyes appears in *your* base's shadow too (the Loop 3 tenant, arriving with contentment pre-seeded at +2 — he came recommended). Hearth-Charm (Loop 3) applies at both addresses. If you chopped the cottage's walls for wood at any point earlier in the match, he knows, and the adoption is refused: "The house remembers axes." |

**Dynamic World Reaction**
- *Solved:* all settlements within 8 tiles of the cottage gain the domestic bonus — structure repair + and **−1 node on the noise ledger** (the cozy woods are the quiet woods; the charm's piper-tech, radiated outward). The cottage renders warm-lit for everyone: a visible shelter in the Deep Grove where there was a ruin.
- *Angered (chopped the cottage, or left it half-cleaned and abandoned):* the half-done state is worse than untouched — he turns mischievous (Loop 3's structure misplacement) on *your* nearest base, and the cottage's windows breathe *red* for the rest of the match. A visible monument to your laziness that every player walks past.

**Cross-links**
- **relic_14 Domovoi's Hearth-Debt** — the quest is the debt's origin story; carrying the cursed relic *into* the cottage while cleaning evicts him instantly (domovoi hate the Guild's iron — Loop 3 rule made narrative).
- **combo_05 Pied Piper** — the cottage's radiated noise-dampening is the turtle build's new home fixture; the whole anti-noise chain can anchor on one clean house.
- **fever_01 Gaia Bloom** — the cottage only "wakes" in the calm band; the quest is another reason the thermostat's low end is *content*, not just safety.

---

## 6. 🦌 `cryptid_06` — Albino Stag of Lukomorye
### *The Quest of the Patient Walk* — grammar: **sound-only following — move when she moves, freeze when she freezes**

> *First Whisper:* "A white hair on a bush. She's close. Now — the map won't help you, and neither will your feet. Only your ears."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | In the Deep Grove during Gaia Bloom: a single **white hair** caught on a wild bush, faintly luminous. Touching it begins the patient hunt — and she takes the light with her: **your minimap dims to near-black** for the quest's duration. You gave away your sight for her trail. (The strand mechanic mirrors the Rusalka's: a trade you didn't read the terms of.) |
| **2 — Approach** | Her **footfalls sound as soft bell-tones**, spatially panned. The rule of the walk: **move only while she moves; freeze when she freezes.** She stops without warning — every freeze is a listening test. Move during a freeze and she relocates 24 tiles, silent now, the bells gone until you find the trail again (a fresh hair on a fresh bush, if you're lucky). |
| **3 — Resolution** | Three freezes, each shorter: **3 s, 2 s, 1 s**. The final 1-second freeze is the exam — human reaction time is the boss. Survive all three without a single wrong step and the trail ends: she stands in a clearing, facing you. The last rule, and the hardest: **do not press E.** The grab hand is the killing hand. Stand. |
| **4 — Secret Gift** | She approaches on her own and touches her nose to your forehead: **Stag's Grace** (Loop 3). The secret, for those who walked the whole trail *barefoot* (no shoes — i.e., the whole quest performed without boots-class cosmetics equipped): she grants one additional gift — **the Deep Grove leans**: for 60 s, wild trees part from your path (collision waived against wild trees for you alone; structures and enemies unaffected). The forest physically makes way for the patient. |

**Dynamic World Reaction**
- *Solved:* for 60 s the **entire Deep Grove falls silent** — all noise-ledger events in the biome register −1 (the Stag's calm settles the whole wood). This is combo_05's piper-tech as a *biome-wide weather of quiet*, and it stacks with the Silent Grove conditions (players running combo_10 during her grace have their easiest window in the game).
- *Angered (grabbed, or broke a freeze with a sprint):* she vanishes and **never spawns again this match** — one chance per walk, gone. The Deep Grove stays loud, and the mist thickens around the trail's clearing as if the wood itself closed the door.

**Cross-links**
- **combo_10 Silent Grove** — her grace is one of the two halves of the secret combo's easiest execution window (the Ghost Sapling being the other).
- **combo_09 Biome Reader** — the dimmed minimap forces pure biome-sense navigation; quest-solvers learn the wood's shape by sound, which is precisely the mastery combo_09 audits.
- **relic_03 Leshy's Compass** — "it points at what the forest misses most": while her quest is active, the compass needle trembles toward her (she is what the forest misses most, walking).

---

## 7. 🪲 `cryptid_07` — Golden Beetle Swarm
### *The Quest of the Figure-Eight* — grammar: **choreography — complete the swarm's dance without touch, chop, or grab**

> *First Whisper:* "The little golden ones are dancing between two oaks. Do not grab. Do not chop. *Dance back.*"

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | A **gold-dust trail** on the bark of wild trees — grazing sign, in a line, leading to two old trees standing 6–8 tiles apart. The dust glitters faintly at Gaia Bloom. It is not a pickup. Do not sweep it. (Sweeping the dust — touching the trees' bark with melee — ends the trail for that match. The tease's "do not chop" is enforced from stage 1.) |
| **2 — Approach** | The swarm traces a slow **figure-eight** between the two anchor trees, 120 u/s, a loose golden cloud. The dance has an empty **focal point** at the eight's center. Stand exactly in it for 5 s, doing nothing, and the swarm reforms **around you** — a rotating ring, 2 tiles out, humming. |
| **3 — Resolution** | Now the hard part: **walk the eight's path, slowly.** The ring follows your lead. Any sprint, any chop, any ability cast within 6 tiles **shatters the ring** — bites and Poison stacks (contact = 2 stacks, Loop 3), the cloud scatters back to grazing, and the dance must be restarted from the focal point. The Seed-Mortar herd-route from Loop 3 is the *alternative* mastery (crush them all); the dance is the *respectful* mastery (take none of them). |
| **4 — Secret Gift** | Complete one full circuit of the eight and the swarm **lands on you like a mantle** — a 6 s standing shower of gold. Beetle Husk (Loop 3), *plus* the secret: both anchor trees take a **permanent gold-leaf tint** for the match — their wood yield reads golden to whoever fells them later, and the gold-dust trail's trees each sprout one blessed sapling. The dancer leaves the wood richer than the crusher found it. |

**Dynamic World Reaction**
- *Solved (danced):* the two anchor trees and the whole dust-trail bloom — blessed sprouts along the line, gold-tinted anchors, and the swarm itself relocates to *a new pair of trees within 30 tiles* and begins the figure-eight again, for someone else to find. The dance propagates.
- *Angered (crushed the full swarm / shattered the ring by violence):* the trail trees stand bare, the hot-hand counter (3 crits/30 s) that gates the next swarm resets for the responsible player, and the two anchor trees' bark stays scratched — a visible scar the whole lobby walks past.

**Cross-links**
- **strain_03 Golden Ginkgo** — "its leaves remember being coins": a Ginkgo planted at the eight's focal point after the dance keeps one beetle behind as a permanent ornament (cosmetic only), and the tree's gold-fall particle tint matches the swarm's.
- **fever_01 Gaia Bloom** — both spawn gates and both completion rewards are Bloom-locked; the swarm is the calm-weather jackpot the low thermostat pays out.
- **relic_10 Upside-Down Acorn** — carrying it during the dance reverses the ring's rotation (dances widdershins) — no mechanical effect, but it is one of the three hidden conditions for the Almanac's "Ring Turned Widdershins" discovery note on C-07.

---

## 8. ☄️ `cryptid_08` — Meteorite Crater Seed
### *The Quest of the Sky's Invoice* — grammar: **debt settlement — pay a temperature bill before the seed releases**

> *First Whisper:* "A star fell, and the sky sent you the bill. Read it carefully. The sky does not itemize."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | The fireball telegraph lands (Loop 3) — but a **Sky Invoice** also appears in the event feed: *"The sky bills you: −2.1°C, payable at the crater."* The number is seeded from the world's current local Fever — the hotter the world when the star fell, the bigger the bill. The crater burns (fire DPS per Loop 3); the seed sits in the center, pulsing, behind the burn. |
| **2 — Approach** | A **thermometer glyph** stands at the crater rim, reading local Fever in real time. Payment is made by *cooling the crater's neighborhood by the invoiced amount*: plant Frost-Pine (strain_07) around the rim, stand in the rain, shrine-dense micro-climate — every thermostat tool in the game pays down the same debt. The invoice is displayed as a shrinking number. You can watch yourself pay it. |
| **3 — Resolution** | When the debt hits zero, the crater's fire **dies on its own** — the dig is then safe (no DPS during the 5 chops). The danger was never the fire; the danger was the *unpaid fire*. Pay by waiting out the 60 s natural cool instead and the seed still releases — but see stage 4. |
| **4 — Secret Gift** | The seed inspects the receipt. If the debt was paid by **planting** (strain_07 or any living tree in the rim's 8 tiles — paid in *growth*, not in patience), it releases the Meteorite Sprout whole (Loop 3 stats). If paid by *waiting only*, it releases half-wilted: the sprout grows in 10 s instead of 5, sequesters at −2.0/s instead of −4.0 (still Ancient-tier, still once per match). Pouring **relic_07 Bottled Acid Cloud** into the crater counts as paying the whole invoice at once — a rainy day kept in a bottle, spent on a star. |

**Dynamic World Reaction**
- *Solved:* the crater becomes a **sky-glass pool** for the rest of the match — a permanent local cool micro-climate (Ashen Clearing's one cold room): strains planted in the rim's 8 tiles grow +1 stage faster, and the pool's edge shows players' reflections a half-beat late (the Vodyanoy Mirror's signature — the sky and the marsh share a post office).
- *Angered (invoice ignored, seed despawns unpaid):* the invoice **escalates** — the event feed prints *"Interest accrued."* and the wave director's fever_05 Iron Giant Alert biases its next spawn to the crater. The sky bills by the lungful, and it sends collectors.

**Cross-links**
- **strain_07 Frost-Pine** — the polite currency of the sky; "the cold is polite about it" is now a payment method.
- **relic_07 Bottled Acid Cloud** — the whole-invoice instant payment; the relic's "waiting for a landlord" quip resolves — the landlord was the sky.
- **combo_02 Gaia Surge / fever_05 Iron Giant Alert** — the quest is Chain 2's finale exam (every cooling skill converges on a *numbered debt*) and the crater's escalation wires directly into the Giant's siren.

---

## 9. 👻 `cryptid_09` — Ghost Sapling
### *The Quest of the Drained Follow* — grammar: **exhaustion-gated procession — follow the dead at zero energy, feeding nothing to yourself**

> *First Whisper:* "You're empty. Good. Empty people can see the little lights. Don't fill yourself back up — walk."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | At **true exhaustion** — Energy at 0 *and* combo meter at 0, the world's sound mutes and desaturates — **ghost-lights appear**: three to five tiny sapling shades, walking a slow line across the ground only the empty can see. (During World Fever Catastrophe the processions are longer and sadder — many lights, wide lines, mass-death nights.) |
| **2 — Approach** | Follow the procession at walk pace. The rule of sight: **refilling yourself breaks it.** Energy pickups, shrine regen, rest — any Energy gain makes you *opaque* again, and the lights vanish (they do not despawn; you stop being able to see them). Sprinting also breaks it (exhaustion has no sprint). Stay empty. Stay walking. A sitting duck leading a parade of the dead through a PvP world. |
| **3 — Resolution** | The procession leads to a **grave grove** — the death-site of the *first player* to die this match (or, in Catastrophe, a mass grave of five). The lights circle the site, once, twice, waiting. The act: **plant a sapling in the circle's center, while still drained.** |
| **4 — Secret Gift** | The sapling takes root as a **Blessed Golden Sapling regardless of the roll** + **Ghost Root** (Loop 3). The secret: the procession *bows* — each ghost-light dips forward once — and then dissolves upward instead of fading. A ghost that dissolves *upward* plants a **second, free blessing seed** at the grave grove's edge for whoever finds it next: the comeback economy compounding, corpse by corpse (Pillar 5's anti-snowball, exactly as Loop 3 specced, now with a visible blessing). |

**Dynamic World Reaction**
- *Solved:* the grave grove becomes **quiet ground** for 3 min — the noise ledger cannot fire within 8 tiles, and no Lumberjack path runs through it. Death-sites, the loudest places in the game, become the safest. The snowballer's trail of corpses literally paves the comeback road for everyone behind them.
- *Angered (attacked a ghost-light):* nothing happens — they are already dead, your axe passes through — but **the dead remember rudeness**: your next respawn begins at half Energy, and the event feed prints, once, deadpan: *"The lights saw that."*

**Cross-links**
- **combo_10 Silent Grove** — the drained-follow is the *third* silence condition (with the Stag's grace and standing still); the secret combo's deepest execution is: exhaustion + stillness + ghost, held together.
- **relic_04 Echoing Acorn** — "it falls twice": plant the Echoing Acorn at a solved grave grove and the second fall lands at the *next* death-site anywhere on the map (a teleporting seed, and a breadcrumb for the next procession-follower).
- **fever_06 World Fever Catastrophe** — mass-death nights spawn mass processions; the Catastrophe's comeback economy has a narrative escort.

---

## 10. 🌑 `cryptid_10` — Leshy's Shadow
### *The Quest of Correcting Yourself* — grammar: **self-confrontation — re-perform your own past mistakes, corrected**

> *First Whisper:* "Your footprints are behind you and they are not yours. Or they are. Say hello politely."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | Leaf-shaped footprints trail you, two beats behind (Loop 3's mirror lag, rendered as prints). Turning to look at them finds nothing — the shadow only exists in motion. The prints appear only after you've made **three input mistakes** in the match (whiffed chops, wall-dashes, ability casts into nothing): the forest only grows a shadow for people who err. |
| **2 — Approach** | The shadow stops mirroring and becomes an **examiner**: it re-enacts *your own mistake from earlier in the match* — your wall-dash, your whiffed chop, your poisoned corridor sprint — in silence, then stands waiting. It is asking a question: *what should you have done?* |
| **3 — Resolution** | Answer in kind: **perform the corrected version of the same input, at the same place.** It replayed your wall-dash — dash *along* the wall. It replayed your whiffed chop — chop the adjacent tree it should have hit. It replayed your poisoned sprint — sprint the same corridor *after* pre-curing. Three corrections, one per re-enacted mistake; each correct answer dims the shadow by a third. Direct attacks pass through it (0 HP to your hits — Loop 3) and **echo back at 0.5×** — you hit yourself, publicly. The alternative mastery is Loop 3's own: kill it with reflected damage (feed it a wall-dash it must copy). Both roads end the exam. |
| **4 — Secret Gift** | After the third correction, it **kneels** — and Leshy's Whistle is granted (Loop 3), plus his only direct line, unchanged: *"Now you have seen yourself. Go gently."* The secret: for 90 s, **the forest trusts you** — every other cryptid's Trace stage treats you as pre-favored: the Firebird's roost timer +5 s in your presence, the Stag's freezes gain +0.5 s of mercy, the ghost-lights' procession slows its pace for you to keep up. One interview passed, and the whole wood's doors loosen. |

**Dynamic World Reaction**
- *Solved:* the "forest trusts you" state radiates visibly — your leaf-prints render gold behind you for the 90 s (a walking advertisement that the Shadow was passed; other players' Trace stages are not gated on it, but every veteran knows to *follow the gold prints* toward cryptid weather). Wild trees you pass lean 2° toward you, cosmetic, unmistakable.
- *Angered (direct-attacked the shadow repeatedly, or answered three corrections wrong):* it never despawns — it follows you the rest of the match, two beats behind, periodically re-enacting your worst moment in the kill feed (*"You whiffed that chop again. The shadow remembers."*). Shame theater. Everyone can see it.

**Cross-links**
- **relic_03 Leshy's Compass** — during the exam, the compass points at *you* (what the forest misses most is the self you haven't corrected; the relic's quip pays off twice).
- **combo_04 Domino Timber** — the correction exam's hardest questions are drawn from the player's own failed chain attempts; mastery of the physics chains is literally the study guide.
- **combo_05 Pied Piper** — Leshy's Whistle is the piper tech as a pocket item (Loop 3); this quest is the narrative price of the pocket.

---

## 11. 🎵 `cryptid_11` — Sirin, Songbird of Sorrow
### *The Quest of the Answering Verse* — grammar: **rhythm antiphony — play the counter-cadence with your own footsteps and chops**

> *First Whisper:* "A bird in the smog is singing about everyone who ever left. Don't sing along. Sing *back*."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | In Smog Haze, a minor-key song, audible 24 tiles. Trees within 10 tiles of her perch **droop** — visibly bent toward the ground, grieving. The drooping trees are the trail: follow the bend gradient to the source. |
| **2 — Approach** | Her song is a **4-beat cadence loop**, rendered as expanding ripple-rings from her tree. Your instruments are the world's: **walking steps** (soft beat), **chops on any tree** (hard beat), **standing still** (rest). The Sorrow debuff is live the whole time (Energy regen halved — grief follows you, Loop 3). |
| **3 — Resolution** | Play the **antiphon — the exact opposite phase**: step where she rests, rest where she steps, chop on her off-beats. Eight clean beats. Every correct beat ticks Sorrow off *early*; every wrong beat **feeds the song** — Sorrow extends and the desaturation deepens (the "two voices break her song, one voice only feeds it" tease honored: matching her rhythm is feeding grief; countering it is breaking it). Two players may instead perform the Loop 3 harmony route (simultaneous emotes) — the duet is the *social* answer, the antiphon is the *solo* one. |
| **4 — Secret Gift** | On a full clean verse, she lands, and sings **one bar in your cadence** — her song wearing your rhythm like a borrowed shawl — then drops **Sirin's Dark Feather** (Loop 3). The secret: if your verse contained **at least two chops on a drooping tree**, the grief-trees recover and **bloom one season early** — Gaia Cherry petals (strain_02 tint) falling upward through the smog. Sorrow answered properly is compost. |

**Dynamic World Reaction**
- *Solved:* every drooping tree within 16 tiles straightens; Sorrow is cleansed map-wide for players within that radius (her song's residue, unmade); and the smog's local visual haze thins — a visibly *lighter* pocket of fever_03 for 2 min, the sky's mood visibly improved by one person's musicianship.
- *Angered (projectile route — Loop 3's spite option):* she drops one feather but doubles the Sorrow on you — and every subsequent Sirin relocation this match **lands nearer you**. Grief follows you, now with intent. The Almanac's black-ink variant on C-11 records it.

**Cross-links**
- **relic_09 Singing Birch Bark** — "the birch choir accepts everyone": carry it while playing the antiphon and the off-beat chops ring a fifth interval higher — pure audio, and the C-09 discovery note's hidden flourish ("the choir sang back").
- **strain_02 Gaia Blossom Cherry** — the early-bloom secret is the strain's showcase ("the petals fall upward when the grove is happy" — here is the one place you can *watch* it happen in a Smog match).
- **fever_03 Koschei's Smog** — her gloaming-band gate ties the quest to the smog's mood; she is the *only* beautiful thing the smog produces, and only for players who answer it correctly.

---

## 12. 🌀 `cryptid_12` — Vodyanoy's Whirlpool
### *The Quest of the Sorting Menu* — grammar: **judged feeding — sort the floating carousel, feed the right things in the right order**

> *First Whisper:* "The marsh has set a table. Everything on it is garbage. That is not an insult — that is the *menu*."

| Stage | What happens |
| :--- | :--- |
| **1 — Trace** | The vortex forms (3 s spiral telegraph, Loop 3) — but before it pulls, its flotsam **carousel** becomes visible: debris orbiting the spiral in a slow ring. Wood scraps, oil-sludge clots, a scrap of rusalka-silk, a Golden Acorn glinting, something that looks like a cursed relic. A table, set. |
| **2 — Approach** | Learn the menu by **watching what the vortex spits back**: feed it fresh-cut logs (living wood) and it *spits them out* (the marsh refuses the living); feed it **sludge or deadwood** and it swallows with a satisfied gurgle; feed it **gold** — a Golden Acorn, a feather, anything golden — and it **rages**: pull +40% for 30 s, and the carousel's orbit speeds up out of spite. Greed offends the marsh. Watch. The rules are all visible; nothing is told. |
| **3 — Resolution** | The **sorting**: push or throw the carousel's sludge and deadwood into the spiral **in order, smallest to largest** — each correct item, correctly ordered, slows the vortex a step. Wrong item, or right item in the wrong order, and the pull *intensifies* for 30 s (the max-drag window is genuinely dangerous — players and their projectiles curve in). The Fermented Spore-Slurry (Loop 3's instant-satisfy route) remains the *chef's shortcut*: one good ferment pleases it like a whole sorted meal. |
| **4 — Secret Gift** | Fully fed and sorted, the whirlpool **stills into a mirror-flat pool** — no drag, no spiral, dead calm. Its surface shows your reflection **a half-beat late**, on purpose. It yields **Vodyanoy's Scale** (Loop 3). The secret: while the pool lies still (3 min), it is **crossable as a bridge** — any player may walk its mirror surface with no marsh slow, and the rain within 16 tiles falls *soft* (Wet cannot be primed — the same local calm the Rusalka grants, the marsh's version). Two cryptids, one weather. |

**Dynamic World Reaction**
- *Solved:* the stilled pool + soft-rain zone for 3 min (above), and the marsh's ambient ferment scent renders — the Marsh Hollows' minimap tint shifts 4% *warmer* for every player (below notice threshold for new players, a veteran signal that someone fed the Vodyanoy properly this match).
- *Angered (fed it gold, or sank a structure in it):* the vortex **doubles its dwell** at max drag, and the marsh remembers: your marsh-slow is doubled for the rest of the match ("the marsh is never angry, dearie — it is *tidal*"). Acid Rain puddles in the Hollows stack their Wet twice as fast for you alone.

**Cross-links**
- **relic_12 Vodyanoy Mirror** — the mirror-flat pool and the relic are the same signature (the late reflection); carrying the Mirror while sorting the carousel makes the gold-rage rule *invert* for you alone (it will accept gold from the mirrored hand — the marsh honors its own reflection).
- **combo_06 Wet Primer** — the soft-rain zone is the wet-chain meta's local counter, the marsh-caliber sibling of the Rusalka's coast-caliber calm.
- **hybrid_01 Vodyanoy Conductor** — a fully-sorted feeding (zero wrong items) is the hidden unlock predicate the Loop 3 hybrid doc gates the Conductor on ("when water and storm agree on a courier"): the storm watches who the water trusted.

---

## 13. Grammar uniqueness audit (the reviewer's cheat-sheet)

| # | ID | Cryptid | Unique grammar | Stages |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `cryptid_01` | Zhar-Ptitsa | Forensic footprint tracking (fading trail, walk-pace only) | 4 |
| 2 | `cryptid_02` | Baba Yaga's Walking Hut | Smoke-shape bargaining at a roving offering bowl | 4 |
| 3 | `cryptid_03` | The Rusalka | Stringing footing across water; sapling-steps rite | 4 |
| 4 | `cryptid_04` | Koschei's Duck | Shell-game outwitting across 3 decoy ponds | 4 |
| 5 | `cryptid_05` | The Domovoi | Housekeeping — litter pickup, compost, hearth rent | 4 |
| 6 | `cryptid_06` | Albino Stag | Sound-led walking: move-when-she-moves, freeze-when-she-freezes | 4 |
| 7 | `cryptid_07` | Golden Beetle Swarm | Choreography — complete the figure-eight dance, no touch | 4 |
| 8 | `cryptid_08` | Meteorite Crater Seed | Invoice settlement — pay a temperature debt before digging | 4 |
| 9 | `cryptid_09` | Ghost Sapling | Exhaustion-gate: follow the dead at zero Energy, refilling breaks sight | 4 |
| 10 | `cryptid_10` | Leshy's Shadow | Self-confrontation — correct your own recorded mistakes in place | 4 |
| 11 | `cryptid_11` | Sirin | Rhythm antiphony — counter-cadence with steps/chops/rests | 4 |
| 12 | `cryptid_12` | Vodyanoy's Whirlpool | Judged feeding — sorting a flotsam menu by observed rules | 4 |

No grammar repeats. No stage sequence reduces to "approach and press E" — stage 3 (Resolution) of every quest requires a distinct skilled/insightful act, and stage 1 (Trace) is always a *read-the-world* sign, never a marker.

## 14. Fold notes (for the integrating pass)

- Every "Reward" field defers to Loop 3's guaranteed-reward table; the only *new* material grants are: the Firebird's hearth (speed-half frenzy, once/player), Yaga's pre-paid Toll (toll-waiver state), the Rusalka's raised willow (one tree, one stage), the Domovoi adoption (Loop 3 tenant, +2 contentment seed), the Stag's leaning grove (wild-tree collision waiver, 60 s, self only), the beetle gold-leaf anchors (+yield tint + blessed sprouts), the half-wilted vs. whole Meteorite Sprout (existing Loop 3 entity, stat halving not a new entity), the upward-dissolve second blessing seed (one Blessed sapling, next-finder), the Shadow's pre-favored Trace state (time-margin adjustments only), Sirin's early bloom (cosmetic + one season), and the Vodyanoy stilled pool/bridge (traversal + primer-denial zone). All are tempo/knowledge/world-shape effects within the Loop 3 budget ceiling; none touch Fever bands, none enter the chain ledger above depth 0, none survive the match.
- The three "hidden unlock predicate" cross-links (hybrid_03 via quest 1, hybrid_01 via quest 12, and the Yaga triple-decline via quest 2) should be reconciled against `loop3_hybrid_evolutions.md`'s own unlock ladders in the fold — this doc proposes them as the *narrative* gate, and yields if the hybrid doc already specced one.
- All quoted *First Whisper* lines and in-feed copy are final-candidate display copy (grandmother-voice, per `loop4_lore_codex.md` §0) — no mechanics, no numbers, per the 03 §5.4 riddle contract honored by `almanac.js`.
- Quests deliberately re-use the Loop 3 counterplay props (walls, mortar, slurry, knock-surf) so the encounter grammar and the combat grammar teach each other; the fold should preserve every "the outplay is X → the quest reuses X" pairing.
