# Loop 4 Scratch — Lukomorye's Last Grove: The Lore Codex

**Project:** Green Tech 2: Eco-Wars (*Lukomorye's Last Grove*)
**Phase:** Loop 4 (Deep Lore, Theatrical Bosses, Environmental Narrative) — scratch input for `04-LORE-EVENTS-AND-JUICE.md`
**Status:** Draft
**Feeds:** Pillar 4 (Living Collectibles), Pillar 3 (Thermostat Warfare), the client's codex/tooltip/event-feed copy, and the shop's cosmetics naming.
**Reads as prerequisites:** `LORE.md` (all), `01-DIAGNOSIS-AND-PILLARS.md` §2–3, Loop 3 scratch (`loop3_cryptids_and_almanac.md` — the Twelve Cryptids, Baba Yaga's Hut, the Almanac).
**Hard rule inherited from `LORE.md`:** this document is **display copy and narrative architecture only**. No code identifier, protocol field, entity ID, or numeric constant changes. Where this doc maps lore onto a mechanic, the mechanic already exists.

---

## 0. The Voice of Lukomorye (style bible for every line of copy)

Lukomorye speaks in one register: **a village grandmother telling you a bedtime story she clearly enjoys too much.** Rules for all client copy:

1. **Warm, then sharp.** Every sweet line ends with a teeth-closing clause. *"The forest forgives the axe. Not the fire."*
2. **Deadpan about death.** Nobody in this universe is horrified. Everyone is *amused*. Koschei is a landlord. Catastrophe is an audit.
3. **Personify everything.** Trees have opinions. Smoke has a boss. The weather has moods and a lawyer.
4. **Never explain, only imply.** Codex entries are rumors, not Wikipedia. The player assembles the horror themselves.
5. **Emojis are part of the canon** (per the LORE.md rename table) — they're the folk-art woodcut of this universe.

Tone calibration examples (do / don't):
- ✅ *"Leshy murmurs: the forest remembers."* — ✅ *"A feather of the Firebird drifts down…"*
- ❌ *"You are an eco-warrior fighting climate change!"* — the word "eco-warrior" appears nowhere in Lukomorye. You are a *leshonok*. You are literally a leaf on legs. Nobody here says "sustainability"; they say *"the forest remembers."*

---

## 1. The Cosmic Conflict — *The Ledger and the Grove*

> **One sentence, for the back of the box:**
> *Koschei the Deathless cannot be killed — only bankrupted — and Lukomorye is the last forest that refuses to be his receipt.*

### 1.1 The Great Ledger vs. The Great Chain

Before anything else existed, there were two bookkeeping systems.

**Koschei's is the Ledger.** Everything that burns can be counted; everything counted can be owed. The Iron-Tooth Guild is not an army of rage — it is an army of *invoices*. Smoke (the Carbon meter) is not pollution in their theology; it is **currency being minted**. Every tree that burns is a line item. Every degree of World Fever is compound interest. Koschei's death hides in a needle in an egg in a duck, so the Guild's core doctrine is simple: **that which cannot be killed must be paid.** Lukomorye's trees are, in Guild accounting, *unrealized gains* — a forest is a number that hasn't been converted yet, and nothing offends a merchant-king like an unconverted number.

**Leshy's is the Chain.** The golden chain of Pushkin's oak — wound widdershins around the Sacred Oak at Lukomorye's heart, tethering sky to soil. The chain is not a weapon; it is a **promise kept for a thousand years**: the sky stays up, the roots stay down, and everything between belongs to itself. The chain does not count. The chain *remembers*. Every tree is a link. Every Sprout is a knot Leshy tied himself.

The war, then, is not fire versus forest. It is **arithmetic versus memory.** Koschei converts; Leshy remembers. The Smoke meter (0–1000) is the sound of the Ledger winning; the Golden Acorn economy (⚡) is memory learning to fight back in the only language merchants understand — *money they cannot tax.*

### 1.2 The Four Powers (and why only two of them are fighting)

#### 🌳 Leshy's Fading Oak — *the Ally who is dying on schedule*
The guardian is fading *because* the chain is heavy and he is the only one holding it. As Smoke rises, Leshy shrinks: the folklore canon says his belt is always on the wrong side, his shadow doesn't match his body, and he grows *taller than the trees when the forest is healthy and smaller than grass when it dies.* Lukomorye renders this literally — **Leshy's effective presence is the Fever meter.** Gaia Bloom (≤ 16.5°C) is Leshy tall as a cathedral, walking the map to bless it; Catastrophe (≥ 28.5°C) is Leshy the size of a mushroom, too small to shout. The Sprouts exist because a dying god with no mouth left grows mouths instead. **He never speaks in full sentences except once per match** (see Leshy's Shadow, Loop 3 #10) — scarcity is what makes the one line land.

#### 🕯️ Koschei the Deathless & the Iron-Tooth Guild — *the Enemy who cannot be killed, only outlasted*
The Guild marches from beyond the fiery river (Smog Haze's horizon-glow is their furnaces). Its hierarchy is a company org chart, not a bestiary: Lumberjacks are contractors, Chainsaw Brutes are enforcers ("iron teeth" is the Guild's *dental plan*), Bulldozer Mechs are heavy equipment, the CEO Polluter is middle management with a quota, and the Mega-Lumberjack is the repo man for the whole forest. **Koschei himself never appears on the 200×200 map.** He is the off-map CEO: every boss drop of ⚡ credits is *payroll leaking* — the only way to hurt a deathless merchant is to make his wars unprofitable. Killing the Mega-Lumberjack drops global Carbon by 300 not because the giant was clean, but because **his contract stipulated severance in fire.**

#### 🏠 Baba Yaga's Scrapyard-Market — *the Neutral Party (fee applies)*
Baba Yaga does not fight for either side, because **both sides shop with her.** Her hut-on-chicken-legs patrols the map's quiet corners (Loop 3 cryptid #2), and her stumps (the harvestable `OvergrowthPatch` nodes) are her *lost & found bins* — which is why 25% of them contain a jackpot and why her trails (see §4.4) are the most reliable loot map in the game. Her epithet "with iron teeth" is a matter of legal dispute: she sold the Guild its iron teeth and insists this is slander-by-association. Her doctrine: **"Everyone is either a customer or a meal, and the difference is manners."** The hut's door only opens to the polite (≤ 1 curse, per Loop 3) — not morality, *customer vetting.* Golden Acorns are the one currency she hoards, which the codex never explains. (The reason: she's the one who keeps losing needles in ducks. Ask no questions.)

#### 🌊 Vodyanoy's Drowned Roots — *the Oppressed Third Party (water under the bridge, on fire)*
Beneath the Coastal Fringe lives the Vodyanoy — the old water-spirit with cat's eyes, a monkfish's grin, and pond-weed for a beard. His grievance: **the Guild's smoke drifts downstream.** Acid Rain is, to him, the Ledger dissolving into his bloodstream. He cannot march on anyone (he is water; water takes the shape of what contains it), so he *drowns his contribution into the roots*: the singing roots of §4.2 are his delegation, and the Rusalka (Loop 3 #3) is his agent on land. His one act of open war: whenever the Catastrophe's firestorm triggers the Meteor Crater (Loop 3 #8), the coastal water-line **rises one tile for the match** — the Vodyanoy pulling his blanket up before the fever. Flavor contract: **the water never forgives, but it does cool.** Every Acid Rain survival is, in canon, a transaction where the Vodyanoy pays you to suffer near him. (The Rusalka's Water-Silk reward is the receipt.)

#### ⚡ Perun's Storm — *the Weather Itself (displeased, currently drafting a response)*
Above everything, Perun the thunder-god — who, in the old canon, spent his whole war fighting the Serpent and splitting oaks — is watching a forest war where **nobody summoned him.** Perun does not fight in Lukomorye because neither side tithes him, and a god does not work pro bono. But his presence is the sky itself: every climate event is Perun *clearing his throat.* Gaia Bloom is him humming in approval; Smog Haze is him squinting at the horizon furnace-glow; the Catastrophe klaxon (28.5°C) is the moment Perun **files the paperwork**: the Meteor/Firestorm that ends the Era is, in canon, *a warning shot he will bill for later.* The client's audio bible should treat all thunder SFX as Perun's voice: he is the only character who is never seen and always heard. **Perun's Law** (codex flavor for the 30-second Emergency Cool-Down timer): *"Thunder is an estimate. The invoice is itemized."*

### 1.3 The Map of the War (who wants what, in one table)

| Power | Wants | Will never | In-game anchor |
| :--- | :--- | :--- | :--- |
| **Leshy 🌳** | The Chain to hold: Fever down, trees up | Fight directly (he's holding the sky) | Fever meter, Gaia Bloom, Sacred Oak center |
| **Koschei 🕯️** | The forest converted to smoke-ledger entries | Set foot on the map (why risk a needle?) | Guild waves, Smoke meter, boss bounty ⚡ |
| **Baba Yaga 🏠** | Fees from everyone, manners from all | Take a side (bad for business) | Hut circuit, Lucky Stumps, egg/duck trade |
| **Vodyanoy 🌊** | His water back, the smoke out | Leave the coast (shape of his container) | Rusalka, Acid Rain, crater flash-cooling |
| **Perun ⚡** | A tithe. One tithe. Anyone. | Act for free | Thunder SFX, Catastrophe meteor, all storms |

**The Sprouts' position (the player's codex summary):** you are the smallest party in a war between five creditors, and your superpower is that **nobody has a lien on you yet.**

---

## 2. Faction & Character Bios

*(Format: 1 epithet line, 3–5 sentence bio in the §0 voice, 1 signature quote, 1 "how players meet them" field tied to real mechanics.)*

### 2.1 🌳 Leshy — *"The Landlord of Leaves"*
**Role:** Guardian of Lukomorye; your father-figure, your employer, and a dying god's last staffing decision.
The shapeshifting forest lord with lichen for a beard and bark-colored skin, whose shadow never quite matches. He wears his belt on the wrong side and his sorrow on both. Leshy sired the Sprouts not from love alone but from *arithmetic of his own*: he cannot hold the chain and shepherd the wild, so he grew children instead of arms. He is fond of eggs and bread (canon), which the codex renders as the reason Lucky Stumps sometimes contain a full-heal blessing — *somebody left an offering.* His temper, when it exists, is a forest's temper: slow, patient, and arriving after you're dead.
**Signature quote (the one full sentence he says per match, via Leshy's Shadow):** *"Now you have seen yourself. Go gently."*
**How you meet him:** you never do. You meet his voice (event-feed murmur lines), his shadow (Loop 3 #10), and his moods (the Fever bar).

### 2.2 🕯️ Koschei the Deathless — *"The Creditor Who Cannot Die"*
**Role:** Off-map final boss; merchant-king; the reason "bosses drop credits" is the game's central irony.
A withered skeleton in merchant's silks whose death is a needle in an egg in a duck in a hare in a chest on an island — the world's first offshore account. He lusts for gold and smoke in that order, and he has never once been present for the consequences, which is the whole point of his organizational chart. The Guild is his firewall; the Fever is his balance sheet growing. The codex's cruelest joke, and the player's actual victory condition in every match: **you cannot kill Koschei, and you never see him — but every tree you plant is a debt he has to write off.**
**Signature quote (from a Guild contract, found on propaganda banners):** *"Terms and conditions apply. The terms are fire. The conditions are also fire."*
**How you meet him:** on the boss kill-feed, as the payer of every bounty. His name appears under every ⚡ drop like fine print.

### 2.3 🏠 Baba Yaga — *"The Proprietress of the Chicken-Legged Establishment"*
**Role:** Neutral merchant, fence, finder of lost things; the game's entire "mystery box" psychology given a house and legs.
Old woman, iron teeth (trademark disputed), hut that walks, fence of skulls that are — and this is the part the codex savors — **previous customers who read the fine print.** She is neither evil nor kind; she is *available.* The Scrapyard-Market is her stall: whatever the Guild burns, she buys as scrap; whatever the forest loses, she holds as found property, marked up 300%. Her hut's door opens only for the polite, which in her terms means the un-cursed — not because she hates curses, but because cursed customers are *pre-litigated*. She respects Leshy (old neighbors), loathes Koschei (competes in the soul-collateral business, does not tithe), ignores the Vodyanoy (bad credit), and is one of only two beings who know where the duck is. She won't say.
**Signature quote (hut knock event, if voice lines are ever added):** *"Prices are final. Patience is extra."*
**How you meet her:** her hut strolling past your base during Cool weather, her stumps glowing `?` in your favorite harvest route, her chicken-tracks (§4.4) crossing your minimap.

### 2.4 🎩 The CEO Polluter — *"The Tax-Collector of Smoke"*
**Role:** Recurring mid-boss (existing `CEO Polluter`); the mortal face of the immortal debt.
A magnate in a top hat the color of a bruise, who arrived at the Guild as a mortal accountant and discovered the fastest promotion in folklore: **make yourself the reason the number goes up.** He does not chop trees — chopping is labor and he is *management*; his ranged smog is essentially aggressive spreadsheet work. His golden throat-mask filters the very air he sells the right to pollute. The codex frames his 4-minute respawn timer as the punchline: even death is a quarterly event to this man. He summons Brutes at 50% HP because *that's what delegation is for.* When killed he drops Carbon by 180 and awards +300 ⚡ — the single largest "payroll leak" in the Guild, and proof of Koschei's one weakness: middle management that costs more than it burns.
**Signature quote (boss intro banner):** *"Nothing personal. Everything profitable. Mostly the trees."*
**How you meet him:** mid-acid-rain, top hat first, wading through your outer grove like a property inspection.

### 2.5 🔥 The Mega-Lumberjack — *"The Iron Giant"*
**Role:** World raid boss (existing `Mega-Lumberjack`); the Guild's final asset; grief given gears.
The repo man of the whole forest — a forty-foot iron colossus with a cleaver the size of a chapel door and a flame trail for a signature. The codex's telling: it is not a machine, it is **the sum of every axe swing the Guild ever paid for, forged into one silhouette when the Fever ran hot enough to make iron ambitious.** It appears only above 26.0°C because iron that large needs a fevered world to soften the ground under it. It has no face; the top-center boss health bar is the only expression it will ever have. Killing it drops Carbon by 300 and pays +600 ⚡ — the Guild's *severance clause* — and the codex adds the dark garnish: somewhere, Koschei files the loss and simply re-folds it into next match's budget. **You do not defeat the Iron Giant. You make it expensive.**
**Signature quote (there is none; the siren is the quote).** Codex entry: *"It does not hate the forest. Hating would require opinions. It only repossesses."*
**How you meet him:** a crimson warning pulse, a server-wide siren, and the horizon getting up.

### 2.6 🌸 The Three Sisters of the Canopy — *"GROVE, LAW, and TECH"*
**Role:** The diegetic authors of the 3×3 Tech Tree — the side-box is not a menu, it is **a consultation with three immortal sisters** who argue about how to save the world.
They live in the canopy of the Sacred Oak and are the last thing Leshy grew before the Sprouts: three advisors, three doctrines, one shared diagnosis. They are why the side-box's three rows have *voices*. Codex contract: **each pip purchased is one sister persuading you** — the client should eventually hear their sibling rivalry in the upgrade chimes and tooltip copy (GROVE's chime is warm, LAW's is a crisp whistle, TECH's is a rising synth arpeggio).

- **🌱 GROVE, the Eldest — "The Sister of Root and Patience."** She believes the war is won the way a forest wins: **slowly, and then all at once.** Her doctrine is deep roots, old trees, and letting the smoke hang itself. Her pips (Fast Saplings, Ancient World Tree, Golden Eco-Shrine) are her three arguments, each one a longer promise than the last. She distrusts TECH's toys and forgives LAW's violence, but privately thinks both are just *roots with anxiety.* Codex line: *"We were here before the fire had a name. We will be here after it forgets its own."*
- **🚓 LAW, the Middle Sister — "The Sister of the Watchful Green."** She believes a grove that cannot defend itself is just a fire with better manners. She organized the Police (re-skinned in tooltips as **Leshy's Watch / Grove Wardens**, per LORE.md's rename table) out of trees that got tired of being scenery. Her pips (Patrol Surge, SWAT Barracks, Eco-Ranger Outpost) escalate from neighborhood watch to *inquisition.* She loves GROVE but thinks patience is a luxury of the un-attacked, and she uses TECH's radios but never admits whose signal it is. Codex line: *"The forest forgives the axe. That is why the axe must also fear us."*
- **⚡ TECH, the Youngest — "The Sister of Sparks and Shortcuts."** The baby of the canopy, obsessed with one heresy: **maybe the forest should cheat.** Solar arrays, thorn-walls, seed artillery — her pips (Overcharged Grid, Poison Thorn Walls, Seed Mortar Artillery) are all natural things she taught to be *unnatural on purpose.* GROVE calls her inventions "roots with opinions"; LAW confiscates them; both secretly build them. She is the reason the tech-tree row glows like a circuit and the reason Leshy sighs at dinner. Codex line: *"Photosynthesis is free. So is theft. I merely combined the two."*

**The Three Sisters' shared codex entry (the side-box's tooltip-lore framing):** *"When the Fever climbs and the Guild marches, three sisters lean from the Sacred Oak and offer you nine ways to say 'no.' Choose which sister you want to disappoint."*

---

## 3. Codex Entries — Punchy Flavor Text

*(Format: `NAME — one line.` All copy fits the §0 voice: warm-then-sharp, deadpan about death, never explains. These are drop-in ready for tooltips, the Almanac, and the store modal.)*

### 3.1 The Five Hotbar Structures & Their Upgrades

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

### 3.2 The Nine Tech Tree Pips (each pip = one sister persuading you)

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

### 3.3 The Six Fever Events (Climate = mood; the bar is a mood ring)

- **🌸 Gaia Bloom** *(≤ 16.5°C)* — *Leshy, tall as a cathedral, walks the grove and blesses it. Trees grow 2× faster, harvests +50%, everyone heals. The forest is showing you what winning looks like. Memorize it.*
- **🌤️ Temperate** *(16.5–20.5°C)* — *The world, holding its breath. Historians will call this "the good part."*
- **🌫️ Smog Haze** *(20.5–23.5°C)* — *The Guild's furnaces on the horizon, billing by the lungful. Lumberjacks move +15% faster in it — smoke is their home air. Solar output −25%: even the sun resents paperwork.*
- **🌧️ Acid Rain** *(23.5–26.0°C)* — *The Vodyanoy's grievance, falling from the sky in green. Structures corrode 2 HP/s. Somewhere below, the old water-spirit is taking notes with a cat's-eye squint.*
- **🪓 Iron Giant Alert** *(26.0–28.5°C)* — *The siren. The horizon stands up. The Guild's final asset is collecting the forest, and it has brought six Brutes for carrying the small stuff.*
- **🔥 World Fever Catastrophe** *(≥ 28.5°C)* — *Thirty seconds before Perun files his complaint as a meteor. Cool the world or become a line item. The klaxon is not an alarm — it's an audit bell.*

### 3.4 Environmental Storytelling Props (the 200×200 map as a readable narrative)

*Design intent: the map already tells the war's history if you know how to read it. Each prop = one story, one glance, zero tutorial text. These are re-skins/tints of existing tiles and decorative nodes (per LORE.md's "pure visual re-skin" doctrine — no new entity types).*

- **🪵 Charred Stumps** *(Ashen Clearings, near old Guild raids)* — *Count the rings: each charred ring is a match Koschei considers settled. Some stumps still smoke gently, years later — the fire, like the Guild, files slowly.*
- **🎶 Singing Roots** *(waterline-adjacent groves; audible hum when within 6 tiles)* — *Roots that drank the Vodyanoy's water when it was still clean, and kept the taste. Stand close and you'll hear the coast arguing with itself. The Rusalka learned the tune first; that's the warning.*
- **🏴 Guild Propaganda Banners** *(iron-gray pennants on burned treelines: "SMOKE IS PROSPERITY," "YOUR FOREST IS AN ASSET IN TRANSIT," "ASK ABOUT OUR SEVERANCE PLAN")* — *Koschei's marketing department has never seen the front line and it shows. Chopping a banner drops 1 wood and, per the codex, "one lie."*
- **🐾 Chicken-Track Trails** *(wandering three-toed tracks crossing the map toward map-center; fresh tracks glow faintly gold)* — *Baba Yaga's hut passed through, and her stumps — the `?` glyph harvest nodes — cluster where the tracks pause. Old-timers follow the feet. The feet know where the lost luck was dropped.*
- **🍄 Leshy's Chair Rings** *(dark moss rings, 2-tile diameter, scattered in Deep Grove)* — *Where the guardian sat to rest between holdings of the chain. Saplings planted inside a ring grow with the golden `blessed` sparkle at triple the ambient rate (codex claim; actual 8% roll unchanged — the rings are a superstition, and superstitions keep farmers farming).*
- **🥚 The Duck's Ponds** *(small ponds with concentric ripples, no duck visible)* — *Somewhere in one of these, in a hare, in a chest, is a needle. Every pond on the map is therefore technically the most dangerous location in folklore. Enjoy the fishing.*
- **🕯️ Guild Toll Signs** *(rusted tin signs at burned clearings: "TOLL: 5 ⚡ — THE DEATHLESS THANK YOU FOR YOUR CUSTOM")* — *Left by Lumberjacks who thought they'd be stationed somewhere with better job security. The arrows point at nothing. The invoices point at you.*

---

## 4. Integration Notes (for Loop 5 / the client & audio workers)

1. **Codex delivery surface:** tooltip `title` attributes and the store modal's flavor column (already HTML-based, zero new client architecture); event-feed murmur lines (already specced in `LORE.md` §4); future Almanac (Loop 3) consumes §3 wholesale as entry bodies.
2. **Voice-per-branch audio chimes:** GROVE = warm sine major-third, LAW = crisp whistle-fifth, TECH = rising synth arpeggio — one voice per Sister, so pip purchases become *dialogue by sound* (audio bible note, `audio.js` existing synth engine).
3. **Perun-as-weather doctrine:** every thunder/klaxon SFX in the game is attributed to Perun in the codex even though no entity exists — the *absence* of a weather god entity is the lore. Do not render him.
4. **Vodyanoy's water-line rise** (§1.2) is the only new *visual* suggestion in this doc: a +1-tile coastal water tint shift for the remainder of a match post-Catastrophe-trigger, achievable as a client-side climate-tint layer tied to the existing event state — no sim change.
5. **Banner/toll-sign/stump props** are decorative tile tints and harvestable-node re-skins (LORE.md §1's doctrine: drop the art, keep the story). The `?` glyph on stumps already ships via the luck layer.
6. **Consistency guards:** the words "eco-warrior," "sustainability," and "climate change" never appear in client copy. The bar labels are SMOKE and FEVER (LORE.md rename table). Police copy says "Leshy's Watch / Grove Wardens" in tooltips only; sprites and code IDs untouched.

---

*Codex colophon (for the store modal's About box, because every scripture deserves a fine-print joke):*
*"Lukomorye's Last Grove is a work of folklore in progress. Any resemblance to actual deathless merchant-kings is a coincidence they will be invoicing us for. The duck is not available for comment."*
