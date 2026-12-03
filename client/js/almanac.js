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
   *  Deduped per session; content is flavor only (04 §4.3 tone rule). */
  discoveryToastText(entryId, kind) {
    if (this._seen.has(entryId)) return null;
    this._seen.add(entryId);
    const info = this.entryInfo(entryId);
    if (!info) return null;
    const glyph = CATEGORY_GLYPH[info.category] ?? "📖";
    if (kind === "bark") return { glyph, name: info.name, quip: info.tease };
    return { glyph: info.category === "relic" ? "🪶" : glyph, name: info.name, quip: info.tease };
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
    summary.innerHTML = `📖 Leshy's Almanac — ${discovered} / 60 entries written <span class="veiled-hint">(the quill is patient; the counters live here, never in the toast)</span>`;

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
      div.innerHTML = `<div class="almanac-icon">${icon}</div><div><div class="almanac-name">${name}</div><div class="${teaseCls}">${tease}</div></div><span class="almanac-cat">${esc(row.category)}</span>`;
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
