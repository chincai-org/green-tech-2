# Loop 3 (Seam 3) — The Sixteen Rites: Self-Explored Quest Arcs for All 10 Strains & 6 Hybrids

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Feeds:** `docs/design/03-COLLECTIBLES-AND-ASSETS.md` §5 (Almanac), `docs/design/06-LESHY-QUESTS-AND-EXPANSION.md` (Secret Quests layer), Loop 3 scratch siblings (`loop3_relics_and_strains.md`, `loop3_hybrid_evolutions.md`, `loop3_cryptids_and_almanac.md`).
**Canon IDs:** exact Almanac keys from `client/js/almanac.js` — strains `strain_01`–`strain_10`, hybrids `hybrid_01`–`hybrid_06`, relics `relic_01`–`relic_16`, cryptids `cryptid_01`–`cryptid_12`, fevers `fever_01`–`fever_06`, combos `combo_01`–`combo_10`, shrines `DrownedBell`/`AntlerGate`/`AshKiln`/`StormStone`/`WeepingFont`.

---

## 0. The Rite Frame (shared implementation contract)

The ambient cross-breeding recipes in `loop3_relics_and_strains.md` §2.1 are **luck** — a pair rolls, the climate agrees, a strain happens. Each of the sixteen entries below is the **lawful opposite**: an *authored, deterministic, never-taught* quest arc — a **Rite** — that a self-exploring Sprout performs to *guarantee* (strains) or *stage* (hybrids) the transformation. Every Rite obeys one schema so the Rust worker can implement them from a single state machine:

> **`RiteRecord { rite_id: StrainRite | HybridRite, stage: u8 (0..=4), echo_timer: u16, anchor: Option<TilePos> }`**
> — ≤ 8 bytes per player in the sim, no new entities, all rolls read `self.rng` only when a stage *fails* (progress is deterministic; only penalty re-rolls are random). Progress is private (never broadcast — the Almanac's discovery contract, `03` §5.4: whispers are flavor, stages are silence).

1. **The Whisper (stage 0 → 1).** Each Rite begins as an *environmental clue already shipped*: a strain tease, a cryptid quirk, a shrine riddle's third line. No new UI — the Almanac entry's existing tease *is* the call. Progressing from whisper to deed flips the entry from `Undiscovered` to `Whispered` (a small leaf-bud glyph on the Almanac card — client-side only).
2. **The Deeds (stage 1 → N).** Mechanical steps that **expand old systems** (chop cadence, planting geometry, parry windows, weather states, cryptid proximity, relic carrying). No new input verbs anywhere.
3. **The Climax (stage N).** A short, high-attention window (`echo_timer`, 6–10 s) where the Rite either takes or breaks. Breaking costs the *evidence* (relic consumed / anchor tile scoured), never the character — Elden-Ring-fair: the quest scolds, the game never does.
4. **The Payoff.** Strain Rites produce the strain **guaranteed** at the anchor tile, at full mutation power, plus one **rite-variant flourish** (a small, unique extra — listed per entry). Hybrid Rites culminate in the existing transformation triggers from `loop3_hybrid_evolutions.md` §3 — the quests are the *staged pilgrimage* that makes those one-frame triggers reachable by intent rather than accident.
5. **Cross-links.** Every entry names 2–3 sibling Almanac entries sharing lore, NPCs, or world-state echoes — the connective tissue that makes the 60-entry book feel like *one forest remembering itself*.

**Stage flow events (wire):** `RiteStageAdvanced { rite_id, stage }` (private), `RiteClimaxed { rite_id, pos, kind }` (public, world-visible — the forest announces mysteries even when it hides mechanics). Client renders: soil-burst + per-rite leitmotif patch (`audio.js` synth, zero new assets, C8).

---

## 1. The Ten Strain Rites (`strain_01`–`strain_10`)

### 1.1 `strain_01` — Ironbark Oak — *The Rite of the Tolling Trunk*

*"A tree that learned the Guild's metallurgy. It rings when it rains."*

- **Whisper (stage 0):** During **Acid Rain** (`fever_04`), a **Mature Grove Tree** hit by a melee chop emits a *bell tone* instead of the axe-crack — only on the very first chop tick of the rain, and only if the chopper stands perfectly still (no momentum). One bell per storm per tree. The Almanac tease is the instruction manual, hiding in plain hearing.
- **Deed 1 — The Toll:** Land that first-tick tolling chop on three different Mature oaks in one rain event, each at least 16 tiles from the last (the ring must carry; a cramped chord is discarded).
- **Deed 2 — The Iron Witness:** While the third toll's echo persists (8 s), **drop the `relic_08` Overclocked Chainsaw Tooth** at the roots of the third oak — the Guild's own work-song answering the grove's bell. Then **plant a sapling directly on the dropped relic** (the game already supports planting on relic ground-tiles: the seed *buries* the tooth).
- **Climax (8 s):** The sapling must **survive one full Scorch Bolt** from any **Pyro-Sawyer** without healing — if it dies, the tooth is consumed and the Rite resets. Quenching metal in fire: the oldest smithing joke in Lukomorye.
- **Payoff:** Guaranteed **Ironbark Oak** at full mutation power, **rite-variant "Bell-Heart":** the +40% HP bark-aura also emits a one-tick *alarm toll* (audible 20 tiles, minimap ping for the owner only) whenever a Guild fire-carrier enters its 4-tile aura — a Guild early-warning system grown from Guild iron.
- **Cross-links:** `relic_08` (the buried tooth *is* the parent metal — a Cryptid/Relic entry that literally becomes a tree); `fever_04` (the rain is the quench); `hybrid_02` Koschei's Turncoat (the same iron-tooth lineage: a player who later performs the Turncoat Rite near a Bell-Heart oak hears it toll *for him* — flavor echo, no mechanic).

### 1.2 `strain_02` — Gaia Blossom Cherry — *The Rite of the Still Heart*

*"The petals fall upward when the grove is happy. Watch which way they go."*

- **Whisper:** Petal-motes near any Gaia Bloom event center drift *upward* only within an exact 6-tile radius ring — walk the ring and the boundary is findable by eye. The happy place has a shape.
- **Deed 1 — The Wreath:** Plant **six saplings** on that 6-tile ring around a **Gaia Bloom** (`fever_01`) center, all six alive at once. (Fusion math: 6 saplings = 12 🪵 — deliberately cheap, the trial is not the price.)
- **Deed 2 — The Vigil:** Keep all six alive for the *entire remaining duration* of the Bloom event, without chopping anything within the ring (Leshy watches hands, not hearts). Each felled tree inside the ring scours one sapling's blessing — six fells, wreath dead, start over.
- **Climax (final 10 s of the event):** Stand at the ring's **exact center** and input **nothing** — no move, no attack, no plant — through the event's last 10 s (the `combo_10` Silent Grove grace-window, reused verbatim; the Ghost Sapling's discipline, borrowed with credit). The petals above you stop falling *and stop rising* — they hang.
- **Payoff:** On the event's end-tick, the six wreath saplings are consumed and a **Gaia Blossom Cherry** sprouts at the center, full power, **rite-variant "Hanging Petals":** its heal-aura (1 HP/s) extends 8 s past the tree's death as a ghost-bloom — the happiness lingers where it was earned.
- **Cross-links:** `cryptid_09` Ghost Sapling (same stillness contract — performing one Rite whispers the other: stillness near a ghost teaches stillness at the ring); `combo_10` Silent Grove (identical input discipline, so mastery transfers); `relic_16` Kupala's Midnight Fern (the "hour nobody names" — a Fern carrier who completes the Vigil hears a second, purple petal-fall, pure Almanac flavor text unlock).

### 1.3 `strain_03` — Golden Ginkgo — *The Rite of the Open Hands*

*"Its leaves remember being coins. So does everyone who sees them."*

- **Whisper:** A Golden Eco-Shrine's sparkle-motes double in density over any tile where **no wood has ever been harvested this match** — unspoiled ground literally glitters more. Greed casts a permanent dull shadow on the map.
- **Deed 1 — The Vow:** Inside a Golden Eco-Shrine's 8-tile aura, plant a single sapling and **vow open hands**: from planting to maturity, harvest *nothing* — no trees, no overgrowth, no stumps — within the sapling's own 8-tile aura. (Turrets and walls are permitted; only the taking hand is banned.)
- **Deed 2 — The Tithe:** When it reaches **Mature**, spend **100 ⚡ Golden Acorns** on nothing: stand beside it and *burn the tithe* — a single `Space`-held channel (4 s) that deletes the credits in a shimmer with zero return (the one deliberate "waste" verb in the game; Koschei cannot comprehend it, which is the point).
- **Climax (6 s):** The Mature tree *gilds in place* — if any player (including you) chops **any** tree within the 8-tile aura during the shimmer, the gilding tarnishes back to plain Mature and the 100 ⚡ are gone. The world's most expensive moment of restraint.
- **Payoff:** Guaranteed **Golden Ginkgo**, **rite-variant "Tithed Bark":** its +2 ⚡ per harvest becomes **+2 ⚡ for any ally who harvests it** (not just the owner) — a public money tree, matching the vow that grew it.
- **Cross-links:** `cryptid_04` Koschei's Duck (cannot resist golden bait — the Duck will *path to a Tithed Ginkgo and sit under it*, a pure spectacle behavior that advertises the tree map-wide, feeding the Duck's own trophy chain); `combo_08` Goose Run (calm-weather full value — the same "don't touch it and it pays" philosophy, mastery transfers); `shrine AntlerGate` blessing *Leshy's Patience* (sapling haste) is the known speed-run for this Rite — an explicit quest-shrine synergy.

### 1.4 `strain_04` — Bramble-Thorn Sapling — *The Rite of the Held Gardener*

*"It grips what stands too near. Some gardeners never sit down again."*

- **Whisper:** A **Poison Thorn Wall's** root-snare (0.8 s, Chain 3) lasts **0.2 s longer** on a target who isn't inputting movement — the bramble holds *willing* flesh gently. Struggle, and it grips.
- **Deed — The Five Holds:** Let **your own** (or any friendly, per aura symmetry) Poison Thorn Wall root you **five separate times**, and during each root hold **zero movement input** for the full extended 1.0 s (releasing the keys is the ritual; twitching resets the count). The wall's hiss drops half an octave each successful hold — an audible progress bar.
- **Climax (immediate, 4 s):** Still snared by the *fifth* root — before it expires — **plant a sapling while held** (Slot 1 works under root by design: roots lock feet, not hands). The wall's thorn visibly *grafts* into the seed as it leaves your hand.
- **Payoff:** Guaranteed **Bramble-Thorn Sapling** where planted, **rite-variant "Grafted Kin":** this specific Bramble and its parent wall **share HP** (damage to one heals-through to the other's pool at 0.5× — the gardener and the grip became one organism; capped so total pool = wall HP + 120).
- **Cross-links:** `combo_07` Bramble Corridor (the Corridor is where this Rite is *easiest* to stage — toll-booth corridors double as ritual chambers); `hybrid_04` Baba Yaga's Apprentice (her Hedge-Witch aura *flips ownership* of enemy brambles — an Apprentice can perform the Held Gardener on an *enemy's* wall and steal the graft; the two entries cite each other as counter and teacher); `relic_05` Witch's Toll (hexed trees' volatile droppings mark walls "fed" — a Toll carrier's walls root 0.1 s longer, easing the five holds).

### 1.5 `strain_05` — Volt-Birch — *The Rite of the Birch Choir*

*"White bark, veins of storm. Do not shelter beneath it in temperate weather."*

- **Whisper:** `relic_09` Singing Birch Bark hums a **third note** when carried near two other singing things (Sirin's song, a tolling Ironbark, another Birch Bark). Choirs want to be triangular. The Almanac quip — "rehearsals are endless" — is the schedule.
- **Deed 1 — The Triangle:** Carry `relic_09` and plant **three saplings** in an **exact equilateral triangle, 3.0 tiles per side** (planting grid tolerance ±0.25 tiles; the soil glows faintly at valid third vertices while the first two live, a discoverable placement aid), centered on a **Police Station** — the "town square" of Leshy's Watch.
- **Deed 2 — The Rehearsal:** All three must reach **Young stage within the same 2 s window** (plant them within one bloom cadence and let Gaia Surge `combo_02` or AntlerGate haste synchronize them). Off-tempo triangles *hiss flat* and reset to saplings.
- **Climax (next rain, 5 s):** When **Acid Rain** (`fever_04`) breaks over the synchronized triangle, the three Young trees sing a **chord** — and if any live **Ley-Line arc** (`combo_01`) passes within 2 tiles of the centroid, the arc *forks into the triangle's center* on its next pulse. Stand at the centroid when the fork lands (this is the "do not shelter beneath it" — the lightning you must stand in).
- **Payoff:** The struck centroid sprouts a **Volt-Birch** (the three choir saplings survive, unharmed — the birch *is* the chord), **rite-variant "Choir-Node":** this Volt-Birch counts as *all three* relay nodes for Ley-Line routing (arcs may enter and exit it on any of three facings — the redundancy of three trees in one trunk).
- **Cross-links:** `relic_09` (the sheet music) and `relic_11` Perun's Lightning Jar (a Jar carrier standing at the centroid during the fork **fills the jar instantly** — one Rite feeding another's economy); `cryptid_11` Sirin ("two voices break her song" — a completed Birch Choir within 8 tiles of Sirin *breaks her pull-song for 6 s*, an explicit anti-cryptid application the Sirin card can now tease back); `shrine StormStone` (its blessing widens the fork window by 1 s — attunement helps the choir).

### 1.6 `strain_06` — Spore-Cap Ash — *The Rite of the Counting Dark*

*"Its dots count themselves in the dark. Nobody has heard it finish."*

- **Whisper:** During **Smog Haze** (`fever_03`), spore-pod clouds (Chain 2 hop 1) emit a faint *clicking*, one click per 10 ticks, only while no enemy is damaged anywhere within 8 tiles. Something in the cloud is counting, and violence interrupts it.
- **Deed — The Listening:** Stand *inside* a spore-pod cloud while Smog is active and **deal no damage to anything for 100 ticks (~3.3 s)** — six clicks will sound, one per dot on a maturing cap (audible only to the listener: a private metronome). Leaving the cloud, attacking, or having your turrets kill nearby resets the count. Nobody has heard it finish *because nobody can keep their hands still.*
- **Climax (6 s after the sixth click):** On the sixth click a **seventh sounds, lower** — the cloud exhales and goes still. In that stillness, plant a sapling **inside the cloud** before it disperses.
- **Payoff:** Guaranteed **Spore-Cap Ash**, **rite-variant "Counted Spores":** its wall-grown spore-pods burst with **3 stacks but zero spread to allies** — the Rite taught the fungus *whose garden it's in* (friendly-fire immunity on its own pods, the single quality-of-life mutation in the strain set, bought with 3.3 s of perfect pacifism).
- **Cross-links:** `fever_03` (Smog is the dark it counts in); `relic_06` Hourglass Bark ("the sand rises" — a Bark carrier hears the clicks *slower and clearer*, effectively +2 effective ticks of tolerance: a waiting-relic that helps a waiting-rite); `hybrid_06` Chernobog's Blight-Root (the Blight Ledger's no-decay poison stacks *preserve* Counted Spores' 3-stack bursts — the two poison economies explicitly stack once, GDL worst-δ rule guards the rest).

### 1.7 `strain_07` — Frost-Pine — *The Rite of the Courteous Winter*

*"Winter, grown on purpose, in a tree. The cold is polite about it."*

- **Whisper:** Enemies frozen by a **Cryo Net** (`combo_03`) and then *left unharvested* thaw with a **grateful shimmer** — a frost-mote burst that briefly tints the ground pale blue where they stood. Kill a frozen thing and the shimmer never comes. The cold keeps manners; it notices who else does.
- **Deed 1 — The Invitation:** Freeze **three enemies simultaneously** in one Cryo Net drop (the combo's own 3-target geometry), with local Fever ≤ 15.0°C — you must be standing in the cold you intend to breed.
- **Deed 2 — The Courtesy:** Let all three thaw *naturally* (net expires, 1.5 s) and **deal no damage to any of them while frozen or for 2 s after** thaw. They walk away confused; the ground where the net centered stays shimmer-tinted for 30 s.
- **Climax (30 s window):** Plant a sapling **on the exact net centroid** (the shimmer marks it; ±0.5 tiles tolerance) before the tint fades.
- **Payoff:** Guaranteed **Frost-Pine**, **rite-variant "Thaw-Grace":** its Cryo-turret shots slow **0.5× instead of 0.4× against targets that have damaged you in the last 5 s** — the tree returns politeness for politeness, and impoliteness for impoliteness.
- **Cross-links:** `combo_03` Cryo Net (the rite *is* the combo performed backwards — using the control tool as a courtesy, which is what the "table is set" tease meant); `cryptid_06` Albino Stag ("she hears everything but the patient" — a Stag sighting within 8 tiles during the Courtesy step grants +1 s on the shimmer window, the stag vouching for your patience); `fever_02` Temperate Grove (its stillness makes the ≤15°C requirement trivial to hold — the event card and the Rite card reference each other's "held breath").

### 1.8 `strain_08` — Blood-Alder — *The Rite of the Ledger's Closure*

*"The forest keeps a ledger too. This is one of its entries."*

- **Whisper:** Where a Sprout **dies**, a **red sap-drip decal** persists on that tile for 60 s (client render of existing death-position data — zero new sim state; the server already knows). The forest underlines every death in red ink.
- **Deed 1 — The Domino Wake:** Fell **three Mature oaks with one Domino Timber chain** (`combo_04`, the 3-hop minimum), letting all three fall. Their three stumps form a **graveyard of felled oaks** — the cheapest deliberate cemetery in the game.
- **Deed 2 — The Return:** While the domino echo persists (6 s), run to the tile where **you yourself died earlier this match** (any death; the drip decal's 60 s window means you must die *recently and deliberately* — this is the only Rite whose whisper includes your own funeral).
- **Climax (at the drip, 4 s):** Carry red remembrance to the graveyard: **plant a sapling on your own death-site**, and the sapling's first root drinks the drip dry.
- **Payoff:** Guaranteed **Blood-Alder**, **rite-variant "Closed Entry":** its +10 XP harvest bonus also applies to **allies'** harvests within its 4-tile aura (the ledger entry paid out to the whole page, not the debtor). *Yes, you may walk from death-site to graveyard after planting — the sapling must merely be planted at the drip; the graveyard is the stage-1 key, not the anchor. Read twice: the tree grows where you fell; the dominoes are the signature.*
- **Cross-links:** `relic_14` Domovoi's Hearth-Debt ("the little housekeeper keeps accounts" — carrying an unpaid Hearth-Debt while planting at your own death-site pays the debt *into* the Alder: it drops the coin-counter entirely, one documented debt-closure route); `cryptid_09` Ghost Sapling (it shows itself to the still — a Ghost Sapling standing at a blood-drip is the strongest known omen that the Rite is live there, ambient only); `fever_05` Iron Giant Alert (the Alert's casualty-rich minutes are when death-sites are abundant — the event card is the Rite's harvest calendar, grimly).

### 1.9 `strain_09` — Koschei's Charcoal Bonsai — *The Rite of the Almost*

*"A little tree of soot and patience. The smoke never quite lands."*

- **Whisper:** A sapling reduced to **exactly 1 HP by a Pyro-Sawyer's Scorch Bolt** does not char like fire-charred wood — it *hovers*, ember-limbed, neither burning nor dying, for as long as its HP stays at 1. The smoke never quite lands. (The sim already holds sub-2 HP states stably; the Rite only *observes* a state the engine already produces.)
- **Deed — The One-HP Vigil:** Aggro a **Pyro-Sawyer** onto your own sapling (Guild targeting already prefers clusters — stand behind the seed) and keep the sapling at **exactly 1 HP for 100 ticks (≈3.3 s)**: every tick above 1 (healed) or at 0 (dead) breaks the Rite. The toolkit: one Eco-Turret's pollen-heal tick from a **Cherry aura** (1 HP/s, strain_02's mutation) is the *known surgical instrument* — heal 1, take 1, hold the line. This is the hardest sustained micro-check in the strain set and it is meant to be.
- **Climax (immediate):** At tick 100 the hovering sapling **folds inward** — bark to soot, canopy to a bonsai silhouette — with a sound like a held breath released.
- **Payoff:** Guaranteed **Charcoal Bonsai**, **rite-variant "Patient Smoke":** its smoke column bends to miss **the planter's own structures** (the −5% max-HP char-rot applies to enemies and neutrals only) — the tree remembers who held it at the edge.
- **Cross-links:** `cryptid_01` Zhar-Ptitsa ("rests where things burned" — a Firebird perch is the ideal place to *find* an already-scorched sapling at 1 HP; the cryptid card literally scouts for this Rite); `strain_02` Gaia Cherry (the 1 HP/s pollen is the surgical tool — the two cards teach each other, and the Cherry's own Rite's stillness discipline is the prerequisite skill); `hybrid_03` Zhar-Ptitsa Herald (an Emberblood trail crossing a *live* One-HP Vigil instantly fails it — fire's messenger cannot attend fire's patient; a deliberate conflict the two entries cross-tease).

### 1.10 `strain_10` — Weeping Willow of Rusalka — *The Rite of the Two Waters*

*"It grieves in green and reaches for water. Give it something worth mourning."*

- **Whisper:** Saplings rained on by **Acid Rain** (`fever_04`) for a full event without dying keep a faint **grief-green tint** on their canopy for 60 s after — rain-mourned seeds are marked. The Willow only roots in a seed that has *already* grieved.
- **Deed 1 — The Grief:** Raise any sapling through one complete Acid Rain shower (it must be a Young-stage survivor — planted before the rain, alive after; the tint is your proof-of-mourning token).
- **Deed 2 — The Grace:** Carry **`relic_07` Bottled Acid Cloud** to the **Weeping Font shrine** and offer it (the Font's own third riddle — "the font only takes what was freely found, not one that holds you" — is satisfied *exactly* by the Bottled Cloud: found, not holding). The Font returns a **Font-Water vial**: a 60 s self-status "Font-Wet" that persists through everything except **sprinting** (running spills the vial — walk, always walk, from the marsh).
- **Climax (60 s, no sprint):** Water the grief-tinted Young tree with the Font-Wet: stand adjacent and **right-click/`R`-channel 2 s** (any lineage verb works; the pour is the intent, not the verb). Grace must be *carried gently to grief* — one sprint anywhere en route and the vial empties into the dirt, Rite reset, relic consumed.
- **Payoff:** Guaranteed **Weeping Willow of Rusalka**, **rite-variant "Mourning Wet":** its 8-tile water-film now also grants allies **20% Acid-Rain damage reduction** while the rain lasts (the tree that learned grief shelters others from the same sky).
- **Cross-links:** `shrine WeepingFont` (Q-3 is this Rite's hinge — the shrine card and strain card are a matched pair by design); `cryptid_03` The Rusalka ("her song drags, cover breaks the pull" — a Rusalka passing within 8 tiles of the climax *chimes along*, halving the pour-channel to 1 s: her cameo on her own tree); `relic_15` Rusalka's Silk Ribbon (a Ribbon carrier's vial never spills — the cursed gift and the graceful burden know each other; also the Ribbon's own entry gains a "returned to the water" flavor line); `fever_04` vs `shrine WeepingFont` as the two waters themselves.

---

## 2. The Six Hybrid Pilgrimages (`hybrid_01`–`hybrid_06`)

Each pilgrimage **stages** the existing transformation trigger from `loop3_hybrid_evolutions.md` §3 as a 3–4 act questline: the trigger conditions are unchanged (canon), but each is now reachable *by intent* through a whispered arc, and each pilgrimage awards a **Pilgrim's Mark** — a persistent private flag (per-account, `profiles` table) that survives death and, at 6/6 Marks, unlocks the Almanac's secret closing page (Loop 3 synthesis note).

### 2.1 `hybrid_01` — Vodyanoy Conductor — *The Pilgrimage of the Wet Relay*

*"When water and storm agree on a courier, they do not ask the courier."*

- **Whisper:** The **Drowned Bell's** first riddle — "the sea keeps every bell it swallows; salt remembers the shape of thunder" — is a job posting. The sea and the storm have arranged a courier between them; the route is the map's diagonal.
- **Act I — The Salt Tithe:** Complete the **DrownedBell shrine quest** (Q-1..Q-3) and, on the final toll, receive **Salt-Wet**: a persistent Wet status that *never dries* — through fire, sun, and Catastrophe — until delivered or the match ends. The sea has stamped your manifest.
- **Act II — The Uphill Carry:** Walk (sprint is permitted but reckless — see below) from the coastal Drowned Bell to the **StormStone shrine** on the far ridge: a ≥ 120-tile overland route. Salt-Wet makes you **visible to Vodyanoy's Whirlpool pull at double radius** (`cryptid_12` — the river wants its property back) and **2× Cryo duration** (freeze the river and the tithe shatters — Act I resets, a new bell, a new toll). The Whirlpool is the road's tollbooth; skirt it, pay it (feed it biomass, its documented feeding rule), or freeze and lose.
- **Act III — The Ridge Communion:** At the StormStone, stand inside a live **Ley-Line Overcharge** (`combo_01`) while Salt-Wet: the arcs *taste the salt*, and for 3 s you are a walking node in fact if not in form (arcs visibly route through your body — the client's existing relay rendering, aimed at a player).
- **Climax:** Fire the **3-fork Chain Lightning cascade** while holding the stored arc charge (the canon trigger, `loop3_hybrid_evolutions.md` §3.1, unchanged). The moment the third fork lands, the Salt-Wet pours *out* of the new Conductor and pools into her ripple-decal — the tithe was the transformation, delivered to the storm.
- **Cross-links:** `shrine DrownedBell` + `shrine StormStone` (the pilgrimage's two terminals — both shrine cards gain a "courier's route" closing line); `cryptid_12` Vodyanoy's Whirlpool (the enforcer of the carry — its trophy "The Drowned Ledger" is the receipt); `combo_06` Wet Primer (Rain-is-a-weapon becomes Rain-is-a-religion; a Wet Primer master finds Act II's hazards familiar).

### 2.2 `hybrid_02` — Koschei's Turncoat (Iron-Sapling) — *The Pilgrimage of the Spare Hand*

*"Some seeds sprout in armor. Ask them nothing about loyalty."*

- **Whisper:** A **Shield-Harvester** at ≤ 10% HP does something no other Guild unit does: it **stops swinging, turns, and trudges away** (a 5-tile retreat walk, existing movement code, new low-HP branch). Koschei's repo-men are the only Guild unit permitted to quit. Watching one limp home is the whisper.
- **Act I — The Spare:** Reduce a Shield-Harvester to ≤ 10% HP and **spare it** — no damage of any kind from you for 10 s while it retreats (turret fire counts; disarm your own grid or bait it away first). It drops one **Power Core on the ground as it turns** — not the death-spill, a *payment*. Koschei noticed mercy toward his payroll; he files everything.
- **Act II — The Depot Shift:** For the next 60 s the Guild "hires" you: all Lumberjack pathing ignores you (the `combo_05` Pied-Piper faction flip, granted rather than played). Spend those 60 s **inside Guild ground** — within 8 tiles of a Bulldozer Mech or the CEO Polluter's aura — **chopping nothing and planting nothing** (either act breaks the truce instantly and flags you back to hostile at 2× aggro). Walk among them. Listen to the work-song. This is the disguise: there is no disguise.
- **Act III — The Contract:** Take up **`relic_01` Koschei's Hollow Needle** (now or already carried — the needle must be in hand for Act III) and land the **killing blow on 3 boss-faction entities** (Bulldozer, CEO, or Mega-Lumberjack — the canon trigger, unchanged). You may spend Act II *choosing* your third boss from inside its own escort. That is what the truce was for.
- **Climax:** On the third boss's death-rattle the needle sinks home and the bark turns to riveted iron — the Deathless has counter-hired his own mercy. The egg, the toll, the iron: all canon from §3.2.
- **Cross-links:** `relic_01` Hollow Needle (death hidden in the needle — now hiding in *you*); `cryptid_04` Koschei's Duck (during Act II, the Duck will waddle alongside you inside Guild ground — the only other creature with a truce; its presence is pure sign, and its trophy "Deathless Debtor" shares the debt-chain theming); `combo_05` Pied Piper (the faction-flip verb, granted as a stage — the combo card and the pilgrimage are the same technology, one wielded, one endured).

### 2.3 `hybrid_03` — Zhar-Ptitsa Herald — *The Pilgrimage of the Patient Ember*

*"The firebird chooses a messenger the way fire chooses a dry summer."*

- **Whisper:** The Firebird (`cryptid_01`) flees the swift — but its **perch-scars** (the burn decals it leaves, existing cryptid data) linger 90 s, warm to the touch for anyone who *walks* to them. Speed chases; patience is invited.
- **Act I — The Three Catches:** Catch the Firebird **three times in one match, never sprinting at it** (any sprint while within 16 tiles of the bird voids the current catch — the cryptid's own rule, weaponized as discipline). Three perches remembered.
- **Act II — The Rain Perch:** Return to the firebird's **latest perch-scar** and remain standing on it through **10 s of Acid Rain** (`fever_04`) without leaving the tile: water falling on the fire's seat while you refuse to flinch. (Cryo hits during the vigil are permitted — but see the canon vulnerability: you are training for a body that hates exactly this weather. The game does warn you, in bird.)
- **Act III — The Rhythm:** Hold **`relic_02` Firebird Feather** (kept, not consumed — canon) and reach **SSS** (`6` distinct style verbs, live chain — canon trigger, unchanged). The feather ignites on the SSS broadcast: `⚡ {Player} caught the Firebird` — the one public transformation, because SSS already was.
- **Climax:** Transformation per §3.3: ember crest, wing-streaks, Emberblood. The pilgrimage's Acts I–II explain *why* the Herald is rain-locked — she spent her apprenticeship standing in the one weather that kills her, and it marked her.
- **Cross-links:** `cryptid_01` Zhar-Ptitsa (master-and-messenger — the cryptid card's "rests where things burned" doubles as the Act II directions); `combo_08` Goose Run (full value only in calm weather — the calm-weather mastery is literally prerequisite rhythm training for Act III's SSS); `strain_09` Charcoal Bonsai Rite (the One-HP Vigil and the Rain Perch are the two fire-patience trials; performing both in one match earns the Almanac's "Twice-Burned" closing line, flavor only).

### 2.4 `hybrid_04` — Baba Yaga's Apprentice — *The Pilgrimage of the Three Chores*

*"Her house has an heir. The interview is survival."*

- **Whisper:** The walking-hut stumps (LORE §1 cameo nodes) **creak on a 30 s cadence** audible at 24 tiles — and when world Fever crosses an integer threshold (up or down), the *nearest* hut stump to the threshold-trigger "walks": it uproots, crawls 24 tiles, and re-roots. Follow the creak and the hut has an itinerary. It is visiting.
- **Act I — The Sweeping (chore one):** Find a hut stump and clear **five overgrowth nodes within 6 tiles of it** without harvesting the stump itself. The hut's door-frame (decorative) creaks open one notch. Five, no more, no less — Yaga counts.
- **Act II — The Grinding (chore two):** Carry **`relic_13` Yaga's Stupa** to the hut and feed it **three distinct materials** — one Wood, one Biomass, one Golden Acorn — ground in sequence (the Stupa's existing consume-verb, three times). The door opens a second notch.
- **Act III — The Lighting (chore three):** Pay **`relic_14` Domovoi's Hearth-Debt** *in full* while standing within 4 tiles of a hut stump (the debt's own payment rule — warmth, billed by the hour — settled at the hearth it was always owed to). The door opens. What is inside is not rendered. What comes *out* is a chicken-feather and a shopping list.
- **Act IV — The Ratification:** Hold **`relic_05` Witch's Toll** with **3 distinct live strains you caused** (canon trigger, unchanged). The hut's door-frame, wherever the hut has walked to now, is *visibly ajar* for the rest of the match — and the third strain's first breath ratifies the apprenticeship (canon climax).
- **Climax:** Transformation per §3.4: hut-roof hat, chicken-claw stilts, floating mortar. The three chores were the interview; the debt was never about biomass.
- **Cross-links:** `cryptid_02` Baba Yaga's Hut ("the door opens once per wanderer, and only for the lightly cursed" — the hut card is the pilgrimage's rules card; curse-level = relics carried, enforced: two or more *cursed* relics in hand and the door will not open at all); `relic_05` / `relic_13` / `relic_14` (the chore tools — three relic cards that each gain an "heir's errand" closing line); `strain_04` Bramble Rite (the Apprentice's Hedge-Witch ownership-flip can steal an enemy's *Grafted Kin* wall whole — the two entries cross-cite as the grove's only theft economy).

### 2.5 `hybrid_05` — Perun's Storm-Warden — *The Pilgrimage of the Held Ground*

*"Seven perfect parries, and the storm signs the paperwork."*

- **Whisper:** The **StormStone's** third riddle — "stand your ground through the sky's complaint; do not leave, do not run" — is a job application. Perun is not testing strength. He is testing *whether you leave.*
- **Act I — The Attunement:** Complete the **StormStone shrine quest** (all three riddles, including the parry-and-return riddle) — the blessing *Storm-Touched* ("the storm steadies your hands and your breath") is the union card.
- **Act II — The Held Ground:** During the next **Iron Giant Alert** (`fever_05`), stand within 4 tiles of the StormStone from the siren's first wail to the boss wave's arrival — through the entire approach, **no leaving, no running** (the riddle, repeated under load; a Mega-Lumberjack inbound is the sky's loudest complaint). The stone hums louder each 10 s you hold; leaving resets the hum to silence.
- **Act III — The Seven:** During a single **Acid Rain** event (`fever_04`), parry **7 projectiles** with ≤ 2 consecutive whiffs (the canon trigger, unchanged — Act I's widened parry window applies, which is why attunement is Act I and not a footnote).
- **Climax:** The eighth bolt stops mid-air and becomes the axe (canon). Transformation per §3.5: storm-slate bark, the lightning axe, *The Sky Answers*.
- **Cross-links:** `shrine StormStone` (the employer — its card gains "the paperwork is an axe" as the closing line once earned); `relic_11` Perun's Lightning Jar ("the thunder god has not noticed the missing tithe" — carrying an *unreturned* Jar during Act III adds a mandatory 8th parry: the god bills you mid-interview; returning the Jar first is the known exploit... which the Jar card itself half-teases); `strain_07` Frost-Pine (a Courteous Winter Rite completed this match widens the parry window 1 further tick — the polite cold vouches for you, cross-teaching patience twice).

### 2.6 `hybrid_06` — Chernobog's Blight-Root — *The Pilgrimage of the Fed Shadow*

*"A root that ate a shadow. It is still hungry."*

- **Whisper:** Where **Leshy's Shadow** (`cryptid_10`) has walked (its two-beats-behind trail), the ground keeps a **grey footprint decal** 30 s. Plant nothing there — everyone knows that. Or: plant something there, and see what the forest's copy does with a seed that trusted it.
- **Act I — The Shadow-Seed:** Let Leshy's Shadow trail you, then plant a sapling **directly on a live Shadow footprint**. The Shadow stops, "considers" the seed (a 2 s freeze of its follow-behavior — existing cryptid AI, one new branch), and *roots itself into it*: the sapling's canopy dims to a grey-black bud. You now own a **shadow-root**: a private, unlisted entity (renders as a dim sapling; HP = 100; sim-side: one tile-anchored entity, ≤ 1 per player).
- **Act II — The Feeding:** During **World Fever Catastrophe** (`fever_06`) — darkness only — kill **poisoned enemies within 3 tiles of the shadow-root** (any poison source: thorn walls, spore-pods, Domino shrapnel — Chain 3/4/7 outputs): each poisoned death feeds it **+20 HP past its cap** (max 200). The root grows visibly blacker and *wider* per feeding. A fed root hums at 16 tiles — the loudest secret in the quietest hour.
- **Act III — The Chain:** While Catastrophe is live and the root is fed to ≥ 160, complete the canon trigger — the **5-hop Poison Thorn Chain** in one 6 s window (5 distinct poisoned victims, your sources, canon from `loop3_hybrid_evolutions.md` §3.6, unchanged). The black-bud progress icons (existing design) count the window; the root counts the meal.
- **Climax:** The fifth victim's exhale is the invocation: the shadow-root **empties into you** (consumed) and the Blight-Root sprouts where *you stand*, not where it fed — the shadow followed its gardener to the end. Transformation per §3.6: void-umber bark, the dimming vignette, The Blight Ledger.
- **Cross-links:** `cryptid_10` Leshy's Shadow (the parent — its card's "your own shape, worn by the forest" gains a darker closing line: sometimes the forest keeps what it wears); `fever_06` World Fever Catastrophe (the only hour the root will eat — the event card is the dining schedule); `relic_16` Kupala's Midnight Fern (a Fern carrier plants shadow-seeds that feed at **+30 HP** instead — "the hour nobody names" is apparently dinnertime; also note the Fern is *cursed*, and the hut door in `hybrid_04`'s pilgrimage will not open to double-curse — the two pilgrimages quietly forbid each other's tools, one deliberate cross-rite tension); `fever_01` Gaia Bloom (the canonical kryptonite — every Gaia Bloom now reads, to a pilgrim mid-Act II, as a countdown).

---

## 3. Quick-Reference Table (for the Loop 5 implementation critic)

| ID | Entry | Rite / Pilgrimage | Core old-system reuse | Key tether | Rite-variant / Mark |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `strain_01` | Ironbark Oak | Tolling Trunk | first-tick chop + rain state | `relic_08`, `fever_04` | Bell-Heart alarm toll |
| `strain_02` | Gaia Cherry | Still Heart | Silent-Grove stillness window | `fever_01`, `cryptid_09` | Hanging Petals (8 s ghost heal) |
| `strain_03` | Golden Ginkgo | Open Hands | harvest-vow zone + credit burn | `cryptid_04`, `combo_08` | Tithed Bark (ally ⚡) |
| `strain_04` | Bramble-Thorn | Held Gardener | thorn-wall root input discipline | `combo_07`, `hybrid_04` | Grafted Kin (shared HP) |
| `strain_05` | Volt-Birch | Birch Choir | exact-triangle planting + ley fork | `relic_09`, `combo_01` | Choir-Node (3-facing relay) |
| `strain_06` | Spore-Cap Ash | Counting Dark | spore-cloud pacifism timer | `fever_03`, `relic_06` | Counted Spores (no ally spread) |
| `strain_07` | Frost-Pine | Courteous Winter | Cryo Net thaw-mercy | `combo_03`, `cryptid_06` | Thaw-Grace (reciprocal slow) |
| `strain_08` | Blood-Alder | Ledger's Closure | Domino 3-chain + own death-site | `combo_04`, `relic_14` | Closed Entry (aura XP share) |
| `strain_09` | Charcoal Bonsai | The Almost | Pyro scorch @ exactly 1 HP × 100 ticks | `cryptid_01`, `strain_02` | Patient Smoke (own-structure safe) |
| `strain_10` | Weeping Willow | Two Waters | Acid-Rain survivor + Font pour channel | `shrine WeepingFont`, `fever_04` | Mourning Wet (rain shelter) |
| `hybrid_01` | Vodyanoy Conductor | Wet Relay | DrownedBell→StormStone carry, Salt-Wet | 2 shrines, `cryptid_12` | Pilgrim's Mark I |
| `hybrid_02` | Turncoat | Spare Hand | low-HP mercy + Guild truce + canon 3-boss | `relic_01`, `combo_05` | Pilgrim's Mark II |
| `hybrid_03` | Zhar-Ptitsa Herald | Patient Ember | no-sprint catches + rain perch + SSS | `cryptid_01`, `combo_08` | Pilgrim's Mark III |
| `hybrid_04` | Yaga's Apprentice | Three Chores | hut-following + 3 relic verbs + canon 3-strains | `relic_05/13/14`, `cryptid_02` | Pilgrim's Mark IV |
| `hybrid_05` | Storm-Warden | Held Ground | StormStone quest + boss-wave vigil + canon 7 parries | shrine, `fever_05` | Pilgrim's Mark V |
| `hybrid_06` | Blight-Root | Fed Shadow | shadow-footprint seed + Catastrophe feeding | `cryptid_10`, `fever_06` | Pilgrim's Mark VI |

**Determinism contract:** all sixteen arcs advance on deterministic predicates (tile geometry, event liveness, HP thresholds, input discipline); `self.rng` is consulted only on *failure* penalties (scoured anchors, consumed evidence) so replayed seeds reproduce identical Rite progressions — `rite_determinism_test` in `crates/sim/src/tests.rs` mirrors `strain_crossbreed_determinism_test`.

**Almanac contract:** stage progress never broadcasts mechanics; `RiteStageAdvanced` is private, `RiteClimaxed` is public-and-wordless (a bloom and a note). The 60-entry book remembers; it never explains (03 §5.4).

---

## 4. Acceptance Criteria for this scratch

1. All 16 IDs present, exact, matching `client/js/almanac.js` keys and `crates/protocol` variant names.
2. Every strain arc is *radically distinct* (no two share a primary verb: toll / stillness / restraint-vow / willing-root / choir-geometry / pacifism-timer / mercy-thaw / death-site-return / 1-HP-hold / two-water-carriage).
3. Every hybrid arc is a 3–4 act pilgrimage whose final act *is* the existing canon trigger from `loop3_hybrid_evolutions.md` §3 (no silent retcon).
4. Every entry names 2–3 cross-links by exact Almanac ID or shrine key.
5. No new input verbs, no new binary assets, all new sim state ≤ 8 bytes/player (RiteRecord) + 1 bounded entity (shadow-root, hybrid_06 only).
