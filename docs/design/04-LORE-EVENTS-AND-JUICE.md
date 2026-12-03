# 04 — Lukomorye Lore Codex, Theatrical Bosses & Interactive Fever Events, and Game-Feel Juice

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 4 Synthesis (Deep Lore · Multi-Phase Bosses · Interactive Climate Events · Diegetic HUD & Juice · Secret-Depth Onboarding)
**Status:** **Authoritative specification.** Supersedes and folds the three Loop 4 scratch documents (`_scratch/loop4_lore_codex.md`, `_scratch/loop4_events_and_bosses.md`, `_scratch/loop4_ui_audio_juice.md`). Where those drafts disagreed or left glyph-level ambiguity, this document is the single source of truth.
**Inputs:** `LORE.md` (all), `01-DIAGNOSIS-AND-PILLARS.md` §1–§3, `02-CHAIN-MECHANICS-AND-MASTERY.md` (Hard Invariants G1–G8, the 5-layer movement stack, Chains 1–8, the hidden style layer §4.1), Loop 3 scratch (`_scratch/loop3_relics_and_strains.md` §1.0 Relic Frame, `_scratch/loop3_cryptids_and_almanac.md` — Twelve Cryptids, Baba Yaga's Hut, the Almanac), `DESIGN.md` §2.5 & §5.2, `client/index.html` + `client/style.css` (measured geometry), `client/js/{intro,hud,audio,particles,renderer,main}.js`.
**Feeds:** Loop 5 (`00-MASTER-SPEC.md`, `05-INTEGRATION-AND-RUBRIC.md`), the client's codex/tooltip/event-feed copy, the shop's cosmetics naming, `crates/sim` boss theatre + climate interactivity, `client/js/juice.js`.

**Two laws govern this whole document:**

1. **The Lore Law (inherited from `LORE.md`):** Part 1 is **display copy and narrative architecture only** — no code identifier, protocol field, entity ID, or numeric constant changes. Where the codex maps lore onto a mechanic, the mechanic already exists.
2. **The Three-Tell Rule (Parts 2–3):** every attack, phase transition, and climate escalation must expose **(1) a telegraph** (≥ 0.6 s of readable warning: ground decal, sound, or bark), **(2) a dodge/counter verb** (an existing movement or build tech — never a new button), and **(3) a punish window** (the boss/event *pays* you for reading it: damage amp, dropped loot, carbon relief). No unavoidable damage, no cutscene you watch instead of play.

**Reconciliation decisions (binding, applied everywhere below):**

| Topic | Scratch source(s) | **Unified value** |
| :--- | :--- | :--- |
| Pollen Cloud reward | events §2.1 (ambiguous glyph `+15 ⌚→ ⚡ 20`) | **`+15 🪵 Wood and +20 ⚡ Credits`** plus the 10 s `+15%` speed petal-trail buff. One spelling everywhere. |
| Boss baseline numbers | events §0 vs `DESIGN.md` | **Golden baseline unchanged:** CEO `2,800 HP · 95 u/s · 55 ranged / 35 melee · +15.0/s carbon · −180 Carbon & +300 ⚡ on kill`; Mega `4,800 HP · 100 u/s · 65 cleaver · +20.0/s carbon · −300 Carbon & +600 ⚡ on kill`. All Part 2 values are *additive theatre on top*, never spec edits. |
| Hit-stop ceiling | ui §2.1–§2.2 | **2/3/4-frame split** (parry 3, wall-slam 4, domino 2/hop capped at 2, relic-break 2), hard cap **4 frames per 300 ms rolling window**. No 5+ frame stop ever (§4.7 rationale). |
| Boss bark rate cap | events §3 | **1 boss line / 1.5 s**, deterministic `self.rng` selection, golden hash covered. |
| Kill-feed wit authority | ui §1.4 vs events §3.2 | **Two layers:** server-broadcast barks/banter (sim-authoritative, Part 3.2–3.3) *and* client-side `CAUSE_VERB` wit (presentational PRNG, zero determinism impact, Part 3.4). They never share strings. |
| Perun rendering | lore §1.2 vs events B8 | **Perun is never rendered.** Every thunder/klaxon SFX is attributed to him in the codex; the *absence* of a weather-god entity **is** the lore. |
| Combo badge visibility | ui §1.1 vs 02 §4.1 G7 | Confirmed: badge renders **B upward only**; D/C multiply silently (consistent with Hard Invariant G7, "casual invisibility"). |
| Relic keybind | plan (§4.2) `Q` vs shipped client | **`G` is the controls-guide binding** ("`G` Relic"); the input binder keeps `Q` as a spec alias — tap = drop, hold 2.0 s = Break the Bargain, either key drives the same channel (`main.js` handles `KeyQ`/`KeyG` identically). |
| Almanac toast count | draft "48 entries" | **60 Almanac entries** (`03` §5.2 and the shipped 60-row `002_almanac.sql` seed) — one spelling everywhere. |

---

## Part 1 — The Lukomorye Lore Codex & Voice Style Bible

### 1.0 The Voice of Lukomorye (style bible for every line of client copy)

Lukomorye speaks in one register: **a village grandmother telling you a bedtime story she clearly enjoys too much.** Rules for all client copy, tooltips, barks, feeds, and store text:

1. **Warm, then sharp.** Every sweet line ends with a teeth-closing clause. *"The forest forgives the axe. Not the fire."*
2. **Deadpan about death.** Nobody in this universe is horrified. Everyone is *amused*. Koschei is a landlord. Catastrophe is an audit.
3. **Personify everything.** Trees have opinions. Smoke has a boss. The weather has moods and a lawyer.
4. **Never explain, only imply.** Codex entries are rumors, not Wikipedia. The player assembles the horror themselves.
5. **Emojis are part of the canon** (per the `LORE.md` rename table) — they are the folk-art woodcut of this universe.

Tone calibration (do / don't):

- ✅ *"Leshy murmurs: the forest remembers."* — ✅ *"A feather of the Firebird drifts down…"*
- ❌ *"You are an eco-warrior fighting climate change!"* — the words **"eco-warrior," "sustainability," and "climate change" never appear in client copy.** You are a *leshonok* — literally a leaf on legs. Nobody here says "sustainability"; they say *"the forest remembers."*
- **Bar labels are SMOKE and FEVER** (LORE.md rename table). Police copy reads "Leshy's Watch / Grove Wardens" in *tooltips only*; sprites and code IDs untouched.

### 1.1 The Cosmic Conflict — *The Ledger and the Grove*

> **One sentence, for the back of the box:**
> *Koschei the Deathless cannot be killed — only bankrupted — and Lukomorye is the last forest that refuses to be his receipt.*

**Koschei's is the Ledger.** Everything that burns can be counted; everything counted can be owed. The Iron-Tooth Guild is not an army of rage — it is an army of *invoices*. Smoke (the Carbon meter) is not pollution in their theology; it is **currency being minted**. Every tree that burns is a line item. Every degree of World Fever is compound interest. Koschei's death hides in a needle in an egg in a duck, so the Guild's core doctrine is simple: **that which cannot be killed must be paid.** Lukomorye's trees are, in Guild accounting, *unrealized gains* — a forest is a number that hasn't been converted yet, and nothing offends a merchant-king like an unconverted number.

**Leshy's is the Chain.** The golden chain of Pushkin's oak — wound widdershins around the Sacred Oak at Lukomorye's heart, tethering sky to soil. The chain is not a weapon; it is a **promise kept for a thousand years**: the sky stays up, the roots stay down, and everything between belongs to itself. The chain does not count. The chain *remembers*. Every tree is a link. Every Sprout is a knot Leshy tied himself.

The war, then, is not fire versus forest. It is **arithmetic versus memory.** Koschei converts; Leshy remembers. The Smoke meter (0–1000) is the sound of the Ledger winning; the Golden Acorn economy (⚡) is memory learning to fight back in the only language merchants understand — *money they cannot tax.*

### 1.2 The Five Powers (and why only two of them are fighting)

#### 🌳 Leshy's Fading Oak — *the Ally who is dying on schedule*
The guardian is fading *because* the chain is heavy and he is the only one holding it. As Smoke rises, Leshy shrinks: the folklore canon says his belt is always on the wrong side, his shadow doesn't match his body, and he grows *taller than the trees when the forest is healthy and smaller than grass when it dies.* Lukomorye renders this literally — **Leshy's effective presence is the Fever meter.** Gaia Bloom (≤ 16.5 °C) is Leshy tall as a cathedral, walking the map to bless it; Catastrophe (≥ 28.5 °C) is Leshy the size of a mushroom, too small to shout. The Sprouts exist because a dying god with no mouth left grows mouths instead. **He never speaks in full sentences except once per match** (Leshy's Shadow, Loop 3 cryptid #10) — scarcity is what makes the one line land.

#### 🕯️ Koschei the Deathless & the Iron-Tooth Guild — *the Enemy who cannot be killed, only outlasted*
The Guild marches from beyond the fiery river (Smog Haze's horizon-glow is their furnaces). Its hierarchy is a company org chart, not a bestiary: Lumberjacks are contractors, Chainsaw Brutes are enforcers ("iron teeth" is the Guild's *dental plan*), Bulldozer Mechs are heavy equipment, the CEO Polluter is middle management with a quota, and the Mega-Lumberjack is the repo man for the whole forest. **Koschei himself never appears on the 200×200 map.** He is the off-map CEO: every boss drop of ⚡ credits is *payroll leaking* — the only way to hurt a deathless merchant is to make his wars unprofitable. Killing the Mega-Lumberjack drops global Carbon by 300 not because the giant was clean, but because **his contract stipulated severance in fire.**

#### 🏠 Baba Yaga's Scrapyard-Market — *the Neutral Party (fee applies)*
Baba Yaga does not fight for either side, because **both sides shop with her.** Her hut-on-chicken-legs patrols the map's quiet corners (Loop 3 cryptid #2), and her stumps (the harvestable `OvergrowthPatch` nodes) are her *lost & found bins* — which is why 25% of them contain a jackpot and why her trails (§1.5) are the most reliable loot map in the game. Her epithet "with iron teeth" is a matter of legal dispute: she sold the Guild its iron teeth and insists this is slander-by-association. Her doctrine: **"Everyone is either a customer or a meal, and the difference is manners."** The hut's door only opens to the polite (≤ 1 curse, per Loop 3) — not morality, *customer vetting.* Golden Acorns are the one currency she hoards, which the codex never explains. (The reason: she's the one who keeps losing needles in ducks. Ask no questions.)

#### 🌊 Vodyanoy's Drowned Roots — *the Oppressed Third Party (water under the bridge, on fire)*
Beneath the Coastal Fringe lives the Vodyanoy — the old water-spirit with cat's eyes, a monkfish's grin, and pond-weed for a beard. His grievance: **the Guild's smoke drifts downstream.** Acid Rain is, to him, the Ledger dissolving into his bloodstream. He cannot march on anyone (he is water; water takes the shape of what contains it), so he *drowns his contribution into the roots*: the singing roots of §1.5 are his delegation, and the Rusalka (Loop 3 cryptid #3) is his agent on land. His one act of open war: whenever the Catastrophe's firestorm triggers the Meteor Crater (Loop 3 cryptid #8), the coastal water-line **rises one tile for the match** (§1.6 integration note) — the Vodyanoy pulling his blanket up before the fever. Flavor contract: **the water never forgives, but it does cool.** Every Acid Rain survival is, in canon, a transaction where the Vodyanoy pays you to suffer near him. (The Rusalka's Water-Silk reward is the receipt.)

#### ⚡ Perun's Storm — *the Weather Itself (displeased, currently drafting a response)*
Above everything, Perun the thunder-god — who, in the old canon, spent his whole war fighting the Serpent and splitting oaks — is watching a forest war where **nobody summoned him.** Perun does not fight in Lukomorye because neither side tithes him, and a god does not work pro bono. But his presence is the sky itself: every climate event is Perun *clearing his throat.* Gaia Bloom is him humming in approval; Smog Haze is him squinting at the horizon furnace-glow; the Catastrophe klaxon (28.5 °C) is the moment Perun **files the paperwork**: the Meteor/Firestorm that ends the Era is, in canon, *a warning shot he will bill for later.* The audio bible treats all thunder SFX as Perun's voice: he is the only character who is never seen and always heard. **Perun's Law** (codex flavor for the 30-second Emergency Cool-Down timer): *"Thunder is an estimate. The invoice is itemized."*

#### The Map of the War (who wants what, in one table)

| Power | Wants | Will never | In-game anchor |
| :--- | :--- | :--- | :--- |
| **Leshy 🌳** | The Chain to hold: Fever down, trees up | Fight directly (he's holding the sky) | Fever meter, Gaia Bloom, Sacred Oak center |
| **Koschei 🕯️** | The forest converted to smoke-ledger entries | Set foot on the map (why risk a needle?) | Guild waves, Smoke meter, boss bounty ⚡ |
| **Baba Yaga 🏠** | Fees from everyone, manners from all | Take a side (bad for business) | Hut circuit, Lucky Stumps, egg/duck trade |
| **Vodyanoy 🌊** | His water back, the smoke out | Leave the coast (shape of his container) | Rusalka, Acid Rain, crater flash-cooling |
| **Perun ⚡** | A tithe. One tithe. Anyone. | Act for free | Thunder SFX, Catastrophe meteor, all storms |

**The Sprouts' position (the player's codex summary):** you are the smallest party in a war between five creditors, and your superpower is that **nobody has a lien on you yet.**

### 1.3 Faction & Character Bios

*(Format: 1 epithet line, 3–5 sentence bio in the §1.0 voice, 1 signature quote, 1 "how players meet them" field tied to real mechanics.)*

#### 🌳 Leshy — *"The Landlord of Leaves"*
**Role:** Guardian of Lukomorye; your father-figure, your employer, and a dying god's last staffing decision.
The shapeshifting forest lord with lichen for a beard and bark-colored skin, whose shadow never quite matches. He wears his belt on the wrong side and his sorrow on both. Leshy sired the Sprouts not from love alone but from *arithmetic of his own*: he cannot hold the chain and shepherd the wild, so he grew children instead of arms. He is fond of eggs and bread (canon), which the codex renders as the reason Lucky Stumps sometimes contain a full-heal blessing — *somebody left an offering.* His temper, when it exists, is a forest's temper: slow, patient, and arriving after you're dead.
**Signature quote (the one full sentence he says per match, via Leshy's Shadow):** *"Now you have seen yourself. Go gently."*
**How you meet him:** you never do. You meet his voice (event-feed murmur lines), his shadow (Loop 3 cryptid #10), and his moods (the Fever bar).

#### 🕯️ Koschei the Deathless — *"The Creditor Who Cannot Die"*
**Role:** Off-map final boss; merchant-king; the reason "bosses drop credits" is the game's central irony.
A withered skeleton in merchant's silks whose death is a needle in an egg in a duck in a hare in a chest on an island — the world's first offshore account. He lusts for gold and smoke in that order, and he has never once been present for the consequences, which is the whole point of his organizational chart. The Guild is his firewall; the Fever is his balance sheet growing. The codex's cruelest joke, and the player's actual victory condition in every match: **you cannot kill Koschei, and you never see him — but every tree you plant is a debt he has to write off.**
**Signature quote (from a Guild contract, found on propaganda banners):** *"Terms and conditions apply. The terms are fire. The conditions are also fire."*
**How you meet him:** on the boss kill-feed, as the payer of every bounty. His name appears under every ⚡ drop like fine print.

#### 🏠 Baba Yaga — *"The Proprietress of the Chicken-Legged Establishment"*
**Role:** Neutral merchant, fence, finder of lost things; the game's entire "mystery box" psychology given a house and legs.
Old woman, iron teeth (trademark disputed), hut that walks, fence of skulls that are — and this is the part the codex savors — **previous customers who read the fine print.** She is neither evil nor kind; she is *available.* The Scrapyard-Market is her stall: whatever the Guild burns, she buys as scrap; whatever the forest loses, she holds as found property, marked up 300%. Her hut's door opens only for the polite, which in her terms means the un-cursed — not because she hates curses, but because cursed customers are *pre-litigated.* She respects Leshy (old neighbors), loathes Koschei (competes in the soul-collateral business, does not tithe), ignores the Vodyanoy (bad credit), and is one of only two beings who know where the duck is. She won't say.
**Signature quote (hut knock event, if voice lines are ever added):** *"Prices are final. Patience is extra."*
**How you meet her:** her hut strolling past your base during Cool weather, her stumps glowing `?` in your favorite harvest route, her chicken-tracks (§1.5) crossing your minimap.

#### 🎩 The CEO Polluter — *"The Tax-Collector of Smoke"*
**Role:** Recurring mid-boss (existing `CEO Polluter`); the mortal face of the immortal debt.
A magnate in a top hat the color of a bruise, who arrived at the Guild as a mortal accountant and discovered the fastest promotion in folklore: **make yourself the reason the number goes up.** He does not chop trees — chopping is labor and he is *management*; his ranged smog is essentially aggressive spreadsheet work. His golden throat-mask filters the very air he sells the right to pollute. The codex frames his 4-minute respawn timer as the punchline: even death is a quarterly event to this man. He summons Brutes at 50% HP because *that's what delegation is for.* When killed he drops Carbon by 180 and awards +300 ⚡ — the single largest "payroll leak" in the Guild, and proof of Koschei's one weakness: middle management that costs more than it burns.
**Signature quote (boss intro banner):** *"Nothing personal. Everything profitable. Mostly the trees."*
**How you meet him:** mid-acid-rain, top hat first, wading through your outer grove like a property inspection.

#### 🔥 The Mega-Lumberjack — *"The Iron Giant"*
**Role:** World raid boss (existing `Mega-Lumberjack`); the Guild's final asset; grief given gears.
The repo man of the whole forest — a forty-foot iron colossus with a cleaver the size of a chapel door and a flame trail for a signature. The codex's telling: it is not a machine, it is **the sum of every axe swing the Guild ever paid for, forged into one silhouette when the Fever ran hot enough to make iron ambitious.** It appears only above 26.0 °C because iron that large needs a fevered world to soften the ground under it. It has no face; the top-center boss health bar is the only expression it will ever have. Killing it drops Carbon by 300 and pays +600 ⚡ — the Guild's *severance clause* — and the codex adds the dark garnish: somewhere, Koschei files the loss and simply re-folds it into next match's budget. **You do not defeat the Iron Giant. You make it expensive.**
**Signature quote (there is none; the siren is the quote).** Codex entry: *"It does not hate the forest. Hating would require opinions. It only repossesses."*
**How you meet him:** a crimson warning pulse, a server-wide siren, and the horizon getting up.

#### 🌸 The Three Sisters of the Canopy — *"GROVE, LAW, and TECH"*
**Role:** The diegetic authors of the 3×3 Tech Tree — the side-box is not a menu, it is **a consultation with three immortal sisters** who argue about how to save the world.
They live in the canopy of the Sacred Oak and are the last thing Leshy grew before the Sprouts: three advisors, three doctrines, one shared diagnosis. They are why the side-box's three rows have *voices.* Codex contract: **each pip purchased is one sister persuading you** — the client should eventually hear their sibling rivalry in the upgrade chimes and tooltip copy (GROVE's chime is warm, LAW's is a crisp whistle, TECH's is a rising synth arpeggio).

- **🌱 GROVE, the Eldest — "The Sister of Root and Patience."** She believes the war is won the way a forest wins: **slowly, and then all at once.** Her doctrine is deep roots, old trees, and letting the smoke hang itself. Her pips (Fast Saplings, Ancient World Tree, Golden Eco-Shrine) are her three arguments, each one a longer promise than the last. She distrusts TECH's toys and forgives LAW's violence, but privately thinks both are just *roots with anxiety.* Codex line: *"We were here before the fire had a name. We will be here after it forgets its own."*
- **🚓 LAW, the Middle Sister — "The Sister of the Watchful Green."** She believes a grove that cannot defend itself is just a fire with better manners. She organized the Police (re-skinned in tooltips as **Leshy's Watch / Grove Wardens**, per `LORE.md`'s rename table) out of trees that got tired of being scenery. Her pips (Patrol Surge, SWAT Barracks, Eco-Ranger Outpost) escalate from neighborhood watch to *inquisition.* She loves GROVE but thinks patience is a luxury of the un-attacked, and she uses TECH's radios but never admits whose signal it is. Codex line: *"The forest forgives the axe. That is why the axe must also fear us."*
- **⚡ TECH, the Youngest — "The Sister of Sparks and Shortcuts."** The baby of the canopy, obsessed with one heresy: **maybe the forest should cheat.** Solar arrays, thorn-walls, seed artillery — her pips (Overcharged Grid, Poison Thorn Walls, Seed Mortar Artillery) are all natural things she taught to be *unnatural on purpose.* GROVE calls her inventions "roots with opinions"; LAW confiscates them; both secretly build them. She is the reason the tech-tree row glows like a circuit and the reason Leshy sighs at dinner. Codex line: *"Photosynthesis is free. So is theft. I merely combined the two."*

**The Three Sisters' shared codex entry (the side-box's tooltip-lore framing):** *"When the Fever climbs and the Guild marches, three sisters lean from the Sacred Oak and offer you nine ways to say 'no.' Choose which sister you want to disappoint."*

### 1.4 Codex Entries — Structure, Tech, and Fever Flavor Copy

*(Format: `NAME — one line.` All copy fits the §1.0 voice: warm-then-sharp, deadpan about death, never explains. Drop-in ready for tooltips, the Almanac, and the store modal.)*

#### 1.4.1 The Five Hotbar Structures & Their Upgrades

**Slot 1 — The Tree Line (Sapling → Young → Mature → Ancient World Tree / Golden Eco-Shrine)**

- **🌱 Sapling** — *Two wood and a promise. Leshy counts every one of them, and he counts the way parents count: endlessly, and slightly heartbroken.*
- **🌿 Young Tree** — *Puberty, but for oaks. All canopy, no judgment.*
- **🌳 Mature Tree** — *Old enough to be worth burning. That is not a flaw in the tree. That is a flaw in the world.*
- **🌲 Ancient World Tree** *(GROVE Pip 2)* — *A thousand HP of grudge. Chop it and it regrows in 8 seconds — the Ancient remembers being a sapling, and it remembers you.*
- **⛩️ Golden Eco-Shrine** *(GROVE Pip 3)* — *Where the Sacred Oak keeps its receipts. Heals friends, mints Acorns, and glows with the specific smugness of a tree that paid off its own mortgage.*

**Slot 2 — The Watch (Police Station → SWAT Barracks → Eco-Ranger Outpost)**

- **🚓 Leshy's Watch Station** — *LAW's answer to arson: a treehouse with a badge and a grudge. Spawns Wardens every 3 seconds because crime also respawns.*
- **🛡️ SWAT Barracks** *(LAW Pip 2)* — *"Special Watch." Cryo-nets, cold stares, colder rounds. Slows offenders 40% — justice, chilled and served.*
- **💠 Eco-Ranger Outpost** *(LAW Pip 3)* — *The final form of the Watch: twin lasers, energy shields, and medics that repair your walls mid-siege. LAW, at peace with her contradictions.*

**Slot 3 — The Spark (Solar Panel → Wind Capacitor)**

- **☀️ Solar Panel** — *TECH taught a leaf to do math with sunlight. GROVE pretends not to be impressed. GROVE is impressed.*
- **🌬️ Wind Capacitor** — *Perun's tithe, finally collected — by a twelve-year-old sister with a coil. The thunder god has not yet noticed. He will invoice retroactively.*

**Slot 4 — The Wall (Spike Wall → Vine Wall → Poison Thorn Wall)**

- **🌵 Spike Wall** — *A hedge fund's hedge: 450 HP of "no."*
- **🌿 Vine Wall** — *It grabs ankles and holds grudges. The Firebird won't fly over it; neither should your enemies.*
- **☠️ Poison Thorn Wall** *(TECH Pip 2)* — *Seven hundred HP of stacked spite. Contact applies bio-poison for 4 seconds — the wall has opinions, and they are all "ow."*

**Slot 5 — The Ordnance (Eco-Turret → Seed Mortar)**

- **🎯 Eco-Turret** — *A sunflower that learned ballistics. Fires hardened seeds at 25 damage — every acorn Koschei will never hold.*
- **💣 Seed Mortar** *(TECH Pip 3)* — *TECH's masterpiece: artillery that shoots *farming.* 45 AoE damage, and a 25% chance the explosion *plants a tree.* You can bomb someone and reforest them in the same invoice.*

#### 1.4.2 The Nine Tech Tree Pips (each pip = one sister persuading you)

**🌳 GROVE — Sister of Root and Patience:**
- **GROVE 1 — "Fast Saplings":** *GROVE's opening argument: growth, but impatient. Saplings in 3.5 seconds, harvest +25%. Even patience, she notes, can be optimized.*
- **GROVE 2 — "Ancient World Tree":** *Her second argument: plant something that outlives the argument. A thousand-HP tree that regrows when chopped — the axe meets a wall that forgives AND forgets nothing.*
- **GROVE 3 — "Golden Eco-Shrine":** *Her closing argument: a shrine that pays for the forest's defense by existing. −6.5 smoke/sec, +2 Acorns/sec, +5 HP/sec of ambient smugness. Case closed.*

**🚓 LAW — Sister of the Watchful Green:**
- **LAW 1 — "Patrol Surge":** *More Wardens, harder Wardens, faster Wardens. The neighborhood watch becomes the neighborhood war.*
- **LAW 2 — "SWAT Barracks":** *Cryo-nets and 42-damage rounds. LAW discovers that "protect and serve" was always missing a fourth verb: "slow."*
- **LAW 3 — "Eco-Ranger Outpost":** *Shields, twin lasers, self-repairing fortifications. The final word on violence in defense of shrubbery — and it is a very well-armed word.*

**⚡ TECH — Sister of Sparks and Shortcuts:**
- **TECH 1 — "Overcharged Grid":** *Double the energy, +15% speed for everyone within six tiles. TECH wires the ley-lines and calls it gardening.*
- **TECH 2 — "Poison Thorn Walls":** *GROVE said the thorn was defensive. TECH said "everything is offensive if you're brave."*
- **TECH 3 — "Seed Mortar Artillery":** *Sixteen tiles of reach, 45 damage of opinion, and a chance to plant a free sapling on impact. The only weapon in the war that leaves the battlefield *better than it found it.* TECH calls this "the apology feature."*

#### 1.4.3 The Six Fever Events (climate = mood; the bar is a mood ring)

- **🌸 Gaia Bloom** *(≤ 16.5 °C)* — *Leshy, tall as a cathedral, walks the grove and blesses it. Trees grow 2× faster, harvests +50%, everyone heals. The forest is showing you what winning looks like. Memorize it.*
- **🌤️ Temperate** *(16.5–20.5 °C)* — *The world, holding its breath. Historians will call this "the good part."*
- **🌫️ Smog Haze** *(20.5–23.5 °C)* — *The Guild's furnaces on the horizon, billing by the lungful. Lumberjacks move +15% faster in it — smoke is their home air. Solar output −25%: even the sun resents paperwork.*
- **🌧️ Acid Rain** *(23.5–26.0 °C)* — *The Vodyanoy's grievance, falling from the sky in green. Structures corrode 2 HP/s. Somewhere below, the old water-spirit is taking notes with a cat's-eye squint.*
- **🪓 Iron Giant Alert** *(26.0–28.5 °C)* — *The siren. The horizon stands up. The Guild's final asset is collecting the forest, and it has brought six Brutes for carrying the small stuff.*
- **🔥 World Fever Catastrophe** *(≥ 28.5 °C)* — *Thirty seconds before Perun files his complaint as a meteor. Cool the world or become a line item. The klaxon is not an alarm — it's an audit bell.*

### 1.5 Environmental Storytelling Props (the 200×200 map as a readable narrative)

*Design intent: the map already tells the war's history if you know how to read it. Each prop = one story, one glance, zero tutorial text. These are re-skins/tints of existing tiles and decorative nodes (per `LORE.md`'s "pure visual re-skin" doctrine — no new entity types).*

- **🪵 Charred Stumps** *(Ashen Clearings, near old Guild raids)* — *Count the rings: each charred ring is a match Koschei considers settled. Some stumps still smoke gently, years later — the fire, like the Guild, files slowly.*
- **🎶 Singing Roots** *(waterline-adjacent groves; audible hum when within 6 tiles)* — *Roots that drank the Vodyanoy's water when it was still clean, and kept the taste. Stand close and you'll hear the coast arguing with itself. The Rusalka learned the tune first; that's the warning.*
- **🏴 Guild Propaganda Banners** *(iron-gray pennants on burned treelines: "SMOKE IS PROSPERITY," "YOUR FOREST IS AN ASSET IN TRANSIT," "ASK ABOUT OUR SEVERANCE PLAN")* — *Koschei's marketing department has never seen the front line and it shows. Chopping a banner drops 1 wood and, per the codex, "one lie."*
- **🐾 Chicken-Track Trails** *(wandering three-toed tracks crossing the map toward map-center; fresh tracks glow faintly gold)* — *Baba Yaga's hut passed through, and her stumps — the `?` glyph harvest nodes — cluster where the tracks pause. Old-timers follow the feet. The feet know where the lost luck was dropped.*
- **🍄 Leshy's Chair Rings** *(dark moss rings, 2-tile diameter, scattered in Deep Grove)* — *Where the guardian sat to rest between holdings of the chain. Saplings planted inside a ring grow with the golden `blessed` sparkle at triple the ambient rate (codex claim; actual 8% roll unchanged — the rings are a superstition, and superstitions keep farmers farming).*
- **🥚 The Duck's Ponds** *(small ponds with concentric ripples, no duck visible)* — *Somewhere in one of these, in a hare, in a chest, is a needle. Every pond on the map is therefore technically the most dangerous location in folklore. Enjoy the fishing.*
- **🕯️ Guild Toll Signs** *(rusted tin signs at burned clearings: "TOLL: 5 ⚡ — THE DEATHLESS THANK YOU FOR YOUR CUSTOM")* — *Left by Lumberjacks who thought they'd be stationed somewhere with better job security. The arrows point at nothing. The invoices point at you.*

### 1.6 Codex delivery surfaces & consistency guards (integration contract)

1. **Codex delivery surface:** tooltip `title` attributes and the store modal's flavor column (already HTML-based, zero new client architecture); event-feed murmur lines (already specced in `LORE.md` §4); the future Almanac (Loop 3) consumes §1.4 wholesale as entry bodies.
2. **Voice-per-branch audio chimes:** GROVE = warm sine major-third, LAW = crisp whistle-fifth, TECH = rising synth arpeggio — one voice per Sister, so pip purchases become *dialogue by sound* (audio bible note, `client/js/audio.js` existing synth engine).
3. **Perun-as-weather doctrine:** every thunder/klaxon SFX in the game is attributed to Perun in the codex even though no entity exists — the *absence* of a weather-god entity is the lore. **Do not render him.**
4. **Vodyanoy's water-line rise** (§1.2) is the only new *visual* suggestion in Part 1: a +1-tile coastal water tint shift for the remainder of a match post-Catastrophe-trigger, achievable as a client-side climate-tint layer tied to the existing event state — no sim change.
5. **Banner/toll-sign/stump props** are decorative tile tints and harvestable-node re-skins (`LORE.md` §1 doctrine: drop the art, keep the story). The `?` glyph on stumps already ships via the luck layer.
6. **Consistency guards:** the words "eco-warrior," "sustainability," and "climate change" never appear in client copy. The bar labels are SMOKE and FEVER. Police copy says "Leshy's Watch / Grove Wardens" in tooltips only; sprites and code IDs untouched.

*Codex colophon (for the store modal's About box, because every scripture deserves a fine-print joke):*
*"Lukomorye's Last Grove is a work of folklore in progress. Any resemblance to actual deathless merchant-kings is a coincidence they will be invoicing us for. The duck is not available for comment."*

---

## Part 2 — Multi-Phase Boss Overhauls & Interactive Climate Fever Events

**Design law (the Three-Tell Rule, restated as implementation contract):** all boss AI is deterministic state on existing entities (`self.rng` only for cosmetic jitter and loot rolls — the golden hash covers everything). No new player verbs. No `DESIGN.md`/`SPEC.md` edits — everything below is additive constants and event state, never spec changes.

**Golden baseline (unchanged, repeated for the implementer):** CEO Polluter `2,800 HP · 95 u/s · 55 ranged / 35 melee · +15.0/s carbon · −180 Carbon & +300 ⚡` on kill. Mega-Lumberjack `4,800 HP · 100 u/s · 65 cleaver · +20.0/s carbon · −300 Carbon & +600 ⚡` on kill. Existing `WaveDirector::observe_count` bookkeeping and the phase-summon rule (CEO summons 3 Brutes at 50% HP) are kept and *expanded*, never deleted.

### 2.0 The Boss Phase Frame (shared contract)

| Rule | Spec |
| :--- | :--- |
| **Phase state** | One `phase: u8` + `phase_channel: Option<f32>` (seconds remaining) on the boss entity. Phase thresholds are HP fractions; transitions *channel* for 2.0 s during which the boss is **invulnerable, rooted, loud** — the theatrical beat. The channel emits a `BossPhaseChange { boss, new_phase, pos }` StepEvent (additive wire variant; old clients ignore). |
| **Boss HP bar** | Top-center segmented bar (one segment per phase) with the active segment pulsing; segment boundaries show a hairline at the HP threshold. Client-only rendering of existing boss HP — no new wire field beyond `phase`. |
| **Aggro law** | Boss targets the *noisiest* nearby player (Chain 5's bribe economy, `02` §3.6) blended 50/50 with the highest structure-density quadrant — bosses want spectacle, not the weakest player. Anti-snowball: a boss parked on the leader is a **public utility** everyone can farm. |
| **Drops** | Boss loot follows the Loop 3 §1.0 Relic Frame: CEO death → 40% relic roll (Koschei's Ledger at Legendary weight); Mega first death → **guaranteed** relic. Loot bursts as ground pickups (existing drop economy), never direct-to-inventory — contested by design (Pillar 5). **As-built extension:** the boss-faction specialists (Pyro-Sawyer, Shield-Harvester — §2.4) participate in the same drop economy via **Power Cores** (`Overdrive`/`ShieldCell`/`TeslaCharge`, `02` §4.6); specialists are *not* `is_boss()` (no top-center HP bar) but are Lumberjack-faction kill targets (`EntityKind::is_lumberjack_faction()` includes both). |
| **Determinism tests** | (a) Phase transition at exact HP tick, both bosses; (b) parry/stagger interactions in seeded unit tests; (c) golden hash + `headless_bot_arena_3000_ticks` perf unchanged (all phase logic O(1) per tick; telegraph decals are client-rendered from event data). |

### 2.1 🎩 CEO Polluter — *"Koschei's tax collector"* (2,800 HP)

**Theme:** a mortal magnate who fights like a corrupt quarterly earnings report — Phase 1 is *money* (drones, bribes, denial), Phase 2 is *hostile acquisition* (heavy machinery, artillery). Every attack buys or burns something, and every tell is ledger-flavored.

**Spawn drama (both phases shared):** spawns with a 3 s "arrival" channel — a gold-edged limousine-door SFX, a top-hat radar ping map-wide, and the bark broadcast (B1, §3.2). During arrival the CEO is invulnerable and *emits double carbon* — kill-priority pressure from second one.

#### Phase 1 — "Q3 Earnings Call" (100% → 50% HP)

| Attack | Telegraph (Tell #1) | Effect | Counter verb (Tell #2) | Punish window (Tell #3) |
| :--- | :--- | :--- | :--- | :--- |
| **Quarterly Tax Bribe-Drones** | 4 golden coin-drones (60 HP each) launch from his hat with a cash-register *ka-ching*; they visibly pick a player each and trail gold lines. | Drone orbits its target for 5 s, then latches and **siphons 15% of their carried Wood + Credits per second** back to the CEO (he heals 2 HP per 10 stolen). Shooting the CEO does nothing to the siphon. | Shoot the drone (60 HP, one turret volley). A *bribed* player can also sprint through a Thorn Wall — the drone detonates on the thorns (contact 20 dmg kills it). | Every drone destroyed drops **25 ⚡** at the kill site. Feed the drones to a turret line and the boss *funds your tech tree*. Deliberate bait tech: stand in turret range and let them latch. |
| **Smoke Barrel Salvo** | CEO stamps his cane 3× (0.9 s total); 3 rust barrels arc to marked 2-tile ground decals (dark rust rings, 0.8 s of travel). | Barrel lands, vents for 1.5 s (gray plume), then **explodes: 40 AoE + a persistent 6 s smoke pool (+0.6 °C/s local Fever, blocks turret line-of-sight through it)**. | Walk out of the decal (plenty of time), or knock-surf *out* (the `02` §1.5 movement stack). An EMP Vine-Net **detonates the venting barrel harmlessly** (LAW counter-play synergy). | A detonating barrel deals 40 to **anything**, including Brutes and the CEO's own drones. Pip a Brute into a venting barrel (Chain 5 surf tech) for a free 40. |
| **Bribe the Watch (1×/phase)** | CEO flips a gold coin in a visible 1.2 s arc over his head; nearby Police Stations get a "$" badge overlay. | For 8 s, all Police Officers within 14 tiles of the coin-arc **switch sides** (gray badges, shoot Sprouts, ignore Lumberjacks). Stations themselves stay loyal. | Kill the CEO (interrupts), leave the radius, or EMP Vine-Net the *station* (stuns its spawns for 2.5 s — the taser Body-Cam reboot). | Officers coming off the bribe are **staggered 1.0 s** (moral whiplash) — free kills/XP, and each ex-bribed Officer grants 15 ⚡ "back-pay" to the nearest player. |

#### Phase 2 — "Hostile Takeover" (< 50% HP, 2.0 s invulnerable channel)

Transition channel: CEO tears off his coat revealing rusted bulldozer plating, sirens rise, **2 Bulldozer Mechs escort-spawn flanking him**, bark B2 fires. Carbon emission stays `+15.0/s` (baseline invariant) — Phase 2's threat is *damage and territory*, not a hidden climate cheat.

| Attack | Telegraph | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- | :--- |
| **Hostile Takeover Escort** | The 2 escort Mechs stay within 6 tiles of the CEO; a rust chain-tether renders between them. | Mechs body-block and charge (standard Mech behavior, `DESIGN.md` §5.2) but **share a damage pool with the tether**: 25% of all damage dealt to the CEO while both Mechs live is redirected to them. EMP Vine-Net stuns Mechs 3.0 s and **severs the tether** (redirect off until they physically re-link). | EMP the Mechs (Bio-Engineer / SWAT cryo-nets), or bait Mech charges into Thorn Walls (crush → 20 contact dmg each). | Tether severed = CEO takes **125% damage** for 5 s (exposed, unguarded). Kill both Mechs = CEO is **rooted 3 s** ("audit paralysis") with a 2× damage amp. |
| **Telegraph Mortar Barrage** | CEO plants his cane; a **2.5 s ledger-page flurry** surrounds him; then 9 red-tinted impact diamonds paint the ground in an expanding ring pattern, filling over 1.2 s before each shell lands in sequence (inner → outer). | Each shell: `55` AoE (his ranged number — one consistent boss damage language), 1.5-tile radius, leaves brief scorch (+0.3 °C local, 3 s). Ring pattern means **the safe zones are the seams between diamonds** — readable, dodgeable geometry. | Stand in a seam; knock-surf between seams; or **stand behind an Ancient World Tree / Golden Eco-Shrine — shells cannot target within 1 tile of an Ancient** (the Sacred Oak shelters its children). | If a shell lands **on the CEO's own escort** (bait him with Mech positioning), it deals full 55 to them. Each seam-dodged full ring grants the dodger 10 ⚡ ("hazard pay") — up to 90 ⚡ per barrage for perfect reads. |

**Climax kill (CEO):** at 0 HP he does not die — he **bankrupts**: 1.0 s gold-implosion (all drones/siphons die, bribed Officers snap back staggered), drops `150 🪵 + 80 🌿 + 220 ⚡` (existing table) plus a **40% relic roll weighted to Koschei's Ledger**. Global Carbon −180 (existing). Server broadcast B3.

#### 📒 Koschei's Ledger — *Legendary / Rule-Writer (A) — CEO exclusive relic*

| Field | Spec |
| :--- | :--- |
| **Drop source** | CEO kill, 40% roll (Legendary weight inside that roll). |
| **Rule-bending effect** | **You see the Guild's books.** All Lumberjack-faction entities within 20 tiles render their **exact HP, aggro target, and next attack cooldown** to you (client overlay from existing snapshot data — zero new sim state, pure information asymmetry). Additionally, Bribe-Drones and Witch's Tollgates **read you as paid-up**: you are never a siphon or toll target. |
| **Downside / tell** | The ledger demands reconciliation: every 12 s you must have **chopped, planted, or damaged something** in the last 12 s or the ledger fines you 5 ⚡ (activity pressure — you cannot camp intel). Tell: a floating open ledger with a quill scratching; audible page-flip at 12 tiles. Heat: +2/s — the Guild knows who has the books. |
| **Chain synergy** | **Chain 5 (Piper, `02` §3.6):** perfect aggro reads = perfect boss delivery. **Chain 8 (Goose, `02` §3.9):** toll-immunity is the courier's dream. With Koschei's Hollow Needle (Loop 3 §1.1): the man who cannot die now also cannot be robbed — the classic cursed double-relic gamble (both drop on death; you are the juiciest target on the map). |

### 2.2 🔥 Mega-Lumberjack — *"the Guild's iron giant"* (4,800 HP)

**Theme:** not a villain, a **machine of the forest gone wrong** — a rusted titan whose furnace *is* the Fever. Phase 1 teaches knockback-surfing (Pillar 1 physics tech as mandatory counterplay); Phase 2 turns him into a walking climate hazard with an exposed weakpoint. He is the only entity whose counter verbs are *movement tech first, DPS second*.

**Spawn drama:** the Mega Alert siren (existing `26.0 °C` event) plus a 2 s ground-quake channel: screen shake ramps, footstep booms, then the boss **erupts from the ground** at the hottest map quadrant (local Fever weighted) with 6 Brutes (existing wave). Bark B4. Boss HP bar segmented in two.

#### Phase 1 — "The Clear-Cut" (100% → 40% HP)

| Attack | Telegraph | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- | :--- |
| **Sweeping Cleave** | Axe raises 1.0 s with a **white arc decal** (140° frontal cone, 4-tile radius) and a whetstone *shiiiing*; the arc flashes once 0.3 s before the swing. | `65` (his one damage number) to everything in the cone + heavy **knockback impulse** (6-tick `moveBy` shove, ~6 tiles — standard knock physics, so it is *surfable*). | Walk out, or — the mastery read — **let the edge of the cone hit you and knock-surf** (cancel knockback into a 480 u/s glide with correct timing, `02` §1.5). Dash cancels the shove entirely. | 1.2 s recovery after each cleave: Mega is **stagger-primed** (see Weakpoint below) and takes **+30% melee damage** while the axe is planted. |
| **Knock-Surfable Shockwave** | Axe slams the ground (distinct from cleave: overhead, no cone decal — a **radial ring decal** expanding 0.7 s). | Expanding ring (9-tile radius over 0.7 s): `35` + knockback to anything the ring *crosses*. The ring is a **physical wave: any player already moving away at ≥ 240 u/s gets carried — surfed — by the wave's own impulse** (additive velocity, Pillar 1's vector law) instead of being hit. | Sprint/jump the timing: match wave direction, ride it. Standing still or sprinting *into* it = full hit. | The wave **fells half-HP trees it crosses** (Domino Timber primer, `02` §2.4/§3.4) and **cracks Bulldozer Mechs and Brutes for 35** — surf *behind* enemy chaff and let his own wave harvest them. Every surfed wave grants 8 ⚡ ("cowabunga bonus," max 24/boss). |
| **Flame Trail (passive)** | Ember tiles glow 0.5 s before igniting. | His path ignites ground (existing flame-trail flavor): `8 dmg/s`, +0.2 °C/s local Fever per burning tile cluster. | Don't stand behind him; walls don't block the trail but **fire clears Brambles at 2×** (one fire-counter rule, everywhere). | Burning tiles **drop Volatile Biomass** where they consume mutant flora (Chain 7 feedstock, `02` §3.8). A Pyro build deliberately walks the Mega in circles through a Bramble field — he is a Volatile-Biomass thresher. |

#### Phase 2 — "Furnace Overdrive" (< 40% HP, 2.0 s invulnerable channel)

Transition: chest grate blasts open, **furnace roar**, bark B5. His internal furnace dumps heat: the **local Fever in a 12-tile radius around him spikes +0.8 °C/s until he leaves the area or dies — sustained local Acid Rain (≥ 23.5 °C) follows him.** He is now a walking micro-climate (Thermostat Warfare made flesh): the intended counter is to **lure him to cold ground** — over a Ley-Line grid (Chain 1 arcs, `02` §3.2), near a Golden Eco-Shrine (−6.5/s carbon offset aura), or into a dense wild grove — where the local Fever fights him to a stalemate.

| Element | Telegraph | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- | :--- |
| **Overdrive aura** | Constant orange heat-shimmer dome + ember particles; a visible local-Fever readout floats over the furnace. | Local Acid Rain in his footprint: structures take `2 HP/s` corrosion (event rules applied locally), his own Brute escorts take it too. | Fight him inside your **own** cooled zones (shrine/grid/grove). Ranged-only players fight from outside 12 tiles. | If local Fever around him is pushed **below 22.0 °C** (cooling tech out-pacing the furnace), Overdrive **sputters**: his speed drops to `80 u/s` and cleave cooldown doubles for as long as the cold holds. A prepared Eco-Guardian with shrine + TECH-2 cooling arrays can *fridge the boss*. |
| **Weakpoint — Axe-Parry the Cleave** | Phase 2 cleaves keep the 1.0 s white arc decal, but the axe head **glows ember-gold during the last 0.3 s** (the parry-window tell). | **Melee-chop (E) into the glowing axe head within the 0.3 s window = PARRY**: the axe recoils; Mega is **staggered 2.5 s** (rooted, furnace vents white steam), takes **2.5× damage** from all sources, and the parrying player gets a free 6-tile knock-impulse *away* (free disengage). | Time the chop into the decal (0.3 s window — a genuine skill read, identical input to chopping a tree: zero new verbs). | Miss the parry and you eat the full cleave — the risk is real. 3 successful parries in one fight shatter the axe haft: Mega loses cleave entirely for 10 s and bark B6 fires. |
| **Weakpoint — Slam him into Ancients** | Ancient World Trees (GROVE-2, 1,000 HP) visibly **root-glow** when the Mega is within 3 tiles (golden chain light, the Sacred Oak's chain tightening). | **Knockback-impulse the staggered/parried Mega into an Ancient's tile**: the tree's roots seize him — **2.0 s full stun + 1,000 damage burst (golden chain-snap)**. Standard knock sources: Razor Dash, Titan Stomp, cryo-net shatter, mortar recoil. | Physics-lawyering (Pillar 1): parry → he's staggered *and rooted in place* → dash-shove him 3 tiles into the glowing Ancient. The intended Phase-2 kill loop, worth ~20% of his HP per slam. | Each Ancient that catches him **cools local Fever −1.5 °C** (the chain draws heat from the furnace). Kill the Mega *via* Ancients and the local Acid Rain he created clears instantly. An Ancient used this way is consumed (roots burn out) — you are spending your sequestration for burst: a real Guardian's dilemma. |

**Climax kill (Mega):** he topples **directionally** — a 3.5-tile falling-timber kill zone in his facing direction (telegraphed 1.0 s by the groan + lean, `45` dmg + knock to anything in it; the final joke: the world's biggest tree-fell, the Domino Timber rule applied to a boss, `02` §3.4). Then: −300 Carbon (existing), `+600 ⚡` (existing), **guaranteed relic on first death** (Loop 3 frame: Koschei's Hollow Needle or Firebird Feather), and the corpse becomes a **harvestable "Iron Colossus Stump"** (OvergrowthPatch-class node, 5 uses, Lucky Stump 25% roll — Baba Yaga's hut came to see the show). Broadcast B7.

### 2.3 Theatrical Climate Fever Events — 6 Events with Micro-Objectives

**Event frame (all six):** each event ships with (a) an **entrance beat** (1.5 s banner + world audio shift), (b) **at least one interactive micro-objective** — a small, contestable, optional thing worth doing *because of* the event, and (c) a **clutch comeback hook** — a lever that lets losing/tempo-behind players convert the *crisis itself* into a swing. Global modifiers from `DESIGN.md` §2.5 stay byte-identical; everything below is *additive on top*.

**Wire contract:** micro-objective entities reuse existing entity kinds (OvergrowthPatch nodes, Saplings, drones, boss units) with event-scoped flags; new `StepEvents` variants (`LeyNodeCaptured`, `PollenCloudHarvested`, `SmogTowerDestroyed`, `RainshieldRaised`, `ParryStreak`, `EraAverted`) — additive, old clients ignore. All spawning goes through the existing `WaveDirector`/`step.rs` paths (never starves `observe_count` — AGENTS.md §5 invariant 4).

#### 2.3.1 🌸 Gaia Bloom (≤ 16.5 °C) — "Leshy's blessing returns"

- **Entrance beat:** all tree canopies shed one synchronized petal pulse (cherry drift, major-chord pad — existing cue, amplified).
- **Micro-objective — Pollen Clouds:** 4–6 drifting golden pollen clouds (3-tile radius, 20 s lifetime) wander slowly across the map. Stand inside 2 s to **harvest** one: `+15 🪵 Wood, +20 ⚡ Credits`, and a 10 s `+15%` speed petal-trail buff. Contested: only one harvest per cloud, so two farmers *race*. Clouds drift toward the densest grove — the best territory gets the best weather (spatial tension, Diagnosis §1.1).
- **Clutch comeback hook — the Bloom Window:** during Gaia Bloom, **any Sapling planted by a player below 500 total Wood earned this match grows instantly to Young** (Leshy feeds the struggling). A robbed/raided player can restart an economy in one Bloom. Anti-snowball by construction (Pillar 5).
- **Bark/ambient:** `"Leshy murmurs: the forest breathes again."` Kill-feed banter on a Pollen steal: `"[name] stole the last pollen cloud. Rude."`

#### 2.3.2 🌤️ Temperate / Cool (16.5–20.5 °C) — "Truce weather"

- **Entrance beat:** crisp `#1c6340` floor return; soft birdsong layer fades in.
- **Micro-objective — Wandering Wildfire Seeds:** baseline weather is the only event with *nothing to fear and nothing free* — by design, it is the **build-and-bargain window** (Chain 8 Goose deliveries only count at full value in Temperate; Ley-Line arcs run at peak efficiency). One gentle objective: **3 Lucky Stump nodes spawn per Temperate period** (the 25% jackpot roll, `LORE.md` §3.3) at contested map thirds — small treasure skirmishes without event pressure.
- **Clutch comeback hook:** a player at `< 30%` of the leader's net worth who harvests any Stump during Temperate gets **double jackpot rewards**. The calm literally pays the wounded.
- **Bark:** `"The Grove is calm. Fortify. Foolish."` (Iron-Tooth war-drums faintly in the far audio field — the next event is always coming.)

#### 2.3.3 🌫️ Smog Haze (20.5–23.5 °C) — "The Guild's smoke screen"

- **Entrance beat:** amber-gray vignette closes in (existing), plus 2 slow airship silhouettes cross the sky (client ambient, zero sim cost).
- **Micro-objective — Smog Towers:** 3 **Guild Smog Bellows Towers** (350 HP each, rust chimney) spawn at map power points, each `+1.5/s` carbon while standing (a visible, killable slice of the meter — the abstract number gets a body). Destroying one: **−60 Carbon** (instant `relieve_carbon`) + `40 ⚡` to every contributor within 6 tiles.
- **Tactical twist (visible):** the amber haze **reduces turret and Police vision range by 25%** (matches the Lumberjack `+15%` speed — glass halves both ways). Smog is the *raider's* event: ambushes, Goose heists, Bramble-corridor raids.
- **Clutch comeback hook — Vulture Salvage:** every structure **destroyed by anyone** during Smog Haze drops a salvage crate (`8 🪵 + 5 🌿`) at its rubble — war scavenging. A broke player trailing the pack can make a living off *other people's* burning bases without winning a single fight.
- **Bark:** `"The Iron-Tooth Guild files its emissions report."`

#### 2.3.4 🌿 Acid Rain (23.5–26.0 °C) — "Weaponized weather"

- **Entrance beat:** diagonal neon-green rain (existing) + first thunderclap **breaks a random decorative stump** (Baba Yaga's hut flees the storm — lore cameo).
- **Micro-objective — Rainshield Constellation:** 5 **Ley-Crystal nodes** (OvergrowthPatch-class, 200 HP, glowing cyan) spawn across the map. A player who **chops-harvests** one carries a **Rainshield** (60 s): no corrosion to self *and a 4-tile umbrella radius* protecting friendly structures from rain corrosion. Competing players can shoot the crystal first (destroy = drops 10 ⚡ crystal shards for the destroyer). Co-operation vs. robbery: every rainfall is a negotiation.
- **Tactical twist:** Wet stacks (Chain 1/6 primer, `02` §3.2/§3.7) apply to everyone in the open — Acid Rain is the **Ley-Line and Cryo-Net player's season**. Chain-lightning forks at 2.8× DPS; flash-freeze nets shatter for double. The rain is a *conductive battlefield*, not just a penalty.
- **Clutch comeback hook — Bottled Sky:** 2 **Bottled Acid Cloud** relics (Loop 3 §1.7) spawn at contested points during the first Acid Rain of a match. The losing player who grabs one owns the only on-demand Wet/Poison primer on the map — a tempo grenade in a bottle, refillable only by standing in the rain itself.
- **Bark:** `"The sky itself files a complaint."` (CEO Polluter can spawn in this band — his arrival bark B1 lands *during* thunder, for free drama.)

#### 2.3.5 🪓 Mega-Lumberjack Alert / Iron Giant Alert (26.0–28.5 °C) — "The world raid"

- **Entrance beat:** existing crimson pulse + siren, plus the 2 s ground-quake channel (§2.2) and B4.
- **Micro-objective — the Public Boss Fight:** the Mega is a **shared-world raid**: his `−300 Carbon / +600 ⚡` payout is **split by contribution share** (damage dealt, parries landed, Ancients used) to *every* participant — including the contribution of "waved him into a rival's base and let their turrets work" (Chain 5 delivery counts via damage attribution). Eco-Guardian bots already cluster during his waves (`DESIGN.md` §5.1) — the event is a temporary server-wide truce by *interest*, not by rule.
- **Tactical twist:** during the Alert, **his Phase-2 Furnace is live from spawn for the local area if carbon > 750** (a fever-soaked world wakes the furnace early) — thermostat warfare becomes a race to cool the ground *before* he arrives.
- **Clutch comeback hook — the Underdog's Stagger:** any player ranked bottom-half by net worth deals **+25% damage to the Mega** (visible "Avenger" gold pip on their sprite). Irony with purpose: the player the boss wrecked is the one who ends him. Combined with parry windows (2.5×) an underdog's perfect read out-damages the leader's turret camp.
- **Bark:** `"THE IRON GIANT WAKES. All hands. All roots."`

#### 2.3.6 🔥 Climate Catastrophe (≥ 28.5 °C) — "The 30-second heist to save the world"

The existing 30 s Emergency Cool-Down timer, reframed as the game's **signature clutch moment** — not a fail-state clock but a **heist countdown with a scoreboard**.

- **Entrance beat:** heat shimmer + klaxon (existing) + **all HUD bars pulse red once** + B8. A **top-center shared relay meter** appears: the whole server's cooling contributions, live.
- **Micro-objective — Cooling Ley-Nodes:** the moment Catastrophe triggers, **5 glowing Cooling Ley-Nodes spawn spread across the map** (cyan-gold crystal spires, visible map-wide with beacon pillars). Each supports two clutch verbs:
  - **Capture (30 s):** stand adjacent 1.5 s to attune, then a 3 s channel — you can be interrupted by damage, and enemies *see your channel* (visible, contested, loud — no stealth saving the world).
  - **Plant (20 s):** alternatively spend `10 🌿` to **plant** the node into a permanent **Ley-Spring structure** (250 HP, `−3.0/s` carbon for 60 s) — the builder's path, vulnerable but compounding.
  - **Either resolution instantly slashes global Carbon by 150** (`relieve_carbon(150.0)` — the headline number; five nodes = −750; one captured node alone can drag Temp under the 28.0 °C escape line depending on lag state). Channels and nodes both broadcast on the kill feed.
- **Clutch comeback hooks (stacked, on purpose):**
  1. **Carbon Kill-Relay:** every polluter (Lumberjack/Brute/Mech/boss) slain during the 30 s counts **double** toward the escape (`relieve_carbon` doubled for the window only) — Eco-Guardians become the last line, and bottom-half players get the Avenger pip here too.
  2. **The Great Planting:** every Sapling planted during Catastrophe sequesters at **3×** for 60 s — farmers who spent the whole match building groves get their moment: the emergency brake is a *forest*.
  3. **Ley-Node conversion:** a player who captures a node keeps a **10 s Gaia-Bloom-grade personal aura** (`+3 HP/s, +2 ⚡/s` — §2.3.1 numbers) — the hero's reward, immediately useful for the next fight.
- **Averted (Temp < 28.0 °C):** white-green screen-wide flash (Chain 2's Gaia Surge visual, map-wide), **Era Averted** banner, every contributor who channeled a node, planted ≥ 5 saplings, or killed ≥ 2 polluters in the window gets `+50 ⚡` and an Almanac feat (**"World Saver"**, Loop 3 almanac tie-in). Bark B9 — the server *earned* the happy path.
- **Failed (timer expires):** existing Meteor/Firestorm + Era Reset, unchanged mechanically; theatrically, every Ley-Node detonates harmlessly in blue as the firestorm lands (the springs tried). Broadcast B10. The Era Reset itself is the anti-snowball superweapon — the leader loses the most — so even failure resets the *race*, which is the point.

#### 2.3.7 Event interplay summary (the thermostat round-trip)

| Event | Gives | Takes | Signature comeback lever |
| :--- | :--- | :--- | :--- |
| 🌸 Gaia Bloom | 2× growth, +50% harvest, regen | nothing (reward state) | instant-Young saplings for the poor |
| 🌤️ Temperate | full-value economies, peak Ley-Lines | nothing (baseline) | double Stump jackpots for the wounded |
| 🌫️ Smog Haze | raider cover, salvage economy | 25% vision, solar −25% | Vulture Salvage crates |
| 🌧 Acid Rain | Wet primers, conductive warfare | 2 HP/s corrosion | Rainshields + Bottled Sky relics |
| 🪓 Mega Alert | shared raid payout | a 4,800 HP giant | Avenger pip +25% boss damage |
| 🔥 Catastrophe | the whole toolbox, doubled | the world (if failed) | **Cooling Ley-Nodes: −150 Carbon each** |

---

### 2.4 The Guild Specialists — Pyro-Sawyer & Shield-Harvester (supplemental, as-built)

**Status: shipped.** Two boss-faction specialist units expand the Lumberjack roster below the Brute/Mech tier and above the Regulars (`crates/protocol` `EntityKind::{PyroSawyer, ShieldHarvester}`; stats in `crates/sim/src/config.rs`: Pyro-Sawyer 260 HP · 155 u/s · 22 dmg · 340 range · +4.0/s carbon, cap 4; Shield-Harvester 520 HP + 180 shield · 115 u/s · 28 dmg · 145 slam radius · +8.0/s carbon, cap 3). Neither is `is_boss()` — no top-center segmented HP bar — but both are Lumberjack-faction kill/XP/credits targets inside the WaveDirector economy.

Three-Tell-Rule tables (same frame as §2.1/§2.2):

#### 🔥 Pyro-Sawyer — *the Guild's wildfire contractor*

| Tell | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- |
| **Tell:** saw-barrage windup (`saw_barrage_cd` cadence) + Scorch Bolt tracer (`#ff4500`, `ProjectileKind::ScorchBolt`) | ranged fire pressure: bolts plus whirling **Boss Sawblade** projectiles (`ProjectileKind::BossSawblade`, `#c0c0c0`) in barrages | Thorn-Lance root pins him mid-barrage (sprint counter); bait barrages into your thorn walls; projectile-parry window (§2.2 Axe-Parry) — sawblades and bolts are parry-eligible | stagger/parry frames; kill for credits/XP (18 ⚡ / 55 XP) | 

#### 🛡️ Shield-Harvester — *the Guild's repo-man in armored plate*

| Tell | Effect | Counter verb | Punish window |
| :--- | :--- | :--- | :--- |
| **Tell:** slam windup (`slam_windup`, `#38b6ff` plate + shield ring; 180 shield over 520 HP) | heavy AoE slam (28 dmg, 145 u radius) on the windup resolution | Wall-Slam bait into your own walls; dash i-frames through the slam; break the shield ring first (it soaks before HP) | **kill drops Power Cores** (Overdrive / ShieldCell / TeslaCharge, `02` §4.6) at the corpse — the specialist skirmish is self-funding | 

Render tells (`renderer.js` `LJ`): Pyro-Sawyer scale 1.15 with `#e25822`/`#ff4500` tint/aura; Shield-Harvester scale 1.5 with `#4a7089`/`#38b6ff`. Client kill-feed wit already carries `PyroSawyer`/`ShieldHarvester`/`harvester_slam` `CAUSE_VERB` entries.

---

## Part 3 — Boss Barks, Kill-Feed Wit & Clutch Comeback Moments

### 3.1 The Broadcast Contract

All server-broadcast lines travel as strings via the existing event-feed (`StepEvents` → client feed), 4–8 words, punchy, simple English + emoji (no localization wall). Selection is **deterministic**: each trigger site rolls `self.rng.next_range(0..N)` over its variant list — the golden hash covers it. Feed spam is capped at **1 boss line / 1.5 s**. The client renders each line in the kill/event feed with a speaker-colored prefix (🎩 rust-gold · 🔥 ember · 🌲 moss · ⚡ gold · ⚔️ steel · ❄️ ice-blue).

Separately (and never sharing strings with the server layer), the client composes **kill-feed wit** locally from the existing `killer/victim/cause` wire fields — zero protocol change, client-side PRNG only (presentational text, no determinism impact).

### 3.2 Boss phase & event barks (B-series, exact strings)

| ID | Trigger | Line |
| :--- | :--- | :--- |
| B1 | CEO spawns | 🎩 *"Quarterly targets won't hit themselves."* |
| B2 | CEO → Phase 2 | 🎩 *"Fine. We do this the hostile way."* |
| B3 | CEO dies | 🎩 *"Audit… this… later—" 💥* |
| B4 | Mega spawns | 🔥 *"THE GROVE BURNS WELL TONIGHT."* |
| B5 | Mega → Phase 2 | 🔥 *"FURNACE. OVERDRIVE. MORE HEAT."* |
| B6 | Axe haft shattered (3 parries) | 🔥 *"MY AXE! WHO TAUGHT YOU THAT?!"* |
| B7 | Mega dies | 🔥 *"…the oak… remembers…" 🌳💥* |
| B8 | Catastrophe begins | ⚡ *"WORLD FEVER CRITICAL. 30 SECONDS."* |
| B9 | Catastrophe averted | 🌲 *"The Grove breathes. You bought it time."* |
| B10 | Era Reset | 🌲 *"The fire came. Begin again, little ones."* |

### 3.3 Server-broadcast kill-feed banter (player-vs-boss moments, broadcast to all)

| Trigger | Lines (pick 1, deterministic roll) |
| :--- | :--- |
| A player **parries** the Mega's cleave | ⚔️ *"[name] PARRIED THE GIANT'S AXE."* · ⚔️ *"[name] just out-timed a titan."* |
| A player **slams the Mega into an Ancient** | 🌳 *"[name] fed the giant to the Oak."* · 🌳 *"The Sacred Oak thanks [name]."* |
| A player **knock-surfs** a shockwave | 🌊 *"[name] is surfing the shockwave."* · 🌊 *"[name] rode the wave. Cowabunga."* |
| A player's **drone-kill** pays out | 🎩 *"[name] audited a bribe-drone."* |
| A player is **caught siphoned** by a Bribe-Drone | 💸 *"[name] is being audited. Brutally."* |
| **Bribe-the-Watch** flips Officers | 🎩 *"The Watch has accepted a donation."* |
| A **Ley-Node is captured/planted** | ❄️ *"[name] seized a Cooling Ley-Node! −150 SMOKE."* · ❄️ *"[name] planted a Ley-Spring. The fever flinches."* |
| **Smog Tower destroyed** | 🏭 *"[name] toppled a Smog Tower. −60 SMOKE."* |
| **Rainshield** raised | ☂️ *"[name] raised a Rainshield."* |
| Underdog **Avenger pip** activates | ⚡ *"[name] has nothing left to lose."* |
| A player **steals a pollen cloud** at the last instant | 🌸 *"[name] stole that cloud. Cold."* |

### 3.4 Client-side kill-feed wit (the `CAUSE_VERB` layer)

Extends the existing `#kill-feed` / `hud._pushKillLine` pipeline (server still sends `killer/victim/cause`; the *wit* is client-side string selection keyed off `cause` — zero protocol change, `cause` already flows through).

| Field | Spec |
| :--- | :--- |
| **Cause → verb table** | Client map `CAUSE_VERB = { LaserSurf: "surfed a Police laser into", Domino: "dropped an oak on", WallSlam: "wall-slammed", Snare: "let the brambles have", Fever: "overcooked", Parry: "deflected fate onto", … }` with 2–3 variants each, picked by a *client-side* PRNG (not sim RNG — no determinism impact; it is presentational text). Example output: `🌿 SPROUT_X surfed a Police laser into Bramble_Y!` Unknown `cause` falls back to the current `"eliminated (cause)"` string — graceful for old events. |
| **XSS safety** | All names still pass through the existing `escapeHtml` in `hud.js` before `innerHTML` — the wit layer composes *after* escaping, template literals only around pre-escaped tokens. **Hard rule: the escape call stays between the wire and the DOM.** |
| **Chain callouts** | On a local-player **rank-up event** (B→A→S→SSS) a `feed-line notice-line` in `#40E0D0` (existing style) fires *locally only*: `✦ A-RANK — 4 distinct verbs, ×1.60`. On SSS the server broadcast already produces the map-wide line (capped 3/match) — the client just styles it gold. No new feed element, no geometry change; `#kill-feed`'s existing 6-line / 6 s cull is untouched. |
| **Anti-spam** | Wit lines only for *chained* kills (victim died to a cause in the verb table); plain kills keep the plain string. The feed stays readable at boss-wave chaos — wit is seasoning, volume stays constant. |

### 3.5 Clutch comeback moments (the curated highlight reel)

These are the moments the broadcast system exists to *manufacture and trumpet* — each is a designed, reachable, high-skill-or-high-courage swing worth 15%+ of a match's outcome, and each one is loud:

1. **The Last-Second Ley-Capture:** Catastrophe timer at 4 s, no nodes resolved, Temp pinned at 28.6 °C — one rooted, channeling, getting-shot-at Sprout finishes a node: −150 Carbon, escape line crossed, screen-wide flash, B9. The single biggest designed dopamine spike in the game.
2. **The Parry Chain:** three consecutive successful axe-parries on the Mega (B6) + stagger-slam into an Ancient = roughly 1,900 burst damage and a local cool-down, all from *reading decals*, not from gear. The mastery moment (Pillars 1 & 5).
3. **The Boss Delivery Payoff:** knock-surf the staggered Mega through a rival leader's turret line mid-Catastrophe — his Furnace *and* their base are now the same problem; kill-attribute share pays you for the chaos. The Pied-Piper's masterclass (Chain 5, `02` §3.6).
4. **The Bankrupt Rebuild:** raided to nothing during Smog Haze → vulture three salvage crates → Bloom window plants instant-Young trees → Temperate double-jackpot Stump → back in the match inside two events, without winning a fight. The comeback *path* is a designed route, not luck.
5. **The CEO's Own Barrage:** bait Phase-2 mortar rings so shells land on his escort Mechs — kill the escort via his ordnance, audit-paralysis root, 2× amp, dead CEO in one opening. Counter-knowledge as execution (Pillar 5).

---

## Part 4 — Diegetic HUD, Juice Choreography & 3-Second Onboarding

**Design law for this whole Part — the Zero-Overlap & Never-Obscure rule:**
> Every new HUD element must (a) occupy a bounding box with **zero collision** against the 9 gate-protected HUD elements at 1280×720 (`.bars`, `#controls-guide`, `.health-bars`, `#inventory-container`, `#side-box-container`, `#leaderboard-panel`, `#minimap-container`, `#menu-button`, `#account-badge`), (b) be `pointer-events: none` unless it is genuinely interactive, and (c) never occlude the Sprout or a 112 px radius around the screen-center crosshair. Juice is a spice, not a fog.

All pixel math below is derived from the *actual* computed layout of `client/style.css` at 1280×720, not from imagination. The verification table is §4.4.

### 4.1 Eco-Combo Badge — `#combo-badge` (bottom-right corner)

The visible tip of the hidden style layer (`02` §4.1): ranks `D → C → B → A → S → SSS`, shown only from **B upward** (the sim already computes `chain_count` / multiplier; D and C are deliberately invisible so a casual's two chops never light anything up — Hard Invariant G7, "mastery is invisible until it detonates").

| Field | Spec |
| :--- | :--- |
| **DOM** | One `<div id="combo-badge" class="combo-badge hidden">` appended after `#minimap-container` in `index.html`. Children: `<span class="combo-rank">` (the letter), `<span class="combo-mult">` (live `×2.20`), `<div class="combo-timer">` (2 px draining bar, 6.0 s chain window, driven from the snapshot combo field each frame — no interpolation guessing). |
| **Geometry (1280×720)** | `position: absolute; right: 190px; bottom: 10px; width: 140px; height: 44px;` → rect `x 950..1090, y 666..710`. This is the only HUD quadrant with no existing element: the minimap begins at `x ≥ 1103`, the hotbar ends at `x ≤ 810` (see §4.4). |
| **Fades in "sleekly"** | `B`: opacity `0 → 0.92` over 300 ms with `translateY(8px → 0)` ease-out and a single soft blip (`_osc("sine", 660→880, 0.12s, 0.06)`, −6 dB under the SFX level — matching the A-rank chime spec in `02` §4.1). Rank *upgrades* (B→A→S→SSS) replay the slide with a rank-tinted flash; rank *decay* to B stays put; window expiry fades out over 250 ms and removes the element from layout (`visibility:hidden`, keeps the box reserved so it never reflows neighbors). |
| **Rank styling** | `B` bronze `#cd7f32` · `A` silver `#d9dde6` · `S` gold `#ffd700` + one rotating 4-pointed sparkle · `SSS` ember `#ff7b25` with a 0.8 s double-pulse loop and the emerald feet-ring on the Sprout rendered in canvas, not DOM. All badges share the existing HUD skin: `background: hsla(0,0%,0%,0.68)`, 1 px `rgba(255,255,255,0.25)` border, `border-radius: 10px`, `#ffd700` rank glyph, peachpuff multiplier text — visually a native sibling of `.credits-pill` / `.feed-line`, not a new UI language. |
| **Interaction** | `pointer-events: none` entirely (ranks are read-only). On `SSS` only: 1 px gold border "breathe" (`box-shadow` pulse `0 0 10px rgba(255,215,0,0.35)`) — the self-endangering tell (Pillar 5) that pairs with the kill-feed broadcast. |
| **Data source** | Server-authoritative combo rank as 1 byte in the local player's snapshot. The client never computes rank — it only *performs* it. Anti-cheat intact. |

**Hidden at D/C — rationale:** the badge appearing at all *is* the reward for the third distinct verb. Below B the multiplier still silently applies to XP/credit ticks, so the discovery moment is: *"wait, why did that harvest give 130%?"* → next chain lights the badge. Discovery, not instruction.

### 4.2 Active Relic Slot — `#relic-slot` (beside the health/XP cluster)

Leshy's Curiosities (Loop 3, 1-slot relics) need exactly one always-visible home so a player *never forgets they are carrying a cursed bargain* (Pillar 5's visible-tell law).

| Field | Spec |
| :--- | :--- |
| **DOM** | `<div id="relic-slot" class="relic-slot hidden" data-tip="...">` with one 36×36 inner `<div class="relic-icon">` (a crisp hand-authored SVG per relic, drawn to the same 64×64 viewBox grid the hotbar icons use), a 16×16 rarity pip (silver / gold-violet / ember, matching Loop 3 rarity glows), and a 12×10 `G` hotkey badge in the existing `.hotkey-badge` style. |
| **Geometry (1280×720)** | `position: absolute; left: 302px; bottom: 66px; width: 36px; height: 36px;` → rect `x 302..338, y 618..654`. Sits flush right of the `.health-bars` block (which ends at `x = 10 + 280 = 290`), aligned with the XP bar's vertical band. The bottom offset of 66 px keeps it above the hotbar's hover-scale bloom (slots scale `1.2` on hover → a hovered slot 1 grows ~7 px; `y 618` top edge clears it by > 40 px; horizontally it is 130 px left of the hotbar's first slot at `x ≈ 470`). |
| **States** | **Empty:** hidden (no ghost slot — the slot's *absence* is diegetic: you don't know you can hold a relic until one drops, another discovery beat). **Carrying:** slides in (`translateX(-6px → 0)`, 200 ms) with the relic icon and a rarity-glow `box-shadow`. **Cursed carrying:** the pip gains a slow red thread animation (a 1 px `#ff4757` line animating around the border — the Koschei needle tell); the curse is legible at a glance without reading anything. |
| **Hover tooltip** | Reuse the exact `data-tip` CSS pattern proven on `.small-image-container[data-tip]::after` (right-side anchored, `hsla(0,0%,0%,0.92)` panel, `0.68rem` text, 150 ms delayed fade). Content: relic name, one-line rule-bend, and — for cursed relics — the bargain price in ember-red plus `Break: hold G 2.0s`. |
| **Keybind `[G]`** | Tap `G` → instant drop (non-cursed): icon ejects with a small world-space arc to the player's feet (canvas particle, not DOM). **Hold `G` 2.0 s → "Break the Bargain"** on cursed relics (Loop 3 §1.0 contract): the badge fills a radial sweep overlay over 36×36 (conic-gradient mask), the player is rooted server-side, any damage interrupts (sweep resets with a glass-crack SFX). The shipped controls-guide line reads "`G` Relic" (`hud.js` `CONTROLS_LINE`); the input binder keeps `Q` as a spec alias (tap = `drop_relic`, hold 2.0 s = `break_bargain` — both `KeyQ` and `KeyG` drive the same channel, per `main.js`). Truncation guard: if the guide's `scrollWidth` exceeds its `max-width` the label drops to a compact form, tested in the HUD-overlap audit. |
| **Interaction** | `pointer-events: auto` on the icon only (tooltip + click-to-drop equivalent of `G`). Nothing else. |

### 4.3 Almanac & Relic Discovery Toast — `#discovery-toast` (top-center, non-blocking)

When any of the 60 Almanac entries (Loop 3) or a relic first enters a player's possession, Leshy "writes it down."

| Field | Spec |
| :--- | :--- |
| **DOM** | `<div id="discovery-toast" class="discovery-toast hidden">` containing an entry-type glyph (📖 Almanac / 🪶 relic), a `<b>` name, and a one-line flavor quip in Leshy's dry voice (e.g. *"Zhar-Ptitsa's feather. The fire remembers you."*). |
| **Geometry (1280×720)** | `position: absolute; top: 138px; left: 50%; transform: translateX(-50%); width: min(420px, 40vw); pointer-events: none;` → rect ≈ `x 430..850, y 138..172`. This is the **only** horizontal band between `#climate-banner` (ends `y ≈ 132`) and open canvas: `#controls-guide` (y 8..~55) and `#boss-hp-banner` (y 47..~88) both sit above; `#kill-feed` lives at `left: 12px` with `max-width: 22rem` → `x ≤ 364`, so the centered toast never touches it. |
| **Animation** | Slide-down `translateY(-12px → 0)` + fade over 200 ms ease-out; holds **3.0 s exactly**; fades 300 ms. **Queue, never stack:** if a second discovery fires mid-toast it is queued and shown next (max queue 3, overflow silently dropped — a triple cryptid encounter must not spam). The toast timer is *wall-clock*, not sim-tick, so a 2-second client hitch cannot eat the discovery. |
| **Tone rule** | Never gamey-nagging: no "+10 XP for finding!" text, no progress bar, no "7/60 entries" counter. Just Leshy's quill. The *Almanac itself* (menu modal tab) holds the counters; the toast is pure flavor + curiosity bait. |
| **pointer-events** | `none` — mandated. The toast can visually pass over nothing interactive (the band is empty), and even mid-slide it cannot swallow a click. |

### 4.4 Zero-Overlap Verification Table (1280×720, from `style.css` computed values)

Existing protected rects (measured): `.bars` x 10..320, y 8..~130 · `#controls-guide` x ~370..910, y 8..~55 · `.health-bars` x 10..290, y ~590..710 · `#inventory-container` x ~470..810, y ~630..~710 · `#side-box-container` right edge strip x ~1240..1280 (closed) / panel x ~980..1280, y 272..~540 (open) · `#leaderboard-panel` x 1065..1270, y 54..262 · `#minimap-container` x 1103..1268, y 545..710 · `#menu-button` x 1230..1270, y 8..48 · `#account-badge` x ~1070..1222, y 14..~32.

**As-built hotbar geometry (supplemental):** the bottom-center hotbar grew **SKILL** (`Space`) and **POWER** (`[R]` Secondary Power) slots alongside the 5 build slots — **7 × 56 px slots + 4 px gaps = 416 px** in the *same reserved 416 px footprint* as the legacy 5-slot bar (per the `client/style.css` hotbar comment: x 432..848 at 1280×720, x 296..712 at 1024×768), so all 12 harness-audited selectors keep zero overlap at both viewports. The controls-guide line reads: `WASD · Shift Sprint · Click/E Chop · 1–5 Build · Space Skill · R Power · G Relic · B Store`.

| New element | Rect | Nearest protected neighbor (gap) | Overlap |
| :--- | :--- | :--- | :--- |
| `#combo-badge` | x 950..1090, y 666..710 | minimap x 1103 (gap 13 px); hotbar x ≤ 810 (gap 140 px) | **none** |
| `#relic-slot` | x 302..338, y 618..654 | health-bars x ≤ 290 (gap 12 px); hotbar x ≥ 470 (gap 132 px) | **none** |
| `#discovery-toast` | x 430..850, y 138..172 | climate-banner y ≤ ~132 (gap 6 px, transient banner); kill-feed x ≤ 364 (gap 66 px) | **none** |
| kill-feed wit | reuses `#kill-feed` rect | unchanged | **none** |

**Runtime guard:** add the three new IDs to the playtest harness HUD audit list so the gate asserts these boxes *stay* clear after implementation (the gate already measures the 9 protected elements; this makes it 12). **As-built confirmation:** the harness audits all 12 selectors at both 1280×720 and 1024×768 (`client/style.css` header documents "all 12 harness-audited HUD selectors").

### 4.5 Tactile Hit-Stop, Screen Shake & Camera Juice Choreography

The client already owns a pooled `ParticleSystem` with `triggerShake(intensity, duration)` + decaying `shakeOffset()`, `renderer.draw(state, particles, shake)` applying camera-space shake, and an `AudioEngine` with master gain + `-14 dB / 6:1` compressor. This section choreographs them into one **`JuiceDirector`** (a small module in `client/js/` that `main.js` calls with event payloads) so effects stack coherently instead of fighting.

**Master law — hit-stop is client-side only.** The sim never pauses (30 TPS determinism, netcode prediction untouched). Hit-stop freezes *visual time*: the interpolation clock, particle `update(dt)`, and floating-text ascent receive `dt × 0.0` for N frames while the WebSocket snapshot buffer keeps filling — resume interpolates smoothly across the freeze (rubber-band telemetry invariant `postStopSlidebackPx ≤ 6.0` re-verified: frozen render + buffered snapshots resume with ≤ 1 frame of catch-up; this is the same prediction/interpolation path the gate already measures, so it is provable, not hopeful).

#### 4.5.1 The Event Choreography Table (all values at 60 FPS render)

| Event | Hit-stop | Camera punch | Flash / chromatic | Audio duck | Particles |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Axe-Parry connect** (`02` §2.2) | **3 frames** (50 ms) | directional punch: 6 px *toward* the deflected projectile's origin (not radial — reads as "you threw it back") | 1-frame white flash on the deflect point only (24 px radial `rgba(255,255,255,0.9)`), no chromatic | master duck to `0.22` for 80 ms; parry "ting" rides the duck (2 harmonics `1320 Hz` + `1980 Hz`, 60 ms, so the *silence frames the ring*) | 8 `spark` + 1 ring |
| **Wall-Slam crit** (impact ≥ 240 u/s, `02` §2.3) | **4 frames** (66 ms) | 8 px directional punch along the victim's final velocity vector + existing `triggerShake(7, 0.25)` layered after | 2-frame `#ffd700`→transparent vignette pulse on the impact tile + 2 px RGB split (emulate chromatic by re-drawing the Sprout sprite thrice with `globalCompositeOperation: "lighter"` offset ±2 px in red/cyan, only on the slammed entity) | duck to `0.25` for 100 ms with a single low `thud` (sine 80→40 Hz, 120 ms) | 12 `wood`/`spark` burst, dust ring |
| **Domino Timber crush** (trunk lands on entity, `02` §2.4) | **2 frames** (33 ms) *per hop*, max 2 hit-stops per chain (a 6-tree domino must stay fluid, not strobe) | escalating: hop 1 = `triggerShake(4, 0.15)`, hop 2+ = `triggerShake(7, 0.22)` with vertical bias (the world feels it drop) | 1-frame darkening (`rgba(0,0,0,0.25)` full-canvas, 16 ms — the forest flinches) | *no* duck (rhythm matters more than crunch here); instead pitch-drop the existing chop cue −300 Hz per hop | `leaf` + `wood` bursts at each crush point, trailing the fall line |
| **Combo rank-up (B→A→S→SSS)** | none (ranks never steal control) | none | SSS only: 1-frame gold border flash on `#combo-badge` (DOM, not canvas) | A: soft chime −6 dB (already specified, `02` §4.1); SSS: chime + short 150 ms duck to `0.35` for the broadcast beat | S: emerald feet-ring (canvas); SSS: 16 `spark` spiral |
| **Boss first-hit / phase** | 3 frames | `triggerShake(10, 0.5)` (existing boss_alert path) | 1-frame red edge vignette | duck to `0.20` for 200 ms under the existing boss horn | existing burst |
| **Relic pickup / Bargain-Break** | 2 frames on break only | none (the player is still rooted; the camera must not lie about movement) | break: 1-frame shatter-glass white + 6 shard particles | pickup: rarity-tuned arpeggio (Rare 2-note, Epic 3-note, Legendary 4-note, each +1 semitone stack — the *sound* teaches rarity); break: glass noise burst through the existing `_noise` helper | gold floating text per `LORE.md` §3 shared juice (Loop 3 §1.0) |

**Why 2–4 frames and not more:** at 60 FPS, 3 frames = 50 ms — below the conscious perception threshold (~70 ms) but above the "did the world skip?" threshold (~30 ms). That window is what reads as *crunch*. 5+ frames on parries would start eating real input timing (a parry chain of 2 within 300 ms would eat 10 frames of reaction time and *punish* mastery — the opposite of the design intent). The 2/3/4 split also creates a tactile hierarchy: parry (precision) < slam (power) — players can *feel the difference* between techs without reading anything.

#### 4.5.2 Stacking & budget rules (the "without ever obscuring" contract)

1. **One hit-stop at a time.** The `JuiceDirector` keeps a single `freezeFrames` counter: a new event during a freeze adds *at most* `+1` frame (co-occurrence like Parry→instant Slam chains get 4 frames total, not 7). A hard cap of **4 frames per 300 ms rolling window** — bosses slamming during acid rain cannot strobe the client.
2. **Screen-center exemption.** All chromatic/flash overlays are exempted from a 112 px radius around the rendered player position (clipped via canvas `save/clip` on the punch rect): your own Sprout stays pixel-crisp during your own combos. This is the literal implementation of "crunchy without ever obscuring gameplay."
3. **Shake budget.** Total concurrent shake amplitude (existing `triggerShake` takes max-intensity; extend it to also *sum* amplitudes up to a 12 px clamp with the directional punch applied additively in `renderer.draw`). The existing decay curve stays. 12 px at 64 px/tile is < 0.2 tiles — readable grid, felt impact.
4. **Audio duck discipline.** Ducking never goes below `0.20` master (the ambient pad at `0.05` stays audible — silence would read as a bug), never lasts > 200 ms, and the compressor (already `-14 dB/6:1`) guarantees the post-duck SFX tail doesn't spike. Duck ramps use the same `linearRampToValueAtTime` pattern as `_startAmbient` — no zipper noise.
5. **Accessibility escape hatch.** A `Reduced Juice` toggle (persisted `localStorage`) halves hit-stop (1/2 frames), clamps shake to 4 px, disables chromatic splits, keeps rank chimes — motion-sensitive players keep *all* information, lose only the violence.

#### 4.5.3 Camera punch implementation note (directional, additive)

Current `shakeOffset()` is symmetric random. The `JuiceDirector` adds `punch = {x, y, life}` — a fixed directional offset decaying `life: 0.3 → 0` over 180 ms with `easeOutCubic`, added to the shake vector in `renderer.draw`'s camera translate. Direction = normalized vector from player toward the event (parry: toward projectile origin; slam: along victim velocity; domino: downward bias). Cost: 2 additions per frame. The interpolation module is untouched (punch is render-space only — `[NETCODE_BUG]` invariant safe by construction).

### 4.6 3-Second Onboarding Meets Secret Depth

#### 4.6.1 The intro card stays ultra-minimal (the existing `intro.js` contract is law)

`client/js/intro.js` already achieves the 3-second promise: one card, 3 steps, dismisses on the *first meaningful keystroke without swallowing it* (no `stopPropagation`/`preventDefault` — the WASD press that closes the card also moves the Sprout). **No additions to the card.** No "press G for relics," no combo tutorial, no chain diagrams. The moment the card lists a secret, it stops being secret (Pillar 5: mastery is invisible until it detonates — the onboarding must not detonate it early).

The only permitted edit: the step-1 line's existing `[?] STUMPS` teaser already sells the mystery; keep it. The card remains one screen of "chop → build → survive," ≤ 10 s auto-dismiss, `localStorage` once-per-browser.

#### 4.6.2 Environmental cues that invite experimentation (post-dismissal, all world-space)

The invite is *staged* by playtime, all diegetic, all optional:

| Cue | Trigger | What it whispers |
| :--- | :--- | :--- |
| **Floating "PERFECT!" chime** | First Axe-Parry / first perfect plant-buffer resolving inside its 6-frame window — on *success*, never before | A gold `addFloatingText("PERFECT!", "#ffd700")` at 1.2× scale + a single 880→1320 Hz two-note sparkle, ducked mix slot. The player did a thing they didn't know was a thing; the game *noted it*, explained nothing. That gap is the curiosity engine. Frequency cap: first 5 per match, then it fades to a subtler "+" tick — reward novelty, not grind. |
| **Glowing ley-lines** | TECH-1 solar grid aura renders as a faint blue-white pulse along the actual aura path, brightness +50% for the 3 s after a chain verb lands near it | "The ground itself is a mechanic." Veterans read it as the snare-reveal ping it is; new players read it as "the forest has wires?" — both correct. |
| **Golden relic pulses** | A ground-dropped relic emits a slow 1.6 s golden pulse ring (visible ~9 tiles, minimap ping on first drop only) | The *absence* of instruction is the hook: no tooltip on the ground item, no "press E to pick up" prompt — the player walks over it, the `#relic-slot` slides in, the discovery toast quips, and the tooltip tells them what they just did. Pick up first, understand second — Baba Yaga's door-opening etiquette. |
| **Almanac ambient marks** | Stump mystery jackpots / cryptid encounters already produce their own stagecraft (Loop 3); the client adds one shared tell — a single feather-shaped sparkle in the corner of the kill-feed notice line | The Almanac's presence is *felt* (things get written down) before it is *found* (menu tab). Opening the Almanac tab is always the player's idea. |

#### 4.6.3 Depth reveal ladder (why this works)

1. **0–3 s:** card → WASD → moving. Done.
2. **3 s–3 min:** "PERFECT!" chimes and gold harvest numbers feel *slightly* better than expected; the player assumes luck.
3. **3–15 min:** the combo badge fades in at B once. The player notices a letter in the corner they've never seen. They experiment. The 6 s window and distinct-verb rule make spam fail and variety win — the *system teaches itself*.
4. **15 min+:** a relic drop, a discovery toast, the Almanac tab, the feet-ring at S, the SSS broadcast with a bounty doubling. Every layer was visible from minute one; none was *explained*. The 3-second onboarding and the 50-hour mastery share one screen because the depth was never hidden *behind* UI — only behind *verbs*.

**Onboarding invariant:** no tutorial ever re-appears — the `INTRO_SEEN_KEY` logic stays, and the environmental cues are rate-capped so a returning veteran's screen isn't re-lit with chimes they've outgrown.

### 4.7 Spatial audio & proximity-scaled juice — supplemental, as-built

**Status: shipped.** Every world-anchored cue and juice effect scales with distance from the local player, so a firefight three screens away reads as ambient weather instead of a strobe:

- **Spatialized audio:** `GameEventDto::SoundCue` carries an optional `{x, y}` world position ("Optional world position for spatialized/panned playback", `crates/protocol`). `client/js/audio.js` maintains a listener position (`listenerX/listenerY`, updated from the local Sprout each frame) and routes every positioned cue through a per-cue gain/pan chain (`_spatialOut`): distance attenuation plus stereo pan (`±0.85` clamp, panned by `(x − listenerX)/680`). Cues without a position fall back to the plain master path.
- **Proximity-scaled visuals:** `main.js` applies camera-proximity falloff (`_proximity(x, y, maxDist)`, smoothstep) to particle bursts, directional punches, screen shake, and boss-alert shake — full intensity within ~200 px of the camera, smoothstep to zero at 1300–1800 px (e.g. boss alert: `triggerShake(10 × (0.25 + 0.75 × prox), 0.5)`). Floating text and particle bursts for off-camera events are culled outright in `_gameEvent`.
- **Harness contract:** the playtest telemetry allowlists the cue names, so spatialization is verified by the same audio-cue coverage assertions (F3) rather than by ear.


---

## 5. Implementation Contract (for the Rust + client workers)

1. **`crates/sim/src/config.rs`** — one `BOSS_THEATRE_*` block: phase thresholds (`CEO_P2_HP_FRAC = 0.5`, `MEGA_P2_HP_FRAC = 0.4`), channel durations (`PHASE_CHANNEL_SECS = 2.0`), telegraph windows (`CLEAVE_TELEGRAPH_SECS = 1.0`, `PARRY_WINDOW_SECS = 0.3`, `MORTAR_DECAL_SECS = 1.2`), Ley-Node constants (`LEY_NODE_COUNT = 5`, `LEY_NODE_CARBON_RELIEF = 150.0`, `LEY_CHANNEL_SECS = 3.0`), Bark-table line lists (exact strings, §3.2–3.3).
2. **`entities.rs`** — `phase: u8`, `phase_channel: Option<f32>`, `staggered_ticks: Option<u32>` on boss entities; `rainshield_until`, `avenger: bool` on Sprout; event-node flags on patch-class entities.
3. **`step.rs` / `ai_lumberjacks.rs`** — phase state machines keyed on existing HP thresholds (as-built: the phase machinery, barks, and fever pockets live in `crates/sim/src/boss_theatre.rs`, the fever micro-objective state in `crates/sim/src/living_world.rs`, both ticked from `step.rs`); all knock/parry resolution flows through the existing `moveBy` impulse path in `combat.rs` (never a bespoke shove); all spawns respect `WaveDirector::observe_count` (kill/removal paths decrement — AGENTS.md §5 invariant 4).
4. **`climate.rs`** — only *consumers* change: `relieve_carbon` already exists and is the sole mutation path for Ley-Nodes/Smog Towers/relay doubling. **No changes to the §2.4 formula, thresholds, or catastrophe timer semantics** (Hard Gate 2 + spec-tamper invariant).
5. **`lib.rs` `StepEvents`** — additive variants: `BossPhaseChange`, `BossBark { id }`, `TelegraphPainted { kind, pos, radius, fill_secs }` (client decals render from this — zero sim-side ground-object cost), `ParryLanded`, `LeyNodeCaptured`, `LeySpringPlanted`, `EraAverted`, `ComebackHighlight { kind, player }`. MessagePack + JSON round-trip tests per Hard Gate 1.
6. **Sim tests:** (a) phase transitions at exact HP; (b) parry window timing (0.3 s inclusive bounds, seeded input streams); (c) Ley-Node capture → `carbon == old − 150` clamped; (d) catastrophe relay double-count window; (e) golden determinism hash identical across two worlds; (f) `headless_bot_arena_3000_ticks` still < 2 s (boss theatre is O(1)/tick; decals are events, not entities).
7. **Client HTML/CSS** — `index.html`: add `#combo-badge`, `#relic-slot`, `#discovery-toast` (hidden by default) after `#minimap-container`. `style.css`: 3 blocks (~60 lines) + `.hotkey-badge` reuse in `#relic-slot`; zero changes to any of the 9 protected elements' geometry.
8. **Client logic** — `hud.js`: `CAUSE_VERB` wit map after `escapeHtml`; combo badge + toast lifecycle methods on the HUD class; `G` (spec alias `Q`) in the input binder (`main.js _keyDown` — tap vs hold 2.0 s with the radial sweep), plus the `[R]`/POWER-slot secondary-power input (`useSecondaryPower` → `net.sendUseSecondaryPower(cursor)`, wired to `hud.onUseSecondaryPower`). `particles.js`: directional `punch` in `shakeOffset()` (additive, 12 px clamp) — existing API unchanged. New `client/js/juice.js` (~120 lines): `JuiceDirector` (freeze-frames budget, punch routing, duck envelope, reduced-juice toggle). `renderer.js`: hit-stop `dt` freeze plumbing + center-exemption clip + chromatic triple-draw helper. All client modules pass `node --check` (Hard Gate 4).
9. **Client effects (`client/js/effects.js`, `feed.js`)** — decal renderer (cone/ring/diamond from `TelegraphPainted`), segmented boss bars, phase-channel invuln shimmer, bark/banter feed with 1.5 s rate cap, Catastrophe relay meter, Ley-Node beacons. All juice obeys the 60 FPS renderer budget (decals are canvas shapes, not DOM).
10. **Audio (`client/js/audio.js`)** — whetstone *shiiing* (filtered noise sweep), cash-register *ka-ching* (two square blips), furnace roar (lowpassed sawtooth stack), klaxon→flash-cool cadence for B8→B9, the petal-pad for Gaia Bloom entrance, and the three Sister-voice upgrade chimes (GROVE warm sine major-third / LAW crisp whistle-fifth / TECH rising synth arpeggio, §1.6). Synthesized; no new asset files required.
11. **`scripts/playtest-harness.mjs`** — add the 3 new IDs to the HUD overlap audit list (§4.4); they must assert empty at 1280×720. Playtest gate re-run required before any commit (project invariant).

**Out of scope, explicitly:** no new player verbs, no new HUD elements outside the boss bar + relay meter + the three §4.1–4.3 elements + feed, no `DESIGN.md`/`SPEC.md` edits (all numbers above are additive constants, not spec changes), no non-deterministic timers (all sim state is ticked in `step.rs`, no threads), no rendering of Perun.

**Residual risks:**

- The combo-rank byte and relic snapshot fields depend on Loop 2/3 server work landing first — all client pieces here degrade gracefully (badge/toast simply never fire) if wired before the sim emits the events.
- The `G`/`Q` guide-label truncation guard needs one manual `scrollWidth` check in the harness.
- Boss contribution-share payout (§2.3.5) requires damage attribution in the kill path; if the attribution patch lands late, the Mega payout falls back to last-hit until it does (graceful, no silent behavior change).
