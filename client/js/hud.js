// HUD controller: stat bars, hotbar selection, tech pips, evolution prompt,
// radar/leaderboard, kill feed, climate banners, and boss HP banner.

const CLASS_EMOJI = { Sproutling: "🌱", Warden: "🛡️", BioEngineer: "🧬", Raider: "🗡️",
  GroveWarden: "🌳", BioArchitect: "🔬", Stalker: "🐾",
  GaiaTitan: "🌍", EcoMogul: "💰", ApexStalker: "🦅" };
const CLASS_ABILITY = { Sproutling: "Dash", Warden: "Overgrowth", BioEngineer: "EMP Vine-Net",
  Raider: "Razor Dash", GroveWarden: "Overgrowth+", BioArchitect: "EMP+",
  Stalker: "Razor Dash+", GaiaTitan: "Titan Stomp", EcoMogul: "EMP+",
  ApexStalker: "Razor Dash++" };
// Short archetype hints per evolution card (DESIGN.md §4 evolution tree).
const CLASS_HINT = { Warden: "Guardian — tanky tree-healer", BioEngineer: "Builder — cheaper structures",
  Raider: "Skirmisher — fast ranged melee", GroveWarden: "Fortify — armored structures",
  BioArchitect: "Engineer — double turret cap", Stalker: "Hunter — dual darts, structure bane",
  GaiaTitan: "Colossus — knockback immune", EcoMogul: "Tycoon — passive credits",
  ApexStalker: "Apex — burst darts + camouflage" };
const CLIMATE_LABEL = { GaiaBloom: "Leshy's Bloom 🌸", Cool: "Temperate Grove 🌤️",
  SmogHaze: "Koschei's Smog 💨", AcidRain: "Acid Rain 🌧️",
  MegaLumberjackBoss: "⚠ Iron Giant Alert! ⚠", ClimateCatastrophe: "🔥 WORLD FEVER CATASTROPHE" };
const PIPE_BRANCHES = ["Grove", "Law", "Tech"];
const BRANCH_EMOJI = { Grove: "🌳", Law: "🚓", Tech: "⚡" };
// Pip costs per DESIGN.md: Pip 1 = 40, Pip 2 = 80, Pip 3 = 140 Carbon Credits.
const PIP_COSTS = [40, 80, 140];
// Controls line with <kbd> keycap styling (client/style.css #controls-guide kbd).
const CONTROLS_LINE = "<kbd>WASD</kbd> · <kbd>Shift</kbd> Sprint · <kbd>Click</kbd>/<kbd>E</kbd> Chop · <kbd>1–5</kbd> Build · <kbd>Space</kbd> Skill · <kbd>R</kbd> Power · <kbd>G</kbd> Relic · <kbd>B</kbd> Store";
const BOSS_KINDS = new Set(["CeoPolluterBoss", "MegaLumberjack"]);
// Clean display names per boss kind (matches crates/sim step.rs
// lumberjack_display_name) used when the snapshot label is absent.
const BOSS_NAMES = { CeoPolluterBoss: "CEO Polluter", MegaLumberjack: "MEGA-LUMBERJACK" };
// Hover tooltips per side-box branch row (DESIGN.md §3.2 pip effects).
// Used as the native `title` fallback and as CSS ::after tooltip text.
const BRANCH_TIPS = {
  Grove: "🌳 GROVE (Forestry & Sequestration)\nPip 1 (40⚗): Fast Saplings — growth 6.0s → 3.5s, chop yield +25%\nPip 2 (80⚗): Ancient World Tree — upgrade Mature Trees (1,000 HP, −4.0/s carbon, regrows when chopped)\nPip 3 (140⚗): Golden Eco-Shrine — upgrade Trees (−6.5/s carbon, heals allies, +2⚗/s credits)",
  Law: "🚓 LAW (Police & Fortifications)\nPip 1 (40⚗): Patrol Surge — officer cap 3 → 5, officers 150 HP & +35% speed\nPip 2 (80⚗): SWAT Barracks — stations 650 HP, cryo-net rounds (40% slow, 42 dmg)\nPip 3 (140⚗): Eco-Ranger Outpost — 220 HP energy shields, 55 dmg twin lasers, repairs nearby structures +8 HP/s",
  Tech: "⚡ TECH (Energy, Walls & Heavy Ordnance)\nPip 1 (40⚗): Overcharged Grid — solar capacitors +6⚡/s and +15% speed aura within 6 tiles\nPip 2 (80⚗): Poison Thorn Walls — Slot 4 walls 700 HP, stackable 8 dmg/s bio-poison\nPip 3 (140⚗): Seed Mortar Artillery — Slot 5 becomes long-range mortars (16-tile range, 45 AoE dmg, spawns Saplings)" };
// Rich per-class Space-skill tooltips (bottom SKILL slot). Name, effect,
// energy cost (25⚡ = ABILITY_ENERGY_COST, crates/sim) and cooldown (seconds,
// SproutClass::ability_cooldown_secs) for every one of the 10 classes.
// Keys use the wire names (serde-camelCase Rust variants) exactly as
// SelfHudState.sprout_class delivers them.
const SKILL_TIPS = {
  Sproutling: "🌱 Sproutling — Leaf Dash (25⚡ · 6s CD)\n3× speed lunge toward the aim direction dealing 25 AoE leaf-burst damage through enemies hit. Evolve at Lv.5 to unlock stronger path skills.",
  Warden: "🛡️ Warden — Overgrowth (25⚡ · 14s CD)\nInstantly matures your Saplings within 5 tiles and heals you 35 HP. Warden also harvests +20% wood.",
  GroveWarden: "🌳 Grove Warden — Overgrowth (25⚡ · 14s CD)\nSame mature-and-heal burst, on a tougher body (240 HP): your structures within 8 tiles also gain +25% armor.",
  GaiaTitan: "🌍 Gaia Titan — Titan Stomp (25⚡ · 14s CD)\n90 AoE damage, roots enemies 2.5s, and plants 3 free Saplings. Titan is knockback-immune with AoE melee.",
  BioEngineer: "🧬 Bio-Engineer — EMP Vine-Net (25⚡ · 15s CD)\nStuns enemies and disables enemy turrets within 5 tiles for 2.5s (Bulldozers 3s). You also build −20% cheaper.",
  BioArchitect: "🔬 Bio-Architect — EMP Vine-Net (25⚡ · 15s CD)\nThe same 5-tile stun net, on the builder body: turret cap 2→4, station cap 3→5, still −20% build cost.",
  EcoMogul: "💰 Eco-Mogul — EMP Vine-Net+ (25⚡ · 15s CD)\nEMP stun net that also overcharges your turrets +50% fire rate; every owned structure pays you +0.5⚡/s passively.",
  Raider: "🗡️ Raider — Razor Dash (25⚡ · 8s CD)\n3× speed dash dealing 45 damage through every target on the line. Raider also gains +15% sprint speed and ranged Seed Darts.",
  Stalker: "🐾 Woodland Stalker — Razor Dash (25⚡ · 8s CD)\nThe 45-damage dash on the hunter body: dual Seed Darts on primary and +25% damage to structures & bountied players.",
  ApexStalker: "⚡ Apex Stalker — Razor Dash++ (25⚡ · 8s CD)\nThe 45-damage dash plus 3s of camouflage on activation. Primary fires a 3-round Seed Burst (80 melee)." };
// Lineage secondary powers ([R], crates/sim step.rs perform_use_secondary_power):
// Guardian line -> Thorn Lance, Bio line -> Arc Bolt, Stalker line -> Gale
// Chakram. Sproutling shares the Guardian-line Thorn Lance.
const SECONDARY_POWERS = {
  Sproutling: { name: "Thorn Lance", emoji: "🌿" },
  Warden: { name: "Thorn Lance", emoji: "🌿" },
  GroveWarden: { name: "Thorn Lance", emoji: "🌿" },
  GaiaTitan: { name: "Thorn Lance", emoji: "🌿" },
  BioEngineer: { name: "Arc Bolt", emoji: "⚡" },
  BioArchitect: { name: "Arc Bolt", emoji: "⚡" },
  EcoMogul: { name: "Arc Bolt", emoji: "⚡" },
  Raider: { name: "Gale Chakram", emoji: "🌪" },
  Stalker: { name: "Gale Chakram", emoji: "🌪" },
  ApexStalker: { name: "Gale Chakram", emoji: "🌪" },
};
// Secondary-power hover tooltip (bottom POWER slot): effect summary per
// lineage projectile (SECONDARY_POWER_ENERGY_COST 20 / 7s cooldown).
const SECONDARY_TIPS = {
  "Thorn Lance": "🌿 POWER — Thorn Lance (20⚡ · 7s CD)\nGuardian-line [R]: piercing root-lance that roots enemies 1.5s and heals nearby friendly trees/structures +25 HP.",
  "Arc Bolt": "⚡ POWER — Arc Bolt (20⚡ · 7s CD)\nBio-line [R]: chain lightning to up to 3 nearby enemies that also overclocks your turrets/stations (+fire rate).",
  "Gale Chakram": "🌪 POWER — Gale Chakram (20⚡ · 7s CD)\nStalker-line [R]: returning boomerang disc that hits on both passes and grants 1.5s of Overdrive speed.",
};
const el = (id) => document.getElementById(id);
// Quest shrine bit order (QuestShrineKind::ALL order, blessing_bit 1<<0..1<<4).
const QUEST_BIT_ORDER = ["DrownedBell", "AntlerGate", "AshKiln", "StormStone", "WeepingFont"];
// Blessing display metadata (06 §2.1): name + flavor desc + accent per shrine.
const BLESSING_META = {
  DrownedBell: { blessing: "Tidebinder's Toll", desc: "The tide carries your steps along the salt rim.", accent: "#7fd4d9" },
  AntlerGate: { blessing: "Leshy's Patience", desc: "Your saplings hasten toward fullness.", accent: "#4a7c2f" },
  AshKiln: { blessing: "Kiln-Forged Bark", desc: "Your blows strike truer against the fire-carriers.", accent: "#808080" },
  StormStone: { blessing: "Storm-Touched", desc: "The storm steadies your hands and your breath.", accent: "#cfe8ff" },
  WeepingFont: { blessing: "Font's Purity", desc: "The marsh yields its green more generously.", accent: "#9acd32" },
};

// Quest Blessings / Talisman Echoes (06 §2.1/§2.3): compact 5-glyph row
// inside .health-bars. Built once, toggled per bit via classList.
function buildBlessingsRow() {
  const row = el("blessings-row");
  if (!row || row.children.length) return row;
  for (const kind of QUEST_BIT_ORDER) {
    const q = BLESSING_META[kind];
    const g = document.createElement("span");
    g.className = "blessing-glyph";
    g.dataset.quest = kind;
    g.innerHTML = shrineGlyphSvg(kind, q.accent);
    g.title = `${q.blessing} — ${q.desc}`; // native tooltip (row is pointer-events:none)
    row.appendChild(g);
  }
  return row;
}
function shrineGlyphSvg(kind, accent) {
  // Compact 20x20 procedural shrine glyph matching the renderer silhouettes.
  const paths = {
    DrownedBell: `<path d="M10 3 C 7 5, 6 8, 6 11 L 14 11 C 14 8, 13 5, 10 3 Z" fill="${accent}"/><circle cx="10" cy="12.5" r="1.3" fill="${accent}"/><path d="M4 14 Q 10 16.5, 16 14" stroke="${accent}" stroke-width="1.2" fill="none"/>`,
    AntlerGate: `<path d="M6 15 C 6 10, 4.5 8.5, 5.5 4 M9 15 C 9 11.5, 7.5 9.5, 8.5 6.5" stroke="${accent}" stroke-width="1.6" fill="none" stroke-linecap="round"/><path d="M14 15 C 14 10, 15.5 8.5, 14.5 4 M11 15 C 11 11.5, 12.5 9.5, 11.5 6.5" stroke="${accent}" stroke-width="1.6" fill="none" stroke-linecap="round"/>`,
    AshKiln: `<circle cx="10" cy="10" r="6.5" stroke="${accent}" stroke-width="1.4" fill="none" stroke-dasharray="3 2.2"/><circle cx="10" cy="10" r="2" fill="${accent}"/>`,
    StormStone: `<path d="M11 2 L 6 10 H 9 L 7.5 17 L 14 8.5 H 10 Z" fill="${accent}"/>`,
    WeepingFont: `<path d="M4 8.5 Q 10 15, 16 8.5 L 14.5 12.5 Q 10 16.5, 5.5 12.5 Z" fill="${accent}"/><circle cx="10" cy="5.5" r="1.2" fill="${accent}"/>`,
  };
  return `<svg viewBox="0 0 20 20" aria-hidden="true">${paths[kind] ?? `<circle cx="10" cy="10" r="5" fill="${accent}"/>`}</svg>`;
}

// Kill-feed wit layer (04 §3.4 CAUSE_VERB): client-side presentational PRNG
// only — zero determinism impact; never shares strings with server barks.
// Unknown causes fall back to the plain "eliminated (cause)" string.
const CAUSE_VERB = {
  WallSlam: ["wall-slammed", "introduced to a wall"],
  Domino: ["dropped an oak on", "timber-surprised"],
  Parry: ["deflected fate onto", "returned to sender"],
  Snare: ["let the brambles have", "gifted to the thorns"],
  LaserSurf: ["surfed a Police laser into", "rode the light into"],
  Fever: ["overcooked", "audited by the weather"],
  Whirlpool: ["drowned the ledger of", "filed under water"],
  Sirin: ["sang the last note for", "silenced"],
  harvester_slam: ["shockwave-slammed", "flattened under the harvester"],
  PyroSawyer: ["scorch-bolted", "incinerated by the Pyro-Sawyer"],
  ShieldHarvester: ["harvested", "shields-downed by the Shield Harvester"],
};

// P1 XSS fix: escape untrusted strings (display names, kill-feed) before innerHTML.
function escapeHtml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;").replace(/'/g, "&#39;");
}

// -- Loop 3 (09 §1.3/§1.4): ambient town dialogue tables -------------------
// Town display names (crates/protocol TownId::name).
const TOWN_DISPLAY = {
  KorenRootMarket: "Koren' Root-Market", MokrayaZvonnitsa: "Mokraya Zvonnitsa",
  RzhavayaVetka: "Rzhavaya Vetka", GromovoyOutpost: "Gromovoy Outpost",
  BanyaBeloyBerezy: "Banya Beloy Berezy", KuryachyaKhromushka: "Kuryach'ya Khromushka",
  SolyanoyDvor: "Solyanoy Dvor", UgolnoyePrilogie: "Ugol'noye Prilogie",
};
// Speaker ids travel as snake_case strings (e.g. "grandmother_turnip");
// display forms follow crates/protocol AmbientNpcKind::name.
const TOWN_SPEAKER_NAMES = {
  grandmother_turnip: "Grandmother Turnip", toll_clerk_of_nothing: "Toll-Clerk of Nothing",
  yagusha_errand_girl: "Yagusha's Errand-Girl", deacon_rzhanoy: "Deacon Rzhanoy",
  salt_keepers_child: "The Salt-Keeper's Child", miron_defector_brute: "Miron, Defector Brute",
  widow_of_the_line: "Widow of the Line", sleeping_payroll_clerk: "Sleeping Payroll Clerk",
  sestra_groma: "Sestra Groma", rod_keeper: "The Rod-Keeper",
  banya_grandmother: "Banya-Grandmother", quiet_bather: "The Quiet Bather",
  kabatchikha_ulyana: "Kabatchikha Ulyana", turncoat_gardener: "The Turncoat Gardener",
  drowned_fiddler: "A Drowned Fiddler", khan_riba_salt_mother: "Khan-riba Salt-Mother",
  wells_watchman: "The Wells' Watchman", sestra_ugol: "Sestra Ugol'",
  bowl: "The Offering Bowl",
};
// Prettify an unknown snake_case speaker id (future speakers stay readable).
TOWN_SPEAKER_NAMES.prettify = (id) => String(id ?? "").split("_")
  .map((w) => w ? w[0].toUpperCase() + w.slice(1) : w).join(" ");

// Murmur pools per mood (NpcDialogueState pool selector, 09 §1.3): the
// server picks `pool_idx`; the client holds pure folkloric text. Index into
// the table via `pool_idx % lines.length` so any server index stays in range.
const MURMUR_POOLS = {
  Bloom: [
    "“Turnips came up sweet this moon. Even the roots are listening, little seed.”",
    "“You hear it too? The stalls creak a lullaby. Trade gently today.”",
    "“A green day. The moss writes luck on every doorstep — read yours before it dries.”",
    "“Plant one for me, would you? I'll count the leaves from my window.”",
  ],
  Weary: [
    "“Another tally, another dusk. The smokestacks keep their own books, and we owe.”",    "“Sleep light. The saws sing past the tree-line when the forest forgets to hum.”",    "“Everything here is owed to someone. Even the quiet. Especially the quiet.”",
    "“We get by. Salt in the pantry, luck in the thatch — don't ask for more.”",
  ],
  Bracing: [
    "“Wind's turning. Smells like iron and rain — sharpen something.”",
    "“Storm's walking the ridge. Best your roots hold, best your lantern's full.”",
    "“Cold sharpens honest folk and honest axes alike. Which are you carrying?”",
    "“The bells will ring before the trouble does. They always have.”",
  ],
  Grieving: [
    "“We counted the stumps at dawn. The ledger read worse than the wood.”",    "“They took the old oak last night. Nobody slept. Nobody said a word either.”",
    "“Mourn quick, plant quicker. That's how this valley keeps its name.”",    "“The smoke went north. Don't follow it. Don't.”",  ],
  Silent: [
    "…",
    "“…”",
    "…",
    "…",
  ],
};
// Deepened murmurs — the town's thread echo has risen (echo ≥ 3): the
// villager leans closer and the murmur names the conspiracy thread.
const DEEP_MURMURS = [
  "“Closer… you've been doing the forest's remembering, haven't you? Then hear this: the debt was never ours.”",  "“The Guild keeps a second ledger. What we pay in wood, someone pays in silence. Follow the salt.”",  "“Ask the signpost what it lost. Ask it twice — the second time it answers.”",];
// Signpost riddles by echo tier (QuestEcho resonance, 09 §1.4):
// torn (<3), restored (3..=5), capstone armed (≥6).
const SIGNPOST_TIERS = {
  torn: [
    "— …salt t… the …ell was t…ken —— words chewed by weather ——",
    "— …o one cr…sses the …ine with……nothing taken, nothing……—",
    "— DE…THLESS FR…… line or…n. no ……turn ser…ce —— torn ——",
  ],
  restored: [
    "“THE SALT TOLLS THE BELL: WHERE WATER KEEPS A PROMISE, THE THREAD RUNS DEEP.”",
    "“NONE CROSSES THE LINE UNMARKED. WHAT THE RAIL OWES, THE FOREST REMEMBERS.”",
    "“SIX DEBTS, SIX ECHOES. STIR THEM ALL AND THE LAST WORD ARMES ITSELF.”",
  ],
  armed: [
    "“THE CAPSTONE IS ARMED: BRING THE SIXTH ECHO TO THE HEARTLAND, AND THE GROVE WILL ANSWER IN KIND.”",
  ],
};
// Loop 4 (09 Part II): six interlocking threads unlock extra murmur depth
// via match-wide resonance (ClimateStateDto.thread_resonance[6], stored on
// the hud by update()). Thread I (>= 3) adds a fire & debt line to every
// town pool; Thread II (>= 3) deepens Thunder-Ridge (Gromovoy Outpost)
// lines with the sea & storm correspondence.
const FIRE_DEBT_DEPTH = [
  "“Every fire here is a loan, little seed — warmth billed by the hour, and the Guild holds the meter.”",
  "“Mind the kiln tonight. The heat is counted, and the counting never stops.”",
];
const SEA_STORM_DEPTH = [
  "“Salt rides the thunder now. The sea keeps every bell the ridge has lost — and it wants them back.”",
];
// Thread IV (>= 3): warm murmur pools unlock EARLY across all towns (before
// the town's own echo_level reaches 3).
const WARM_MURMURS = [
  "“Come in, come in — the kettle's still warm. Plant something before you go, won't you?”",
  "“You've the look of a seed-carrier. The scar forgives, given time and patience.”",
  "“It's a soft evening — even the turnips are smiling. Sit a while.”",
  "“Good earth under your boots tonight. Spend it on something that grows.”",
];
// Thunder-Ridge town (crates/sim ambient_npcs.rs town_thread_idx neighbors:
// the ridge lines the salt bells answer).
const THUNDER_RIDGE_TOWN = "GromovoyOutpost";

/** Deterministic non-negative offset from speaker/town so distinct NPCs and
 *  signposts don't all index slot 0 of the same murmur/riddle pool. */
function dialogueSeedOffset(ev) {
  const key = `${ev.town ?? ""}:${ev.speaker ?? ""}`;
  let h = 0;
  for (let i = 0; i < key.length; i++) h = (h * 31 + key.charCodeAt(i)) >>> 0;
  return h;
}

/** Compose the dialogue line for a TownDialogue event (client-side text
 *  only — the server sends indexes, never strings). `res` is the live
 *  match-wide thread resonance ([u8; 6], 09 Part II) or null. */
function townDialogueLine(ev, res, cycle = 0) {
  const echo = ev.echo_level ?? 0;
  const idx = ((ev.pool_idx ?? 0) + dialogueSeedOffset(ev) + cycle) >>> 0;
  if (ev.is_signpost) {
    // Progressive riddle restoration (QuestEcho, 09 §1.4): torn < 3,
    // restored 3..=5, capstone armed at ≥ 6.
    const tier = echo >= 6 ? SIGNPOST_TIERS.armed
      : echo >= 3 ? SIGNPOST_TIERS.restored : SIGNPOST_TIERS.torn;
    return tier[idx % tier.length];
  }
  const pool = MURMUR_POOLS[ev.mood] ?? MURMUR_POOLS.Weary;
  // Echo ≥ 3 deepens the murmur into the town's conspiracy thread (09 §1.4).
  if (echo >= 3 && ev.mood !== "Silent") return DEEP_MURMURS[idx % DEEP_MURMURS.length];
  // Thread IV (>= 3): warm murmur pool unlocked earlier across all towns
  // (09 Part II) — the warmth arrives before the town's own echo deepens.
  if ((res?.[3] ?? 0) >= 3 && ev.mood !== "Silent") return WARM_MURMURS[idx % WARM_MURMURS.length];
  return pool[idx % pool.length];
}

/** Loop 4 (09 Part II) extra depth lines under the murmur: Thread I
 *  (resonance ≥ 3) appends a fire & debt line to every town pool; Thread II
 *  (≥ 3) appends the sea & storm correspondence to Thunder-Ridge lines.
 * Signposts and Silent towns never carry the depth voice. */
function threadDepthLines(ev, res, cycle = 0) {
  if (ev.is_signpost || ev.mood === "Silent") return [];
  const idx = ((ev.pool_idx ?? 0) + dialogueSeedOffset(ev) + cycle) >>> 0;
  const lines = [];
  if ((res?.[0] ?? 0) >= 3) lines.push(FIRE_DEBT_DEPTH[idx % FIRE_DEBT_DEPTH.length]);
  if ((res?.[1] ?? 0) >= 3 && ev.town === THUNDER_RIDGE_TOWN)
    lines.push(SEA_STORM_DEPTH[idx % SEA_STORM_DEPTH.length]);
  return lines;
}

/** 24×24 procedural portrait for the town dialogue card (folkloric
 *  silhouette in the town mood wash — villager hood, signpost post, bowl). */
function townPortraitSvg(ev) {
  const acc = ev.is_signpost ? "#c2854a" : "#d9c48a";
  if (ev.is_signpost) {
    return `<svg viewBox="0 0 24 24" aria-hidden="true">` +
      `<line x1="12" y1="22" x2="12" y2="4" stroke="#5a4a2a" stroke-width="2.2" stroke-linecap="round"/>` +
      `<rect x="2" y="5" width="16" height="3.4" rx="0.6" fill="#6a5636" stroke="#3a2e1a" transform="rotate(-3 10 6.7)"/>` +
      `<rect x="4" y="11" width="11" height="3" rx="0.6" fill="#6a5636" stroke="#3a2e1a" transform="rotate(4 9.5 12.5)"/>` +
      `<g stroke="${acc}" stroke-width="1" opacity="0.85">` +
      `<line x1="10.5" y1="8" x2="13.5" y2="8"/><line x1="10.5" y1="12" x2="13.5" y2="12"/><line x1="10.5" y1="16" x2="13.5" y2="16"/></g></svg>`;
  }
  return `<svg viewBox="0 0 24 24" aria-hidden="true">` +
    `<path d="M7 22 C 7 12, 9 6, 12 4 C 15 6, 17 12, 17 22 Z" fill="#3a4a3f" stroke="#2a352c"/>` +
    `<ellipse cx="12" cy="7.5" rx="4" ry="3.2" fill="#0a120e"/>` +
    `<rect x="10.4" y="7" width="3.2" height="1.4" fill="#eaffea" opacity="0.6"/>` +
    `<path d="M6.5 22 Q 12 24.5, 17.5 22" stroke="${acc}" stroke-width="1.6" fill="none" opacity="0.8"/>` +
    `<rect x="17.2" y="8" width="2.4" height="2.8" fill="#ffdf78" stroke="${acc}" stroke-width="0.7" transform="rotate(8 18.4 9.4)"/></svg>`;
}

// 14..=30 C -> hue 210 (blue) .. 8 (red).
function tempToColor(tempC) { const t = Math.max(0, Math.min(1, (tempC - 14) / 16)); return `hsl(${(210 - t * 202).toFixed(0)}, 80%, 45%)`; }

export class HudController {
  constructor({ onSelectSlot, onUseAbility, onBuyTechPip, onSelectEvolution, onPlaceBounty, onToggleMenu, onUseSecondaryPower }) {
    this.onSelectSlot = onSelectSlot; this.onUseAbility = onUseAbility;
    this.onBuyTechPip = onBuyTechPip; this.onSelectEvolution = onSelectEvolution;
    this.onPlaceBounty = onPlaceBounty; this.onUseSecondaryPower = onUseSecondaryPower;
    this.onToggleMenu = onToggleMenu; this.selectedSlot = null; this._climateBannerTimer = null;
    this._catastropheBanner = false;
    this._shownEvoLevel = null;
    // Last written bar values keyed by element id: skip redundant 60 FPS DOM
    // writes in _setBar when number/label/width are unchanged.
    this._barCache = new Map();
    this._buildControlsGuide();
    for (const box of document.querySelectorAll(".inventory-box")) {
      box.addEventListener("click", (e) => { e.stopPropagation();
        const s = Number(box.dataset.slot), next = this.selectedSlot === s ? null : s;
        this.setSelectedSlot(next); this.onSelectSlot?.(next); }); }
    for (const pip of document.querySelectorAll(".box")) {
      pip.addEventListener("click", (e) => { e.stopPropagation(); this.onBuyTechPip?.(pip.dataset.branch); }); }
    // Whole branch row is clickable, not just the tiny pip squares.
    for (const row of document.querySelectorAll(".small-image-container[data-branch]")) {
      row.style.cursor = "pointer";
      const tip = BRANCH_TIPS[row.dataset.branch];
      // data-tip drives the rich CSS ::after tooltip; the static `title` in
      // index.html (GROVE/LAW/TECH pip summaries) stays authoritative.
      if (tip) row.dataset.tip = tip;
      row.addEventListener("click", () => this.onBuyTechPip?.(row.dataset.branch));
    }
    // Class ability card: activate by click as well as the Space hotkey.
    for (const id of ["class-showcase", "ability-badge", "ability-slot"]) {
      const target = el(id);
      if (target) { target.style.cursor = "pointer"; target.addEventListener("click", () => this.onUseAbility?.()); }
    }
    // [R] POWER slot mirrors the SKILL slot: click fires the secondary
    // power at the last known cursor position via onUseSecondaryPower.
    const secondary = el("secondary-slot");
    if (secondary) { secondary.style.cursor = "pointer"; secondary.addEventListener("click", () => this.onUseSecondaryPower?.()); }
    // Side-box collapse toggle (open by default like the original).
    const sideBox = el("side-box-container");
    sideBox.classList.add("open");
    el("side-box-button").addEventListener("click", () => { const willOpen = !sideBox.classList.contains("open");
      sideBox.classList.toggle("open", willOpen); sideBox.classList.toggle("closed", !willOpen); });
    if (this.onToggleMenu) el("menu-button").addEventListener("click", this.onToggleMenu);
    this._buildDeathBanner();
  }

  _buildDeathBanner() {
    if (el("death-banner")) return;
    const banner = document.createElement("div");
    banner.id = "death-banner"; banner.className = "hidden";
    const title = document.createElement("div"); title.className = "death-title";
    title.textContent = "\uD83D\uDC80 YOU DIED";
    const sub = document.createElement("div"); sub.className = "death-sub";
    sub.textContent = "Respawning in a safe grove in a few seconds...";
    banner.append(title, sub); document.body.appendChild(banner);
  }

  _buildControlsGuide() {
    // Compact top-center pill: static controls line + live objective line.
    if (el("controls-guide")) return;
    const guide = document.createElement("div");
    guide.id = "controls-guide";
    const mk = (cls, text) => { const d = document.createElement("div"); d.className = cls; d.innerHTML = text; return d; };
    const objective = mk("guide-objective", "🌱 Chop trees to gather wood");
    guide.append(mk("guide-controls", CONTROLS_LINE), objective);
    document.body.appendChild(guide); this._objectiveEl = objective;
  }

  _objectiveLine(s) {
    if (!s) return null;
    const p = s.unlocked_pips ?? { grove: 0, law: 0, tech: 0 };
    if ((p.grove || 0) + (p.law || 0) + (p.tech || 0) === 0 && (s.carbon_credits ?? 0) >= 40) return "🎯 Step 1: Click GROVE / LAW / TECH (40⚗) on the right panel to upgrade!";
    if (s.xp === 0) return "🎯 Step 2: Walk to a Tree or 🌿 Bush and Click / press E to harvest!";
    if (s.level < 5) return "🎯 Step 3: Build [1] Saplings, [2] Police Station & [3] Solar Panel — reach Lv.5 to Evolve!";
    return "🌟 Press [Space] for Class Ability & upgrade Mature Trees into Ancient World Trees!";
  }

  _updateControlsGuide(selfState) {
    if (!this._objectiveEl) return;
    if ((selfState.firebird_secs_remaining ?? 0) > 0) return; // Firebird banner owns the line.
    if (this.selectedSlot != null) {
      const t = "🔨 BUILD MODE [Slot " + (this.selectedSlot + 1) + "]: Left-Click (or Drag) on map to place · Right-Click to cancel";
      if (this._objectiveEl.textContent !== t) this._objectiveEl.textContent = t;
      return; }
    const line = this._objectiveLine(selfState);
    if (line && line !== this._objectiveEl.textContent) this._objectiveEl.textContent = line; }

  update(selfState, climateState, selectedSlot, entities) {
    if (!selfState) return;
    // Loop 4 (09 Part II): live match-wide thread resonance [0..=6] x 6,
    // read by showTownDialogue when a TownDialogue arrives.
    this._threadResonance = Array.isArray(climateState?.thread_resonance)
      ? climateState.thread_resonance : null;
    this._updateDeathBanner(selfState);
    this._setBar("resources", `${selfState.wood} 🪵`, `| ${selfState.biomass} 🌿 | ${selfState.carbon_credits ?? 0} ⚗`, Math.min(100, (selfState.wood / 500) * 100));
    this._setBar("carbon-emmision", `${Math.round(climateState?.carbon ?? 500)}/1000`,
      "Smoke (Carbon)", ((climateState?.carbon ?? 500) / 1000) * 100);
    const firebirdLeft = selfState.firebird_secs_remaining ?? 0;
    if (firebirdLeft > 0) {
      const firebird = `🔥 FIREBIRD FRENZY (${firebirdLeft.toFixed(1)}s)`;
      if (this._objectiveEl) { this._objectiveEl.textContent = firebird; this._objectiveEl.classList.add("firebird"); }
    } else if (this._objectiveEl) {
      this._objectiveEl.classList.remove("firebird");
    }
    const tempC = climateState?.temperature ?? 22, eventName = climateState?.active_event ?? "Cool";
    const tempEl = el("temp");
    tempEl.dataset.number = `${tempC.toFixed(1)}°C`;
    tempEl.dataset.label = this._updateCatastropheBanner(climateState) ?? (CLIMATE_LABEL[eventName] ?? eventName);
    tempEl.style.setProperty("--temp-color", tempToColor(tempC));
    tempEl.style.setProperty("--width", (((tempC - 14) / 16) * 100).toFixed(1));

    // Health bar with dynamic hue (green -> yellow -> red).
    const hpPct = Math.max(0, selfState.hp / Math.max(1, selfState.max_hp));
    const healthBar = el("health-bar");
    healthBar.dataset.number = `${selfState.hp}/${selfState.max_hp}`; healthBar.dataset.label = "Health";
    healthBar.style.setProperty("--health-color", `hsl(${(hpPct * 120).toFixed(0)}, 55%, 40%)`);
    healthBar.style.setProperty("--width", (hpPct * 100).toFixed(1));
    this._setBar("energy-bar", `${selfState.energy}/${selfState.max_energy}`,
      "Energy 🔋", (selfState.energy / Math.max(1, selfState.max_energy)) * 100);

    // XP bar: xp progress toward the next-level threshold.
    const xpPct = Math.max(0, Math.min(100, (selfState.xp / Math.max(1, selfState.next_level_xp)) * 100));
    const xpBar = el("xp-bar");
    xpBar.dataset.number = `Lv.${selfState.level} (${selfState.xp}/${selfState.next_level_xp} XP)`;
    xpBar.dataset.label = this._className(selfState); xpBar.style.setProperty("--width", xpPct.toFixed(1));
    // Overdrive Power Core buff: electric-gold pill under the XP bar while
    // the golden speed aura is active (hidden otherwise).
    const overdrive = el("overdrive-indicator");
    if (overdrive) {
      const od = selfState.overdrive_secs_remaining ?? 0;
      if (od > 0) { const txt = `⚡ OVERDRIVE ${od.toFixed(1)}s`;
        if (overdrive.textContent !== txt) overdrive.textContent = txt;
        overdrive.classList.remove("hidden"); }
      else overdrive.classList.add("hidden"); }
    this._updateHotbar(selfState);
    this._updateBlessings(selfState);
    this._updateControlsGuide(selfState);
    this._updatePips(selfState.unlocked_pips, selfState.carbon_credits);
    this._updateClassShowcase(selfState);
    this._updateBossBanner(entities, selfState);
    this.setSelectedSlot(selectedSlot === undefined ? this.selectedSlot : selectedSlot);
  }

  /** Keep a persistent firestorm countdown banner while the Catastrophe runs.
   *  Returns the countdown label for the #temp bar, or null when inactive. */
  _updateCatastropheBanner(climateState) {
    const banner = el("climate-banner");
    if (!banner) return null;
    const timer = climateState?.active_event === "ClimateCatastrophe" ? climateState.catastrophe_timer : null;
    if (timer != null && timer > 0) {
      const msg = `🔥 FIRESTORM IN ${Math.ceil(timer)}s — COOL BELOW 28°C!`;
      if (banner.textContent !== msg) banner.textContent = msg;
      banner.classList.remove("hidden");
      clearTimeout(this._climateBannerTimer); // persistent: overrides the 5s auto-hide
      this._catastropheBanner = true;
      return msg;
    }
    if (this._catastropheBanner) { this._catastropheBanner = false; banner.classList.add("hidden"); }
    return null;
  }

  _updateDeathBanner(selfState) {
    const banner = el("death-banner");
    if (!banner) return;
    const dead = selfState.hp <= 0 || selfState.entity_id === 0;
    banner.classList.toggle("hidden", !dead);
    if (!dead) return;
    // A death must never leave the evolution modal stuck half-open.
    const evo = el("evolution-modal");
    if (evo && !evo.classList.contains("hidden")) { evo.classList.add("hidden"); this._shownEvoLevel = null; this._evoOptions = []; }
  }

  _className(selfState) {
    const raw = selfState.sprout_class;
    return typeof raw === "string" ? raw : (raw?.name ?? String(raw ?? "Sproutling")); }
  /** Grove Resonance pill (07 §4): a subtle `✦ RESONANCE` chip appended to
   *  #blessings-row while 2+ full blessings are active. Reuses the row's
   *  layout (W9 — no new top-level DOM node; the row is inside the audited
   *  .health-bars region). */
  setGroveResonance(active) {
    if (!this._blessingsRow) this._blessingsRow = buildBlessingsRow();
    const row = this._blessingsRow;
    if (!row) return;
    if (!this._resonancePill) {
      const pill = document.createElement("span");
      pill.className = "blessing-glyph resonance-pill";
      pill.id = "grove-resonance-pill";
      pill.title = "Grove Resonance — +8% max HP, +2 HP/s";
      pill.textContent = "✦ RESONANCE";
      // Inline pill styling: .blessing-glyph is a 20×20 glyph box; the pill
      // needs auto width + the golden-emerald breathing cue (07 §4). Same
      // height (20px) as the glyph row so the audited .health-bars region
      // geometry is unchanged (W9).
      pill.style.cssText = "width:auto;height:20px;display:inline-flex;align-items:center;" +
        "padding:0 8px;font:700 0.68rem 'Segoe UI',sans-serif;letter-spacing:0.06em;" +
        "color:#ffd700;background:hsla(43,100%,45%,0.16);" +
        "border:1px solid rgba(80,250,123,0.55);border-radius:100vh;" +
        "text-shadow:0 1px 2px #000;";
      row.appendChild(pill);
      this._resonancePill = pill;
    }
    const show = !!active;
    this._resonancePill.classList.toggle("hidden", !show);
    // While active the row itself must stay visible even between masks.
    if (show) row.classList.remove("hidden");
  }

  _setBar(id, number, label, pct) {
    const bar = el(id);
    if (!bar) return;
    const width = Math.max(0, Math.min(100, pct)).toFixed(1);
    let cached = this._barCache.get(id);
    if (!cached) { cached = {}; this._barCache.set(id, cached); }
    if (cached.number !== number) { bar.dataset.number = number; cached.number = number; }
    if (cached.label !== label) { bar.dataset.label = label; cached.label = label; }
    if (cached.width !== width) { bar.style.setProperty("--width", width); cached.width = width; } }

  // Base wood/biomass costs per hotbar slot (DESIGN.md §3.1 build costs).
  // The Bio line (BioEngineer/BioArchitect) gets a -20% discount
  // (mirrors crates/sim build_cost BIO_BUILD_COST_FACTOR 0.8).
  static HOTBAR_COSTS = [
    { wood: 2, biomass: 0 },   // 0: Sapling
    { wood: 50, biomass: 0 },  // 1: Police Station
    { wood: 25, biomass: 10 }, // 2: Solar Capacitor
    { wood: 12, biomass: 4 },  // 3: Vine Wall
    { wood: 70, biomass: 30 }, // 4: Eco-Turret / Seed Mortar
  ];
  /** Quest Blessings glyph row (06 §7.2): one compact glyph per set bit in
   *  self_state.blessings. Echo attunements set the same blessing bits
   *  server-side (50% strength), so the single mask covers both; the
   *  echo_ready offer mask is deliberately NOT rendered (Q7: no HUD element
   *  advertises a shrine until the player is standing at one). */
  _updateBlessings(selfState) {
    if (!this._blessingsRow) this._blessingsRow = buildBlessingsRow();
    const row = this._blessingsRow;
    if (!row) return;
    const mask = selfState.blessings ?? 0;
    row.classList.toggle("hidden", mask === 0);
    if (mask === 0) return;
    // Only the first 5 children are shrine glyphs; any later children are
    // sibling chips (the 07 §4 resonance pill) owned by their own setters.
    const glyphs = row.querySelectorAll(".blessing-glyph[data-quest]");
    for (let i = 0; i < glyphs.length; i++) {
      glyphs[i].classList.toggle("hidden", (mask & (1 << i)) === 0);
    }
  }

  _updateHotbar(selfState) {
    const cls = this._className(selfState);
    const bioDiscount = cls === "BioEngineer" || cls === "BioArchitect";
    const pips = selfState.unlocked_pips ?? { grove: 0, law: 0, tech: 0 };
    const law = pips.law ?? 0, tech = pips.tech ?? 0;
    // Dynamic slot names when unlocked pips upgrade the structure.
    const slotNames = [null,
      law >= 3 ? "RNGR" : law >= 1 ? "SWAT" : "GUARD",
      null, tech >= 2 ? "THORN" : "WALL", tech >= 3 ? "MORTAR" : "TURRET"];
    for (let i = 0; i < 5; i++) {
      const box = document.querySelector(`.inventory-box[data-slot="${i}"]`);
      if (!box) continue;
      let sweep = box.querySelector(".cooldown-sweep");
      if (!sweep) { sweep = document.createElement("div"); sweep.className = "cooldown-sweep"; box.appendChild(sweep); }
      const cd = selfState.hotbar_cooldowns?.[i] ?? 0;
      if (cd > 0) {
        sweep.style.background = "hsla(0, 0%, 0%, 0.55)";
        sweep.style.clipPath = `inset(0 0 ${Math.min(100, cd * 20)}% 0)`;
      } else { sweep.style.background = "none"; sweep.style.clipPath = "none"; }
      // Affordability: gray out the slot when resources fall short.
      const cost = HudController.HOTBAR_COSTS[i];
      const reqWood = bioDiscount ? Math.round(cost.wood * 0.8) : cost.wood;
      const reqBio = bioDiscount ? Math.round(cost.biomass * 0.8) : cost.biomass;
      box.classList.toggle("unaffordable",
        (selfState.wood ?? 0) < reqWood || (selfState.biomass ?? 0) < reqBio);
      // Upgraded slot label — write to DOM only when the text changes.
      if (slotNames[i] != null) {
        const label = box.querySelector(".slot-label");
        if (label && label.textContent !== slotNames[i]) label.textContent = slotNames[i];
      }
    }
    this._updateSecondary(selfState);
  }

  /** [R] POWER slot (hud.js lineage secondary power): cooldown sweep from
   *  `secondary_cooldown_remaining` / `secondary_max_cooldown` and the
   *  lineage-specific label (Thorn Lance / Arc Bolt / Gale Chakram). */
  _updateSecondary(selfState) {
    const slot = el("secondary-slot");
    if (!slot) return;
    const power = SECONDARY_POWERS[this._className(selfState)] ?? SECONDARY_POWERS.Sproutling;
    const icon = el("secondary-icon");
    if (icon && icon.textContent !== power.emoji) icon.textContent = power.emoji;
    const badge = el("secondary-badge");
    const remaining = selfState.secondary_cooldown_remaining ?? 0;
    const max = Math.max(0.1, selfState.secondary_max_cooldown ?? 7);
    const ready = remaining <= 0;
    if (badge) {
      const text = ready ? power.name : `${power.name} ${Math.max(0, remaining).toFixed(1)}s`;
      if (badge.textContent !== text) badge.textContent = text;
      badge.classList.toggle("ready", ready);
      badge.classList.toggle("on-cooldown", !ready);
    }
    let sweep = slot.querySelector(".cooldown-sweep");
    if (!sweep) { sweep = document.createElement("div"); sweep.className = "cooldown-sweep"; slot.appendChild(sweep); }
    if (remaining > 0) {
      // Sweep drains top-down as the cooldown recovers (same visual as
      // the hotbar slots: clip rises from cd*20% to 0 at full recovery).
      const pct = Math.min(100, (remaining / max) * 100);
      sweep.style.background = "hsla(0, 0%, 0%, 0.55)";
      sweep.style.clipPath = `inset(0 0 ${pct.toFixed(1)}% 0)`;
    } else { sweep.style.background = "none"; sweep.style.clipPath = "none"; }
    slot.classList.toggle("ready", ready);
    slot.classList.toggle("on-cooldown", !ready);
    const tip = SECONDARY_TIPS[power.name] ?? SECONDARY_TIPS["Thorn Lance"];
    if (slot.dataset.tip !== tip) slot.dataset.tip = tip;
  }

  _updatePips(pips, carbonCredits) {
    const p = pips ?? { grove: 0, law: 0, tech: 0 };
    const counts = { Grove: p.grove, Law: p.law, Tech: p.tech };
    for (const branch of PIPE_BRANCHES) {
      const unlocked = counts[branch] ?? 0;
      for (let i = 1; i <= 3; i++) {
        const box = document.querySelector(`.box[data-branch="${branch}"][data-pip="${i}"]`);
        if (box) box.classList.toggle("unlocked", i <= unlocked); }
      const cost = PIP_COSTS[unlocked] ?? null; // null => branch fully maxed
      const row = document.querySelector(`.small-image-container[data-branch="${branch}"]`);
      if (row) { const label = row.querySelector(".small-image");
        if (label) label.textContent = `${BRANCH_EMOJI[branch]} ${branch.toUpperCase()} ${cost == null ? "(MAX)" : `(${cost}⚗)`}`;
        row.classList.toggle("affordable", cost != null && (carbonCredits ?? 0) >= cost); }
    }
  }

  _updateClassShowcase(selfState) {
    const name = this._className(selfState), emoji = CLASS_EMOJI[name] ?? "🌱";
    const hudEmoji = el("hud-class-emoji"); if (hudEmoji) hudEmoji.textContent = emoji;
    const showcase = el("class-showcase");
    showcase.querySelector(".class-emoji").textContent = emoji; showcase.querySelector(".class-title").textContent = name;
    const credits = el("credits-pill"); if (credits) credits.textContent = `${selfState.carbon_credits ?? 0} ⚗`;
    const remaining = selfState.ability_cooldown_remaining ?? 0;
    const ready = remaining <= 0 && (selfState.energy ?? 0) >= 25;
    const ability = CLASS_ABILITY[name] ?? "Skill";
    const badge = el("ability-badge");
    // Badge shows the exact current skill name while ready; the countdown
    // replaces it on cooldown so the player sees exactly when it returns.
    badge.textContent = ready ? `${ability} ⚡` : `${ability} ${remaining.toFixed(1)}s`;
    badge.classList.toggle("ready", ready); badge.classList.toggle("on-cooldown", remaining > 0);
    const slot = el("ability-slot"); if (slot) { slot.classList.toggle("ready", ready); slot.classList.toggle("on-cooldown", remaining > 0);
      // Keep the rich hover tooltip (CSS ::after) live for the current
      // class: exact skill name, effect, energy cost (25⚡) and cooldown.
      const tip = SKILL_TIPS[name] ?? SKILL_TIPS.Sproutling;
      if (slot.dataset.tip !== tip) slot.dataset.tip = tip; }
  }

  /** Boss telemetry banner: clean boss name + live HP readout. `selfState`
   *  is accepted for parity with the other _update* helpers; the banner is
   *  fully informative from the tracked boss entity alone. The Awakened
   *  Hollowed Watchman is included via the client-side predicate (07 §2.4:
   *  EntityKind::is_boss() is deliberately NOT extended — the Watchman is
   *  not a wave boss, W7). */
  _updateBossBanner(entities, selfState) {
    const banner = el("boss-hp-banner");
    if (!banner) return;
    const boss = entities?.find ? entities.find((e) => BOSS_KINDS.has(e.kind)
      || (e.kind?.WorldNpc === "HollowedWatchman" && e.max_hp > 1)) : null;
    if (!boss) { banner.classList.add("hidden"); return; }
    banner.classList.remove("hidden");
    const icon = boss.kind === "MegaLumberjack" ? "🔥" : boss.kind?.WorldNpc ? "🕯️" : "🏭"; // 🏭 CEO Polluter / 🔥 Mega / 🕯️ Watchman
    // Prefer the snapshot label, then the clean per-kind name, then the raw kind.
    const name = boss.label || BOSS_NAMES[boss.kind] || (boss.kind?.WorldNpc ? "Hollowed Watchman" : boss.kind);
    const maxHp = Math.max(1, boss.max_hp);
    const hp = Math.max(0, boss.hp);
    const pct = Math.max(0, Math.min(100, (hp / maxHp) * 100));
    const enraged = hp / maxHp <= 0.5;
    el("boss-hp-name").textContent =
      `${icon} ${name} — ${hp}/${maxHp} HP (${pct.toFixed(0)}%)${enraged ? " ⚡ ENRAGED" : ""}`;
    const fill = el("boss-hp-fill");
    if (fill) {
      fill.style.width = `${pct.toFixed(1)}%`;
      fill.classList.toggle("enraged", enraged);
    }
  }

  /** Leaderboard + bounty board refresh (RadarAndLeaderboard snapshot).
   *  Each row shows the player's class emoji (sprout_class, wire name) and
   *  the local player's row is highlighted with both the .self accent and an
   *  explicit (YOU) marker. */
  updateLeaderboard(leaderboard, activeBounties, selfPlayerId) {
    const list = el("leaderboard-list");
    list.innerHTML = "";
    const top = (leaderboard ?? []).slice(0, 5);
    // Add the local player's row as a 6th entry if outside the top 5.
    if (selfPlayerId != null && !top.some((e) => e.player_id === selfPlayerId)) { const self = (leaderboard ?? []).find((e) => e.player_id === selfPlayerId); if (self) top.push(self); }
    for (const entry of top) {
      const li = document.createElement("li");
      const isSelf = entry.player_id === selfPlayerId;
      if (isSelf) li.classList.add("self");
      const cls = typeof entry.sprout_class === "string" ? entry.sprout_class : null;
      const classEmoji = cls && CLASS_EMOJI[cls] ? `${CLASS_EMOJI[cls]} ` : "";
      const youTag = isSelf ? " <b>(YOU)</b>" : "";
      li.innerHTML = `<span class="lb-rank">${entry.rank}.</span><span>${classEmoji}${entry.supporter_badge ? "👑 " : ""}${escapeHtml(entry.display_name)}${youTag}</span><span>${entry.eco_score}</span>`;
      if (this.onPlaceBounty && entry.player_id !== selfPlayerId) {
        const btn = document.createElement("button");
        btn.className = "btn-bounty"; btn.textContent = "+💰";
        btn.title = `Place bounty on ${entry.display_name}`;
        btn.addEventListener("click", () => this.onPlaceBounty(entry.player_id));
        li.appendChild(btn); }
      list.appendChild(li);
    }

    const bountyList = el("bounty-list");
    bountyList.innerHTML = "";
    const bounties = (activeBounties ?? []).slice(0, 2);
    if (bounties.length === 0) { bountyList.innerHTML = "<li>No active bounties</li>"; return; }
    for (const b of bounties) {
      const li = document.createElement("li");
      li.textContent = `💰 ${b.target_name} — ${b.amount} credits`;
      bountyList.appendChild(li); }
  }

  /** Legacy entry point (main.js): delegates to updateLeaderboard. */
  updateRadar(leaderboard, activeBounties, selfPlayerId) {
    this.updateLeaderboard(leaderboard, activeBounties, selfPlayerId);
  }

  showEvolutionPrompt(level, options) {
    const modal = el("evolution-modal");
    // Idempotent: if this same level's modal is already open, do not rebuild
    // the cards (re-attaching click handlers on every snapshot tick).
    if (this._shownEvoLevel === level && !modal.classList.contains("hidden")) return;
    const cards = el("evolution-cards");
    cards.innerHTML = "";
    el("evolution-title").textContent = `Level ${level} — Evolution Available!`;
    this._evoOptions = [];
    for (const opt of options ?? []) {
      const name = typeof opt === "string" ? opt : (opt?.name ?? String(opt));
      const card = document.createElement("div");
      card.className = "evo-card"; card.dataset.evoIndex = this._evoOptions.length;
      const ability = CLASS_ABILITY[name] ? `<p class="evo-ability">Ability: ${CLASS_ABILITY[name]}</p>` : "";
      const hint = CLASS_HINT[name] ? `<p class="evo-hint">${CLASS_HINT[name]}</p>` : "";
      card.innerHTML = `<div class="evo-emoji">${CLASS_EMOJI[name] ?? "🌱"}</div><h3>${name}</h3>${ability}<p>Tier ${level === 5 ? 1 : level === 10 ? 2 : 3} evolution — permanent choice.</p>${hint}<p class="evo-key">Press ${this._evoOptions.length + 1} to choose</p>`;
      card.addEventListener("click", () => this._selectEvolution(opt));
      cards.appendChild(card);
      this._evoOptions.push(opt);
    }
    modal.classList.remove("hidden"); this._shownEvoLevel = level; }

  /** Select the option at index (keyboard 1/2/3 or click); no-op when closed. */
  selectEvolutionIndex(index) {
    const modal = el("evolution-modal");
    if (!modal || modal.classList.contains("hidden")) return false;
    if (index < 0 || index >= (this._evoOptions?.length ?? 0)) return false;
    this._selectEvolution(this._evoOptions[index]);
    return true; }

  /** True while the evolution modal is visible (main.js hotkey guard). */
  isEvolutionModalOpen() {
    const modal = el("evolution-modal");
    return !!modal && !modal.classList.contains("hidden"); }

  _selectEvolution(opt) {
    const modal = el("evolution-modal");
    if (!modal || modal.classList.contains("hidden")) return; // already chosen / closed
    modal.classList.add("hidden"); this._shownEvoLevel = null; this._evoOptions = [];
    this.onSelectEvolution?.(opt); }

  pushEvent(ev) {
    if (!ev) return;
    if (ev.type === "notice") { this._showNotice(ev.message ?? String(ev)); return; }
    if (ev.type === "boss") { this._showNotice(ev.kind ? `⚠ Boss incoming: ${ev.kind}` : "⚠ Boss incoming!"); return; }
    if (ev.type === "kill_feed" || (ev.killer !== undefined && ev.victim !== undefined)) this._pushKillLine(ev);
    else if (ev.type === "climate_banner" || ev.event !== undefined) this._showClimateBanner(ev);
  }
  _showNotice(message) {
    const feed = el("kill-feed");
    if (!feed) return;
    const line = document.createElement("div");
    line.className = "feed-line notice-line";
    line.textContent = `ℹ️ ${message}`;
    feed.appendChild(line);
    while (feed.children.length > 6) feed.removeChild(feed.firstChild);
    setTimeout(() => line.remove(), 6000); }
  _pushKillLine(ev) {
    const feed = el("kill-feed");
    const line = document.createElement("div");
    line.className = "feed-line";
    // Wit composes AFTER escapeHtml (XSS rule): only pre-escaped names enter
    // the template. Wit lines fire only for known chained causes.
    const verbs = CAUSE_VERB[ev.cause ?? ""];
    const killer = escapeHtml(ev.killer ?? "?"), victim = escapeHtml(ev.victim ?? "?");
    if (ev.cause === "evolution") {
      // Celebrations, not eliminations: "🌟 You evolved into Warden!".
      line.classList.add("kf-evo");
      line.innerHTML = `🌟 <b>${killer}</b> ${victim}!`;
    } else if (verbs) {
      const verb = verbs[(Math.random() * verbs.length) | 0];
      line.innerHTML = `<b>${killer}</b> ${verb} ${victim}!`;
    } else {
      line.innerHTML = `<b>${killer}</b> eliminated ${victim} ${ev.cause ? `(${escapeHtml(ev.cause)})` : ""}`;
    }
    feed.appendChild(line);
    while (feed.children.length > 6) feed.removeChild(feed.firstChild);
    setTimeout(() => line.remove(), 6000); }
  _showClimateBanner(ev) {
    const banner = el("climate-banner");
    const eventName = typeof ev.event === "string" ? ev.event : (ev.event?.name ?? String(ev.event ?? ""));
    banner.textContent = ev.message ?? CLIMATE_LABEL[eventName] ?? eventName;
    banner.classList.remove("hidden");
    clearTimeout(this._climateBannerTimer);
    this._climateBannerTimer = setTimeout(() => banner.classList.add("hidden"), 5000);
  }
  getSelectedSlot() { return this.selectedSlot; }
  setSelectedSlot(slot) {
    // Pure setter: never toggles and never re-enters onSelectSlot (fixes the
    // historical selectSlot <-> setSelectedSlot infinite mutual deselect).
    this.selectedSlot = slot === null || slot === undefined ? null
      : Math.max(0, Math.min(4, Number(slot)));
    for (let i = 0; i < 5; i++) this._paintSlot(i);
  }

  _paintSlot(slot) {
    if (slot === null || slot === undefined) return;
    const box = document.querySelector(`.inventory-box[data-slot="${slot}"]`);
    if (box) box.classList.toggle("selected", slot === this.selectedSlot); }

  /** Free-form toast line into the event feed (ℹ️ notice styling). */
  toast(message) { this._showNotice(message); }

  // -- Loop 3 (09 §1.3/§1.4): ambient town dialogue card ----------------

  /** TownDialogue (09 §1.3/§1.4): the #quest-dialogue-box folkloric card
   *  reused for ambient villagers, Offering-Bowl lore replies and signpost
   *  riddles. The protocol carries only `(town, speaker, pool_idx, mood,
   *  echo_level, is_signpost)` — every line below is pure client text
   *  (NpcDialogueState murmur-pool contract). Signposts are echo-gated:
   *  torn riddle at echo_level < 3, restored words at 3..=5, capstone armed
   *  at ≥ 6. Pips show the thread echo_level (0..=6 of 6). */
  showTownDialogue(ev) {
    if (!ev) return;
    const box = document.getElementById("quest-dialogue-box");
    if (!box) return;
    const town = TOWN_DISPLAY[ev.town] ?? String(ev.town ?? "");
    const speaker = TOWN_SPEAKER_NAMES[ev.speaker] ?? TOWN_SPEAKER_NAMES.prettify?.(ev.speaker) ?? String(ev.speaker ?? "");
    // Loop 4 (09 Part II): the live resonance table, carried on the event or
    // stored on the hud by update() (last ClimateStateDto.thread_resonance).
    const res = Array.isArray(ev.thread_resonance) ? ev.thread_resonance : this._threadResonance;
    const cycleKey = `${ev.town ?? ""}:${ev.speaker ?? ""}`;
    this._dialogueCycles ??= new Map();
    const cycle = this._dialogueCycles.get(cycleKey) ?? 0;
    this._dialogueCycles.set(cycleKey, cycle + 1);
    const line = townDialogueLine(ev, res, cycle);
    box.classList.remove("hidden", "blessed");
    document.getElementById("quest-dialogue-portrait").innerHTML = townPortraitSvg(ev);
    document.getElementById("quest-dialogue-title").textContent =
      ev.is_signpost ? `${town} — Whispering Signpost` : `${speaker} · ${town}`;
    const riddle = document.getElementById("quest-riddle");
    riddle.textContent = line;
    // Loop 4 thread depth (09 Part II): Thread I (>= 3) fire & debt line on
    // every town pool, Thread II (>= 3) the sea & storm correspondence on
    // Thunder-Ridge lines — rendered as inherited-style sub-lines under the
    // murmur (signposts and Silent towns never carry the depth voice).
    for (const extra of threadDepthLines(ev, res, cycle)) {
      const sub = document.createElement("div");
      sub.textContent = extra;
      riddle.appendChild(sub);
    }
    // Torn signpost riddles read weather-chewed: sp letterspacing + fade
    // (restored tiers read crisp and full-weight).
    riddle.style.letterSpacing = ev.is_signpost && (ev.echo_level ?? 0) < 3 ? "0.12em" : "";
    riddle.style.opacity = ev.is_signpost && (ev.echo_level ?? 0) < 3 ? "0.85" : "";
    const pips = box.querySelectorAll(".quest-pips .pip");
    pips.forEach((p, i) => p.classList.toggle("lit", i < Math.min(6, ev.echo_level ?? 0)));
    const hint = box.querySelector(".quest-hint");
    if (hint) hint.textContent =
      ev.is_signpost ? "Move to dismiss · [F] to read again" : "Move to dismiss · [F] to listen again";
  }
}

export { CLASS_EMOJI, CLASS_ABILITY, CLIMATE_LABEL, tempToColor, SKILL_TIPS, SECONDARY_POWERS };
