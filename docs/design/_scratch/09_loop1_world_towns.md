# Loop 1 — The Wider Lukomorye: Expanded World Map, Immersive Towns, the NPC Cast & the 60-Quest Subtle Web

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 1 of the 5-loop design workflow (World · Towns · NPCs · Quest Architecture)
**Status:** Draft for fold into `09-ALMANAC-SECRETS-TRIGGER-AND-QUEST.md` (quest grammar) and a new world-layout section of `docs/design/03` / `04`.
**Feeds:** Loop 2 (balance math — travel times, biome hazard curves), Loop 3 (cryptids/strains/relics placement), Loop 4 (events, boss staging, lore codex), Loop 5 (synthesis + integration).
**Parent docs:** `LORE.md` (Leshy, Koschei, Yaga, Perun-never-rendered doctrine, SMOKE/FEVER labels), `docs/design/06` (the 5 shrine quests Q-1..Q-5, Talisman Echo, zero-P2W invariants), `docs/design/_scratch/loop3_*` (12 cryptids, 16 relics, 10 strains, 6 hybrids), `loop4_lore_codex.md` (voice bible: "eco-warrior/sustainability/climate change" never appear in copy).
**Voice contract:** every line of NPC dialogue and prop copy below obeys the codex style bible — folkloric, wry, oblique, zero tutorial value, zero modern vocabulary.

---

## 0. Scope & Non-Negotiable Invariants (inherited + extended)

This document designs the **geography, inhabitants, and quest grammar** of the expanded Lukomorye. It is the *world layer* that Loop 3's collectibles, Loop 2's combat math, and Loop 4's fever drama all hang from. It adds no wire changes of its own — every primitive named here is a design-level contract for the implementation workers, specified to be:

| # | Invariant | Rationale |
| :--- | :--- | :--- |
| **W1** | **Determinism absolute.** World layout, town placement, NPC patrol routes, town mood, and all quest memory are pure functions of `seed` + tick + player actions, fully hashed into `World::state_hash()`. Golden determinism extends automatically. | C6 |
| **W2** | **Towns are not safe zones.** No PvP/PvE immunity, no door, no wall of rules. A town is a *mood*, a cluster of neutral entities and props — the Guild can burn it, a Catastrophe can drown it. The only protection is that nothing wants to path there *yet*. | Pillar 5, anti-snowball |
| **W3** | **NPCs never fight and never die.** Ambient NPCs are `EntityKind::Cryptid`-class neutral bodies (non-targetable, `blocks_tiles() = false`) with a 1-verb interaction (`E` = *Listen*). They are weather, not combatants. Killing is not an option players are offered, so no grief surface exists. | Q3 pattern |
| **W4** | **Zero quest markers, zero HUD checklists, zero quest logs.** The only quest surfaces in the entire game are: NPC murmurs, prop states, riddle text at shrines, and the Almanac's veiled silhouettes. No map ping, no exclamation point, no "objective added." | Pillar 4 / Q7 |
| **W5** | **Dialogue is never instruction.** No NPC line, prop riddle, or signpost contains a verb-noun imperative ("chop 3 trees"). They contain *memory, mood, and metaphor*; the trigger grammar lives server-side, invisible. | Elden-Ring grammar, §3 |
| **W6** | **Zero new binary assets (C8).** All town silhouettes, props, and NPC bodies are procedural canvas/SVG paths in the existing renderer; all audio reuses the WebAudio synth voices. | Phase-4 gate |
| **W7** | **Zero-P2W (C7/Q2).** Nothing in the world layer touches wallets, SKUs, or equips. Towns offer *knowledge, mood, and memory* — the only "shop" in Lukomorye is Baba Yaga's, and she doesn't take Stripe. | audit |
| **W8** | **The map grows, the loop doesn't.** The world expands to 320×320, but `WALK_SPEED`/`SPRINT_SPEED`, TPS, snapshot cadence, and viewport culling constants are untouched. Distance is paid in *minutes walked*, not in new code paths. | C1 / playtest gate |

---

## 1. Map Expansion — The 320×320 Lukomorye ("Three Claws and a Heart")

### 1.1 The migration contract

The legacy **200×200 world becomes the Heartland**: the old map is embedded, byte-identical in spirit, at tile offset **(+56, +56)** inside the new 320×320 grid. Every existing seed-stable feature — the 5 shrines (Q-1..Q-5), the cryptid spawn grammar, Baba Yaga's corner circuits, the duck ponds, the chair rings — keeps its legacy tile coordinates *shifted by (+56, +56)* and its legacy `biome_at` semantics via:

```text
biome_at_v2(seed, tx, ty):
    if tx < 12 or ty < 12 or tx >= 308 or ty >= 308:  CoastalFringe   # the Sea Ring
    if 56 <= tx < 256 and 56 <= ty < 256:             legacy biome_at(seed, tx-56, ty-56)   # Heartland
    else:                                             frontier band test (§1.2)
```

- `GRID_WIDTH`/`GRID_HEIGHT` move `200 → 320` (`TILE_SIZE = 64.0` unchanged → the world grows from 12,800 to 20,480 world-units square).
- The Heartland quadrants keep their legacy split: **DeepGrove** (Heartland north), **MarshHollows** (Heartland SE), **AshenClearings** (Heartland SW, seed-parity split preserved so replays stay stable).
- Minimap scales 1 px : 1 tile (320×320 render, existing canvas path, no new pipeline).

**Why 320 and not 360:** the three frontier arms (below) need 44–52 tiles of walking depth to feel like *distance*, and 320 keeps the corner-to-corner crossing at ~7.5 minutes sprint (`320 tiles × 64 u / 432 u/s ≈ 445 s` diagonal) — far enough to make frontier expeditions a *decision*, near enough that death in the Heartland doesn't strand a Sprout for a quarter-hour. Loop 2 owns the final travel-time audit.

### 1.2 The three frontier claws + the Sea Ring (exact bands)

Picture the map as a **heart wrapped in three claws and a ring of sea**: Thunder's claw grips the northwest, Salt's claw the northeast, the Rail's claw drags along the south and southwest, and cold water closes the ring beyond everything. Each claw *reaches toward the Heartland but never enters it* — the frontier bands stop at the Heartland border (tx/ty 56 and 256), like fingers spread around a cupped palm.

| # | Region | Exact tile band (tx, ty ∈ 0..319) | % of map | One-line soul |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **The Sea Ring — CoastalFringe** | `tx<12 ∥ ty<12 ∥ tx≥308 ∥ ty≥308` (outer 12-tile ring) | ~14.5% | Mist, kelp, the Rusalka's shallows, the Oak of Lukomorye itself somewhere out in the fog. |
| 2 | **DeepGrove** (legacy) | Heartland `56..256 × 56..256`, north half (`ty < 116` after offset) | ~11% | Old growth, tallest trees, Leshy's domain, fireflies. |
| 3 | **MarshHollows** (legacy) | Heartland SE block (`tx ≥ 116, ty ≥ 116` after offset; SW block flips to Ashen on odd seed) | ~11% | Peat, Vodyanoy's pools, the Weeping Font, the Silent Choir's drowned stage. |
| 4 | **AshenClearings** (legacy) | Heartland SW block (seed-parity) | ~8% | Charcoal stumpland, the Guild's march-path, the Ash Kiln, grief you can stub your toe on. |
| 5 | **Perun's Thunder Ridge** | `(12≤tx<56 AND 12≤ty<160)` ∪ `(12≤ty<56 AND 56≤tx<176)` — the northwest/north L | ~13% | Granite spines, frozen lightning, a god who never appears and never stops arguing. |
| 6 | **The Sunken Salt-Flats** | `(256≤tx<308 AND 12≤ty<176)` ∪ `(12≤ty<56 AND 176≤tx<256)` — the northeast/east L | ~13% | A drowned salt lagoon, white crust, a bell that rings underwater, mirages that remember. |
| 7 | **Koschei's Rail-Scar** | `(12≤tx<56 AND 160≤ty<308)` ∪ `(256≤ty<308 AND 12≤tx<308)` ∪ `(256≤tx<308 AND 160≤ty<256)` — the southwest/south/southeast L | ~16% | A rusted charcoal rail cutting the land open from the fiery river to the Heartland's throat. |

*(Percentages are of the 320×320 grid, inclusive of overlaps resolved by evaluation order: Sea Ring first, Heartland second, claws last. The bands are fixed, not seed-stable — frontiers are geography, not weather; only the legacy SW Ashen/Marsh parity remains seed-dependent.)*

### 1.3 Environmental storytelling per region (the readable war)

The codex doctrine (loop4 §3.4): the map tells the war's history if you know how to read it. Each frontier adds one chapter:

**🌩 Perun's Thunder Ridge (NW/N claw).** The land climbs in bare granite whale-backs; lichen grows in fork-patterns — every patch is shaped like a lightning bolt frozen mid-strike. **Standing bronze arrowheads** (2-tile procedural glyphs) lean all pointing *away from the Heartland*: the god shooing mortals back from something. In a 20-tile band along the ridge crest, **frozen lightning bolts** are embedded in the rock — the Storm Stone's (Q-4) siblings, all of them dark, all of them *slightly warm* (faint `#cfe8ff` shimmer in the renderer). During any Acid Rain, the entire crest *hums* (3-tile audible radius, existing synth drone) — the ridge is a capacitor, and the Storm-Warden hybrids (loop3 §3.5) are born on it. **No Guild presence at all** — the one region Koschei's maps simply label *NON-PAYROLL ZONE* (rusted tin sign at the claw's base, one of the toll-sign re-skins).

**🧂 The Sunken Salt-Flats (NE/E claw).** White salt-crust floor (flat terrain tint, highest footstep-echo of any biome — audio tells you where you are with your eyes shut). **Drowned orchards**: dead apple trees in perfect grid rows, salt-crusted, each wearing a tiny hanging bell that the wind does not ring. The crust **crackles underfoot** (existing footstep voice, pitched up + detuned). **Mirage pools** shimmer at the diagonal sight-line limit — a client-side heat-shimmer tint during Smog Haze/World Fever only; walk into one and it's just salt (the disappointment *is* the flavor: the flats remember water that isn't there). Half-buried **whale ribs** arch out of the crust at 40-tile intervals — Sadko's tithe (Q-1, Drowned Bell) was paid somewhere among them. Salt crystals grow gold-tinted near the Sea Ring — the Firebird molts over the flats in a straight line once per match *if* the Fever runs hot (a freebreadcrumb trail of feathers, visible to anyone who reads gold).

**🚂 Koschei's Rail-Scar (SW/S/SE claw).** A rusted narrow-gauge rail line — the **Fiery River Line** — enters at the SW corner (tx 12, ty 290ish) and runs a dead-straight scar to the Heartland's south border, then curves east and exits at the SE. The track itself is 2 tiles wide, rendered as sleepers + twin rust lines; **it is the one land feature that never curves for anything** — trees, hills, players, all cut through. Along it: **charcoal depots** (see Rzhavaya Vetka, §2.3), **empty flatcars** sunk to their axles in moss (harvestable overgrowth-node re-skins — the Guild abandoned them mid-invoice), and **milestone markers** counting *down* toward the Heartland (rail-side posts: 400, 300, 200… rendered as scratched tallies — the number of groves the Line has eaten). Steam-heat still rises from the ballast stones in the mornings (TimeOfDay-gated particle pass, §3.4). During Iron Giant Alert, the **rails sing** — a rising metallic whine audible 30 tiles out, the only telegraph the Mega-Lumberjack gets when it stages on the Line.

**🌊 The Sea Ring.** Doubled depth from the legacy 8-tile ring: an outer 6 tiles of open water fog (impassable rendering, not a wall — just mist and the sense of the Oak somewhere out there) and an inner 6 of shallows, kelp, singing roots, and the duck ponds. Baba Yaga's hut strolls the shallows' edge. The water-line tint rise (loop4 codex §4.4) applies to the whole Ring post-Catastrophe.

### 1.4 What the expansion *doesn't* change (guardrails for the implementation workers)

- No new terrain data structure: frontier biomes remain the lightweight `biome_at` pattern (pure function, ±4% minimap saturation tint, no per-tile state).
- Snapshot/viewport culling math: unchanged; the world is bigger, the *view* is not.
- Bot AI: bots spawn in the Heartland and stay there (frontier bands are excluded from bot wander targets) — `headless_bot_arena_3000_ticks` sees a bigger map and identical behavior.
- Cryptid spawn bands extend into the three claws via the existing director gate (new biome arms in the predicate table — Loop 3 folds the placement table).

---

## 2. Immersive Towns, Hamlets & Landmarks — the Eight Places

> **What a town is, mechanically:** a named 8–14-tile cluster of procedural structures, 2–4 ambient NPCs (`E` to *Listen*, one murmur line each, cycling with `NpcDialogueState` §3.2), 1–3 interactive props (`E` to touch: notice boards, offering bowls, broken clocks, weathervanes), and a **TownMood** (§3.3) that re-tints the cluster and re-rolls NPC murmur pools as the Fever swings. No shop, no bank, no fast travel, no minimap label — you learn where towns are by *having been there*. The Almanac's world section (Loop 5) records first-visit entries ("the book remembers you back").

### 2.1 🌿 Koren' Root-Market — *the mossy trading town under the Old Oak's shadow*

- **Where:** DeepGrove, Heartland north, `tx 128..142, ty 88..100` (seed-stable block, 6 tiles clear of Leshy's Antler Gate Q-2 band so the two never collide).
- **Silhouette:** a root-market is stalls *grown, not built* — nine living root-arches braided into market stalls, moss awnings, mushrooms used as stools, lantern-gourds strung on living vines between stall-posts. The whole town is faintly luminous at Night (§3.4). One giant grandfather willow at the center with its trunk carved into a **notice board**.
- **Ambient NPCs (3):**
  - **Grandmother Turnip** *(an enormous moss-backed elder Sprout who never stops sorting a basket of identical turnips)* — lines: *"Every root here grew from something that fell. Ask no further, it's rude to the dead."* / later, if a Fever Catastrophe has ever occurred in-match: *"The basket was fuller last spring. So were we all."*
  - **The Toll-Clerk of Nothing** *(a small gray Sprout wearing a Guild tally-board like armor, obviously a defector, obviously nervous)* — *"I counted trees for them. Forty a day. I can still hear the number when it's quiet."* / *"Don't stand near me when the smoke comes. They look for their ledgers."*
  - **Yagusha's Errand-Girl** *(Baba Yaga's courier, a brisk leaf-child with a salt-stained satchel, only present during Cool or Gaia Bloom)* — *"Grandmother wants no part of this war. Grandmother wants payment. Learn the difference before you knock."*
- **Interactive props:** the **Carved Willow Board** (torn riddles — see WhisperingSignpost §3.6; currently displaying a scrap that reads *"…and the salt will give back what the bell…"* with the rest torn away — a free echo pointing at the Salt & Bell thread §4.2); an **offering bowl** at the willow's roots (§3.5 — leave 5 🪵, hear one extra Grandmother Turnip line); a **weathervane** shaped like a firebird that points *toward the hottest biome on the map right now* (a live Fever read-out disguised as folk art).
- **Fever reactions:** **Gaia Bloom** — the market genuinely blooms: root-arches flower, murmur pool swaps to the warm variants ("Stay. The bread is warm and the war is far."), firefly density ×2. **Acid Rain** — awnings of leaves unfurl over the stalls (visual only); the Toll-Clerk hides under the willow; Grandmother Turnip keeps sorting in the rain ("*It's only water with opinions.*"). **World Fever** — lantern-gourds gutter out, the willow's carved board *cracks one more line* (permanent-for-match prop state, visible grief), and all three NPCs fall silent for the event's duration — the town mourns, audibly.

### 2.2 🔔 Mokraya Zvonnitsa — *the flooded bell-pier hamlet on the Sunken Flats*

- **Where:** Sunken Salt-Flats, `tx 262..276, ty 70..84` — built on stilts over a salt lagoon, 10 tiles inland of the Sea Ring.
- **Silhouette:** a drowned bell-tower rising at a 10° lean out of a mirror-flat lagoon, surrounded by six stilt-houses connected by rope bridges, all leaning the *same* direction as if flinching from one old wave. Beneath the surface, the drowned half of the town is visible as darker silhouettes (flat tint layer). The great bell hangs half-submerged; the tide moves it, and it **rings underwater** — a muffled bronze tone audible 12 tiles out, once every 40 s, always at the same pitch.
- **Ambient NPCs (2):**
  - **Deacon Rzhanoy** *(a soaked, patient figure in a salt-crusted robe who is always, always ringing out water from his sleeve)* — *"The sea keeps every bell it swallows. We stayed to learn the tune."* / after Q-1's stage II is entered by anyone in the match: *"Someone paid the tithe. The water noticed. So did I."*
  - **The Salt-Keeper's Child** *(small, hooded, dragging a tiny sled of bell-shards)* — *"Mama says when the tide gives it back, we move the town inland. I hope not. I like the ringing."*
- **Interactive props:** an **offering bowl** of green sea-glass (drop a Power Core found near whale ribs → the underwater bell rings *clear* for 10 s, audible map-wide to anyone within 30 tiles — a hand-made beacon, and the free-est echo of Q-1's stage II grammar in the world); a **broken clock** in the tower's dry half, hands frozen at 3:03 — during Acid Rain only, the hands *tremble* (TimeOfDay + FeverTint gating on a prop state); rope-bridge planks that creak per footstep (existing audio, pitched).
- **Fever reactions:** **Gaia Bloom** — the lagoon's salt crust blooms tiny white flowers between the stilts; the bell rings on its 40 s cycle but *sweet* (major third up). **Acid Rain** — the lagoon surface dimples and pocks (client particle pass); the Deacon stands out in it, unbothered, robe steaming; murmur pool drops to one line, repeated: *"Salt remembers the shape of thunder."* **World Fever** — the lagoon *recedes* one tile (waterline tint shift), exposing drowned doorways and a carved stone threshold that is not visible any other time — pure environmental storytelling, no mechanic, no flag, just grief with a doorframe.

### 2.3 ⛓️ Rzhavaya Vetka — *the Guild charcoal rail-depot the Guild forgot it owned*

- **Where:** Koschei's Rail-Scar, on the Line itself, `tx 96..110, ty 282..294` (south band, SW of the Heartland border).
- **Silhouette:** a rusted rail spur off the main Line, three empty flatcars, a coal-tip heap gone to moss, and one **intact Guild payroll office** — a corrugated iron shed with the iron-gray pennant still flying, doors open, ledger-desk abandoned with the tally-board *mid-stroke* (a chiseled "4" missing its final serif). Guild banners here have been **overwritten in moss** with folk-glyphs (roots growing through the letters "SMOKE IS PROSPERITY" until it reads something like "S___ IS P___").
- **Ambient NPCs (3):**
  - **Miron, the Defector Brute** *(a retired Chainsaw Brute with his iron teeth filed to stumps, sitting on the flatcar, feeding birds)* — *"Filed 'em myself. Took a day and a night. You want to know what the Guild pays for teeth? Ask the trees. They held the invoice."* / if the player has ever dealt the killing blow to a Chainsaw Brute: *"You've met my brothers. I don't hold it against you. They stopped being mine when they took the teeth."*
  - **The Widow of the Line** *(a Sprout in a conductor's coat six sizes too big, who walks the spur counting empty ties)* — *"He said one more season. The Line says one more season too. Only one of them ever stops saying it."*
  - **A Sleeping Payroll Clerk** *(never wakes, never speaks; a ledger lies open on his chest showing a row of tally-marks — exactly the number of Lumberjacks slain in this match so far. The book literally counts the war. Server-authoritative prop state, zero gameplay.)*
- **Interactive props:** the **overwritten banners** (`E` = read; chopping one drops 1 🪵 and one torn scrap of propaganda — codex "one lie" rule); the **abandoned tally-board** (touching it during Iron Giant Alert makes the mid-stroke "4" finish itself in charcoal — match-scoped prop state, one of the quiet dread beats); the **payroll ledger** (readable; its contents change as the war's kill-count moves — see the Sleeping Clerk).
- **Fever reactions:** **Gaia Bloom** — moss finishes overwriting the banners entirely; Miron's birds return (particle pass). **Acid Rain** — the corrugated shed *rings* faintly (rain on tin, existing synth voice), and the Widow stops counting, stands still under the eaves. **World Fever** — the rails sing their Iron Giant whine even if no Giant stages (the Line *practices*), and Miron gets off the flatcar and stands facing the Heartland — the only NPC in the game who visibly braces.

### 2.4 ⛈️ Gromovoy Outpost — *the weather-station monastery on Thunder Ridge*

- **Where:** Perun's Thunder Ridge crest, `tx 28..42, ty 84..98` (the west arm's high band).
- **Silhouette:** a ring of nine standing lightning-rods (thin bronze spires, 1.5 tiles tall) around a low stone bothy with a turf roof; every rod is struck simultaneously during Acid Rain (all nine bolt-glyphs render at once — the loudest quiet place in the game). A wild **weathervane-harp** (strings strung between rods) plays itself in any wind event.
- **Ambient NPCs (2):**
  - **Sestra Groma** *(the Thunder-Sister; a wiry figure in oilcloth who has clearly been struck and is clearly fine about it; her hair has not lay flat in years)* — *"He never shows. That's the whole lesson. He only ever *answers*."* / after any player lands ≥5 parries within 6 tiles of the Storm Stone (Q-4 stage II, by anyone): *"Someone down there is timing the sky's complaints. Good. He hates sloppy students."*
  - **The Rod-Keeper** *(silent; walks the ring adjusting guy-wires; if you stand exactly inside the ring during Acid Rain for 10 s without leaving — attunement grammar, no reward, no feedback — he gives you one nod and one line, once per match: "Now you know why the bothy has no roof.")* — an Elden-Ring-grade secret: mechanical silence, one nod, one sentence, nothing else.
- **Interactive props:** the **weathervane-harp** (its pitch tells the active Fever event — each of the six events is one distinct chord; learn them and you can read the world's mood from anywhere in the biome, audio-only diegetic UI); an **offering bowl** of rain-water (offer nothing and simply stand — the bowl *ripples once* if your parry count this match is ≥ 20, a progress-whisper for the Storm-Warden hybrid path, loop3 §3.5).
- **Fever reactions:** **Gaia Bloom** — impossible: the crest's local weather overrides to Cool (the god does not celebrate, he waits) — murmur pool swaps to Sestra Groma's coldest line: *"Bloom. Hm. He'll want the paperwork."* **Acid Rain** — the full nine-rod strike spectacle; the bothy's turf roof steams; both NPCs stand in the open, unkillable, unbothered (the town that *likes* the world's worst weather — the inversion that makes the Ridge its own place). **World Fever** — the rods all lean 5° toward the Heartland, all match long (prop state, no reset: even the geometry grieves).

### 2.5 🧖 Banya Beloy Berezy — *the white-birch bathhouse sanctuary on the DeepGrove/Ridge border*

- **Where:** DeepGrove's northwest rim, `tx 64..76, ty 64..76` — in the Heartland but pressed against the Thunder Ridge border, steam drifting across the boundary line.
- **Silhouette:** a bent-wood bathhouse of living white birches trained into an arched hall, steam permanently rising from a stone basin, a brook running through the middle of the floor. The steam renders as the softest particle pass in the game (spec per Loop 4). Fireflies warm themselves on the wet stones.
- **Ambient NPCs (2):**
  - **Banya-Grandmother** *(head scarf, birch-branch fan, entirely unimpressed by the war)* — *"Steam for the body, salt for the wound, silence for the rest. Sit. You're dripping war everywhere."* / if the player is currently carrying any **cursed** relic: *"And *that* you carry in like a guest. Go rinse it in the brook or leave it at the door."* (the only NPC line in the game that acknowledges your relic state by mood, not by name).
  - **The Quiet Bather** *(an anonymous Sprout face-down in the steam, who speaks exactly once per match, to whoever is present at a Fever event's first tick, and says one word for the event: "Bloom." / "Haze." / "Acid." / "Iron." / "Fever." — then nothing. The world's most minimal town crier.)*
- **Interactive props:** the **basin** (stand in the steam for 5 s → *one* full Energy refill per player per match — the town's single mechanical gift, deliberately modest, deliberately non-combat: the banya heals tiredness, not wounds); a **broken clock** over the door whose hands spin backward exactly one revolution whenever any player completes any shrine quest stage III anywhere on the map (the bathhouse clocks all run backward toward the world's debts being settled — pure lore, server-fed prop state).
- **Fever reactions:** **Gaia Bloom** — birch trunks whiten one shade, steam smells sweet (no smell in an .io; the murmur pool says so instead: "*Smells like the good years.*"). **Acid Rain** — the brook running through the floor visibly darkens upstream-to-downstream over the event's duration (a slow tint sweep — the one town where the poison's arrival is a *process*, not a banner). **World Fever** — the steam stops. Total visual silence from the most steam-filled place in the game. Banya-Grandmother stands in the dry basin and says, once, to everyone in 10 tiles: *"Then it's ours to sweat out."*

### 2.6 🐔 Kuryach'ya Khromushka — *the crooked tavern on chicken legs*

- **Where:** MarshHollows' western rim, `tx 132..144, ty 168..180`, deliberately within sight of the Weeping Font's (Q-5) band — the tavern and the shrine have a relationship (§4.5).
- **Silhouette:** a two-story tavern that *used to be* a hut on chicken legs: the legs have gone lame and it now squats, knees bent, in the peat — but it still **shifts its weight** every 90 s (a slow 2-tile lean left, hold, lean right; the only structure in the game that visibly fidgets). Lantern light leaks through moss-chinked walls. A signboard: a painted hen, one leg crossed out, lettering *«ХРОМУШКА»*.
- **Ambient NPCs (3):**
  - **Kabatchikha Ulyana** *(the keeper: enormous, aproned, drying one glass forever)* — *"Grandmother Yaga left it here when the legs went. Payment plan continues. No, you can't read the terms. Nobody has."* / if any Baba Yaga's Hut cryptid is currently walking (loop3 A.2): *"You hear her out there? Still walking. Must be nice, the legs."*
  - **The Turncoat Gardener** *(a Sprout with dirt permanently under every nail, nursing one drink)* — *"I grew trees for them. Told myself it was just *a* tree. There's no such thing as just a tree. That's the whole trick, and I fell for it."* / if the player has planted ≥ 20 trees this match: *"You plant like someone paying something back. Drink's on the house. One."*
  - **A Drowned Fiddler** *(a rusalka-touched busker playing a strung hollow reed; during Acid Rain only, his tune is in the same key as the Rusalka's wail — the tavern's own warning siren, hidden in the ambience)* — *"Learned it off a girl in the shallows. She said it was a joke. I said it was a *living*."*
- **Interactive props:** the **notice board** of torn riddles (three scraps; one is always a thread-echo for the Silent Choir §4.5, currently: *"…the font takes what was freely…"* with the second half torn — a free pointer to Q-5's stage III grammar); the **counter bell** (ring it → the hut-legs *uncross* for 1 s and the whole building levels perfectly straight — one frame of what it used to be; no mechanic, the community will screenshot it); the **terms-of-payment plaque** (`E` = try to read; result is always: *"The rest of the terms are behind the bar."* Ulyana, asked, always: *"No."*)
- **Fever reactions:** **Gaia Bloom** — the lame leg *twitches*, once, visibly (folk hope rendered as one animation frame). **Acid Rain** — the fiddler's key change (above); the roof grows a moss scab over the worst leak mid-event (time-lapse prop state). **World Fever** — the tavern stands up. Both legs. Full height, 1 storey taller, for exactly the event's first 10 s, then settles back down with its knees bent the *other* way (the old girl remembers how; she just doesn't want to). The whole event, Ulyana dries the same glass faster.

### 2.7 🏺 Solyanoy Dvor — *the salt caravan-saray in the deep Flats*

- **Where:** Sunken Salt-Flats interior, `tx 270..282, ty 116..128` — a day's walk from everything, on purpose.
- **Silhouette:** a walled courtyard of salt-block masonry (white-gold tint) around a single ancient brine-well; caravanserai arches, sun-bleached awnings, a yard of salt-crusted cart skeletons. The well is the visual anchor: a black circle of brine in a white world, ringed by offering bowls of green sea-glass.
- **Ambient NPCs (2):**
  - **Khan-riba Salt-Mother** *(a broad, shrewd, sun-cured matriarch who trades in nothing — the Flats' economy is memory and gossip)* — *"Everything here was under water. The water left, the salt stayed, the stories got concentrated. That's all I sell. Sit."* / after the Mega-Lumberjack has died at least once this match: *"The big iron one fell. You can taste it in the brine. Everything this year tastes like * pennies*."*
  - **The Wells' Watchman** *(a withered elder who never sleeps and admits it: he is *listening to the well*)* — *"The well hears the rail. When the rail is quiet, the well is quiet. When the well goes quiet, walk."* (The Watchman is the world's only pre-tremor sensor for Rail-Scar staging; his line changes one full event before any Guild surge — an auditory radar with a folkloric explanation, learnable, unmarked.)
- **Interactive props:** the **brine-well** (drop any Golden Acorn ⚡ in → it sinks, glows once from below, and for 30 s every *mirage pool* on the Flats shows a true image: the nearest Power Core, cryptid, or Boss — the desert oracle, one query, cheap cost, no map pin, just *sight*); the **broken clock** over the gate, correct twice a day by accident, correct *all* day during Temperate (the one place where "temperate" is a physical condition).
- **Fever reactions:** **Gaia Bloom** — white salt flowers everywhere; the caravan-skeletons wear them like bridle-gear (particle pass + one Watchman line: "*Ridiculous. The dead dressed for a wedding.*"). **Acid Rain** — the salt walls *hiss* audibly (dissolving; a decay tint accrues across repeated events — permanent for the match, the one town that visibly loses to the war by attrition). **World Fever** — the well level drops visibly; the Salt-Mother's murmur pool reduces to a single repeated line: *"Concentrated. Everything gets concentrated."*

### 2.8 🕯️ Ugol'noye Prilogie — *the kiln-hospice in the Ashen Clearings*

- **Where:** AshenClearings, `tx 96..108, ty 140..152` — a short walk east of Koschei's Ash Kiln shrine (Q-3), close enough that the hospice's warmth and the shrine's grief read as one compound.
- **Silhouette:** a low hospice of char-timber and clay grown around a single **ever-warm hearth-kiln** — the one fire in Lukomorye that never went weaponized. Smoke from its chimney rises in a *spiral*, not a plume (the only fire that curls; the codex will claim Leshy taught it to dance so it wouldn't learn to bite). Cots of moss. Bandage-linen on every line.
- **Ambient NPCs (3):**
  - **Sestra Ugol'** *(the charcoal-nurse; hands permanently black to the elbow, voice like a banked fire)* — *"The fire that hurts and the fire that heals are the same fire, asked politely or not. That's the entire profession."* / if any Pyro-Sawyer has been slain this match: *"One of the angry ones went quiet. They burn hottest, they burn *fastest*. Bring me no more of them."*
  - **The Kiln-Orphan** *(a small soot-black Sprout who never speaks — instead, is always *drawings* in the hearth-ash: matches, and what the match depicts is the last Guild unit to have died anywhere on the map, rendered in ash-stroke. The orphan is the kill-feed, drawn in soot.)* — pure environmental telemetry, zero HUD.
  - **An Old Woodcutting Foreman** *(a retired mortal chopper, hands ruined, warming them)* — *"I never took the teeth. That's all. That's the whole difference between me and what comes out of that forest now. A set of teeth."*
- **Interactive props:** the **hearth-kiln** (stand at it → gentle warmth tint; if you arrive carrying a *cursed* relic, the hearth's flames bend *away* from you for as long as you stay — the fire that polices its own kind); the **offering bowl of clean ash** (offer 3 🪵 → the Kiln-Orphan draws *your* portrait in the hearth, once per match, and if you have ever planted a Blessed Golden Sapling, the portrait wears a crown. Nothing else happens. People will chase this for weeks.).
- **Fever reactions:** **Gaia Bloom** — the hospice's moss cots *green visibly*; Sestra Ugol' allows herself one laugh (audio: a single warm major-third chime). **Acid Rain** — the chimney spiral tightens; linen lines are drawn in under the eaves. **World Fever** — the kiln is the only fire in the world that *gutterers* (dims to coals): the town's whole identity is warmth, and the Catastrophe takes even that. The Foreman's line, once, to everyone present: *"Now you know why we sit so close to it."*

### 2.9 Minor landmarks (prop clusters, no NPCs — waypoint grammar only)

- **The Oak-Chain Stump** *(Sea Ring, east, `tx ~300, ty 160`):* one colossal stump with a broken golden chain leading *into the water*. The chain is the game's largest single procedural glyph. Nothing marks it. Touching the chain link gives one floating line, once per account: *"The chain goes down, not up. Someone should tell the sky."* — the game's quietest lore bomb, and the Loop 5 Almanac's final world-entry.
- **The Duck's Second Pond** *(Rail-Scar, `tx 150, ty 270`):* identical to the Heartland duck ponds (codex §3.4) but its ripples run *counterclockwise*. Veteran folklore: the needle is in the other one. It isn't. Or it is. The sim does not say.
- **Mile-Zero of the Fiery River Line** *(SW Sea Ring corner, `tx 14, ty 300`):* the rail's birthplace — a rusted sign: *"LINE ORIGIN. DEATHLESS FREIGHT. NO RETURN SERVICE."* Below it, in moss, in a different hand: *"good."*

---

## 3. Elden-Ring Quest Design Philosophy & Mechanics — the grammar for `09-ALMANAC-SECRETS-TRIGGER-AND-QUEST.md`

### 3.1 The doctrine (what makes a quest "Elden-Ring" in an .io)

1. **The world is the quest log.** No quest exists as data the player sees. A quest is a *convergence* the world arranges: an NPC line changes, a prop decays, a biome hums, a riddle fragment tears — and a player who notices *remembers*. The Almanac is the only confirmation surface, and it confirms *after* the fact, in silhouette.
2. **Triggers are invisible; outcomes are visible.** The server holds stage conditions (as in `06` §1.3); the client holds only *consequences of truth* (a bell rings, a murmur changes, a crack grows). The player never sees a condition, only the world's *reply*.
3. **Echos, not arrows.** When a quest thread wants to point at another, it never says where. It says *what it misses* ("*the salt will give back what the bell—*", torn). The player does the geography. Every pointer in §4 is a torn half-sentence, a mood shift, or a prop-state change — never a coordinate.
4. **No order, only resonance.** Quests are gated by *resonance conditions* (state the world holds because someone, somewhere, did a thing) — never by prerequisites a player must personally satisfy in sequence. A match where 12 strangers each trigger one echo of the same thread is a match where the thread *surfaces* — multiplayer folk-epistemology: the world remembers everyone's contributions and tells everyone the partial sum.
5. **Failure is weather.** No quest fails. Miss a window and the window closes *quietly* (a prop resets, a murmur goes stale, a bell falls silent) — and re-opens on the next resonance. Grief, not punishment.
6. **One verb, everywhere.** `E` on a shrine = *commune*. `E` on an NPC = *listen*. `E` on a prop = *touch*. The interaction grammar never grows; only the world's replies do.

### 3.2 The generic sim primitives (contracts for the implementation workers)

All live in `crates/sim`, deterministic, hashed, per-match unless noted. None touch the wire beyond additive optional fields (the `05` §0 strategy).

#### `WorldMemory` — the world's long memory (match-scoped)
```rust
pub struct WorldMemory {
    /// Coarse event-memory bits: set-once flags for "a Catastrophe occurred,"
    /// "a boss fell," "a shrine quest reached stage II/III," "the Firebird
    /// crossed the Flats," "≥N parries landed near the Storm Stone," ...
    flags: u64,
    /// Counters the props read: lumberjacks slain, trees planted, Power Cores
    /// dropped/consumed, bell-tolls heard, cursed relics currently held.
    counters: [u16; 8],
}
```
- **Set site:** the existing resolution sites (boss death, `commune()`, cryptid director, kill/chop/plant hooks) each OR one bit / bump one counter. Zero new tick cost; pure write-through at event time.
- **Read site:** NPC murmur-pool selection, prop-state transitions (§2), and thread-surfacing gates (§4) — all 1 Hz or on-touch, never per-tick.
- **Hashed.** Golden determinism covers it free.

#### `QuestEcho` — the cross-thread whisper (match-scoped, per-thread)
```rust
pub struct QuestEcho {
    /// Per thematic thread (§4, 6 threads): how "awake" the thread is.
    /// Raised by any player's qualifying deed; decays 1 bit / 2 min if idle.
    resonance: [u8; 6],
}
```
- A thread at `resonance ≥ 3` *surfaces*: its NPC murmurs swap to the deeper pool, its torn riddles complete one more word, its props advance one state. At `resonance ≥ 6`, its capstone riddle (the thread's Q-capstone, §4) becomes *communeable* — i.e., the thread's final secret quest arms. **The web is thus literally a meter the players fill by playing, individually unowned.**

#### `NpcDialogueState` — the murmur engine
- Per NPC: a **murmur pool** = 2–4 lines keyed by predicate over `WorldMemory`/`QuestEcho`/Fever/TownMood (all above already exist as state). `E` = *Listen* draws the highest-priority unsaid line; heard lines don't repeat until the pool cycles. **Lines are pure client data** (riddle-contract from `03` §5.4: no verbs, no numbers) selected by a server-sent pool index — the client never learns the predicates.
- **State survival:** NPC state is per-match, not per-player — everyone hears the town's *current* truth (the multiplayer-memory doctrine, §3.1 rule 4).

#### `TownMood` — the aggregate weather of a place
```rust
pub enum TownMood { Bloom, Weary, Bracing, Grieving, Silent }
```
- Derived per town at 1 Hz from: active Fever event + `WorldMemory` flags + local prop decay. Selects: tint pass, particle pass, murmur-pool branch, and prop animations (§2's per-town reactions are all *expressions of this one enum* — five moods, eight towns, forty distinct renderings).

#### `TimeOfDay` / `MoonPhase` — the sky's own clock (deterministic, from tick)
- `TimeOfDay`: a 20-minute real-world day cycle (36,000 ticks) — Dawn/Day/Dusk/Night quarters. Pure function of tick; hashed trivially (it *is* tick). Gates: lantern-gourd glow, NPC presence windows (Yagusha's Errand-Girl only in Cool+Day), the banya's steam density, fireflies.
- `MoonPhase`: 8 phases over 8 in-match days for long matches; a New Moon night is the only time the Weeping Font's ripples run backward (a Silent Choir echo §4.5). Zero sim cost; one u8 derived at hash time.

#### `FeverTint` — the world's mood light
- Not a new system: a formalization of the existing climate-tint layer — one biome-tint blend matrix `(Biome × FeverEvent × TimeOfDay)` applied at render; the contract lives here so Loop 4's client work has one name for it. The Salt-Flats mirages, the Ridge's crest-hum, and the hospice's guttering kiln (all §2) are `FeverTint`-gated expressions.

#### `OfferingBowl` — the giving verb
- `EntityKind`-neutral prop: `E` = *offer* whatever the context accepts (🪵, ⚡, a Power Core, a non-cursed relic, *nothing/standing*). Server validates against a per-bowl accept-table; the bowl replies via `FloatingText` + particle + the prop's state advance. **Bowls never give power** — they give *information, sound, or a state change another thread reads* (the Mokraya Zvonnitsa sea-glass bowl's clear bell is audible 30 tiles: a player-made beacon that the Salt & Bell thread counts as resonance).

#### `WhisperingSignpost` — the torn-riddle family
- The notice boards and signposts of §2. Each holds 1–3 **riddle fragments** (client text) whose *completeness* is a server-side function of `QuestEcho` resonance for the fragment's owning thread: low resonance shows the torn half; each resonance tier restores one word; full resonance shows the whole line — and the whole line is always a *description of where a thread-campsite already is*, never an instruction. The world literally heals its own signage as the players wake a thread.

---

## 4. The Subtle Web — six threads through the sixty quests

> **What the threads are:** the 60 Almanac quest-entries (16 Relic deeds + 10 Strain deeds + 12 Cryptid encounters + 6 Hybrid secrets + 5 shrine quests + 11 Combo/SSS deeds) are not a list — they are **six overlapping conspiracies**. Each thread owns ~10 nodes scattered across all six content pools, plus one **capstone riddle-shrine** (a `WhisperingSignpost` that becomes communeable at `resonance ≥ 6`). Threads never gate each other's *progress* — they gate each other's *visibility*. You can complete the entire web never noticing it is a web; you can also notice it in your first hour and spend a month pulling it.

### 4.1 🔥 Thread I — **The Debt of Warmth** *(who owes the forest what)*

- **Theme:** every fire in Lukomorye is a loan. The Guild borrowed the forest and repaid it in smoke; the banya and the kiln-hospice borrowed it and repay in steam and healing; the player borrows it (chop, burn, build) and the thread quietly audits.
- **Nodes (~10):** the Witch's Toll relic (the toll is *warmth-denominated*), Hourglass Bark (time as interest), Domovoi's Hearth-Debt relic (the thread's name-sake), the Ash Kiln shrine quest (Q-3 — the kiln *is* the foreclosure office), the Pyro strain family, the hospice's hearth-kiln prop, Sestra Ugol's murmur pool, the CEO Polluter's "Q3 Earnings Call" phase (the Debt's loud brother), the Acid-Rain parry hybrid's warm hands, and a Combo deed: "stand at a guttering kiln during World Fever and plant a sapling in the ash" (SSS-adjacent, quiet).
- **Echoes outward:** the Debt *warms the web*: its resonance contributes one bit to every other thread's murmur depth (all six threads' NPCs say one extra line about warmth when the Debt is awake). Its capstone signpost sits outside **Ugol'noye Prilogie**: *"The fire that pays its debts keeps its teeth."*

### 4.2 🔔 Thread II — **The Salt & Bell** *(what the sea kept, and what it wants back)*

- **Theme:** Sadko's tithe, the drowned bell (Q-1), the Rusalka's grief, and the salt that remembers everything. Water as the world's ledger-of-loss — the sea kept records the Guild never thought to audit.
- **Nodes (~10):** the Drowned Bell shrine quest (Q-1, the thread's spine), the Rusalka cryptid + Water-Silk reward, Rusalka's Silk Ribbon relic, the Mirror of Vodyanoy relic, the drowned-orchard bells (Flats props), Mokraya Zvonnitsa's whole cast, the sea-glass offering-bowl beacon, a Strain deed (salt-tolerant marsh strain grown within 10 tiles of the lagoon), the Catastrophe's receding lagoon doorframes, and a Combo deed: "ring the counter-bell at the Khromushka while the underwater bell is mid-toll" (two bells, one conversation).
- **Echoes outward:** the Salt & Bell thread *cools the web*: its resonance deepens the Thunder Ridge's murmur pool (the sea and the storm are old correspondents — Sestra Groma's extra line: *"She writes. He never writes back."*). Capstone signpost on the Zvonnitsa pier: *"The tide gives back exactly what it took, to whoever is standing there."*

### 4.3 ⚡ Thread III — **The Stolen Lightning** *(the god who was robbed by the meter)*

- **Theme:** Perun's bolts sit frozen in the Ridge because the Guild's smoke grounds them out of the sky before they land — the weather itself is being *defrauded*. Every frozen bolt is a stolen invoice.
- **Nodes (~10):** the Storm Stone shrine quest (Q-4, the thread's spine), Perun's Lightning Jar relic (a *stolen* bolt, literally), the Storm-Warden hybrid (parry-streak birth), the nine-rod spectacle at Gromovoy Outpost, the weathervane-harp chords, the Ridge crest-hum during Acid Rain, the Firebird's gold-tint over the Flats (the storm and the bird share a flight path), a Strain deed (a Volt-Birch grown within the crest band), a Cryptid echo (Zhar-Ptitsa perch during a Smog Haze — the bird reads the stolen sky), and a Combo deed: "parry a Scorch Bolt back into a frozen bolt in the Ridge" (returning one small piece of the theft).
- **Echoes outward:** the Lightning thread *sharpen the web*: its resonance extends every player's parry-window feedback by one visual frame (client-only, zero sim change — the thread's gift is *clarity*, not power, per Q6). Capstone signpost inside the nine-rod ring: *"He is not angry. He is owed. It looks the same from below."*

### 4.4 🌱 Thread IV — **The Turncoat Seed** *(everything planted in bad faith)*

- **Theme:** the Guild's deepest crime isn't chopping — it's *planting*: iron-saplings, tooth-seeds, the Kiln's guardian-forests of fast pine. The thread interrogates which side any growing thing is on, including the player's.
- **Nodes (~10):** the Antler Gate shrine quest (Q-2 — the gate counts *your* trees and trusts nothing), Koschei's Turncoat/Iron-Sapling hybrid (the thread's dark mirror), the Overclocked Chainsaw Tooth relic (a seed of the enemy's engine), the Echoing Acorn + Upside-Down Acorn relics (acorn-side debate), the Turncoat Gardener's murmur pool at the Khromushka, Miron's filed teeth (a turncoat's *body* as evidence), a Strain deed (grow any cross-bred strain inside the Guild's Rail-Scar band — a seed that defects), a Cryptid echo (Baba Yaga's Hut will detour one leg of its circuit to pass any 3+ player-planted grove — the hut inspects plantations), and a Combo deed: "plant a sapling on the Fiery River Line's ballast itself" (one seed on the scar).
- **Echoes outward:** the Seed thread *feeds the web*: its resonance raises every thread's murmur-pool fertility (NPCs' warm-pool lines unlock early). Capstone signpost at Mile-Zero of the Line: *"Whatever you plant on the scar, the scar plants in you."*

### 4.5 🎶 Thread V — **The Silent Choir** *(the voices the war drowned out)*

- **Theme:** the marshes hold a choir — the Weeping Font's willow, the singing roots, the Rusalka's tune, the Drowned Fiddler's reed — all in the *same key*, all singing a round that lost its singers one Fever at a time. The thread is the game's sadness, and its reward is the song's missing voice.
- **Nodes (~10):** the Weeping Font shrine quest (Q-5, the thread's mouth), the Singing Birch Bark relic, Kupala's Midnight Fern relic (the midnight the choir remembers), the singing-roots waterline props, the Drowned Fiddler (whose tune is the thread's key made audible), the New-Moon backward ripples (MoonPhase-gate above), the marsh-strain deeds (peat-grown strains hum), the Font's moss-basin ripples as a Combo surface ("stand in the font's ring through a full Acid Rain without leaving" — grief's attendance), a Cryptid echo (the Rusalka's 8-solo-dance gift, loop3 A.3), and the Khromushka's torn notice-board fragment (the thread's free pointer).
- **Echoes outward:** the Choir thread *quiets the web*: its resonance mutes the event-banner audio (not the visuals — banners still show; the *sound* of the war recedes) within the marsh band. The thread's reward is literally *the volume of the world*. Capstone signpost under the Font's willow: *"The choir was never gone. You were just too loud to hear it."*

### 4.6 📒 Thread VI — **Koschei's Accounting** *(the war as a ledger — and ledgers can be burned)*

- **Theme:** the Deathless cannot be killed, only *bankrupted*. The thread gathers every counting thing in the world — the sleeping payroll clerk's tally-ledger, the Kiln-Orphan's ash drawings, the milestone markers, the toll signs, the CEO's earnings call — and turns arithmetic into a weapon: the world's bookkeeping is a single distributed ledger, and it is *one entry short of collapsing*.
- **Nodes (~10):** the CEO Polluter boss (the thread's loudest node), Koschei's Ledger relic (the boss-drop — the thread's spine), the Hollow Needle relic (the needle-in-the-egg *is* the off-book entry), the Rzhavaya Vetka depot entire (payroll office, ledger, over-written banners), the Sleepy Payroll Clerk's live kill-count ledger, the milestone-marker tally posts, the Guild toll-sign family, the Mega-Lumberjack's Iron Giant Alert rails-song (the Line calling in its debt), a Strain deed (grow a **Ledger-Leaf** strain — a tree whose rings count slain Lumberjacks), and a Combo deed: "read all six milestone markers of the Line in one match" (walk the whole scar; the last marker, Mile-0, is §2.9's).
- **Echoes outward:** the Accounting thread *prices the web*: its resonance unlocks every town's **second offering-bowl line** (the bowls, resonant, accept rarer offerings). It is the only thread whose resonance is visible on the minimap — as a spreading rust-tint along the Line (the Ledger physically covering its collateral). Capstone signpost at the payroll office: *"Every empire is one unpayable invoice from folk tale."*

### 4.7 The weave, mechanically (how threads cross without ordering)

- **Resonance is shared, progress is personal.** `QuestEcho.resonance[thread]` rises from *any* player's qualifying deed (a deed counts once per 90 s per thread — anti-farm, loop3 invariant family); the *rewards* still resolve per-player (once-per-player locks, `06` Q6-style). Strangers help each other by *existing attentively* — the MMO .io version of leaving messages outside boss fog.
- **Threads point at each other only through mood and torn text.** Each thread's murmur-pool deep lines name another thread's *object* (the bell, the teeth, the storm, the seed, the song, the invoice) but never its *location or verb* — the pointers in §4 are one-way *thematic* lenses, not gates: no thread's capstone requires any other thread's state. The web is a harmony, not a tech tree.
- **Six capstones, sixty entries, zero of it on the HUD.** The only UI surface in the entire web is the Almanac's veiled silhouettes (one new row of 6 thread-capstone silhouettes, folded into Loop 5's book layout) — discovered, never advertised, per Q7.
- **Failure = decay.** `resonance` decays 1 bit per 2 idle minutes: a thread nobody feeds goes back to sleep, its murmur-pools shelve the deep lines, its signposts re-tear. The web *breathes* — a match where nobody cares is a match where the world, quietly, forgets itself again. (And it re-awakes the same way it always has: someone wandering somewhere, noticing something.)

---

## 5. Integration guardrails & fold notes (for Loop 5 + the workers)

1. **Fold targets:** §1 → world-layout section of `03`/`04` + a `biome_at_v2` ticket; §2 town bodies → `04`'s living-world render passes + the codex; §3 primitives → the head of `09-ALMANAC-SECRETS-TRIGGER-AND-QUEST.md` as the quest grammar; §4 threads → the interlock chapter of `09` (replacing any flat 60-entry list with the web).
2. **Constants the implementation must not invent:** town tile bands are fixed in §2 (seed-stable, collision-checked against the 5 shrine bands of `06` §1.1 by construction); `WorldMemory` is 1 `u64` + 8 `u16` — do not grow it without Loop 2's hash/perf audit; the murmur pools are client data files (one JSON per town), predicates server-side, index-only on the wire.
3. **Order of implementation:** `WorldMemory` + `NpcDialogueState` + `TownMood` first (they carry §2's towns), `QuestEcho` + `WhisperingSignpost` second (they carry §4), `OfferingBowl` + `TimeOfDay`/`MoonPhase` last (pure enrichment). Every stage is independently shippable and independently testable (determinism: hash covers all; arena test: bots never interact with any of it).
4. **Performance budget (M9 family):** towns are ≤ 14 tiles of tint + ≤ 4 neutral entities + ≤ 3 props; the whole world-layer's steady-state cost is one 1 Hz town-mood scan and event-time writes. The fidgeting tavern and the leaning rods are client-side animation states keyed off snapshot fields — zero per-tick sim work.
5. **Voice-bible compliance sweep (W5/codex):** every line in §2/§4 uses folkloric register; the banned modern vocabulary never appears; no line contains a number tied to a mechanic (the *Ledger's* numbers are diegetic props, not instructions).
6. **Open questions deliberately deferred to Loop 5 synthesis:** exact 60-entry allocation arithmetic per pool (16+10+12+6+5+11 = 60 — confirmed, but per-thread node counts (~10 × 6 = 60) overlap by design; the synthesis doc must resolve each entry to exactly one *primary* thread while allowing secondary resonance credit); whether the thread-capstone commune grants a cosmetic-only trophy (leaning yes, `SECRET_TROPHY_IDS`-adjacent, zero-P2W-audited) — flagged for the final council.

---

*Loop 1 colophon: the map grew 60% and gained eight towns, six conspiracies, one lame tavern that can still stand, a god who never renders and never stops arguing, and exactly zero new things a new player must be told. The forest keeps its secrets; now it has somewhere to keep them.*
