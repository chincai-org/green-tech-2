// Leshy's Living Almanac (03 §5): 60-entry discovery book + 16 mastery
// trophies rendered inside the Green Tech 2 Hub modal (#store-modal tab),
// fed by `GET /api/almanac`. Riddle/tease text is pure client data — never
// mechanics, never numbers (03 §5.4 riddle contract). Procedural inline SVG
// icons only (C8: zero new binary assets).

// -- Shared wire-value -> display metadata tables --------------------------
// RelicId / TreeStrain / CryptidKind / HybridKind serialize as their bare
// variant names (crates/protocol snake-case-free unit enums).

export const RELICS = {
  HollowNeedle: { id: "relic_01", name: "Koschei's Hollow Needle", rarity: "Legendary", cursed: true, accent: "#6e3b1f", quip: "The needle hides in the egg, in the duck, in the hare. Carry it and the hare is you." },
  FirebirdFeather: { id: "relic_02", name: "Firebird Feather", rarity: "Legendary", cursed: true, accent: "#ff7b25", quip: "The fire remembers you. That is not a comfort." },
  LeshyCompass: { id: "relic_03", name: "Leshy's Compass", rarity: "Epic", cursed: false, accent: "#daa520", quip: "It points at what the forest misses most. Some days that is you." },
  EchoingAcorn: { id: "relic_04", name: "Echoing Acorn", rarity: "Rare", cursed: false, accent: "#4a7c2f", quip: "It falls twice. Plant it once and the forest hums along." },
  WitchToll: { id: "relic_05", name: "Witch's Toll", rarity: "Epic", cursed: true, accent: "#6e3b1f", quip: "Her gate has no fence, only a price. Everyone pays eventually." },
  HourglassBark: { id: "relic_06", name: "Hourglass Bark", rarity: "Rare", cursed: false, accent: "#4a3728", quip: "The sand rises. The tree does not explain itself." },
  BottledAcidCloud: { id: "relic_07", name: "Bottled Acid Cloud", rarity: "Rare", cursed: false, accent: "#7cfc00", quip: "A rainy day, kept in a bottle, waiting for a landlord." },
  ChainsawTooth: { id: "relic_08", name: "Overclocked Chainsaw Tooth", rarity: "Epic", cursed: true, accent: "#808080", quip: "It still hums the Guild's work song. In your pocket." },
  SingingBirchBark: { id: "relic_09", name: "Singing Birch Bark", rarity: "Rare", cursed: false, accent: "#e8f0e6", quip: "The birch choir accepts everyone. Rehearsals are endless." },
  UpsideDownAcorn: { id: "relic_10", name: "Upside-Down Acorn", rarity: "Epic", cursed: false, accent: "#9acd32", quip: "Its shadow falls the wrong way. So does its luck." },
  LightningJar: { id: "relic_11", name: "Perun's Lightning Jar", rarity: "Legendary", cursed: false, accent: "#cfe8ff", quip: "The thunder god has not noticed the missing tithe. He will." },
  VodyanoyMirror: { id: "relic_12", name: "Mirror of Vodyanoy", rarity: "Epic", cursed: true, accent: "#7fd4d9", quip: "It shows your reflection an instant late, on purpose." },
  YagaStupa: { id: "relic_13", name: "Yaga's Stupa", rarity: "Epic", cursed: false, accent: "#8a5a2b", quip: "Grinds what you feed it. Feed it wisely." },
  HearthDebt: { id: "relic_14", name: "Domovoi's Hearth-Debt", rarity: "Epic", cursed: true, accent: "#ff4500", quip: "The little housekeeper keeps accounts. Warmth, billed by the hour." },
  SilkRibbon: { id: "relic_15", name: "Rusalka's Silk Ribbon", rarity: "Epic", cursed: true, accent: "#7fd4d9", quip: "It was a gift. From her, that is a threat with lace on it." },
  MidnightFern: { id: "relic_16", name: "Kupala's Midnight Fern", rarity: "Legendary", cursed: true, accent: "#5d2a6b", quip: "It blooms once a year, at the hour nobody names. You now carry that hour." },
};

export const STRAINS = {
  IronbarkOak: { id: "strain_01", name: "Ironbark Oak", tease: "A tree that learned the Guild's metallurgy. It rings when it rains." },
  GaiaCherry: { id: "strain_02", name: "Gaia Blossom Cherry", tease: "The petals fall upward when the grove is happy. Watch which way they go." },
  GoldenGinkgo: { id: "strain_03", name: "Golden Ginkgo", tease: "Its leaves remember being coins. So does everyone who sees them." },
  BrambleThorn: { id: "strain_04", name: "Bramble-Thorn Sapling", tease: "It grips what stands too near. Some gardeners never sit down again." },
  VoltBirch: { id: "strain_05", name: "Volt-Birch", tease: "White bark, veins of storm. Do not shelter beneath it in temperamental weather." },
  SporeCapAsh: { id: "strain_06", name: "Spore-Cap Ash", tease: "Its dots count themselves in the dark. Nobody has heard it finish." },
  FrostPine: { id: "strain_07", name: "Frost-Pine", tease: "Winter, grown on purpose, in a tree. The cold is polite about it." },
  BloodAlder: { id: "strain_08", name: "Blood-Alder", tease: "The forest keeps a ledger too. This is one of its entries." },
  CharcoalBonsai: { id: "strain_09", name: "Koschei's Charcoal Bonsai", tease: "A little tree of soot and patience. The smoke never quite lands." },
  WeepingWillow: { id: "strain_10", name: "Weeping Willow of Rusalka", tease: "It grieves in green and reaches for water. Give it something worth mourning." },
};

export const CRYPTIDS = {
  ZharPtitsa: { id: "cryptid_01", name: "Zhar-Ptitsa (Firebird)", tease: "A golden animal that flees the swift and rests where things burned." },
  BabaYagaHut: { id: "cryptid_02", name: "Baba Yaga's Walking Hut", tease: "The door opens once per wanderer, and only for the lightly cursed." },
  Rusalka: { id: "cryptid_03", name: "The Rusalka", tease: "Her song drags. Cover breaks the pull." },
  KoscheiDuck: { id: "cryptid_04", name: "Koschei's Duck", tease: "It cannot resist golden bait, and it is never in the pond you checked." },
  Domovoi: { id: "cryptid_05", name: "The Domovoi", tease: "A tenant who grades your housekeeping. Leave the hearth tidy." },
  AlbinoStag: { id: "cryptid_06", name: "Albino Stag of Lukomorye", tease: "She hears everything but the patient." },
  BeetleSwarm: { id: "cryptid_07", name: "Golden Beetle Swarm", tease: "Herded by felled timber, crushed by touch. Do not grab, do not chop." },
  MeteorCrater: { id: "cryptid_08", name: "Meteorite Crater Seed", tease: "A seed waits at the crater's heart, and the sky bills you for the dig." },
  GhostSapling: { id: "cryptid_09", name: "Ghost Sapling", tease: "It shows itself only to those standing perfectly still." },
  LeshyShadow: { id: "cryptid_10", name: "Leshy's Shadow", tease: "Your own shape, worn by the forest, two beats behind you." },
  Sirin: { id: "cryptid_11", name: "Sirin, Songbird of Sorrow", tease: "Two voices break her song. One voice only feeds it." },
  Vodyanoy: { id: "cryptid_12", name: "Vodyanoy's Whirlpool", tease: "The vortex pulls at everything. Feed it wisely, not bravely." },
};

export const HYBRIDS = {
  VodyanoyConductor: { id: "hybrid_01", name: "Vodyanoy Conductor", tease: "When water and storm agree on a courier, they do not ask the courier." },
  IronSapling: { id: "hybrid_02", name: "Koschei's Turncoat (Iron-Sapling)", tease: "Some seeds sprout in armor. Ask them nothing about loyalty." },
  ZharPtitsaHerald: { id: "hybrid_03", name: "Zhar-Ptitsa Herald", tease: "The firebird chooses a messenger the way fire chooses a dry summer." },
  YagaApprentice: { id: "hybrid_04", name: "Baba Yaga's Apprentice", tease: "Her house has an heir. The interview is survival." },
  StormWarden: { id: "hybrid_05", name: "Perun's Storm-Warden", tease: "Seven perfect parries, and the storm signs the paperwork." },
  BlightRoot: { id: "hybrid_06", name: "Chernobog's Blight-Root", tease: "A root that ate a shadow. It is still hungry." },
};

// Fever events + secret combos: entries exist without live wire entities.
export const FEVERS = {
  fever_01: { name: "Gaia Bloom", tease: "Leshy, tall as a cathedral, walks the grove. Memorize what winning looks like." },
  fever_02: { name: "Temperate Grove", tease: "The world, holding its breath. Historians will call this the good part." },
  fever_03: { name: "Koschei's Smog", tease: "The Guild's furnaces on the horizon, billing by the lungful." },
  fever_04: { name: "Acid Rain", tease: "The sky files a complaint in green." },
  fever_05: { name: "Iron Giant Alert", tease: "The siren. The horizon stands up. All roots, all hands." },
  fever_06: { name: "World Fever Catastrophe", tease: "The klaxon is not an alarm — it is an audit bell." },
};

export const COMBOS = {
  combo_01: { name: "Chain 1 — The Ley-Line", tease: "Wire the ground and it fights with you." },
  combo_02: { name: "Chain 2 — The Gaia Surge", tease: "Growth, weaponized gently." },
  combo_03: { name: "Chain 3 — The Cryo Net", tease: "Cold, set like a table." },
  combo_04: { name: "Chain 4 — Domino Timber", tease: "One felled oak introduces the next." },
  combo_05: { name: "Chain 5 — The Pied Piper", tease: "Deliver the enemy to someone else's doorbell." },
  combo_06: { name: "Chain 6 — The Wet Primer", tease: "Rain is a weapon that falls on schedule." },
  combo_07: { name: "Chain 7 — The Bramble Corridor", tease: "The forest grows toll booths." },
  combo_08: { name: "Chain 8 — The Goose Run", tease: "Full value only in calm weather." },
  combo_09: { name: "Secret Combo — Biome Reader", tease: "Walk the whole forest in one walk." },
  combo_10: { name: "Secret Combo — Silent Grove", tease: "Grace, held perfectly still, beside a ghost." },
};

// -- Almanac Blessings (08 §2/§3): one permanent mini-buff per entry ----
// `buff`/`mech` mirror 08 §2's Mini-Buff + Signature Mechanic columns
// verbatim; `family`/`value` drive the display-only Active-Blessings
// rollup (per-family sums clamped by BLESSING_CAPS — client copy of 08
// §1.5; the server clamp is authoritative). Anti-spoiler (08 §3.2/A7):
// this table renders ONLY on discovered cards — veiled ("???") and
// teased rows never show a pill or a mechanic line.
export const BLESSINGS = {
  relic_01: { buff: "Respawn delay −15% (3.0 s → 2.55 s, floor 2.0 s) — the needle teaches you its own exit from death.", mech: "Death Refusal: lethal hits leave you at 30% HP, rooted 5 s, stripped of all credits and 60% wood (once per 30 s; 5 cracks then the relic shatters).", family: "respawn", value: -15 },
  relic_02: { buff: "Frenzy drop chance +2% (10% → 12%) — the molt's scent lingers on you.", mech: "Walking torch: Frenzy duration doubled for the holder; a 2-tile ember trail heals allies 5 HP/s, burns enemies 8 DPS, and spikes local Fever +0.2°C per burning tile (cap 10).", family: "economy", value: 2 },
  relic_03: { buff: "Lucky Stump jackpot +2% (25% → 27%) — the forest tips its hand slightly more often.", mech: "The needle minimap: replaces your minimap with a single golden needle to top loot; +12% speed only on-needle; every 20 s it lies for 3 s, pointing at wave spawns.", family: "economy", value: 2 },
  relic_04: { buff: "Ability cooldowns −2% — every cast leaves a shorter shadow behind it.", mech: "The echo: every `Space` cast replays 1.0 s later at 0.6× strength from your current position and aim (re-aimable; 10 ⚡ or it fizzles and stuns you 0.5 s).", family: "cooldown", value: -2 },
  relic_05: { buff: "Credit gain +2% — you have learned to read the fine print on gates.", mech: "Tollgate Rune Ring: stand still 1 s to plant a 3-tile ring; enemies crossing pay 15% of carried resources to you + 0.5 s slow. Rent: 1 credit/10 s or the witch takes wood.", family: "economy", value: 2 },
  relic_06: { buff: "Chop cooldown −3% (0.50 s → 0.485 s) — your personal clock stays a shade fast.", mech: "Split time: your cooldowns tick at 0.7×, your planted trees grow at 0.5×, buffs on you expire 1.3× faster — a raider's tempo in a builder's body.", family: "cooldown", value: -3 },
  relic_07: { buff: "Wet/Poison stack duration from your sources +5% — you keep a little weather in your pocket.", mech: "Throwable weather: a 6-tile arc throws a 3-tile acid cloud (12 s, 1 Wet + 1 Poison/s); refills only by standing in actual Acid Rain 3 s.", family: "status_out", value: 5 },
  relic_08: { buff: "Your chop damage vs structures +4% — the work song taught you where walls are weak.", mech: "Cleave chops: every chop hits a 1.25-tile arc at full damage (+1 wood per extra target, 2× vs structures); every wave spawns +1 personal hunter that paths only to you.", family: "siege", value: 4 },
  relic_09: { buff: "Knockback impulses you emit +5% strength — your shoves carry a note of the choir.", mech: "Knockback chords: 3 distinct knockback notes within 3 s detonate a 60-dmg radial chord with a 0.8-tile shove (hop-class 0.6 decay); the bark sings your position at 16 tiles, always.", family: "knockback", value: 5 },
  relic_10: { buff: "Your mortar/thrown projectile range +5% — your arcs remember being inverted.", mech: "Inverted physics: projectiles ignore line-of-sight; your melee knockback *pulls* enemies 1.5 tiles; mortar recoil pushes you back 1 tile; incoming knockback drags you *into* the attacker.", family: "range", value: 5 },
  relic_11: { buff: "+5% damage vs Wet enemies — a residual charge clings to your strikes.", mech: "Damage becomes ammunition: store up to 3 charges from electrical/Ley-Line hits; discharge a 12-tile bolt at 80 dmg/charge + 1 Wet/charge; at 3 charges the jar leaks 2 HP/s.", family: "vs_wet", value: 5 },
  relic_12: { buff: "Projectile damage taken −3% while you are Wet — the reflection lingers a half-step late for you too.", mech: "The reflection takes the bullet: while carrying ≥1 Wet, incoming projectiles reflect at 0.6× to the nearest enemy and you take only 70%; your Wet lasts 2× as long (freeze bait).", family: "defense", value: -3 },
  relic_13: { buff: "Mortar sapling-sprout chance +3% (25% → 28%) — your shells land a little more alive.", mech: "Artillery as transport: your in-flight mortar shells are rideable (16-tile steerable flight); dismount is a 30-dmg AoE; a seeded 15% chance the flight betrays its direction.", family: "economy", value: 3 },
  relic_14: { buff: "Your structures regen +0.2 HP/s — the little housekeeper still sweeps for you.", mech: "The tenant: your structures self-repair 2 HP/s mid-siege and rubble auto-collects (60%); lose one structure and the Domovoi sulks 60 s — repairs stop, costs +50%.", family: "structure_regen", value: 0.2 },
  relic_15: { buff: "Snare/root duration on you −10% — the ribbon disagrees with everything that grabs.", mech: "Vengeance tether: anyone who melees you is rooted 1.0 s and dragged 2 tiles *toward* you; stand still >3 s and the ribbon weeps, dragging you toward the nearest Wet zone.", family: "status_self", value: -10 },
  relic_16: { buff: "Blessed Sapling chance +1% (8% → 9%) — one petal of the bloom-hour stays with you.", mech: "Instant genetics: 30% of your saplings bloom directly into a random Mature strain; each bloom steals 25 XP (can revoke an evolution) and −10 max HP, regenerating slowly.", family: "economy", value: 1 },
  strain_01: { buff: "Your structures +3% max HP — a memory of bark in everything you build.", mech: "Bark overgrowth aura (4 tiles): structures gain +40% HP but build/place interval ×1.5 — the bark grows over your hands too.", family: "structure", value: 3 },
  strain_02: { buff: "Healing received +5% during Gaia Bloom — the petals still fall upward for you.", mech: "Healing canopy (6 tiles): heals all buildings 1 HP/s; Eco-Turrets trade DPS for healing-pollen bolts that patch allied Sprouts.", family: "healing", value: 5 },
  strain_03: { buff: "Shrine credit rate +2% (2.0 → 2.04 credits/s) — your shrines remember being coins.", mech: "Golden photosynthesis (5 tiles): Solar Capacitors +50% Energy/s; shrines lay Golden Eggs 25% faster — the loudest money tree on the map.", family: "economy", value: 2 },
  strain_04: { buff: "Your Poison Thorn Walls +4% HP — a thorn's patience in your fences.", mech: "Co-mutation aura (1.5 tiles): adjacent thorn walls gain +50% HP and +1 root duration — the core of the Bramble Corridor chain.", family: "structure", value: 4 },
  strain_05: { buff: "Your turret projectile speed +3% — a static hum rides your barrels.", mech: "Relay aura (6 tiles): every building becomes a Ley-Line relay node (grid redundancy); turrets +10% projectile speed; the most burn-vulnerable strain (fire 3×).", family: "turret", value: 3 },
  strain_06: { buff: "Poison stack duration from your sources +3% — the dots keep counting themselves.", mech: "Demolition traps (5 tiles): walls in aura grow spore-pods that burst 3 poison stacks when the wall dies; mortars fire spore-laced shells.", family: "status_out", value: 3 },
  strain_07: { buff: "Slows you apply +4% strength — a polite winter in your fingertips.", mech: "Living air-conditioning (5 tiles): drags local Fever −0.5°C/s per building; turrets gain cryo-shots (0.4× slow) — the Pyro counter.", family: "slow", value: 4 },
  strain_08: { buff: "+3 XP per tree harvest — the ledger remembers you fed it once.", mech: "Fed-on-death aura (4 tiles): police drones gain lifesteal (20% of their damage heals the nearest Sprout); enemy buildings −15% repair.", family: "xp", value: 3 },
  strain_09: { buff: "+4% damage vs Pyro-Sawyers — your blows remember fire's patience.", mech: "The anti-tree (3 tiles, fire-immune): turrets +25% fire rate but overheat-stagger; other buildings lose 5% HP to char rot; smoke column visible at 20 tiles.", family: "vs_lumberjack", value: 4 },
  strain_10: { buff: "Fire damage to your structures −4% — a water-film still clings to your walls.", mech: "Wet-film aura (8 tiles — the largest): buildings count as Wet (arcs fork off them, −20% fire damage); shrines charge Gaia Surge 30% faster; SWAT bolts cryo-tinted.", family: "defense", value: -4 },
  cryptid_01: { buff: "Frenzy duration +2 s (10 s → 12 s) — she remembers your warmth.", mech: "The uncatchable gold: flees at 400 u/s but stops 1.5 s wherever a tree burned in the last 30 s — pre-burn her perch trail, or wall-corridor her aviary; catch = melee `E` while perched.", family: "frenzy", value: 2 },
  cryptid_02: { buff: "Yaga's Bargain offers 4 curiosities instead of 3 (still exactly 1 cursed) — the door remembers your knock.", mech: "The 150 s calm-weather circuit: the hut strolls the coast at 60 u/s; knock (`E`, once per match, only if you carry ≤1 curse) opens a modal-of-3 relics — or decline for a guaranteed jackpot roll.", family: "bargain", value: 1 },
  cryptid_03: { buff: "Wet-stack gain 10% slower in rain and puddles — the water remembers you broke her line once.", mech: "The pull-song: a 10-tile ring drags you 30 u/s toward her; break line-of-sight behind any tree or wall; solo-dance 8 s inside without touching her and she gifts her comb.", family: "status_self", value: -10 },
  cryptid_04: { buff: "+5% damage vs boss-tier enemies — the needle's guard respects your greed.", mech: "The node-pecker: waddles eating Ley-Line arc links (+30% speed per arc); cannot resist a Golden Egg or 20+ wood drop — bait the 2 s swallow, grab with `E`; victims are *compensated* one Golden Acorn per eaten arc.", family: "vs_lumberjack", value: 5 },
  cryptid_05: { buff: "His contentment meter starts at +1 — the tenant recognizes a returning keeper.", mech: "The housekeeping grade: +1 per build/repair, +1 per 5-biomass offering, −2 per structure lost, −3 per cursed relic near his cluster; below 0 he misplaces your blueprints 3 tiles off-target.", family: "domovoi", value: 1 },
  cryptid_06: { buff: "+4% walk speed while no enemy is within 12 tiles — you learned to move the way she listens.", mech: "The silence test: she flees *noise*, not proximity (12-tile hearing: sprints, chops, gunfire, builds); knock-surf impulses are silent — the master's route; catch = a silent `E` touch.", family: "move", value: 4 },
  cryptid_07: { buff: "OvergrowthPatch biomass harvest +4% — the herd left you a grazier's eye.", mech: "Herd-by-harvest: 12 beetles avoid felled timber — fell flank trees to compress the cloud against walls and sweep; full 12/12 capture mints the Beetle Husk (blessed-sapling chance doubled).", family: "harvest", value: 4 },
  cryptid_08: { buff: "The seed dig takes 4 chops instead of 5 — your hands know how the sky bills.", mech: "The timed excavation: a 4-tile burning crater (20 DPS, 60 s cooling) guards a pulsing seed; wait out the cool, flash-cool in Acid Rain, or tank it with Water-Silk — then plant a 5 s full-growth ancient.", family: "dig", value: -1 },
  cryptid_09: { buff: "Ghosts stay visible 1 s after you start moving — the veil lingers for the patient.", mech: "The stillness reveal: spawns 20 s after any death, visible only to a player standing still ≥1.5 s; plant slot 1 exactly on its tile and the sapling is Blessed regardless of the 8% roll.", family: "ghost", value: 1 },
  cryptid_10: { buff: "Your Shadow mirrors you at a 2.2 s delay (2.0 s base) — you have learned your own tells.", mech: "The 2 s mirror: it replays your inputs 2 s behind (no energy cost, 200 HP, immune to direct attacks — only reflected/momentum damage lands); kill it via self-deception: feed it a wall-slam.", family: "shadow", value: 0.2 },
  cryptid_11: { buff: "Sorrow on you −15% duration (20 s → 17 s) — the song's grief thins for the harmony-singer.", mech: "Two counters: two players emote on opposite sides to break the song (Harmony — she drops two feathers), or hit her with a projectile (spite — Sorrow doubles first, one feather).", family: "status_self", value: -15 },
  cryptid_12: { buff: "Marsh tile slow on you −15% — the vortex taught you where the peat is firm.", mech: "The pull-everything spiral: drags players (40 u/s), curves projectiles, and swallows structures placed inside; feed it a Brute wave or a Fermented Spore-Slurry to collapse it into its reward.", family: "status_self", value: -15 },
  fever_01: { buff: "+5% harvest yield during Gaia Bloom — you memorized what winning looks like.", mech: "The bloom window (≤16.5°C): the grove's harvest/sequester surge; Stag stalks and Cherry recipes only fire here — the calm is an economy, not a break.", family: "harvest", value: 5 },
  fever_02: { buff: "+6% energy regen during Temperate — you breathe with the held-breath world.", mech: "The building window (<20.5°C): Baba Yaga walks, base tempo peaks, and fever-spike planning happens — the quiet quarter is when masters terraform.", family: "energy", value: 6 },
  fever_03: { buff: "Ranged damage taken −4% during Smog Haze — you learned to read the furnaces' light.", mech: "The gloaming band (20.5–23.5°C): the Firebird and Sirin perch, spore-blooms breed, and the fever-spike/flash-cool duel is fought from here — the thermostat's pivot.", family: "defense", value: -4 },
  fever_04: { buff: "Your structures take −4% damage during Acid Rain — you learned which walls the sky likes.", mech: "Rain as weapon (<26.0°C): Wet primes every Ley-Line fork and Cryo-Net freeze; Rusalka and the Whirlpool walk the coast; the Wet-primer chain is the event.", family: "defense", value: -4 },
  fever_05: { buff: "+8% damage vs the Mega-Lumberjack while the Alert is live — all roots, all hands, and yours know the join.", mech: "The siren (<28.5°C): the horizon stands up — the boss wave every other system was baiting; the all-hands defense and boss-punish economy.", family: "vs_lumberjack", value: 8 },
  fever_06: { buff: "+6% move speed while the Catastrophe klaxon is live — the audit bell taught you to run the right errands.", mech: "The audit (≥28.5°C): firestorm DPS map-wide, Meteor seeds on escape (<28.0°C), Blight-Root's birth-window — the extraction economy's final exam.", family: "move", value: 6 },
  hybrid_01: { buff: "+4% energy regen while inside your own Ley-Line arcs — the grid remembers your footsteps.", mech: "The courier grid (Lv 15 + Lightning Jar + 5 wet hops): your Ley-Line arcs ride your movement path — walk the circuit and the grid follows; standing in your own river of it is the point.", family: "energy", value: 4 },
  hybrid_02: { buff: "+3% melee damage vs the Lumberjack faction — iron remembers whose side you once held.", mech: "The faction flip (Lv 15 + 3 boss kills holding the Hollow Needle): waves treat you as Guild — walk the map un-harvested, and Break the Truce to deliver the boss on your enemies.", family: "vs_lumberjack", value: 3 },
  hybrid_03: { buff: "+3% sprint speed — the firebird's stride stays in your legs.", mech: "The emberblood Flow (Stalker Lv 15 + Feather + SSS): Frenzy's speed while Flow lives, an ember trail that ignites Brambles, and Dawn Crescendo — 5-tile leap, 60-dmg burst, +1.0°C. Rain is her kryptonite.", family: "move", value: 3 },
  hybrid_04: { buff: "Sapling placement range +0.5 tiles — you still landscape from the tree line.", mech: "The Hedge-Witch rule (Bio Lv 15 + Witch's Toll + 3 strains): mutant flora within 6 tiles obeys her (ownership flips), hexed trees bleed Volatile Biomass, and planting is thrown on a 6-tile arc — with a 30 s rent in flesh.", family: "range", value: 0.5 },
  hybrid_05: { buff: "Parry window +1 tick (5 → 6 base) — the storm steadied your hands.", mech: "The sky answers (Guardian Lv 15, no relic, 7 rain parries): parries fork 0.6× lightning to two enemies in rain; Perun's Judgment hurls the axe — 70 AoE, Wet-chain, and the game's only *defensive* flash-cool (−1.5°C).", family: "parry", value: 1 },
  hybrid_06: { buff: "Your poison stacks decay 15% slower — the ledger keeps a line for you.", mech: "The Blight Ledger (any Lv 15 + Catastrophe + 5-hop poison chain): your stacks stop decaying and propagate on death (0.6 per hop, depth 4); Black Blossom detonates the epidemic; Gaia's light is the counter.", family: "poison_decay", value: 15 },
  combo_01: { buff: "Ley-Line fork damage +3% — the wired ground hums at your pitch.", mech: "Wire the ground and it fights with you: Solar panels + arcs chain into a series circuit that forks onto Wet targets — build the grid, prime the rain, route the river.", family: "ley", value: 3 },
  combo_02: { buff: "Gaia Surge flash-cool 0.3°C deeper (−6.0 → −6.3) — the bloom answers you a half-breath sooner.", mech: "Growth, weaponized gently: shrine density overcharges into a −6°C flash-cool — the thermostat duel's defensive move, ending Smog engines and Catastrophe edges.", family: "flashcool", value: 0.3 },
  combo_03: { buff: "Your Cryo-Net freeze/root duration +0.2 s — the frost keeps your books now.", mech: "Cold, set like a table: Wet stacks + SWAT nets freeze ≥1-slowed targets into a Debt Prison — the counter-primer economy's teeth.", family: "cryo", value: 0.2 },
  combo_04: { buff: "Domino fall damage +4% — your felled oaks introduce themselves a little harder.", mech: "One felled oak introduces the next: aim fall lines into neighbors; each crash is a knockback + shrapnel impulse feeding the next domino — C4 cadence is mastery.", family: "domino", value: 4 },
  combo_05: { buff: "Your noise −5% on the piper ledger — the Guild's ear loses you a little.", mech: "Deliver the enemy to someone else's doorbell: knock-surf Brutes and wave aggro across the map as a leash — wave-director economics as a weapon, priced in noise.", family: "noise", value: -5 },
  combo_06: { buff: "Wet stack duration from your sources +4% — you schedule rain like a tradesman.", mech: "Rain is a weapon that falls on schedule: every Wet stack is a fork license and a freeze contract — the primer half of the wet-chain meta.", family: "status_out", value: 4 },
  combo_07: { buff: "Your Vine Snare root duration +0.15 s — the toll booths recognize their landlord.", mech: "The forest grows toll booths: Brambles + snares + slurry goop turn lanes into gauntlets that farm the escape route — C3's corridor language.", family: "snare", value: 0.15 },
  combo_08: { buff: "+4% move speed while carrying a Golden Egg — the run's rhythm lives in your feet.", mech: "Full value only in calm weather: steal the egg, survive the handoff, deliver through the calm — hunters, tollgates, and the weather itself all take their cut.", family: "move", value: 4 },
  combo_09: { buff: "+2% XP gain — the whole forest taught you, and it shows.", mech: "Walk the whole forest in one walk: visit Coastal Fringe, Deep Grove, Marsh Hollows, and Ashen Clearings in a single match — the minimap's ±4% biome tint is the secret's face.", family: "xp", value: 2 },
  combo_10: { buff: "Energy regen +8% while standing still ≥1.5 s — grace, held perfectly still, is a skill you keep.", mech: "Grace beside a ghost: Stag's Grace active while a Ghost Sapling is planted — silence, stillness, and the kill-site's second objective combined into the book's quietest page.", family: "energy", value: 8 },
};

// Client copy of 08 §1.5's Blessing Band caps — DISPLAY ONLY (the server
// clamp is authoritative). Percent families; `status_self`/`cooldown` are
// floors (negative); `structure_regen` is HP/s; `parry` is a hard tick cap.
export const BLESSING_CAPS = {
  move: 8, pvp_damage: 4, vs_lumberjack: 10, vs_wet: 6, status_out: 12,
  status_self: -20, xp: 6, harvest: 8, economy: 6, cooldown: -6,
  structure: 6, structure_regen: 1, energy: 10, parry: 1,
};

// Rollup display metadata per family (label + unit). Order = display order.
const BLESSING_FAMILY_META = {
  move: { label: "Move", unit: "%" },
  pvp_damage: { label: "PvP damage", unit: "%" },
  vs_lumberjack: { label: "vs Iron-Tooth", unit: "%" },
  vs_wet: { label: "vs Wet", unit: "%" },
  status_out: { label: "Status you inflict", unit: "%" },
  status_self: { label: "Status on you", unit: "%" },
  xp: { label: "XP", unit: "%" },
  harvest: { label: "Harvest", unit: "%" },
  economy: { label: "Economy", unit: "%" },
  energy: { label: "Energy regen", unit: "%" },
  cooldown: { label: "Cooldown", unit: "%" },
  structure: { label: "Structure HP", unit: "%" },
  structure_regen: { label: "Structure regen", unit: " HP/s" },
  parry: { label: "Parry", unit: " tick" },
  healing: { label: "Healing", unit: "%" },
  defense: { label: "Damage taken", unit: "%" },
  respawn: { label: "Respawn delay", unit: "%" },
  siege: { label: "Chop vs structures", unit: "%" },
  knockback: { label: "Knockback", unit: "%" },
  range: { label: "Range", unit: " tiles" },
  frenzy: { label: "Frenzy duration", unit: " s" },
  turret: { label: "Turret shots", unit: "%" },
  slow: { label: "Slows you apply", unit: "%" },
  poison_decay: { label: "Poison decay", unit: "%" },
  ley: { label: "Ley-Line forks", unit: "%" },
  flashcool: { label: "Gaia Surge flash-cool", unit: "°C" },
  cryo: { label: "Cryo-Net duration", unit: " s" },
  domino: { label: "Domino falls", unit: "%" },
  noise: { label: "Piper noise", unit: "%" },
  snare: { label: "Vine Snare root", unit: " s" },
  bargain: { label: "Yaga's Bargain", unit: " curios" },
  domovoi: { label: "Domovoi contentment", unit: "" },
  dig: { label: "Meteor dig", unit: " chops" },
  ghost: { label: "Ghost sight", unit: " s" },
  shadow: { label: "Shadow delay", unit: " s" },
};
const BLESSING_FAMILY_ORDER = Object.keys(BLESSING_FAMILY_META);

const fmtBlessingNum = (v) => String(Math.round(Math.abs(v) * 100) / 100);
const fmtBlessingValue = (v, unit) => `${v > 0 ? "+" : v < 0 ? "−" : ""}${fmtBlessingNum(v)}${unit}`;

// -- Secret quest shrines (06 §1–§2): riddles are pure client flavor ----
// Keys use the exact QuestShrineKind wire variant names (DrownedBell..
// WeepingFont) in Q-1..Q-5 bit order (blessing_bit 1<<0..1<<4).
export const SECRET_QUESTS = {
  DrownedBell: {
    id: "trophy_secret_drowned_bell", name: "The Drowned Bell of Sadko", accent: "#7fd4d9",
    riddles: [
      "The sea keeps every bell it swallows. Salt remembers the shape of thunder.",
      "The Tsar's tithe is not paid in words. Bring the sky's coin to the ring.",
      "One more toll and the tide gives back what it took. The sky must be weeping for it.",
    ],
    blessing: { name: "Tidebinder's Toll", desc: "The tide carries your steps along the salt rim." },
  },
  AntlerGate: {
    id: "trophy_secret_antler_gate", name: "Leshy's Antler Gate", accent: "#4a7c2f",
    riddles: [
      "The forest does not open for the swift. It opens for the patient gardener.",
      "Circle me in green, seed by seed, and I will count them.",
      "What you planted, raise to fullness, and call the blossom-hour to witness.",
    ],
    blessing: { name: "Leshy's Patience", desc: "Your saplings hasten toward fullness." },
  },
  AshKiln: {
    id: "trophy_secret_ash_kiln", name: "Koschei's Ash Kiln", accent: "#808080",
    riddles: [
      "Death hides his needle where fire learns to be patient. Warm your hands on my grief.",
      "The kiln is fed by the burning ones. Silence one of the fire-carriers near my stones.",
      "Ash asks for ash. Fell the old wood in my yard, then speak.",
    ],
    blessing: { name: "Kiln-Forged Bark", desc: "Your blows strike truer against the fire-carriers." },
  },
  StormStone: {
    id: "trophy_secret_storm_stone", name: "Perun's Storm Stone", accent: "#cfe8ff",
    riddles: [
      "The thunder god does not honor bravery. He honors timing.",
      "Turn their anger back at them, here, where the stone can see it.",
      "Stand your ground through the sky's complaint. Do not leave, do not run.",
    ],
    blessing: { name: "Storm-Touched", desc: "The storm steadies your hands and your breath." },
  },
  WeepingFont: {
    id: "trophy_secret_weeping_font", name: "The Weeping Font", accent: "#9acd32",
    riddles: [
      "The marsh grieves in green. Grief loves company.",
      "Clear my banks of the choking mats. Five, no more, no less.",
      "The font only takes what was freely found. Offer the forest's keepsake — not one that holds you.",
    ],
    blessing: { name: "Font's Purity", desc: "The marsh yields its green more generously." },
  },
  // 6th Secret Deed (07 §5.2): riddle-free — flavor dialogue only, no
  // mechanics, no numbers (Q7). Bit 5 of the discovery mask when used.
  HollowedWatchman: {
    id: "trophy_secret_hollow_duel", name: "The Hollowed Watchman", accent: "#8a9bb5",
    riddles: [
      "The Watchman's Oath: none shall pass untested.",
      "The lantern was lit for those who never came home. Give it a reason to burn again.",
      "Iron keeps its word longer than wood does. Outlast the Oath, and the border calls you keeper.",
    ],
    blessing: { name: "Watchman's Favor", desc: "The border's old sentinel remembers you kindly." },
  },
};

// 6 secret trophy badges (06 §2.2 + 07 §5.2's Watchman's Oath) — separate
// from the 16 TROPHIES; the slug ids live in the same open-TEXT space of
// almanac_trophies.
export const SECRET_TROPHIES = [
  { id: "trophy_secret_drowned_bell", quest: "DrownedBell", name: "The Drowned Bell", glyph: "quest_bell", feat: "Toll the bell the sea kept" },
  { id: "trophy_secret_antler_gate", quest: "AntlerGate", name: "The Antler Gate", glyph: "quest_antler", feat: "Open Leshy's gate" },
  { id: "trophy_secret_ash_kiln", quest: "AshKiln", name: "The Ash Kiln", glyph: "quest_kiln", feat: "Warm Koschei's kiln" },
  { id: "trophy_secret_storm_stone", quest: "StormStone", name: "The Storm Stone", glyph: "quest_bolt", feat: "Attune to Perun's stone" },
  { id: "trophy_secret_weeping_font", quest: "WeepingFont", name: "The Weeping Font", glyph: "quest_basin", feat: "Still the font's grief" },
  { id: "trophy_secret_hollow_duel", quest: "HollowedWatchman", name: "Watchman's Oath", glyph: "quest_lantern", feat: "Rouse the border sentinel and keep the Oath" },
];

// Per-shrine procedural SVG glyph paths (24×24 viewBox; 06 §1.1 shapes:
// bell arc, antler curve, kiln ring, bolt, basin). Shared by the Secret
// Deeds badges (almanacIconSvg) and the quest dialogue portrait.
const QUEST_GLYPHS = {
  DrownedBell: `<path d="M12 4 C 8 6, 6 10, 6 15 L 18 15 C 18 10, 16 6, 12 4 Z" fill="ACC"/><line x1="9" y1="9" x2="11" y2="13" stroke="rgba(0,0,0,0.6)" stroke-width="1"/><circle cx="12" cy="17.5" r="1.6" fill="ACC"/><path d="M5 19 Q 12 22, 19 19" stroke="ACC" stroke-width="1.4" fill="none"/>`,
  AntlerGate: `<path d="M7 20 C 7 12, 5 10, 6 4 M9 20 C 9 14, 7 11, 8 7" stroke="ACC" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M17 20 C 17 12, 19 10, 18 4 M15 20 C 15 14, 17 11, 16 7" stroke="ACC" stroke-width="2" fill="none" stroke-linecap="round"/>`,
  AshKiln: `<circle cx="12" cy="12" r="8" stroke="ACC" stroke-width="1.8" fill="none" stroke-dasharray="4 3"/><circle cx="12" cy="12" r="2.6" fill="ACC"/>`,
  StormStone: `<path d="M13 3 L7 13 H11 L9 21 L17 10 H12 Z" fill="ACC"/>`,
  WeepingFont: `<path d="M5 11 Q 12 19, 19 11 L 17 16 Q 12 21, 7 16 Z" fill="ACC"/><circle cx="12" cy="7" r="1.6" fill="ACC"/>`,
  // 07 §5.2: hanging-lantern outline with a cold-blue core (#cfe8ff).
  HollowedWatchman: `<path d="M12 7 C 10.5 5, 10 4, 12 3 C 14 4, 13.5 5, 12 7" stroke="ACC" stroke-width="1.6" fill="none"/><rect x="8" y="7" width="8" height="10" rx="2" stroke="ACC" stroke-width="1.8" fill="none"/><line x1="8" y1="10" x2="16" y2="10" stroke="ACC" stroke-width="1"/><line x1="8" y1="14" x2="16" y2="14" stroke="ACC" stroke-width="1"/><circle cx="12" cy="12" r="2.2" fill="#cfe8ff"/>`,
};

/** Bare procedural shrine silhouette (no badge plate) — the quest dialogue
 *  portrait (06 §7.2). Zero binary assets (C8). */
export function shrineSilhouetteSvg(quest, accent) {
  const a = esc(accent || "#7fd4d9");
  const g = QUEST_GLYPHS[quest];
  if (!g) return `<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="6" fill="${a}"/></svg>`;
  return `<svg viewBox="0 0 24 24" aria-hidden="true">${g.replaceAll("ACC", a)}</svg>`;
}

// 16 mastery trophies (03 §5.5). Earned flags come from the server.
export const TROPHIES = [
  { id: "trophy_ember_wing", name: "Ember-Wing", icon: "🔥", feat: "Catch the Firebird many times" },
  { id: "trophy_bearded_by_leshy", name: "Bearded by Leshy", icon: "🌿", feat: "Defeat your own shadow" },
  { id: "trophy_crowned_in_white", name: "Crowned in White", icon: "🦌", feat: "Catch the Albino Stag" },
  { id: "trophy_drowned_ledger", name: "The Drowned Ledger", icon: "🌊", feat: "Feed the whirlpool what it is owed" },
  { id: "trophy_deathless_debtor", name: "Deathless Debtor", icon: "🪡", feat: "Catch the duck that guards a needle" },
  { id: "trophy_house_guest", name: "House-Guest", icon: "🏠", feat: "Earn the hearth-keeper's approval" },
  { id: "trophy_choirbreaker", name: "Choirbreaker", icon: "🎵", feat: "Break the song of sorrow in harmony" },
  { id: "trophy_grave_gardener", name: "Grave-Gardener", icon: "👻", feat: "Plant beside the ghost, again and again" },
  { id: "trophy_star_seeder", name: "Star-Seeder", icon: "🌠", feat: "Dig where the sky fell" },
  { id: "trophy_beetle_baron", name: "Beetle-Baron", icon: "🪲", feat: "Capture whole swarms intact" },
  { id: "trophy_first_quill", name: "First Quill", icon: "🪶", feat: "Fill the first quarter of the book" },
  { id: "trophy_half_wise", name: "Half-Wise", icon: "📖", feat: "Fill half the book" },
  { id: "trophy_leshy_confidant", name: "Leshy's Confidant", icon: "🌳", feat: "Finish the whole book" },
  { id: "trophy_combo_cartographer", name: "Combo Cartographer", icon: "🗺️", feat: "Chart every secret combo" },
  { id: "trophy_naturalists_vow", name: "Naturalist's Vow", icon: "🕊️", feat: "Resolve the wild without a single kill, in one walk" },
  { id: "trophy_fortunes_favorite", name: "Fortune's Favorite", icon: "🍀", feat: "Keep finding what the stumps hide" },
];

// Category label + glyph for the 60-entry book.
const CATEGORY_META = { relic: "Relic", strain: "Strain", cryptid: "Cryptid", fever: "Fever", hybrid: "Hybrid", combo: "Combo" };
const CATEGORY_GLYPH = { relic: "🪶", strain: "🌱", cryptid: "🐾", fever: "🌡️", hybrid: "✨", combo: "✦" };

const el = (id) => document.getElementById(id);
const esc = (s) => String(s ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

// -- Procedural SVG icon (badge-plate + accent silhouette) -----------------
/** One compact SVG per entry: a shared badge plate plus a per-category
 *  glyph drawn from simple path data (03 §6.2 conventions, 24×24 viewBox). */
export function almanacIconSvg(accent, category, discovered) {
  const a = esc(accent || "#4a7c2f");
  const opacity = discovered ? 1 : 0.35;
  const glyphs = {
    relic: `<path d="M12 3 L19 12 L12 21 L5 12 Z" fill="${a}"/><circle cx="12" cy="12" r="2.4" fill="#ffd700" opacity="0.9"/>`,
    strain: `<path d="M12 21 V10" stroke="${a}" stroke-width="2"/><path d="M12 10 C 8 9, 7 5, 12 3 C 17 5, 16 9, 12 10" fill="${a}"/>`,
    cryptid: `<circle cx="9" cy="10" r="1.4" fill="${a}"/><circle cx="15" cy="10" r="1.4" fill="${a}"/><path d="M6 6 Q 12 2, 18 6" stroke="${a}" stroke-width="1.6" fill="none"/><path d="M7 18 Q 12 14, 17 18" stroke="${a}" stroke-width="1.6" fill="none"/>`,
    fever: `<path d="M12 4 V20" stroke="${a}" stroke-width="2.4"/><path d="M7 8 L12 4 L17 8" fill="none" stroke="${a}" stroke-width="1.6"/><path d="M7 16 L12 20 L17 16" fill="none" stroke="${a}" stroke-width="1.6"/>`,
    hybrid: `<path d="M12 3 L14 10 L21 12 L14 14 L12 21 L10 14 L3 12 L10 10 Z" fill="${a}"/>`,
    combo: `<path d="M6 18 Q 12 6, 18 18" stroke="${a}" stroke-width="2.4" fill="none"/><circle cx="12" cy="7.5" r="2" fill="#ffd700"/>`,
    quest_bell: QUEST_GLYPHS.DrownedBell.replaceAll("ACC", a),
    quest_antler: QUEST_GLYPHS.AntlerGate.replaceAll("ACC", a),
    quest_kiln: QUEST_GLYPHS.AshKiln.replaceAll("ACC", a),
    quest_bolt: QUEST_GLYPHS.StormStone.replaceAll("ACC", a),
    quest_basin: QUEST_GLYPHS.WeepingFont.replaceAll("ACC", a),
    quest_lantern: QUEST_GLYPHS.HollowedWatchman.replaceAll("ACC", a),
  };
  return `<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="1" y="1" width="22" height="22" rx="5" fill="rgba(20,32,24,0.85)" stroke="${a}" stroke-width="1.5" opacity="${opacity}"/>${glyphs[category] ?? glyphs.relic}</svg>`;
}

// -- The controller --------------------------------------------------------
export class AlmanacStore {
  /** netClient: NetClient (REST via _rest-compatible `getAlmanac`). */
  constructor(netClient) {
    this.net = netClient;
    this.entries = [];   // [{ entry_id, category, slot, discovered, discovered_at, teaser }]
    this.trophies = [];  // [{ trophy_id, earned, earned_at }]
    this.secretTrophies = []; // [{ trophy_id, earned, earned_at }] (06 §2.2)
    this._lastFetch = 0;
    this._seen = new Set(); // entry ids toasted this session (dedupe)
    this.discoveredShrines = 0; // per-viewer bit mask (07 §3.1 wire: bit i = shrine i)
  }

  /** Fetch + cache /api/almanac (min 30 s between refetches). Degrades to the
   *  static 60-entry table when the endpoint is absent (older server). */
  async load(force = false) {
    const now = performance.now();
    if (!force && this.entries.length && now - this._lastFetch < 30000) return this.entries;
    const res = await this.net.getAlmanac?.().catch(() => null);
    if (res?.ok && Array.isArray(res.data?.entries)) {
      this.entries = res.data.entries;
      this.trophies = res.data.trophies ?? [];
      this.secretTrophies = res.data.secret_trophies ?? [];
      this._lastFetch = now;
    } else if (!this.entries.length) {
      // Static fallback: full book, everything veiled.
      this.entries = this._staticEntries();
      this.trophies = TROPHIES.map((t) => ({ trophy_id: t.id, earned: false, earned_at: null }));
      this.secretTrophies = SECRET_TROPHIES.map((t) => ({ trophy_id: t.id, earned: false, earned_at: null }));
      this._lastFetch = now;
    }
    return this.entries;
  }

  _staticEntries() {
    const out = [];
    const push = (category, count, fn) => { for (let i = 1; i <= count; i++) { const e = fn(i); out.push({ entry_id: e.id, category, slot: i, discovered: false, discovered_at: null, teaser: false }); } };
    push("relic", 16, (i) => RELICS[Object.keys(RELICS)[i - 1]]);
    push("strain", 10, (i) => STRAINS[Object.keys(STRAINS)[i - 1]]);
    push("cryptid", 12, (i) => CRYPTIDS[Object.keys(CRYPTIDS)[i - 1]]);
    push("fever", 6, (i) => ({ id: `fever_0${i}` }));
    push("hybrid", 6, (i) => HYBRIDS[Object.keys(HYBRIDS)[i - 1]]);
    push("combo", 10, (i) => ({ id: `combo_0${i}` }));
    return out;
  }

  /** Static display info for one entry id (name/tease/icon accent). */
  entryInfo(entryId) {
    if (entryId?.startsWith("relic_")) { const r = Object.values(RELICS).find((x) => x.id === entryId); return r ? { name: r.name, tease: r.quip, accent: r.accent, category: "relic" } : null; }
    if (entryId?.startsWith("strain_")) { const s = Object.values(STRAINS).find((x) => x.id === entryId); return s ? { name: s.name, tease: s.tease, accent: "#3a5f4a", category: "strain" } : null; }
    if (entryId?.startsWith("cryptid_")) { const c = Object.values(CRYPTIDS).find((x) => x.id === entryId); return c ? { name: c.name, tease: c.tease, accent: "#4a7c2f", category: "cryptid" } : null; }
    if (entryId?.startsWith("hybrid_")) { const h = Object.values(HYBRIDS).find((x) => x.id === entryId); return h ? { name: h.name, tease: h.tease, accent: "#7b2fbf", category: "hybrid" } : null; }
    if (entryId?.startsWith("fever_")) { const f = FEVERS[entryId]; return f ? { name: f.name, tease: f.tease, accent: "#ff7b25", category: "fever" } : null; }
    if (entryId?.startsWith("combo_")) { const c = COMBOS[entryId]; return c ? { name: c.name, tease: c.tease, accent: "#40E0D0", category: "combo" } : null; }
    return null;
  }

  /** Toast for a fresh discovery (AlmanacDiscovery / RelicPickedUp paths).
   *  Deduped per session; content is flavor only (04 §4.3 tone rule).
   *  08 §3.4: the quip appends `— ✦ <buff>` when a Blessing exists — the
   *  toast stays the ONLY in-match Blessing signal (R5/A6). */
  discoveryToastText(entryId, kind) {
    if (this._seen.has(entryId)) return null;
    this._seen.add(entryId);
    const info = this.entryInfo(entryId);
    if (!info) return null;
    const glyph = CATEGORY_GLYPH[info.category] ?? "📖";
    const blessing = BLESSINGS[entryId];
    const quip = blessing ? `${info.tease} — ✦ ${blessing.buff}` : info.tease;
    if (kind === "bark") return { glyph, name: info.name, quip };
    return { glyph: info.category === "relic" ? "🪶" : glyph, name: info.name, quip };
  }

  /** 08 §3.3: compact Active-Blessings rollup text — discovered rows ×
   *  BLESSINGS, summed per stat family, clamped with BLESSING_CAPS
   *  (cap shown only for non-zero capped families). Collapses to
   *  `✦ Active Blessings — 0/60 · the quill is patient` for a fresh book. */
  _blessingsRollup(rows) {
    const discovered = rows.filter((r) => r.discovered);
    const parts = [];
    if (!discovered.length) {
      return `✦ Active Blessings — 0/60 · the quill is patient`;
    }
    const totals = new Map();
    for (const row of discovered) {
      const b = BLESSINGS[row.entry_id];
      if (!b?.family) continue;
      totals.set(b.family, (totals.get(b.family) ?? 0) + (b.value ?? 0));
    }
    for (const family of BLESSING_FAMILY_ORDER) {
      if (!totals.has(family)) continue;
      const meta = BLESSING_FAMILY_META[family];
      let v = totals.get(family);
      if (v === 0) continue;
      const cap = BLESSING_CAPS[family];
      if (cap !== undefined) v = cap < 0 ? Math.max(v, cap) : Math.min(v, cap); // caps clamp down, floors clamp up (toward zero)
      parts.push(`${meta.label} ${fmtBlessingValue(v, meta.unit)}${cap !== undefined && v !== 0 ? ` (cap ${fmtBlessingValue(cap, meta.unit)})` : ""}`);
    }
    const detail = parts.length ? parts.join(" · ") : "the quill is patient";
    return `✦ Active Blessings — ${discovered.length}/60 · ${detail}`;
  }

  /** Render the modal tab: 60 entries (veiled → ??? silhouette + tease,
   *  teaser → tease, discovered → full name + quip) + 16 trophies. */
  async render() {
    await this.load();
    const grid = el("almanac-grid");
    const trophiesEl = el("almanac-trophies");
    const summary = el("almanac-summary");
    if (!grid || !trophiesEl) return;

    // Discovery state local overlay: server rows + any session discoveries.
    const rows = [...this.entries].sort((a, b) => (a.category === b.category ? a.slot - b.slot : a.category.localeCompare(b.category)));
    const discovered = rows.filter((r) => r.discovered).length;
    summary.innerHTML = `📖 Leshy's Almanac — ${discovered} / 60 entries written <span class="veiled-hint">(the quill is patient; the counters live here, never in the toast)</span><div class="almanac-blessings-rollup">${esc(this._blessingsRollup(rows))}</div>`;

    grid.innerHTML = "";
    for (const row of rows) {
      const info = this.entryInfo(row.entry_id);
      const div = document.createElement("div");
      const cls = row.discovered ? "discovered" : "veiled";
      div.className = `almanac-entry ${cls}`;
      const icon = almanacIconSvg(info?.accent, row.category, row.discovered);
      const name = row.discovered && info ? esc(info.name) : "???";
      // 07 §5.3 tease-leak fix: only discovered rows (epigraph) and server
      // near-miss `teaser` rows (one-line riddle) show text — fully veiled
      // rows render a bare silhouette + "Not yet encountered.".
      const tease = row.discovered
        ? (info ? esc(info.tease) : "")                     // discovered: quip as epigraph
        : row.teaser
          ? (info ? esc(info.tease) : "")                  // near-miss teaser only
          : "Not yet encountered.";                          // fully veiled: no leak
      const teaseCls = row.discovered ? "almanac-tease" : "almanac-tease";
      // 08 §3.2 anti-spoiler contract: the Blessing pill + mechanic summary
      // render ONLY on discovered cards — veiled ("???" / "Not yet
      // encountered.") and teaser rows never show `.almanac-buff` /
      // `.almanac-mech` (A7: pills show the reward, never the trigger).
      const blessing = row.discovered ? BLESSINGS[row.entry_id] : null;
      const buffPill = blessing ? `<span class="almanac-buff" style="--buff-accent:${esc(info?.accent ?? "#4a7c2f")}">✦ ${esc(blessing.buff)}</span>` : "";
      const mechLine = blessing ? `<div class="almanac-mech">${esc(blessing.mech)}</div>` : "";
      div.innerHTML = `<div class="almanac-icon">${icon}</div><div>${buffPill}<div class="almanac-name">${name}</div><div class="${teaseCls}">${tease}</div>${mechLine}</div><span class="almanac-cat">${esc(row.category)}</span>`;
      grid.appendChild(div);
    }

    const earned = new Set(this.trophies.filter((t) => t.earned).map((t) => t.trophy_id));
    trophiesEl.innerHTML = "";
    for (const t of TROPHIES) {
      const div = document.createElement("div");
      div.className = "almanac-trophy" + (earned.has(t.id) ? " earned" : "");
      div.innerHTML = `<span class="trophy-icon">${t.icon}</span><span class="trophy-name">${esc(t.name)}</span><span class="trophy-state">${earned.has(t.id) ? "✔ Earned" : "veiled"}</span>`;
      div.title = t.feat;
      trophiesEl.appendChild(div);
    }

    // Secret Deeds (06 §7.1): 5 veiled silhouettes below the 16 trophies.
    const secretEl = el("almanac-secret-deeds");
    if (secretEl) {
      const secretEarned = new Set((this.secretTrophies.length ? this.secretTrophies : SECRET_TROPHIES.map((t) => ({ trophy_id: t.id, earned: false, earned_at: null })))
        .filter((t) => t.earned).map((t) => t.trophy_id));
      secretEl.innerHTML = "";
      for (const t of SECRET_TROPHIES) {
        const q = SECRET_QUESTS[t.quest];
        const got = secretEarned.has(t.id);
        const div = document.createElement("div");
        div.className = "almanac-secret-trophy" + (got ? " earned" : "");
        div.innerHTML = `<span class="almanac-icon">${almanacIconSvg(q?.accent, t.glyph, got)}</span><span class="secret-trophy-name">${got ? esc(q?.name ?? t.name) : "???"}</span><span class="trophy-state">${got ? "✔ Deed Done" : "veiled"}</span>`;
        div.title = got ? `${q?.blessing?.name ?? ""} — ${q?.blessing?.desc ?? ""}` : "A hidden shrine keeps this deed.";
        secretEl.appendChild(div);
      }

      // ✦ Discovered Shrines (07 §3.1 per-viewer mask): compact row of
      // discovered shrine names + current riddles; veiled "???" otherwise.
      // Mask bits 0..4 = Q-1..Q-5; the Watchman is a duel post, not a shrine.
      const qk = Object.keys(SECRET_QUESTS).slice(0, 5);
      const shrines = qk.map((quest, i) => {
        const q = SECRET_QUESTS[quest];
        const got = (this.discoveredShrines >> i) & 1;
        const riddle = got ? (q.riddles[0] ?? "") : "???";
        return `<span class="shrine-chip${got ? " lit" : ""}" style="--shrine-accent:${esc(q.accent)}"><span class="shrine-chip-name">${got ? esc(q.name) : "???"}</span><span class="shrine-chip-riddle">${esc(riddle)}</span></span>`;
      }).join("");
      const shrineRow = document.createElement("div");
      shrineRow.className = "almanac-shrine-row";
      shrineRow.innerHTML = `<span class="almanac-shrine-row-title">✦ Discovered Shrines</span><div class="almanac-shrine-chips">${shrines}</div>`;
      secretEl.appendChild(shrineRow);
    }
  }

  /** Instant in-memory discovery flip (AlmanacDiscovery / RelicPickedUp
   *  paths): the toast fires immediately while `load(true)` reconciles
   *  with the authoritative `/api/almanac` rows in the background. */
  onDiscovery(entryId) {
    if (!entryId) return;
    for (const row of this.entries) {
      if (row.entry_id === entryId) { row.discovered = true; row.teaser = false; }
    }
    this.load(true).catch(() => {});
  }

  /** Per-viewer discovered-shrine bitmask from SelfHudState (07 §3.1).
   *  Drives the ✦ Discovered Shrines row in the Secret Deeds panel. */
  setDiscoveredShrines(mask) {
    this.discoveredShrines = mask >>> 0 & 0xff;
  }

  /** QuestCompleted (06 §7.1): toast + forced refetch so the badge lights
   *  up in the Secret Deeds row. Deduped per session via `_seen`. */
  onQuestCompleted(quest) {
    const q = SECRET_QUESTS[quest];
    if (!q) return null;
    if (this._seen.has(q.id)) return null;
    this._seen.add(q.id);
    this.load(true).catch(() => {}); // refetch so the badge lights up
    return { glyph: "✦", name: q.name, quip: `✦ Blessed — ${q.blessing.name}: ${q.blessing.desc}` };
  }
}
