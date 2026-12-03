# 09 — Almanac Secrets, Triggers & Quests: The Living Lukomorye Master Specification

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)  
**Role:** Master specification for the **60-entry Elden-Ring-style open-world quest & secret-trigger layer**, expanding the 200×200 Heartland into a **320×320 living world** with **8 immersive towns**, **5 landmarks**, **ambient NPCs**, **6 interlocking thematic threads**, and **60 radically distinct, subtly cross-linked self-explored quests** across every entry in Leshy's Living Almanac (`relic_01`–`16`, `strain_01`–`10`, `hybrid_01`–`06`, `cryptid_01`–`12`, `fever_01`–`06`, `combo_01`–`10`).  
**Status:** **Master Design Specification (Future Implementation Blueprint).** Extends `00`–`06` and `LORE.md` additively. Zero quest markers, zero HUD checklists, zero modern vocabulary in player-facing copy, zero P2W.

---

## Part 0 — Elden-Ring Quest Philosophy & Non-Negotiable Invariants

### 0.1 The Six Laws of Lukomorye Questing

1. **The world is the quest log.** No quest exists as data the player sees. A quest is a *convergence* the world arranges: an NPC line changes, a prop decays, a biome hums, a riddle fragment tears — and a player who notices *remembers*. The Almanac is the only confirmation surface, and it confirms *after* the fact, in silhouette.
2. **Triggers are invisible; outcomes are visible.** The server holds stage conditions; the client holds only *consequences of truth* (a bell rings, a murmur changes, a crack grows). The player never sees a condition, only the world's *reply*.
3. **Echoes, not arrows.** When one quest points at another, it never gives coordinates. It names *what it misses* (*"…and the salt will give back what the bell—"*). The player does the geography.
4. **No order, only resonance.** Quests are gated by *resonance conditions* (world-state held because someone, somewhere, did a deed) — never by rigid linear prerequisites (save two deliberate mythic chains: `relic_05 → relic_13`, and `relic_04` as the solo duet key for `relic_09`). A match where 12 strangers each trigger one echo of a thread is a match where the thread *surfaces* for everyone.
5. **Failure is weather.** No quest permanently soft-locks. Miss a window and it closes *quietly* (a prop resets, a murmur goes stale, a bell falls silent) — and re-opens on the next resonance. Grief, not punishment.
6. **One verb, everywhere.** `E` / `[F]` on a shrine = *commune*. `E` on an NPC = *listen*. `E` on a prop = *touch/offer*. Existing combat/movement/planting inputs (`1`–`5`, `Space`, `R`, `Shift`, melee) carry the mechanical weight.

### 0.2 Hard Invariants

| # | Invariant | Rationale |
| :--- | :--- | :--- |
| **Q9-1** | **Determinism absolute.** World layout, town placement, NPC patrol routes, `TownMood`, `WorldMemory`, `QuestEcho`, and all 60 quest state machines are pure functions of `seed` + tick + player actions, hashed into `World::state_hash()`. | C6 |
| **Q9-2** | **Towns are not safe zones.** No PvP/PvE immunity, no walls of rules. A town is a *mood*, a cluster of neutral entities and props — the Guild can burn it, Catastrophe can drown it. | Pillar 5, anti-snowball |
| **Q9-3** | **NPCs never fight and never die.** Ambient NPCs are `EntityKind::Cryptid`-class neutral bodies (`blocks_tiles() = false`, non-targetable) with `E` = *Listen*. | Q3 pattern |
| **Q9-4** | **Zero new binary assets (C8).** All town silhouettes, props, decals, and NPC bodies are procedural Canvas/SVG paths; all audio reuses WebAudio synth voices. | Phase-4 gate |
| **Q9-5** | **Zero-P2W (C7/Q2).** Nothing touches wallets, SKUs, or shop equips. All quest rewards, blessings, and Rite variants are match-scoped or persistent Almanac prestige earned strictly by play. | Audit |
| **Q9-6** | **`WALK_SPEED`/`SPRINT_SPEED` constants untouched (C1).** Movement-gating quests read velocity/flags downstream of constants. | `[NETCODE_BUG]` gate |
| **Q9-7** | **Bots never commune or progress quests.** Bots spawn and wander in the Heartland; frontier regions and quests are human-discovery territory. | `headless_bot_arena_3000_ticks` |

---

## Part I — The Expanded 320×320 World, Towns, NPCs & Sim Primitives

### 1.1 Map Expansion: "Three Claws and a Heart" (200×200 → 320×320)

The legacy **200×200 world becomes the Heartland**, embedded at tile offset **`(+56, +56)`** inside the **320×320** grid (`TILE_SIZE = 64.0`, 20,480×20,480 world-units). All legacy Q-1..Q-5 shrines, duck ponds, and Heartland coordinates shift cleanly by `(+56, +56)`.

```text
biome_at_v2(seed, tx, ty):
    if tx < 12 or ty < 12 or tx >= 308 or ty >= 308:  CoastalFringe   // The Sea Ring
    if 56 <= tx < 256 and 56 <= ty < 256:             legacy biome_at(seed, tx-56, ty-56) // Heartland
    else:                                             frontier claw band test (§1.2)
```

### 1.2 The Seven Regions (Exact Tile Bands)

| # | Region | Exact Tile Band (`tx, ty ∈ 0..319`) | Environmental Soul |
| :--- | :--- | :--- | :--- |
| 1 | **The Sea Ring (`CoastalFringe`)** | `tx < 12 ∥ ty < 12 ∥ tx ≥ 308 ∥ ty ≥ 308` | Outer 6 tiles open-water mist; inner 6 tiles kelp, shallows, singing roots, duck ponds. |
| 2 | **DeepGrove** *(Heartland N)* | `56..256 × 56..156` | Old growth, tallest oaks, fireflies, Leshy's domain. |
| 3 | **MarshHollows** *(Heartland SE)* | `156..256 × 156..256` (SW flips on odd seed) | Peat, Vodyanoy's pools, the Weeping Font, drowned reeds. |
| 4 | **AshenClearings** *(Heartland SW)* | `56..156 × 156..256` (even seed) | Charcoal stumpland, Guild march-paths, the Ash Kiln. |
| 5 | **Perun's Thunder Ridge** *(NW/N Claw)* | `(12≤tx<56 ∧ 12≤ty<160) ∪ (12≤ty<56 ∧ 56≤tx<176)` | Granite whale-backs, fork-lichen, bronze arrowheads pointing away from the Heartland, frozen bolts that hum during Acid Rain. Labeled *NON-PAYROLL ZONE* on rusted Guild signs. |
| 6 | **The Sunken Salt-Flats** *(NE/E Claw)* | `(256≤tx<308 ∧ 12≤ty<176) ∪ (12≤ty<56 ∧ 176≤tx<256)` | White salt-crust floor (high-pitch footstep echo), drowned apple orchards with silent hanging bells, whale ribs, heat-shimmer mirages in Smog/Fever, buried surveyor iron plates. |
| 7 | **Koschei's Rail-Scar** *(SW/S/SE Claw)* | `(12≤tx<56 ∧ 160≤ty<308) ∪ (256≤ty<308 ∧ 12≤tx<308) ∪ (256≤tx<308 ∧ 160≤ty<256)` | The dead-straight **Fiery River Line** narrow-gauge track cutting across terrain, abandoned moss-sunk flatcars, descending milestone tallies (`400, 300, 200...`). Rails sing 30 tiles out during Iron Giant Alert. |

### 1.3 The Eight Immersive Towns & Five Landmarks

Every town is an 8–14-tile procedural cluster with **ambient NPCs** (`E` = *Listen*), **interactive props** (`E` = *Touch/Offer*), and a dynamic **`TownMood`** (`Bloom`, `Weary`, `Bracing`, `Grieving`, `Silent`) that shifts visuals, audio, and NPC murmur pools per Fever event.

1. **🌿 Koren' Root-Market** *(DeepGrove, `tx 128..142, ty 88..100`)* — Nine living root-arches braided into market stalls, lantern-gourds lit at Night, a grandfather willow carved into a notice board.
   - *NPCs:* **Grandmother Turnip** (sorts identical turnips; mourns after Catastrophe), **The Toll-Clerk of Nothing** (Guild defector in tally-board armor), **Yagusha's Errand-Girl** (Day + Cool/Bloom only).
   - *Props:* **Carved Willow Board** (torn Salt & Bell fragment), **Offering Bowl** (5 🪵 for extra lore), **Firebird Weathervane** (points toward the hottest biome).
   - *Fever:* Blooms in Gaia Bloom; leaf awnings unfurl in Acid Rain; gourds gutter and NPCs fall silent in World Fever.

2. **🔔 Mokraya Zvonnitsa (Sadko's Wharf)** *(Sunken Salt-Flats, `tx 262..276, ty 70..84`)* — Six stilt-houses leaning 10° away from the sea over a mirror lagoon, surrounding a half-sunk bell tower whose bronze bell tolls underwater every 40 s.
   - *NPCs:* **Deacon Rzhanoy** (wrings salt water from his robe; reacts when Q-1 Stage II is entered), **The Salt-Keeper's Child** (drags a sled of bell-shards).
   - *Props:* **Sea-Glass Offering Bowl** (drop a Power Core → bell rings clear for 10 s across 30 tiles), **Broken Tower Clock** (frozen at 3:03; hands tremble in Acid Rain).
   - *Fever:* Salt flowers in Bloom; lagoon dimples in Acid Rain; water recedes 1 tile in World Fever, exposing drowned doorways.

3. **⛓️ Rzhavaya Vetka (Bell-Foundry Row)** *(Koschei's Rail-Scar, `tx 96..110, ty 282..294`)* — Rusted rail spur, three moss-sunk flatcars, an abandoned corrugated payroll office, and towering smokestack valve towers on the eastern foundry fringe.
   - *NPCs:* **Miron, the Defector Brute** (Chainsaw Brute with teeth filed to stumps, feeding birds), **The Widow of the Line** (walks the ties), **A Sleeping Payroll Clerk** (ledger on his chest live-counts slain Lumberjacks).
   - *Props:* **Moss-Overwritten Guild Banners** (`E` = read, chop for 1 🪵 + torn propaganda), **Abandoned Tally-Board** (finishes its half-chiseled "4" during Iron Giant Alert), **Four-Bell Foundry Row & Armory Vault**.
   - *Fever:* Moss reclaims banners in Bloom; tin roof rings in Acid Rain; rails whine and Miron stands facing the Heartland in World Fever.

4. **⛈️ Gromovoy Outpost** *(Perun's Thunder Ridge, `tx 28..42, ty 84..98`)* — Nine bronze lightning-rods ringing a low turf-roofed stone bothy; all nine rods take simultaneous bolt-strikes in Acid Rain.
   - *NPCs:* **Sestra Groma** (hair permanently standing on end; reacts to Q-4 Stage II parries), **The Rod-Keeper** (silent; nods once if you stand inside the ring 10 s during Acid Rain).
   - *Props:* **Weathervane-Harp** (each Fever event plays a distinct chord), **Rainwater Offering Bowl** (ripples once if your match parries ≥ 20).
   - *Fever:* Local weather overrides Gaia Bloom to Cool (*"He'll want the paperwork"*); thrives in Acid Rain; all rods lean 5° toward the Heartland in World Fever.

5. **🧖 Banya Beloy Berezy** *(DeepGrove/Ridge rim, `tx 64..76, ty 64..76`)* — Bent white-birch bathhouse with a brook cutting through its stone floor and soft steam rising.
   - *NPCs:* **Banya-Grandmother** (scolds players carrying cursed relics to rinse at the door), **The Quiet Bather** (speaks a single word once per match at each Fever transition).
   - *Props:* **Steam Basin** (stand 5 s → one full Energy refill per match), **Backward Clock** (spins backward 1 revolution whenever any Q-1..Q-5 shrine completes Stage III).
   - *Fever:* Brook darkens upstream-to-downstream in Acid Rain; steam stops completely in World Fever.

6. **🐔 Kuryach'ya Khromushka** *(MarshHollows W, `tx 132..144, ty 168..180`)* — A two-story crooked tavern squatting on lame chicken legs that visibly shifts its weight every 90 s.
   - *NPCs:* **Kabatchikha Ulyana** (dries one glass forever), **The Turncoat Gardener** (offers a free drink if you planted ≥ 20 trees), **A Drowned Fiddler** (switches to the Rusalka's key during Acid Rain).
   - *Props:* **Torn Riddle Board** (Silent Choir pointer), **Counter Bell** (uncrosses the hut's legs for 1 s), **Terms-of-Payment Plaque**.
   - *Fever:* Lame leg twitches in Bloom; tavern stands full height for 10 s at World Fever onset before settling back.

7. **🏺 Solyanoy Dvor** *(Sunken Salt-Flats interior, `tx 270..282, ty 116..128`)* — Salt-block caravanserai courtyard around a black brine-well.
   - *NPCs:* **Khan-riba Salt-Mother** (comments on the brine tasting like pennies after Mega-Lumberjack dies), **The Wells' Watchman** (hears Rail-Scar tremors one full event before Guild surges).
   - *Props:* **Brine-Well** (drop 1 ⚡ → for 30 s, Flats mirage pools reflect the nearest Power Core, cryptid, or Boss), **Gate Clock** (runs accurately only during Temperate).

8. **🕯️ Ugol'noye Prilogie** *(AshenClearings, `tx 96..108, ty 140..152`)* — Clay-and-charcoal hospice built around an ever-warm hearth-kiln whose smoke rises in a gentle spiral.
   - *NPCs:* **Sestra Ugol'** (charcoal-nurse), **The Kiln-Orphan** (draws the last slain Guild unit in hearth-ash — a diegetic kill-feed), **Old Woodcutting Foreman**.
   - *Props:* **Hearth-Kiln** (flames bend *away* from cursed-relic carriers), **Clean-Ash Bowl** (offer 3 🪵 → Orphan draws your portrait in ash, crowned if you planted a Blessed Golden Sapling).

9. **Five Named Landmarks (Prop Clusters):**
   - **The Lantern Cape** *(NW coastal spit, `tx 14..24, ty 14..24`)* — Dead lighthouse whose lens can be re-wired (`combo_01`).
   - **The Quiet Commons** *(DeepGrove interior, `tx 170..182, ty 108..120`)* — Moss chapel-rings and an hourly bell-post (`fever_06`, `combo_10`).
   - **The Oak-Chain Stump** *(East Sea Ring, `tx 300, ty 160`)* — Colossal stump with a golden chain descending into the sea.
   - **The Duck's Second Pond** *(Rail-Scar, `tx 150, ty 270`)* — Counterclockwise ripples.
   - **Mile-Zero of the Fiery River Line** *(SW Sea Ring, `tx 14, ty 300`)* — *"LINE ORIGIN. DEATHLESS FREIGHT. NO RETURN SERVICE."*

### 1.4 Generic Sim Primitives (Implementation Contract)

- **`WorldMemory { flags: u64, counters: [u16; 8] }`**: Match-scoped coarse event bits & counts (boss deaths, shrine stages, parry counts, Firebird flight, trees burned). Zero tick cost; written at event sites, hashed in `state_hash()`.
- **`QuestEcho { resonance: [u8; 6] }`**: Per-thread match-wide resonance meter (`0..=6+`), raised by any player's qualifying deed (90 s anti-farm cooldown per thread), decaying 1 bit / 2 min if idle. At `≥ 3`, NPC murmurs deepen and torn signposts restore words; at `≥ 6`, the thread's capstone signpost arms.
- **`NpcDialogueState`**: Server selects a client murmur-pool index from `WorldMemory`/`QuestEcho`/`TownMood`; client holds pure folkloric text.
- **`TownMood`**: `Bloom | Weary | Bracing | Grieving | Silent`, evaluated at 1 Hz per town.
- **`TimeOfDay` & `MoonPhase`**: Deterministic from `world.tick` (20-min day cycle = 36,000 ticks; 8-phase moon).
- **`FeverTint`**: `(Biome × FeverEvent × TimeOfDay)` render matrix.
- **`OfferingBowl` & `WhisperingSignpost`**: Neutral props accepting context offerings (`🪵`, `⚡`, Power Core, Relic, Stillness) and revealing progressive riddle fragments as `QuestEcho` rises.
- **`RiteRecord { rite_id, stage: u8, echo_timer: u16, anchor: Option<TilePos> }`**: ≤ 8 bytes per player tracking deterministic strain/hybrid/relic stages.

---

## Part II — The Subtle Web: Six Interlocking Threads

All 60 entries belong to **six overlapping thematic conspiracies** (~10 entries per thread). Threads never gate each other's *progress* — they gate each other's *visibility* and world mood.

| # | Thread | Core Theme | World Effect at High Resonance | Capstone Signpost Location |
| :--- | :--- | :--- | :--- | :--- |
| **I** | **🔥 The Debt of Warmth** | Every fire in Lukomorye is a loan; warmth is billed by the hour. | Adds +1 depth line to all NPC pools about fire & debt. | Outside *Ugol'noye Prilogie* |
| **II** | **🔔 The Salt & Bell** | Water is the world's ledger of loss; the sea keeps every bell. | Deepens Thunder Ridge NPC lines (sea & storm correspondence). | *Mokraya Zvonnitsa* pier |
| **III** | **⚡ The Stolen Lightning** | Guild smoke grounds Perun's bolts before they land — defrauded weather. | Adds 1 visual frame of parry-window clarity (client-only). | Inside *Gromovoy* 9-rod ring |
| **IV** | **🌱 The Turncoat Seed** | Planting in bad faith vs. redemption on the scar. | Unlocks warm NPC murmur pools earlier across all towns. | *Mile-Zero* of the Rail-Scar |
| **V** | **🎶 The Silent Choir** | The drowned voices of the marsh singing in one hidden key. | Mutes war-banner audio inside the marsh (peaceful quiet). | Under *The Weeping Font*'s willow |
| **VI** | **📒 Koschei's Accounting** | The Deathless cannot be killed, only bankrupted. | Unlocks tier-2 town offering bowls; paints rust-tint on Rail-Scar minimap. | *Rzhavaya Vetka* payroll office |

---

## Part III — The Sixteen Relic Quests (`relic_01`–`relic_16`)

Every relic quest ends in `AlmanacDiscovery { entry_id: "relic_NN" }`, obeys the 1-slot Relic Frame (cursed relics require the 2 s *Break the Bargain* channel and drop on death), and introduces a distinct primary verb.

### `relic_01` — Koschei's Hollow Needle 🪡 *(Legendary, Cursed)*
- **Hook — "Carry the egg to the duck, without waking the hare."** Inverted cargo-escort: speed is forbidden.
- **Stage 0 (Whisper):** Rare Lucky Stump rolls in DeepGrove burst with pale **eggshell shards**. Collecting 3 shards makes **Koschei's Duck** lay a visible **Golden Egg** prop at its pond.
- **Stage 1 (The Slow Crossing):** Pick up `EntityKind::GoldenEgg`. Any sprint tick, dash, or knockback received shatters it (`carrying_fragile`). Walk it on foot to the Ash Kiln quadrant (`tx 86..146, ty 176..236`); the Duck waddles 6 tiles behind you.
- **Stage 2 (The Swap):** Within 3 tiles of the Ash Kiln, the Duck darts in, swallows the egg, and becomes catchable for 30 s. Catch it (do not kill it) to drop the Hollow Needle.
- **Stage 3 (Climax):** Pick up the needle, then **die once while holding it**. Its Death Refusal proc (30% HP, rooted 5 s, credits/wood seized) awakens `relic_01`.
- **Cross-links:** `cryptid_04` Koschei's Duck · `shrine AshKiln` (Q-3) · `strain_03` Golden Ginkgo.

### `relic_02` — Firebird Feather 🔥 *(Legendary, Cursed)*
- **Hook — "Relight the fire's own funeral."** Sustained-motion ember relay across biomes.
- **Stage 0 (Whisper):** Pyro-Sawyer Scorch Bolts leave burn-scar pits; standing on a cold pit (>300 s old) plays a faint feather-rustle audio cue.
- **Stage 1 (The Ember Walk):** Swing at a fresh pit to scoop a **Live Ember** (10 s timer that resets *only* while moving ≥ 100 u/s). Relight 3 cold pits in 3 different biomes.
- **Stage 2 (The Molting):** Zhar-Ptitsa (`cryptid_01`) lands on a fourth unlit pit near DeepGrove *only while no other player is within 20 tiles*. Walk up (no sprint) and stand 8 s through her preen cycle; she molts a feather.
- **Stage 3 (Climax):** Hold the feather while **3 of your own planted trees burn down** anywhere on the map. The third collapse awakens `relic_02` (walking-torch trail, Frenzy ×2).
- **Cross-links:** `cryptid_01` Zhar-Ptitsa · `hybrid_03` Zhar-Ptitsa Herald · `strain_02` Gaia Blossom Cherry.

### `relic_03` — Leshy's Compass 🧭 *(Epic)*
- **Hook — "Find the place where the needle spins."** Cartography of absence.
- **Stage 0 (Whisper):** After visiting all core biomes (`combo_09` scan), passing within 6 tiles of a seed-stable 9×9 **Clearcut Scar** plays a soft brass *tick-tick*.
- **Stage 1 (The Dead Ring):** Stand at the scar's center 30 s; a ghost-compass spins. Plant **9 saplings in a 3×3 ring** around it — each sapling slows the spin by one notch.
- **Stage 2 (The Lie):** The needle points at you (visible within 24 tiles) and periodically fires its **3 s lie** toward the nearest wave-spawn. Walk to within 3 tiles of the pointed wave-spawn tile and return within 15 s (`trusted_the_lie`).
- **Stage 3 (Climax):** Return with ≥ 6 of the 9 ring saplings alive; the needle locks and spawns the Compass where the 9th sapling was planted.
- **Cross-links:** `combo_09` Biome Reader · `shrine AntlerGate` (Q-2) · `cryptid_10` Leshy's Shadow.

### `relic_04` — Echoing Acorn 🌰 *(Rare)*
- **Hook — "Repeat your last mistake, exactly."** Path-replay memory quest.
- **Stage 0 (Whisper):** Death leaves a **Hollow Echo** gold ring decal for 120 s (sim keeps a 600-tick position ring buffer per player).
- **Stage 1 (The Retrace):** Return to your Echo ring within 120 s. A **Ghost Sapling** (`cryptid_09`) spawns when you stand still and walks your final 20 s at 0.6× speed.
- **Stage 2 (The Match):** Walk alongside the ghost matching its 16-way compass heading for ≥ 480 of 600 ticks. At your death spot, the ghost splits into two: true past vs. false (corrected) path.
- **Stage 3 (Climax):** Follow the **wrong** ghost (the path away from what killed you). At its end, it kneels and leaves the Echoing Acorn.
- **Cross-links:** `cryptid_09` Ghost Sapling · `cryptid_10` Leshy's Shadow · `combo_10` Silent Grove.

### `relic_05` — Witch's Toll 🚧 *(Epic, Cursed)*
- **Hook — "Pay the ferryman in the rain, and the price rises with every drop."** Weather-hostage economy.
- **Stage 0 (Whisper):** During Acid Rain, one chicken-legged hut stump in MarshHollows stops rotating when approached and clinks like coins.
- **Stage 1 (The Counting):** Commune (`[F]`) during Acid Rain. Toll starts at 20 🪵 and rises +1 🪵 per 2 s of rain; standing at the stump drains your Wood at 5 🪵/s into the ledger.
- **Stage 2 (The Ferry):** Toll paid, the stump door opens for 30 s of rain, teleporting you 20 tiles to a hidden **Far Bank** pocket with a **Ferryman's Post**. Deliver 1 Power Core to the post.
- **Stage 3 (Climax):** The Witch's Toll appears in your slot *with* a match-long debt (+1 heat/s + half wood on next 3 fells until 100 🪵 is repaid into any watched stump).
- **Cross-links:** `cryptid_02` Baba Yaga's Walking Hut · `hybrid_04` Baba Yaga's Apprentice · `fever_04` Acid Rain.

### `relic_06` — Hourglass Bark ⏳ *(Rare)*
- **Hook — "Chop the tree at the moment it becomes a seed."** Reverse-aging timing window.
- **Stage 0 (Whisper):** One **Yava-Tree** (`inverted_growth: true`) in DeepGrove sheds canopy sand upward and shrinks a stage every 40 s (Ancient → Mature → Young → Sapling → 1 s Seed-moment → despawn).
- **Stage 1 (The Patient Watch):** Standing within 4 tiles across a stage shift plays a soft hourglass turn cue.
- **Stage 2 (The Windfall):** Each chop removes 2 s from the stage timer, letting you accelerate it down to Sapling — but chopping during the 1 s Seed-moment kills it.
- **Stage 3 (Climax):** Stop chopping at Sapling, wait for the Seed-moment, and **plant (`[1]`)** on its tile to catch the seed. Fell the resulting hourglass sapling to claim `relic_06`.
- **Cross-links:** `shrine AntlerGate` (Leshy's Patience) · `strain_07` Frost-Pine · `fever_01` Gaia Bloom (pauses the de-age timer).

### `relic_07` — Bottled Acid Cloud ☁️ *(Rare)*
- **Hook — "Bottle the complaint."** Portable weather capture & release.
- **Stage 0 (Whisper):** During Acid Rain, a **Drowned Bottle** glints in a MarshHollows pond.
- **Stage 1 (The Fill):** Pick it up and stand still **unshielded** (no structure within 1.5 tiles) in Acid Rain for 30 s (900 ticks) while taking rain damage.
- **Stage 2 (The Eviction):** Sprint speed is halved while full. Commune at the **Ash Kiln** to feed it the cloud, creating a 60 s local rain-shadow (−2°C) and earning a second empty bottle + *Kiln's Gratitude* flag.
- **Stage 3 (Climax):** Fill the second bottle and smash it (melee swing) onto a **Guild furnace/scorch site**, snuffing it and raining friendly acid on Guild units within 8 tiles for 10 s. The furnace drops `relic_07`.
- **Cross-links:** `fever_04` Acid Rain · `shrine DrownedBell` (Q-1) · `combo_06` Wet Primer.

### `relic_08` — Overclocked Chainsaw Tooth ⚙️ *(Epic, Cursed)*
- **Hook — "Trade with the deserter, and never let his old coworkers see you do it."** Social-proximity stealth trade.
- **Stage 0 (Whisper):** One `defector` Chainsaw Brute patrols a burned Guild camp ruin in AshenClearings, idling at half-rev and fleeing other Guild units.
- **Stage 1 (The Approach):** Stay within 8 tiles of him for 5 s while **zero other Guild units are within 16 tiles**. He stops and revs twice.
- **Stage 2 (The Trade):** Commune (`[F]`) while holding any cursed relic to swap for the Tooth. Immediately **knock-surf him 10+ tiles away** from the nearest wave spawn within 3 s so he escapes recapture (bonus 100 🪵 + 2 Power Cores stash).
- **Stage 3 (Climax):** Stand still inside an active Guild wave for 10 s while Brutes pass within 2 tiles; the tooth syncs to their work-song and awakens `relic_08`.
- **Cross-links:** `hybrid_02` Koschei's Turncoat · `shrine AshKiln` (Q-3) · `relic_14` Domovoi's Hearth-Debt (dissonant pair).

### `relic_09` — Singing Birch Bark 🎵 *(Rare)*
- **Hook — "The choir auditions on the beat."** 30 TPS metronome rhythm quest.
- **Stage 0 (Whisper):** Three Volt-Birches in a 2-tile DeepGrove triangle hum tones on a 60-tick (2 s) beat (`world.tick % 60 == 0`), turning sour during Smog Haze.
- **Stage 1 (The Note):** Cast `[Space]` within ±5 ticks of the beat after 15 ticks of stillness in phrase order A → B → C.
- **Stage 2 (The Harmony):** The choir demands a **duet**: a second player (or your own `relic_04` Echoing Acorn 1 s echo!) must land the 4th beat.
- **Stage 3 (Climax):** During **Gaia Bloom**, stand at the triangle's center and **parry** an incoming projectile on the beat; the birches shed `relic_09`.
- **Cross-links:** `cryptid_11` Sirin · `strain_05` Volt-Birch · `relic_04` Echoing Acorn (solo duet key).

### `relic_10` — Upside-Down Acorn 🍀 *(Epic)*
- **Hook — "The shadow knows where the luck fell."** Weather-driven shadow geometry.
- **Stage 0 (Whisper):** Felled trunk decals (8 s) crossing a Lucky Stump's shadow disc flicker an inverted acorn silhouette.
- **Stage 1 (The Cast):** Global light vector rotates by Fever event (Gaia Bloom = NE, Iron Giant = SE, Acid Rain = overhead, Smog = diffuse). Aim a directional domino-fell in the matching Fever so the trunk shadow crosses a Lucky Stump.
- **Stage 2 (The Herd):** A **Golden Beetle Swarm** (`cryptid_07`) claims the crossing. Herd them ≥ 4 tiles away using felled trunks as fences without touching or chopping them.
- **Stage 3 (Climax):** Plant (`[1]`) directly onto the cleared crossing tile; a downward-leafed sapling pops `relic_10` from the soil.
- **Cross-links:** `cryptid_07` Golden Beetle Swarm · `combo_04` Domino Timber · `Fortune's Favorite` trophy.

### `relic_11` — Perun's Lightning Jar ⚡ *(Legendary)*
- **Hook — "Return the tithe you didn't know you owed."** Smog-window logistics + knock-surf delivery.
- **Stage 0 (Whisper):** During **Smog Haze**, the Storm Stone (Q-4) double-flickers and spawns an unclaimed `TeslaCharge` core.
- **Stage 1 (The Ledger):** Carry 7 Power Cores one-by-one to the Storm Stone **during Smog Haze**; clear weather rusts 1 runic tally mark per 60 s.
- **Stage 2 (The Conductor's Errand):** Core #6 must enter the stone's 12-tile radius **while you are actively knock-surfed** by an enemy impulse (nearby Brutes bias toward you).
- **Stage 3 (Climax):** Deliver Core #7 and stand motionless on the stone's crown for 3 s; lightning strikes you for 25 HP as a receipt, raising `relic_11`.
- **Cross-links:** `shrine StormStone` (Q-4) · `hybrid_05` Perun's Storm-Warden · `strain_05` Volt-Birch (intercepts the Stage 3 bolt if you shelter under it!).

### `relic_12` — Mirror of Vodyanoy 🪞 *(Epic, Cursed)*
- **Hook — "The vortex gives back everything you lost — to whoever's standing closest."** Social-geometry positioning duel.
- **Stage 0 (Whisper):** Death-dropped items within 8 tiles of Vodyanoy's Whirlpool (`cryptid_12`) sink instead of despawning, orbiting as glints.
- **Stage 1 (The First Return):** Commune (`[F]`) at the pool; it ejects one swallowed item to **whichever living entity is closest** within 6 tiles.
- **Stage 2 (The Reflection):** After 3 communions, the pool mirrors your position **2 ticks late** and measures "closest" to your *lagging reflection*, forcing you to step away on the beat (or trade items with a partner).
- **Stage 3 (Climax):** Stand still on your reflection for 10 beats and **voluntarily drop your highest-value held item** into the water; `relic_12` surfaces.
- **Cross-links:** `cryptid_12` Vodyanoy's Whirlpool · `The Drowned Ledger` trophy · `hybrid_01` Vodyanoy Conductor.

### `relic_13` — Yaga's Stupa 🫙 *(Epic)*
- **Hook — "The mortar transmutes whatever you feed it — in strictly ascending order."** Alchemical ordering puzzle.
- **Stage 0 (Whisper):** On the Far Bank behind `relic_05`'s ferry sits an idle stone mortar that ignores casual drops.
- **Stage 1 (The Ascension):** Drop 4 rungs directly onto the mortar tile in strict ascending value: **3 Biomass → 3 Wood → 30 Golden Acorns → 1 Strain Seed**. Wrong order ejects everything loudly.
- **Stage 2 (The Refusal):** The 5th rung demands a **non-cursed relic** (or `relic_07`'s *Kiln's Gratitude* flag). Dropping a cursed relic blasts you with its own heat.
- **Stage 3 (Climax):** Five runes lit, the mortar inverts and grinds out transmuted rewards (fertilizer, hardwood, Golden Acorn seed, hybrid seed) and leaves its own heartstone: `relic_13`.
- **Cross-links:** `relic_05` Witch's Toll · `cryptid_02` Baba Yaga's Walking Hut · `strain_09` Charcoal Bonsai.

### `relic_14` — Domovoi's Hearth-Debt 🏠 *(Epic, Cursed)*
- **Hook — "The tenant grades your housekeeping, and warmth is billed by the hour."** Base-upkeep & abandonment-trust trial.
- **Stage 0 (Whisper):** Building ≥ 3 structures within 6 tiles spawns a private **Domovoi** (`cryptid_05`) at Smog onset who repairs them (+2 HP/s).
- **Stage 1 (The Trial):** Survive a scheduled **Bulldozer Mech** raid with ≥ 3 cluster structures standing.
- **Stage 2 (The Invoice):** Standing inside your cluster halves Energy regen. Drop Biomass to keep the account current, or at 120 s debt he repossesses a structure (turrets first).
- **Stage 3 (Climax):** Walk > 24 tiles away during an active raid and **do not return until it ends**. If he keeps ≥ 2 structures alive alone, he resigns and drops `relic_14`.
- **Cross-links:** `cryptid_05` The Domovoi · `House-Guest` trophy · `relic_08` Overclocked Chainsaw Tooth.

### `relic_15` — Rusalka's Silk Ribbon 🎀 *(Epic, Cursed)*
- **Hook — "Let her take it. The ribbon is given only to those who do not fight back."** Total-passivity anti-quest.
- **Stage 0 (Whisper):** Endure a **Rusalka's** (`cryptid_03`) full song-pull without attacking, casting, or planting; she drops a green silk thread on the shore.
- **Stage 1 (The Gift Given Back):** Pick up the thread and voluntarily drop it back into her water within 4 tiles; her pull stills for 30 s.
- **Stage 2 (The Theft):** Stand within 2 tiles of her for 10 s holding > 50% max Wood and do nothing; she steals half your Wood and arranges it on the bank in your session's felled-tree pattern.
- **Stage 3 (Climax):** She ties the Ribbon to the nearest **Weeping Willow of Rusalka** (`strain_10`) and submerges. Fell that Willow and retrieve `relic_15` from the waterline while she watches from below.
- **Cross-links:** `cryptid_03` The Rusalka · `strain_10` Weeping Willow · `shrine WeepingFont` (Q-5).

### `relic_16` — Kupala's Midnight Fern 🌿 *(Legendary, Cursed)*
- **Hook — "The hour nobody names is the single tick between two fevers."** Climate-transition time-engineering.
- **Stage 0 (Whisper):** Two seed-stable **Ley-Line Crossroads** (`combo_01`) hold inert fern-shadow decals that breathe for 1 tick on specific Fever transitions (NW: Acid Rain → Gaia Bloom; SE: Smog → Temperate).
- **Stage 1 (The Named Hours):** Stand within 3 tiles of both crossroads during their respective transition ticks.
- **Stage 2 (The Vesper):** At the NW crossroad during Acid Rain, fire a **Gaia Surge** (`combo_02`) within ±15 ticks of the scheduled rain-break (telegraphed by slowing raindrop cadence) twice to force a 1-tick dual-weather collision.
- **Stage 3 (Climax):** Plant (`[1]`) into the 1 s violet bloom. It sprouts a **Midnight Fern** that only wilts in clear skies; fell it **while it is wilting** (invulnerable while healthy) to claim `relic_16` (1/match 10 s climate-clock freeze).
- **Cross-links:** `combo_01` Ley-Line · `combo_02` Gaia Surge · `fever_01` Gaia Bloom.

---

## Part IV — The Ten Mutated Strain Rites (`strain_01`–`strain_10`)

Each Strain Rite uses the shared `RiteRecord` state machine to guarantee a full-power mutated strain plus a unique **Rite-Variant Flourish**, using a completely distinct primary verb.

### `strain_01` — Ironbark Oak · *The Rite of the Tolling Trunk* *(Verb: First-tick stillness chop)*
- **Whisper:** In Acid Rain, a first-tick melee chop on a Mature oak while standing still rings like a bell.
- **Deeds:** Ring 3 Mature oaks ≥ 16 tiles apart in one rain → drop `relic_08` Chainsaw Tooth at the 3rd oak's roots and plant a sapling on top of it → **Climax (8 s):** sapling survives 1 Scorch Bolt from a Pyro-Sawyer unhealed.
- **Payoff & Flourish ("Bell-Heart"):** +40% HP aura emits a private alarm toll + minimap ping when Guild fire-carriers enter 4 tiles.
- **Cross-links:** `relic_08` Chainsaw Tooth · `fever_04` Acid Rain · `hybrid_02` Koschei's Turncoat.

### `strain_02` — Gaia Blossom Cherry · *The Rite of the Still Heart* *(Verb: Zero-input vigil)*
- **Whisper:** Petals drift upward in an exact 6-tile ring around any Gaia Bloom center.
- **Deeds:** Plant 6 saplings on that 6-tile ring → keep all 6 alive without chopping inside the ring → **Climax (final 10 s of Bloom):** stand at the ring center with zero input.
- **Payoff & Flourish ("Hanging Petals"):** 1 HP/s heal aura lingers 8 s as a ghost-bloom after the tree dies.
- **Cross-links:** `cryptid_09` Ghost Sapling · `combo_10` Silent Grove · `relic_16` Midnight Fern.

### `strain_03` — Golden Ginkgo · *The Rite of the Open Hands* *(Verb: Non-harvest vow + credit burn)*
- **Whisper:** Unspoiled tiles inside a Golden Eco-Shrine's aura glitter twice as brightly.
- **Deeds:** Plant inside the aura and harvest *nothing* within 8 tiles until Mature → channel `[Space]` for 4 s to burn 100 ⚡ for zero return → **Climax (6 s):** nobody chops within 8 tiles during gilding.
- **Payoff & Flourish ("Tithed Bark"):** +2 ⚡ per harvest applies to *allies* too.
- **Cross-links:** `cryptid_04` Koschei's Duck (sits under Tithed Ginkgos) · `combo_08` Goose Run · `shrine AntlerGate`.

### `strain_04` — Bramble-Thorn Sapling · *The Rite of the Held Gardener* *(Verb: Willing root-snare)*
- **Whisper:** Poison Thorn Wall roots last 0.2 s longer if you input zero movement.
- **Deeds:** Let a friendly Poison Thorn Wall root you 5 times with zero movement input (audible pitch drop) → **Climax (4 s):** plant a sapling *while* snared by the 5th root.
- **Payoff & Flourish ("Grafted Kin"):** Bramble and parent wall share HP (0.5× heal-through, capped).
- **Cross-links:** `combo_07` Bramble Corridor · `hybrid_04` Yaga's Apprentice · `relic_05` Witch's Toll.

### `strain_05` — Volt-Birch · *The Rite of the Birch Choir* *(Verb: Equilateral geometry + lightning fork)*
- **Whisper:** `relic_09` hums a third note near two other singing trees; choirs want triangles.
- **Deeds:** Carry `relic_09` and plant 3 saplings in an exact 3.0-tile equilateral triangle around a Police Station (*Leshy's Watch*) → all 3 hit Young within 2 s → **Climax (Acid Rain, 5 s):** stand at the centroid when a Ley-Line arc forks into the choir.
- **Payoff & Flourish ("Choir-Node"):** Acts as a 3-facing Ley-Line relay node.
- **Cross-links:** `relic_09` Singing Birch Bark · `relic_11` Lightning Jar · `cryptid_11` Sirin.

### `strain_06` — Spore-Cap Ash · *The Rite of the Counting Dark* *(Verb: Pacifism timer in smoke)*
- **Whisper:** During Smog Haze, spore-pod clouds click every 10 ticks only while no enemy is damaged within 8 tiles.
- **Deeds:** Stand inside a spore-pod cloud in Smog dealing zero damage for 100 ticks (6 clicks, then a 7th low exhale) → **Climax (6 s):** plant a sapling inside the still cloud.
- **Payoff & Flourish ("Counted Spores"):** 3-stack spore bursts with zero friendly-fire spread.
- **Cross-links:** `fever_03` Koschei's Smog · `relic_06` Hourglass Bark · `hybrid_06` Blight-Root.

### `strain_07` — Frost-Pine · *The Rite of the Courteous Winter* *(Verb: Mercy-thaw after freeze)*
- **Whisper:** Enemies thawed naturally from a Cryo Net without taking damage leave a pale blue gratitude shimmer.
- **Deeds:** Freeze 3 enemies simultaneously in one Cryo Net at local Fever ≤ 15.0°C → deal zero damage while frozen or for 2 s after thaw → **Climax (30 s):** plant on the shimmer centroid.
- **Payoff & Flourish ("Thaw-Grace"):** Cryo-turret slow deepens from 0.4× to 0.5× against targets that damaged you in the last 5 s.
- **Cross-links:** `combo_03` Cryo Net · `cryptid_06` Albino Stag · `fever_02` Temperate Grove.

### `strain_08` — Blood-Alder · *The Rite of the Ledger's Closure* *(Verb: Domino wake + own death-site)*
- **Whisper:** Sprout deaths leave a red sap-drip decal for 60 s.
- **Deeds:** Fell 3 Mature oaks in one Domino Timber cascade → within 6 s, run to your own recent death-site → **Climax (4 s):** plant a sapling on your own blood-drip.
- **Payoff & Flourish ("Closed Entry"):** +10 XP harvest bonus shared with allies in 4-tile aura (also clears unpaid `relic_14` debt).
- **Cross-links:** `combo_04` Domino Timber · `relic_14` Hearth-Debt · `cryptid_09` Ghost Sapling.

### `strain_09` — Koschei's Charcoal Bonsai · *The Rite of the Almost* *(Verb: 1-HP micro-vigil)*
- **Whisper:** A sapling brought to *exact* 1 HP by a Pyro-Sawyer hovers ember-limbed without burning out.
- **Deeds:** Aggro a Pyro-Sawyer onto your sapling and hold it at **exact 1 HP for 100 ticks (3.3 s)** (surgical use of Gaia Cherry 1 HP/s heal aura) → **Climax:** folds into a Charcoal Bonsai.
- **Payoff & Flourish ("Patient Smoke"):** Smoke column spares the planter's own structures.
- **Cross-links:** `cryptid_01` Zhar-Ptitsa · `strain_02` Gaia Cherry · `hybrid_03` Zhar-Ptitsa Herald.

### `strain_10` — Weeping Willow of Rusalka · *The Rite of the Two Waters* *(Verb: Unspilled water-carriage)*
- **Whisper:** Saplings surviving a full Acid Rain keep a faint grief-green canopy tint for 60 s.
- **Deeds:** Raise a Young survivor through Acid Rain → offer `relic_07` Bottled Acid Cloud at the Weeping Font (Q-5) to receive 60 s **Font-Wet** (sprinting spills it!) → **Climax:** walk to the grief-tinted tree without sprinting and channel `[R]` for 2 s.
- **Payoff & Flourish ("Mourning Wet"):** 8-tile water-film grants allies 20% Acid Rain damage reduction.
- **Cross-links:** `shrine WeepingFont` · `cryptid_03` The Rusalka · `relic_15` Silk Ribbon.

---

## Part V — The Six Hybrid Evolution Pilgrimages (`hybrid_01`–`hybrid_06`)

Each pilgrimage stages the canon hybrid transformation as a 3–4 act mythic journey, awarding a persistent **Pilgrim's Mark** (6/6 Marks unlocks the Almanac's secret closing page).

### `hybrid_01` — Vodyanoy Conductor · *The Pilgrimage of the Wet Relay*
- **Act I (Salt Tithe):** Complete `shrine DrownedBell` (Q-1) to receive permanent **Salt-Wet** (never dries).
- **Act II (Uphill Carry):** Traverse ≥ 120 tiles from the Salt-Flats/coast to `shrine StormStone` (Q-4) on Thunder Ridge while Salt-Wet (double Whirlpool pull radius, 2× Cryo duration — freezing shatters the tithe).
- **Act III (Ridge Communion):** Stand inside a live Ley-Line Overcharge at StormStone so arcs route through your Salt-Wet body for 3 s.
- **Climax:** Fire the 3-fork Chain Lightning cascade to transform.
- **Cross-links:** `shrine DrownedBell` · `shrine StormStone` · `cryptid_12` Vodyanoy's Whirlpool · `combo_06` Wet Primer.

### `hybrid_02` — Koschei's Turncoat (Iron-Sapling) · *The Pilgrimage of the Spare Hand*
- **Act I (The Spare):** Drop a Shield-Harvester to ≤ 10% HP and spare it for 10 s while it retreats; it drops a Power Core as payment.
- **Act II (Depot Shift):** Receive a 60 s Guild truce; walk inside Guild ground (Rzhavaya Vetka / within 8 tiles of Bulldozer or CEO) without chopping or planting.
- **Act III & Climax:** Hold `relic_01` Hollow Needle and land killing blows on 3 boss-faction entities to rivet into iron bark.
- **Cross-links:** `relic_01` Hollow Needle · `cryptid_04` Koschei's Duck (waddles beside you in truce) · `combo_05` Pied Piper.

### `hybrid_03` — Zhar-Ptitsa Herald · *The Pilgrimage of the Patient Ember*
- **Act I (Three Catches):** Catch Zhar-Ptitsa 3 times in one match without ever sprinting within 16 tiles of her.
- **Act II (Rain Perch):** Stand on her latest burn-perch through 10 s of Acid Rain without flinching.
- **Act III & Climax:** Hold `relic_02` Firebird Feather and hit **SSS Style Rank** (6 distinct verbs) to ignite the public transformation.
- **Cross-links:** `cryptid_01` Zhar-Ptitsa · `combo_08` Goose Run · `strain_09` Charcoal Bonsai.

### `hybrid_04` — Baba Yaga's Apprentice · *The Pilgrimage of the Three Chores*
- **Act I (Sweeping):** Clear 5 overgrowth nodes within 6 tiles of a Walking Hut stump without chopping the stump.
- **Act II (Grinding):** Carry `relic_13` Yaga's Stupa to the hut and grind 1 Wood, 1 Biomass, and 1 Golden Acorn.
- **Act III (Lighting):** Pay `relic_14` Domovoi's Hearth-Debt in full within 4 tiles of a hut stump (requires ≤ 1 cursed relic held).
- **Act IV & Climax:** Hold `relic_05` Witch's Toll while maintaining 3 distinct live Strains you caused.
- **Cross-links:** `cryptid_02` Walking Hut · `relic_05`/`13`/`14` · `strain_04` Bramble-Thorn.

### `hybrid_05` — Perun's Storm-Warden · *The Pilgrimage of the Held Ground*
- **Act I (Attunement):** Complete `shrine StormStone` (Q-4) for *Storm-Touched*.
- **Act II (Held Ground):** During `fever_05` Iron Giant Alert, stand within 4 tiles of StormStone from siren to boss arrival without leaving or running.
- **Act III & Climax:** During `fever_04` Acid Rain, parry 7 projectiles with ≤ 2 consecutive whiffs (carrying an unreturned `relic_11` adds an 8th penalty parry).
- **Cross-links:** `shrine StormStone` · `relic_11` Lightning Jar · `strain_07` Frost-Pine.

### `hybrid_06` — Chernobog's Blight-Root · *The Pilgrimage of the Fed Shadow*
- **Act I (Shadow-Seed):** Plant a sapling directly on a grey footprint left by `cryptid_10` Leshy's Shadow to grow a 100 HP **shadow-root**.
- **Act II (The Feeding):** During `fever_06` World Fever Catastrophe, kill poisoned enemies within 3 tiles of the shadow-root until fed to ≥ 160 HP (`relic_16` boosts feeding).
- **Act III & Climax:** Complete the 5-hop Poison Thorn Chain in 6 s; the shadow-root empties into you.
- **Cross-links:** `cryptid_10` Leshy's Shadow · `fever_06` Catastrophe · `relic_16` Midnight Fern · `fever_01` Gaia Bloom.

---

## Part VI — The Twelve Cryptid Encounter Quests (`cryptid_01`–`cryptid_12`)

Twelve living-world interviews, twelve completely distinct interaction grammars, each with a **First Whisper** (grandmother-voice), **4 stages**, **Solved vs. Angered Dynamic World Reactions**, and **2–3 cross-links**.

| # | ID | Cryptid | Unique Verb / Grammar | Stages 1–4 Summary & World Reaction | Cross-Links |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | `cryptid_01` | **Zhar-Ptitsa** | Forensic ash-footprint tracking | Follow walk-pace gold-on-ash prints from burned towns → find white-ash cold pyre → drop 10 🪵, ignite, **face away 10 s** during roost → **Solved:** burned towns sprout 3× faster; **Angered:** fires burn 25% longer. | `relic_02`, `hybrid_03`, `strain_09` |
| 2 | `cryptid_02` | **Baba Yaga's Walking Hut** | Smoke-shape offering-bowl bargaining | Track leaning town fence-posts → read chimney smoke (Spiral=🌿, Ladder=🪵, Ring=Cursed Relic) at town gate bowl → decline her bargain 3× in one match to pre-pay `relic_05` → **Solved:** visited towns gain Swept safe-corridor; **Angered:** route reverses aggro into your base. | `relic_13`, `relic_05`, `combo_08` |
| 3 | `cryptid_03` | **The Rusalka** | Stringing footing across water | Water-silk catches on ankle in Acid Rain → points to drowned willow → plant 3 saplings in a line from shore so she walks up → **Solved:** coast clears & blocks Wet priming 3 min; **Angered:** pull radius doubles & fog thickens. | `relic_15`, `strain_10`, `combo_06` |
| 4 | `cryptid_04` | **Koschei's Duck** | 3-pond shell-game outwitting | Follow 3-shell triangles to 3 ponds → toss 20+ 🪵 to test ripples (decoys make zero ripple; widdershins order always finds true pond 3rd) → bait twice & grab → **Solved:** all ley arcs ping 30 s; **Angered:** unbounded speed stack. | `relic_01`, `combo_01`, `combo_08` |
| 5 | `cryptid_05` | **The Domovoi** | Literal cottage housekeeping | Find breathing ruined cottage in Gaia Bloom → scoop 10 Guild litter items (hold 🌿 to avoid poison) to compost → leave 5 🪵/🌿 hearth rent → **Solved:** adopts your base (+2 contentment) & −1 noise; **Angered:** misplaces your structures. | `relic_14`, `combo_05`, `fever_01` |
| 6 | `cryptid_06` | **Albino Stag** | Sound-led move/freeze stalking | Touch white hair (minimap dims black) → follow bell-tones, freezing on 3 s / 2 s / 1 s pauses → **do not press E** at end → **Solved:** DeepGrove noise −1 & wild-tree collision waived 60 s if barefoot; **Angered:** vanishes for match. | `combo_10`, `combo_09`, `relic_03` |
| 7 | `cryptid_07` | **Golden Beetle Swarm** | Figure-eight dance choreography | Follow gold bark-dust to 2 oaks → stand at figure-eight focal center 5 s → walk the full 8-circuit without sprinting/chopping → **Solved:** oaks turn gold-leaf & swarm relocates; **Angered:** crit counter resets. | `strain_03`, `fever_01`, `relic_10` |
| 8 | `cryptid_08` | **Meteorite Crater Seed** | Temperature invoice settlement | Read Sky Invoice (e.g. `−2.1°C`) → cool crater rim via Frost-Pine/rain/Bottled Cloud → crater fire dies for safe dig → **Solved:** permanent cool sky-glass pool; **Angered:** Iron Giant Alert biases to crater. | `strain_07`, `relic_07`, `fever_05` |
| 9 | `cryptid_09` | **Ghost Sapling** | Zero-Energy exhaustion procession | At 0 Energy & 0 Combo, see ghost-lights → walk behind them without gaining Energy → plant at the first death-site → **Solved:** grave becomes quiet ground 3 min & spawns bonus Blessed seed; **Angered:** next respawn at half Energy. | `combo_10`, `relic_04`, `fever_06` |
| 10 | `cryptid_10` | **Leshy's Shadow** | Self-confrontation (mistake correction) | Shadow re-enacts 3 of your own past whiffs/wall-dashes → perform the *corrected* input in place → **Solved:** gold footprints & pre-favored Cryptid Traces 90 s; **Angered:** follows & mocks you in kill-feed all match. | `relic_03`, `combo_04`, `combo_05` |
| 11 | `cryptid_11` | **Sirin** | Rhythm antiphony (counter-cadence) | Follow drooping trees in Smog → step/chop on her 4-beat rests (or duet emote with ally) for 8 clean beats → **Solved:** drooping trees bloom Cherry petals & smog thins; **Angered:** Sorrow doubles & she stalks you. | `relic_09`, `strain_02`, `fever_03` |
| 12 | `cryptid_12` | **Vodyanoy's Whirlpool** | Judged flotsam menu sorting | Watch floating carousel → push sludge/deadwood in smallest-to-largest order (never living logs or gold, unless holding `relic_12`) → **Solved:** stills into walkable mirror-bridge 3 min; **Angered:** double marsh-slow all match. | `relic_12`, `combo_06`, `hybrid_01` |

---

## Part VII — The Six Fever World-State Secret Quests (`fever_01`–`fever_06`)

Transforms "witness the weather" into multi-beat town & world secrets (each granting a Q6-legal ≤ +12% gated blessing).

- **`fever_01` Gaia Bloom — *The Cathedral Beneath the Market*:** Where Leshy's shadow crosses *Koren' Root-Market*, a golden seam opens. Stand 2 s, plant a Gaia Cherry (`strain_02`) inside a Chair-Ring, and catch 3 market-bell tolls in the Bloom's final 30 s → **"Cathedral Heart"** (+12% sapling growth in towns). *Links:* `strain_02`, `relic_16`, `relic_04`, `cryptid_10`.
- **`fever_02` Temperate Grove — *The Ledger of the Good Part*:** Stand at the Root-Market's Ledger Stone with zero combat actions for 20 s while Baba Yaga's Hut passes within 8 tiles, then pay 5 🪵 + 5 🌿 → **"Truce-Keeper"** (Guild waves skip you for their first 6 s in towns). *Links:* `cryptid_02`, `relic_14`, `cryptid_11`.
- **`fever_03` Koschei's Smog — *The Smokestack Confession*:** Damage *Rzhavaya Vetka*'s 3 smokestack valves below 50% HP without destroying them; stand where their sideways plumes cross to read Koschei's soot ledger, then chop a Guild banner → −60 Carbon + **"Auditor's Eye"** (reveals true invoice text on props). *Links:* `strain_09`, `relic_07`, `cryptid_11`.
- **`fever_04` Acid Rain — *What the Rust Was Hiding*:** In the *Sunken Salt-Flats*, read 3 iron surveyor plates during their 15 s rust-dissolve windows (`relic_07` pre-dissolves 1), carry the stakes to *Mokraya Zvonnitsa*, and ring the Drowned Bell → **"Salt-Surveyor"** (full biome tint saturation on minimap). *Links:* `relic_12`, `strain_10`, `cryptid_03`, `combo_09`.
- **`fever_05` Iron Giant Alert — *The Evacuated Armory*:** While the Mega-Lumberjack lives, *Rzhavaya Vetka*'s garrison evacuates, leaving the Armory Vault open. Ring the 4 rank-bells lowest-to-highest, management last *and twice* → Epic+ Rootcache + **"Bell-Voice"** (+12% Pied-Piper range in sirens). *Links:* `relic_08`, `hybrid_02`, `shrine StormStone`.
- **`fever_06` World Fever Catastrophe — *Truce or Reckoning*:** During the 30 s klaxon, ring *The Quiet Commons* chapel bell: with **0 cursed relics & heat ≤ 5** (**Truce**, rewarding +50 ⚡ to peaceful players if averted — **"Verdict: Clean"**) or with **cursed relics / heat ≥ 20** (**Reckoning**, doubling Ley-Node caches & 150% PvP bounty — **"Verdict: Debt"**, waiving future tolls). *Links:* `relic_02`, `relic_03`, `hybrid_06`, `hybrid_03`.

---

## Part VIII — The Ten Combo Mastery & Discovery Quests (`combo_01`–`combo_10`)

- **`combo_01` Ley-Line — *Light for the Lantern Cape*:** Wire a Ley-Line grid to *The Lantern Cape* lighthouse (`tx 14..24, ty 14..24`) and land 3 water-forking Overcharges within 8 tiles. Relights the lighthouse beam (60 s sweep revealing secret props) + **"Lamplighter"** (grids appear forest-green to rivals 5 s). *Links:* `strain_05`, `relic_11`, `hybrid_01`.
- **`combo_02` Gaia Surge — *Walk the Blessing Down the Road*:** Walk a local Gaia Bloom east across 3 zones (Root-Market → Foundry Row → Salt-Flats) over 90 continuous seconds, re-sequestering en route → leaves a match-long petal road + **"Bloom-Bearer"** (+50% bloom bonus extends to edge). *Links:* `strain_02`, `relic_02`, `cryptid_06`.
- **`combo_03` Cryo Net — *Set the Table for the Whirlpool*:** Freeze and shatter 3 Guild units *inside* `cryptid_12` Vodyanoy's Whirlpool → calms the vortex 30 s + **"Court Adjourned"** (Cryo Capacitor momentum debt survives death once). *Links:* `relic_12`, `strain_07`, `hybrid_01`.
- **`combo_04` Domino Timber — *Chasm Bridge & Watchtower Gallows*:** Cascade 3 trunks across the Salt-Flats' north chasm to form a 20 s public log-bridge (Ironbark makes it permanent), OR domino-fell Foundry Row's 600 HP watchtower onto Guild banners/Mega → **"Timberwright"** (water-crossing hop 1 decay 0.6 → 0.85). *Links:* `relic_06`, `strain_01`, `cryptid_07`.
- **`combo_05` Pied Piper — *Someone Else's Doorbell*:** Kite a Chainsaw Brute or Mega-Lumberjack continuously into a rival's Golden Eco-Shrine turrets, Vodyanoy's Whirlpool, or a Cryptid lair → **"Bell-Ringer"** (tether fades 60% for rivals for first 4 s). *Links:* `relic_05`, `relic_13`, `hybrid_04`.
- **`combo_06` Wet Primer — *Weather, on Schedule*:** In one Acid Rain, carry decaying 45 s Wet primers from all 4 map quarters to *Koren' Root-Market* to weld a 120 s **Rain-Maker's Sigil** (dry-day conductive ground) + **"Rainmaker"** (+1 tile Wet radius). *Links:* `relic_07`, `relic_12`, `cryptid_12`.
- **`combo_07` Bramble Corridor — *The Forest Grows Toll Booths*:** Grow a continuous 24-tile Bramble-and-Vine road connecting any two towns and hold it intact through 1 full Guild wave → flowers map-wide + **"Toll-Gardener"** (knockback thorn-strikes deposit 1 🌿 to builder). *Links:* `strain_04`, `relic_15`, `hybrid_06`.
- **`combo_08` Golden Goose — *Full Value, Both Ways*:** Steal and deliver 2 separate eggs for full value within a single Temperate Grove window under the Ransom Banner → **"Master Courier"** (permits sprinting on Ley-Line grid tiles while carrying eggs). *Links:* `relic_01`, `relic_05`, `cryptid_04`, `cryptid_01`.
- **`combo_09` Biome Reader — *Carry Spring Across the Whole Forest*:** Pluck an unspoiled Gaia Cherry blossom during Gaia Bloom (wilts on any fire damage) and carry it on foot through all 7 regions, planting it in *Koren' Root-Market* → map-visible bloom + **"Spring-Reader"** (7-leaf rosette + +2% minimap biome tint aura for nearby allies). *Links:* `strain_02`, `relic_02`, `cryptid_01`, `fever_04`.
- **`combo_10` Silent Grove — *Grace, Held Perfectly Still, While the Bell Tolls*:** With Stag's Grace active beside a Ghost Sapling on a *Quiet Commons* Chair-Ring, hold zero input through 1 hourly bell-toll while a Guild wave passes within 12 tiles → **"Bell-Still"** (2 s post-sprint stillness grants instant Stag-tier stillness; doubles Ghost Root drop). *Links:* `cryptid_06`, `relic_03`, `relic_16`, `cryptid_11`.

---

## Part IX — Master 60-Entry Audit & Cross-Link Verification

1. **Completeness:** 16 Relics + 10 Strains + 6 Hybrids + 12 Cryptids + 6 Fevers + 10 Combos = **60 unique entries**, matching `crates/server/migrations/002_almanac.sql` and `client/js/almanac.js` 1:1.
2. **Verb Uniqueness:** Zero repeated primary verbs across all 60 entries (escort-no-sprint, ember-relay, clearcut-replant, death-echo-retrace, rain-toll, reverse-growth-catch, weather-bottling, stealth-defector-trade, 60-tick-rhythm, light-vector-shadows, smog-core-surf, reflection-duel, ascending-alchemy, base-abandonment, total-passivity, 1-tick-transition-bloom, etc.).
3. **Subtle Interlock:** Every entry links to ≥ 2–4 sibling entries across the 6 Thematic Threads (`WorldMemory` + `QuestEcho`), turning the 320×320 Lukomorye world — its 8 towns, 5 landmarks, 7 biomes, and ambient NPCs — into a single self-explored Elden-Ring-style tapestry.
