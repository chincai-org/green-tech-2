// 60 FPS canvas renderer: vendored PNG sprites (`client/assets/img/`), rich structure/rock art, projectiles,
// climate-tinted world, tile grid, aim/swing combat, build ghost, emote bubbles,
// Sanctuary Core / raid-radar compass visuals.
// Status FX: invisible (alpha), dashing (afterimages), shield (cyan ring),
// rooted (vine ring), stunned (spinning stars). Projectile art per ProjectileKind.

const TILE = 64;
// World tile extent (Loop 1: 320×320). Flora loop culls to this bound.
const WORLD_TILES = 320;
const IMG_PATHS = { tree: "assets/img/tree.png", lumberjack: "assets/img/lumberjack.png", sproutFront: "assets/img/sproutFront.png", sproutBack: "assets/img/sproutBack.png", sproutLeft: "assets/img/sproutLeft.png", sproutRight: "assets/img/sproutRight.png" };
const SPROUT_IMGS = { Front: "sproutFront", Back: "sproutBack", Left: "sproutLeft", Right: "sproutRight" };
const CLIMATE_TINTS = { GaiaBloom: "rgba(160,255,170,0.10)", Cool: null, SmogHaze: "rgba(90,90,80,0.16)", AcidRain: "rgba(140,200,60,0.14)", MegaLumberjackBoss: "rgba(120,60,0,0.12)", ClimateCatastrophe: "rgba(200,60,20,0.22)" };
// Lumberjack faction visuals: [scale, tint, aura].
const LJ = { RegularLumberjack: [1, "#808080", null], ChainsawBrute: [1.35, "#a0522d", "#ff8c00"], BulldozerMech: [1.7, "#4a4a5a", "#ff4500"], CeoPolluterBoss: [2.1, "#1a1a2e", "#a020f0"], MegaLumberjack: [2.8, "#3a3a3a", "#ff0000"], PyroSawyer: [1.15, "#e25822", "#ff4500"], ShieldHarvester: [1.5, "#4a7089", "#38b6ff"] };
const STRUCT = { PoliceStation: { color: "#ff0000", badge: "P" }, SwatBarracks: { color: "#00008b", badge: "S" }, EcoRangerOutpost: { color: "#0e7c66", badge: "E" }, SolarPanel: { color: "#f1c40f" }, WindCapacitor: { color: "#ecf0f1" }, VineWall: { color: "#2e8b57" }, PoisonThornWall: { color: "#8a2be2" }, EcoTurret: { color: "#40E0D0" }, SeedMortar: { color: "#228b22" }, Rock: { color: "#808080" }, OvergrowthPatch: { color: "#1e7a4a" } };
// Entities that permanently block new placement on a tile (Rocks, bushes,
// and every built structure). Trees are special-cased: Slot 1 on your own
// Mature Tree is an upgrade, not a blocked placement.
const BLOCKING_KINDS = new Set(["Rock", "OvergrowthPatch", "PoliceStation", "SwatBarracks", "EcoRangerOutpost", "SolarPanel", "WindCapacitor", "VineWall", "PoisonThornWall", "EcoTurret", "SeedMortar"]);
// Per-structure effect radius shown while placing (px, screen == world units).
// Loop 6: smart build placement rings — Police Station 10 tiles, Solar Panel
// 6 tiles, Eco-Turret 12 tiles (16 tiles with TECH >= 3 pips).
const GHOST_RINGS = { 0: { r: 192, rgba: "rgba(80,255,120,0.5)" } };
const GHOST_RANGE_TILES = { 1: 10, 2: 6, 4: 12 };
const GHOST_RANGE_RGBA = { 1: "rgba(0,229,255,0.5)", 2: "rgba(255,215,0,0.5)", 4: "rgba(64,224,208,0.55)" };
// Loop 7: edge-only climate vignette tints (max alpha 0.14 for clarity).
const CLIMATE_VIGNETTE = {
  GaiaBloom: "255,199,158",               // soft pink-gold
  AcidRain: "176,200,90",                // toxic amber-green
  MegaLumberjackBoss: "255,120,70",      // warm ember-red
  ClimateCatastrophe: "255,120,70",      // warm ember-red
};
const TREE_SZ = { Sapling: 24, Young: 40, Mature: 56, AncientWorldTree: 76, GoldenEcoShrine: 70 };
const EMOTE_ICONS = { emote_wave: "👋", emote_laugh: "😂", emote_cry: "😢", emote_salute: "🫡", emote_nature_salute: "🌿🫡" };
// Fallback dash direction when snapshot velocity is zero: sprite facing.
const FACING_DIR = { Front: Math.PI / 2, Back: -Math.PI / 2, Left: Math.PI, Right: 0 };
const ORDER = { Rock: 0, PowerCore: 1, VineWall: 1, PoisonThornWall: 1, OvergrowthPatch: 1, SolarPanel: 2, WindCapacitor: 2, EcoTurret: 2, SeedMortar: 2, PoliceStation: 3, SwatBarracks: 3, EcoRangerOutpost: 3, Tree: 4, PoliceOfficer: 5, Sprout: 6, RegularLumberjack: 6, ChainsawBrute: 6, BulldozerMech: 6, PyroSawyer: 6, ShieldHarvester: 6, CeoPolluterBoss: 7, MegaLumberjack: 8, Cryptid: 6, QuestShrine: 4, WorldNpc: 5, AmbientNpc: 5, OfferingBowl: 4, WhisperingSignpost: 4 };
// PowerCore pickup palettes: orb/glow/ring per PowerCoreKind (gold / cyan / violet).
const CORE_STYLE = {
  Overdrive: { orb: "#ffd700", glow: "rgba(255,215,0,0.30)", ring: "#ffd700" },
  ShieldCell: { orb: "#00e5ff", glow: "rgba(0,229,255,0.28)", ring: "#00e5ff" },
  TeslaCharge: { orb: "#a020f0", glow: "rgba(160,32,240,0.30)", ring: "#c860ff" },
};
const GHOST_LABELS = ["1: Sapling (2🪵)", "2: Police Station (50🪵)", "3: Solar Panel (25🪵 10🌿)", "4: Vine Wall (12🪵 4🌿)", "5: Eco-Turret (70🪵 30🌿)"];
const SWING_MS = 300, HIT_FLASH_MS = 160, BUILD_RANGE = 896, HOME_ARROW_DIST = 70, THREAT_ARROW_DIST = 60, HOME_OFFSCREEN = 450, THREAT_RANGE = 900;
// -- Living-world render tables (03 §6 / 04; Erratum #5) ---------------------
// Telegraph decal kind codes — must mirror crates/protocol TELEGRAPH_* consts.
const TELEGRAPH_KINDS = { 0: "cone", 1: "ring", 2: "diamond", 3: "charge" };
// 10 strain tints: { canopy, bark, accent (FX/aura) }.
const STRAIN_STYLE = {
  IronbarkOak: { canopy: "#3a5f4a", bark: "#5a6a7a", accent: "#b8c4d0" },
  GaiaCherry: { canopy: "#ffb7c5", bark: "#8a5a2b", accent: "#ffd9b3" },
  GoldenGinkgo: { canopy: "#ffd700", bark: "#b8860b", accent: "#fff2b3" },
  BrambleThorn: { canopy: "#4a148c", bark: "#2a0a3a", accent: "#7b2fbf" },
  VoltBirch: { canopy: "#d8e8e0", bark: "#e8f0e6", accent: "#40e0d0" },
  SporeCapAsh: { canopy: "#1e7a4a", bark: "#2e5b1f", accent: "#9acd32" },
  FrostPine: { canopy: "rgba(168,216,234,0.55)", bark: "#e8f0e6", accent: "#a8d8ea" },
  BloodAlder: { canopy: "rgba(160,32,32,0.85)", bark: "#5a1a0a", accent: "#a02020" },
  CharcoalBonsai: { canopy: "#3a2a1a", bark: "#1a1a1a", accent: "#ff7b25" },
  WeepingWillow: { canopy: null, bark: "#3a5f4a", accent: "#7fd4d9" },
};
// 12 cryptid body palettes: { size, main, accent, glow }.
const CRYPTID_STYLE = {
  ZharPtitsa: { w: 56, h: 40, main: "#ffd700", accent: "#ff7b25", glow: "#ffd700" },
  BabaYagaHut: { w: 72, h: 84, main: "#8a5a2b", accent: "#5a3a1a", glow: "#ffb7c5" },
  Rusalka: { w: 36, h: 56, main: "#7fd4d9", accent: "#3a5f4a", glow: "#7fd4d9" },
  KoscheiDuck: { w: 40, h: 32, main: "#f5f5f0", accent: "#daa520", glow: "#daa520" },
  Domovoi: { w: 20, h: 20, main: "#d4a373", accent: "#4a7c2f", glow: "#ffb347" },
  AlbinoStag: { w: 64, h: 64, main: "#f5f5f0", accent: "#e8e8e8", glow: "#ffd700" },
  BeetleSwarm: { w: 60, h: 36, main: "#ffd700", accent: "#b8860b", glow: "#fff2b3" },
  MeteorCrater: { w: 128, h: 128, main: "#3a2a1a", accent: "#ff7b25", glow: "#ffd700" },
  GhostSapling: { w: 24, h: 24, main: "rgba(232,240,230,0.5)", accent: "#e8f0e6", glow: "#e8f0e6" },
  LeshyShadow: { w: 48, h: 48, main: "#0e2418", accent: "#4a7c2f", glow: "#4a7c2f" },
  Sirin: { w: 44, h: 52, main: "#3a2a5a", accent: "#7b2fbf", glow: "#7b2fbf" },
  Vodyanoy: { w: 40, h: 40, main: "#2f6d4f", accent: "#a8d8ea", glow: "#a8d8ea" },
};
// 6 hybrid Sprout forms: silhouette tint + aura accent + glyph.
const HYBRID_STYLE = {
  VodyanoyConductor: { tint: "#2f6d4f", aura: "#7fd4d9", glyph: "🌊" },
  IronSapling: { tint: "#5a6a7a", aura: "#b8c4d0", glyph: "⚙" },
  ZharPtitsaHerald: { tint: "#ff7b25", aura: "#ffd700", glyph: "🔥" },
  YagaApprentice: { tint: "#5a3a1a", aura: "#ffb7c5", glyph: "🏠" },
  StormWarden: { tint: "#3a4a5a", aura: "#cfe8ff", glyph: "⚡" },
  BlightRoot: { tint: "#2a0a3a", aura: "#7b2fbf", glyph: "🌑" },
};
const COMBO_RANK_COLORS = { B: "#cd7f32", A: "#d9dde6", S: "#ffd700", Sss: "#ff7b25" };
// -- Towns & Landmarks (09 §1.3; Loop 2) --------------------------------------
// The eight regional towns (tile-band centers, matching crates/protocol
// TownId::tile_band midpoints) + five landmarks (canonical anchor tiles).
// Pure procedural Canvas2D art (C8: zero binary assets). Exported for the
// minimap's town diamond markers (single source of truth).
export const TOWNS = [
  { id: "KorenRootMarket",     tx: 135, ty: 94,  name: "Koren' Root-Market",    apron: "rgba(46,139,87,0.25)" },
  { id: "MokrayaZvonnitsa",    tx: 269, ty: 77,  name: "Mokraya Zvonnitsa",     apron: "rgba(127,212,217,0.20)" },
  { id: "RzhavayaVetka",       tx: 103, ty: 288, name: "Rzhavaya Vetka",        apron: "rgba(120,70,40,0.22)" },
  { id: "GromovoyOutpost",     tx: 35,  ty: 91,  name: "Gromovoy Outpost",      apron: "rgba(90,100,110,0.22)" },
  { id: "BanyaBeloyBerezy",    tx: 70,  ty: 70,  name: "Banya Beloy Berezy",    apron: "rgba(232,240,230,0.16)" },
  { id: "KuryachyaKhromushka", tx: 138, ty: 174, name: "Kuryach'ya Khromushka", apron: "rgba(62,80,50,0.25)" },
  { id: "SolyanoyDvor",        tx: 276, ty: 122, name: "Solyanoy Dvor",         apron: "rgba(240,238,228,0.28)" },
  { id: "UgolnoyePrilogie",    tx: 102, ty: 146, name: "Ugol'noye Prilogie",    apron: "rgba(58,42,26,0.26)" },
];
const LANDMARKS = [
  { id: "LanternCape",    tx: 19,  ty: 19 },
  { id: "QuietCommons",   tx: 176, ty: 114 },
  { id: "OakChainStump",  tx: 300, ty: 160 },
  { id: "DucksSecondPond", tx: 150, ty: 270 },
  { id: "MileZero",       tx: 14,  ty: 300 },
];
// TownMood wash (overlay tint), accent & structure alpha (ClimateStateDto.town_moods).
// Per-town render accent (Loop 3 props/NPCs), matching each town's identity:
// market moss-gold, salt-bell cyan, rail rust, storm steel, birch pale,
// tavern amber, salt-white, hearth ember.
const TOWN_ACCENT = {
  KorenRootMarket: "#9acb68", MokrayaZvonnitsa: "#7fd4d9", RzhavayaVetka: "#c2854a",
  GromovoyOutpost: "#cfe8ff", BanyaBeloyBerezy: "#e8f0e6", KuryachyaKhromushka: "#d9a44a",
  SolyanoyDvor: "#f0eee4", UgolnoyePrilogie: "#ff9a4a",
};
// 09 §1.3 Loop 3: each AmbientNpcKind's home town (crates/protocol
// AmbientNpcKind::town) for the town-tinted cloak/sash coloring.
const AMBIENT_NPC_TOWN = {
  GrandmotherTurnip: "KorenRootMarket", TollClerkOfNothing: "KorenRootMarket", YagushaErrandGirl: "KorenRootMarket",
  DeaconRzhanoy: "MokrayaZvonnitsa", SaltKeepersChild: "MokrayaZvonnitsa",
  MironDefectorBrute: "RzhavayaVetka", WidowOfTheLine: "RzhavayaVetka", SleepingPayrollClerk: "RzhavayaVetka",
  SestraGroma: "GromovoyOutpost", RodKeeper: "GromovoyOutpost",
  BanyaGrandmother: "BanyaBeloyBerezy", QuietBather: "BanyaBeloyBerezy",
  KabatchikhaUlyana: "KuryachyaKhromushka", TurncoatGardener: "KuryachyaKhromushka", DrownedFiddler: "KuryachyaKhromushka",
  KhanRibaSaltMother: "SolyanoyDvor", WellsWatchman: "SolyanoyDvor",
  SestraUgol: "UgolnoyePrilogie",
};
// 09 §1.3 Loop 3 villager display names (crates/protocol AmbientNpcKind::name).
const AMBIENT_NPC_NAMES = {
  GrandmotherTurnip: "Grandmother Turnip", TollClerkOfNothing: "Toll-Clerk of Nothing", YagushaErrandGirl: "Yagusha's Errand-Girl",
  DeaconRzhanoy: "Deacon Rzhanoy", SaltKeepersChild: "The Salt-Keeper's Child",
  MironDefectorBrute: "Miron, Defector Brute", WidowOfTheLine: "Widow of the Line", SleepingPayrollClerk: "Sleeping Payroll Clerk",
  SestraGroma: "Sestra Groma", RodKeeper: "The Rod-Keeper",
  BanyaGrandmother: "Banya-Grandmother", QuietBather: "The Quiet Bather",
  KabatchikhaUlyana: "Kabatchikha Ulyana", TurncoatGardener: "The Turncoat Gardener", DrownedFiddler: "A Drowned Fiddler",
  KhanRibaSaltMother: "Khan-riba Salt-Mother", WellsWatchman: "The Wells' Watchman",
  SestraUgol: "Sestra Ugol'",
};
const TOWN_MOOD_STYLE = {
  Bloom:    { wash: "rgba(110,231,183,0.16)", alpha: 1.0 },
  Weary:    { wash: "rgba(201,168,106,0.14)", alpha: 0.85 },
  Bracing:  { wash: "rgba(160,216,234,0.14)", alpha: 0.95 },
  Grieving: { wash: "rgba(123,47,191,0.12)",  alpha: 0.75 },
  Silent:   { wash: "rgba(120,120,120,0.12)", alpha: 0.6 },
};
// Loop 4 (09 Part II): each town's primary interlocking thread (mirrors
// crates/sim ambient_npcs.rs town_thread_idx) — used to gate the Whispering
// Signpost capstone golden halo on that thread's resonance reaching 6.
const TOWN_THREAD_IDX = {
  KorenRootMarket: 3, MokrayaZvonnitsa: 1, RzhavayaVetka: 5,
  GromovoyOutpost: 2, BanyaBeloyBerezy: 0, KuryachyaKhromushka: 4,
  SolyanoyDvor: 5, UgolnoyePrilogie: 0,
};

function now0() { return performance.now(); }

export class Renderer {
  constructor(canvasId = "game-canvas") {
    this.canvas = typeof canvasId === "string" ? document.getElementById(canvasId) : canvasId;
    this.ctx = this.canvas.getContext("2d"); this.images = {}; this.camera = { x: 10240, y: 10240 }; // world center (320 * 64 / 2)
    this.aimAngle = 0; this.swingTimer = 0; this.swingAngle = 0;
    this.lastHpById = new Map(); this.hitFlashById = new Map(); this.emotes = new Map(); this._lastDraw = performance.now();
    // Living-world render state: telegraph decals (TelegraphPainted),
    // domino falls, ley-line arcs, parry flashes, combo/hybrid overlays.
    this.decals = [];            // { kind, x, y, radius, fill, born }
    this.dominos = [];           // { x, y, dirX, dirY, stage, born } (telegraph + fall)
    this.leyArcs = [];           // { ax, ay, bx, by, hops, born }
    this.parryFx = [];           // { x, y, born }
    this.snareFx = [];           // { x, y, phase, born } shimmering-stealth + snap tell
    this.bossPhases = new Map(); // entity id -> { phase, until }
    this.flowTrail = [];         // local Flow ribbon ring buffer { x, y, t }
    this._combatHot = 0;         // >0 while combat is near: mutes ally trails (Erratum #5)
    this._lastFlowSample = 0;
    this._relicAtlas = null; this._strainAtlas = new Map(); this._cryptidAtlas = new Map();
    for (const [key, path] of Object.entries(IMG_PATHS)) { const img = new Image(); img.src = path; this.images[key] = img; }
    this.resize(); addEventListener("resize", () => this.resize()); }
  resize() { // HiDPI: backing store scaled by devicePixelRatio (clamped 1..=2); w/h stay in CSS pixels.
    const dpr = Math.max(1, Math.min(2, window.devicePixelRatio || 1));
    this.dpr = dpr;
    this.canvas.width = Math.floor(innerWidth * dpr);
    this.canvas.height = Math.floor(innerHeight * dpr);
    this.w = innerWidth; this.h = innerHeight; }
  worldToScreen(x, y, sh = { x: 0, y: 0 }) { return { x: x - this.camera.x + this.w / 2 + sh.x, y: y - this.camera.y + this.h / 2 + sh.y }; }
  screenToWorld(sx, sy) { return { x: sx + this.camera.x - this.w / 2, y: sy + this.camera.y - this.h / 2 }; }
  setCamera(x, y) { this.camera.x = x; this.camera.y = y; }
  setAim(angle) { this.aimAngle = angle; } // live aim angle for the local player's chevron
  triggerSwing(angle) { this.swingTimer = SWING_MS; this.swingAngle = angle; }
  _img(key) { const i = this.images[key]; return i && i.complete && i.naturalWidth > 0 ? i : null; }
  showEmote(playerId, emoteId) { // canvas speech bubble for ~2.8s
    this.emotes.set(playerId, { icon: EMOTE_ICONS[emoteId] ?? "🌱", expires: performance.now() + 2800 }); }

  /** TelegraphPainted event -> ground decal (kind codes mirror TELEGRAPH_*).
   *  Painted in the TOP layer so it reads above all additive auras. */
  paintTelegraph(kind, x, y, radius, fillSecs) {
    if (this.decals.length > 24) this.decals.shift(); // rate cap
    this.decals.push({ kind: TELEGRAPH_KINDS[kind] ?? "ring", x, y, radius, fill: Math.max(0.2, fillSecs), born: performance.now() }); }
  /** DominoTelegraph event -> 36-tick fall line. */
  addDomino(x, y, dirX, dirY, stage) {
    if (this.dominos.length > 16) this.dominos.shift();
    this.dominos.push({ x, y, dirX, dirY, size: TREE_SZ[stage] ?? 48, born: performance.now() }); }
  /** Ley arc between two nodes (hops 1..3 decay the intensity). */
  addLeyArc(ax, ay, bx, by, hops = 1) {
    if (this.leyArcs.length > 12) this.leyArcs.shift();
    this.leyArcs.push({ ax, ay, bx, by, hops, born: performance.now() }); }
  /** ParryLanded event -> white spark star (1-frame flash + 120 ms star). */
  addParry(x, y) {
    if (this.parryFx.length > 8) this.parryFx.shift();
    this.parryFx.push({ x, y, born: performance.now() }); }
  /** Shimmering Stealth Vine Snare (Erratum #2): faint disturbed-earth
   *  shimmer; `snap` true during the 0.35 s pre-root snap telegraph. */
  addSnare(x, y, snap = false) {
    if (!snap) { // dedupe persistent shimmers by tile
      const kx = Math.floor(x / 64), ky = Math.floor(y / 64);
      if (this.snareFx.some((sn) => Math.floor(sn.x / 64) === kx && Math.floor(sn.y / 64) === ky)) return; }
    if (this.snareFx.length > 12) this.snareFx.shift();
    this.snareFx.push({ x, y, snap, born: performance.now() }); }
  /** BossPhaseChange event -> phase shock ring at the boss. */
  addBossPhase(x, y, phase) { this.bossPhases.set(x * 131071 ^ Math.floor(y), { phase, until: performance.now() + 2000 }); }
  /** Local Flow ribbon sample (02 §1.9): 10-sample ring buffer, 50 ms cadence. */
  sampleFlow(x, y, active, now = performance.now()) {
    if (!active) { this.flowTrail.length = 0; return; }
    if (now - this._lastFlowSample < 50) return;
    this._lastFlowSample = now;
    this.flowTrail.push({ x, y, t: now });
    if (this.flowTrail.length > 10) this.flowTrail.shift(); }

  _pruneFx(now) {
    this.decals = this.decals.filter((d) => now - d.born < (d.fill + 0.4) * 1000);
    this.dominos = this.dominos.filter((d) => now - d.born < 1600);
    this.leyArcs = this.leyArcs.filter((a) => now - a.born < 900);
    this.parryFx = this.parryFx.filter((p) => now - p.born < 260);
    this.snareFx = this.snareFx.filter((sn) => sn.snap ? now - sn.born < 350 : now - sn.born < 45000);
  }

  /** Main frame draw. state: renderState; opts: { ghost, combatHot }.
   *  Render order enforces the 4-layer visual priority (Erratum #5):
   *  Telegraphs > Threats > Player > Juice — additive `lighter` auras are
   *  collected during the entity pass and painted AFTER the threat layer but
   *  BEFORE telegraph decals, so boss tells always read above the glow. */
  draw(state, particles, shake = { x: 0, y: 0 }, opts = {}) {
    const ctx = this.ctx, now = performance.now();
    this.swingTimer = Math.max(0, this.swingTimer - Math.max(0, now - this._lastDraw)); this._lastDraw = now;
    if (state?.entities) this._pruneTrackedIds(state.entities);
    for (const [id, em] of this.emotes) { if (em.expires <= now) this.emotes.delete(id); } // prune expired bubbles
    this._combatHot = opts.combatHot ? 1 : Math.max(0, this._combatHot - 0.03);
    this._pruneFx(now);
    const dpr = this.dpr || 1; ctx.setTransform(dpr, 0, 0, dpr, 0, 0); ctx.fillStyle = "#1c6340"; ctx.fillRect(0, 0, this.w, this.h); // dark forest green
    if (!state) return;
    this._gridLines(shake);
    this._groundFlora(ctx, shake, state);
    // Ground layer: procedural towns & landmarks (09 §1.3) — above the biome
    // pass, beneath every entity silhouette.
    this.drawTownsAndLandmarks(ctx, this.camera.x + shake.x, this.camera.y + shake.y, this.w, this.h, state?.climate);
    // Ground layer: ley arcs + vine snares (shimmering stealth, Erratum #2) + domino shadows.
    this._leyArcs(ctx, shake, now);
    this._snareDecals(ctx, shake, now);
    this._dominoShadows(ctx, shake, now);
    // Threat layer: entities (sorted). Additive auras defer to the aura pass.
    this._auraQueue = [];
    if (state.entities) this._entities(ctx, state.entities, shake, state, now);
    if (state.projectiles) this._projectiles(ctx, state.projectiles, shake);
    this._auraPass(ctx, now); // additive glow UNDER telegraphs, above entities
    this._flowRibbon(ctx, shake, now); // Flow-State wind ribbon (juice layer)
    if (!opts.ghost && state?.entities && state?.self_state) this._meleeTargetRing(ctx, state, shake);
    if (opts.ghost) this._ghost(ctx, opts.ghost, state);
    // TELEGRAPH LAYER (top visual priority): boss decals, domino falls,
    // parry flash — painted above every `lighter` aura.
    this._telegraphDecals(ctx, shake, now, state);
    this._dominoFalls(ctx, shake, now);
    this._parryFx(ctx, shake, now);
    if (particles) { ctx.save(); ctx.translate(-this.camera.x + this.w / 2 + shake.x, -this.camera.y + this.h / 2 + shake.y); particles.draw(ctx); ctx.restore(); }
    const tint = state.climate && CLIMATE_TINTS[state.climate.active_event];
    if (tint) { ctx.fillStyle = tint; ctx.fillRect(0, 0, this.w, this.h); }
    this._climateAtmosphere(ctx, state, now);
    this._climateVignette(ctx, state, now);
    if (state.climate?.active_event === "ClimateCatastrophe") this._catastropheVignette(ctx, now);
    this._offscreenBossArrows(ctx, state, this.camera.x + shake.x, this.camera.y + shake.y, this.w, this.h);
    this._compass(ctx, state); }
  _catastropheVignette(ctx, now) { // animated crimson pulse around the screen edges
    const pulse = Math.sin(now * 0.006);
    const alpha = 0.18 + 0.14 * (0.5 + 0.5 * pulse); // 0.18..0.32 breathing edge glow
    const w = this.w, h = this.h, maxR = Math.hypot(w, h) / 2;
    const grad = ctx.createRadialGradient(w / 2, h / 2, maxR * 0.62, w / 2, h / 2, maxR);
    grad.addColorStop(0, "rgba(180,20,10,0)");
    grad.addColorStop(1, `rgba(200,30,15,${alpha.toFixed(3)})`);
    ctx.save();
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);
    ctx.strokeStyle = `rgba(255,60,30,${(0.25 + 0.3 * Math.abs(pulse)).toFixed(3)})`;
    ctx.lineWidth = 2;
    ctx.strokeRect(1, 1, w - 2, h - 2);
    ctx.restore(); }
  /** Loop 7: subtle edge-only radial vignette tinted by the active climate
   *  event. Max opacity 0.14 (with a gentle breathing) so gameplay clarity
   *  stays crisp — the center of the screen stays completely clear. */
  _climateVignette(ctx, state, now) {
    const rgb = CLIMATE_VIGNETTE[state?.climate?.active_event];
    if (!rgb) return;
    const breathe = 0.10 + 0.04 * (0.5 + 0.5 * Math.sin(now * 0.0016)); // 0.10..0.14
    const w = this.w, h = this.h, maxR = Math.hypot(w, h) / 2;
    const grad = ctx.createRadialGradient(w / 2, h / 2, maxR * 0.72, w / 2, h / 2, maxR);
    grad.addColorStop(0, `rgba(${rgb},0)`);
    grad.addColorStop(1, `rgba(${rgb},${breathe.toFixed(3)})`);
    ctx.save();
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);
    ctx.restore(); }
  _pruneTrackedIds(entities) { // keep only IDs present in this snapshot: never wipe live hit flashes
    const seen = new Set(entities.map((e) => e.id));
    for (const id of this.lastHpById.keys()) if (!seen.has(id)) this.lastHpById.delete(id);
    for (const id of this.hitFlashById.keys()) if (!seen.has(id)) this.hitFlashById.delete(id); }
  _gridLines(shake) { // 1px black tile grid (64 u tiles) — the classic Lukomorye floor.
    const ctx = this.ctx, offX = ((this.camera.x - this.w / 2 + shake.x) % TILE + TILE) % TILE, offY = ((this.camera.y - this.h / 2 + shake.y) % TILE + TILE) % TILE;
    ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1; ctx.beginPath();
    for (let x = -offX; x <= this.w; x += TILE) { ctx.moveTo(x + 0.5, 0); ctx.lineTo(x + 0.5, this.h); }
    for (let y = -offY; y <= this.h; y += TILE) { ctx.moveTo(0, y + 0.5); ctx.lineTo(this.w, y + 0.5); }
    ctx.stroke(); }
  _groundFlora(ctx, shake, state) { // Deterministic world-anchored moss patches, grass tufts & blossoms.
    const camLeft = this.camera.x - this.w / 2 + shake.x, camTop = this.camera.y - this.h / 2 + shake.y;
    const tx0 = Math.max(0, Math.floor(camLeft / TILE)), tx1 = Math.min(WORLD_TILES - 1, Math.ceil((camLeft + this.w) / TILE));
    const ty0 = Math.max(0, Math.floor(camTop / TILE)), ty1 = Math.min(WORLD_TILES - 1, Math.ceil((camTop + this.h) / TILE));
    const bloom = state?.climate?.active_event === "GaiaBloom";
    ctx.save();
    for (let ty = ty0; ty <= ty1; ty++) {
      for (let tx = tx0; tx <= tx1; tx++) {
        const h = (Math.imul(tx * 374761393 + ty * 668265263, 1274126177) >>> 0);
        const mod = h % 100;
        if (mod >= 36) continue;
        const sx = tx * TILE - camLeft, sy = ty * TILE - camTop;
        const ox = 10 + ((h >>> 8) % 44), oy = 10 + ((h >>> 14) % 44);
        if (mod < 16) {
          ctx.fillStyle = "rgba(12, 62, 36, 0.34)";
          ctx.beginPath(); ctx.arc(sx + ox, sy + oy, 11 + (h & 7), 0, 6.284); ctx.fill();
        } else {
          ctx.strokeStyle = bloom ? "#6ee7b7" : "#2ea86b";
          ctx.lineWidth = 1.4;
          const bx = sx + ox, by = sy + oy;
          ctx.beginPath();
          ctx.moveTo(bx, by); ctx.lineTo(bx - 4, by - 6);
          ctx.moveTo(bx, by); ctx.lineTo(bx, by - 8);
          ctx.moveTo(bx, by); ctx.lineTo(bx + 4, by - 6);
          ctx.stroke();
          if (mod < 24) {
            ctx.fillStyle = bloom ? "#f9a8d4" : ((h & 1) ? "#fde047" : "#a7f3d0");
            ctx.beginPath(); ctx.arc(bx + 1, by - 8, 2.1, 0, 6.284); ctx.fill();
          }
        }
      }
    }
    ctx.restore(); }
  _climateAtmosphere(ctx, state, now) { // Subtle weather motes & rain streaks keyed to active climate event.
    const ev = state?.climate?.active_event;
    if (!ev || ev === "Cool") return;
    const w = this.w, h = this.h, t = now * 0.001;
    ctx.save();
    if (ev === "GaiaBloom") {
      ctx.fillStyle = "rgba(249, 168, 212, 0.55)";
      for (let i = 0; i < 16; i++) {
        const px = ((i * 173 + t * (18 + (i % 5) * 4)) % (w + 40)) - 20;
        const py = ((i * 97 + t * (14 + (i % 3) * 5) + Math.sin(t * 1.4 + i) * 18) % (h + 40)) - 20;
        ctx.beginPath(); ctx.ellipse(px, py, 3.2, 1.8, t + i, 0, 6.284); ctx.fill();
      }
    } else if (ev === "SmogHaze") {
      ctx.fillStyle = "rgba(214, 198, 178, 0.25)";
      for (let i = 0; i < 14; i++) {
        const px = ((i * 199 + t * (10 + (i % 4) * 3)) % (w + 30)) - 15;
        const py = ((i * 131 + Math.sin(t * 0.8 + i) * 20) % h + h) % h;
        ctx.beginPath(); ctx.arc(px, py, 2 + (i % 2), 0, 6.284); ctx.fill();
      }
    } else if (ev === "AcidRain") {
      ctx.strokeStyle = "rgba(132, 204, 22, 0.28)";
      ctx.lineWidth = 1.3;
      ctx.beginPath();
      for (let i = 0; i < 24; i++) {
        const rx = ((i * 137 - t * 180) % w + w) % w;
        const ry = ((i * 89 + t * 520) % h + h) % h;
        ctx.moveTo(rx, ry); ctx.lineTo(rx - 6, ry + 16);
      }
      ctx.stroke();
    } else if (ev === "MegaLumberjackBoss" || ev === "ClimateCatastrophe") {
      ctx.fillStyle = "rgba(251, 146, 60, 0.5)";
      for (let i = 0; i < 16; i++) {
        const px = ((i * 157 + Math.sin(t * 2 + i) * 24) % w + w) % w;
        const py = ((h - ((i * 113 + t * (45 + (i % 4) * 12)) % h)) + h) % h;
        ctx.beginPath(); ctx.arc(px, py, 2, 0, 6.284); ctx.fill();
      }
    }
    ctx.restore(); }

  /** Loop 2 (09 §1.3): viewport-culled procedural towns & landmarks,
   *  painted after the ground/biome pass and before entities. Each town gets
   *  a mood-tinted ground apron + distinct architectural silhouette; each
   *  landmark a distinct decal. A regional title label fades in when the
   *  camera center is within 12 tiles of the town. Pure Canvas2D (C8). */
  drawTownsAndLandmarks(ctx, camX, camY, viewW, viewH, climate) {
    const camLeft = camX - viewW / 2, camTop = camY - viewH / 2;
    const margin = 560; // world units (≈ 8.75 tiles) of pre-cull padding
    for (let i = 0; i < TOWNS.length; i++) {
      const t = TOWNS[i];
      const wx = t.tx * TILE, wy = t.ty * TILE;
      if (wx < camLeft - margin || wx > camLeft + viewW + margin ||
          wy < camTop - margin || wy > camTop + viewH + margin) continue;
      const sx = wx - camLeft, sy = wy - camTop;
      const mood = climate?.town_moods?.[i] ?? "Bloom";
      const style = TOWN_MOOD_STYLE[mood] ?? TOWN_MOOD_STYLE.Bloom;
      // Ground apron (town footprint hint) + mood wash.
      ctx.save();
      ctx.fillStyle = t.apron;
      ctx.beginPath(); ctx.ellipse(sx, sy, 360, 300, 0, 0, 6.284); ctx.fill();
      ctx.fillStyle = style.wash;
      ctx.beginPath(); ctx.ellipse(sx, sy, 360, 300, 0, 0, 6.284); ctx.fill();
      ctx.globalAlpha = style.alpha;
      this._townArt(ctx, t.id, sx, sy);
      ctx.restore();
      // Regional title label: only when the camera center is within 12 tiles.
      if (Math.hypot(camX - wx, camY - wy) <= 12 * TILE) {
        ctx.save();
        ctx.font = "600 15px 'Segoe UI', system-ui, sans-serif";
        ctx.textAlign = "center"; ctx.textBaseline = "top";
        const label = t.name;
        const tw = ctx.measureText(label).width;
        ctx.fillStyle = "rgba(10, 24, 16, 0.72)";
        ctx.fillRect(sx - tw / 2 - 10, sy + 40, tw + 20, 24);
        ctx.fillStyle = "rgba(240, 250, 240, 0.92)";
        ctx.fillText(label, sx, sy + 44);
        ctx.strokeStyle = "rgba(255,215,0,0.4)"; ctx.lineWidth = 1;
        ctx.strokeRect(sx - tw / 2 - 10, sy + 40, tw + 20, 24);
        ctx.restore(); }
    }
    for (const l of LANDMARKS) {
      const wx = l.tx * TILE, wy = l.ty * TILE;
      if (wx < camLeft - margin || wx > camLeft + viewW + margin ||
          wy < camTop - margin || wy > camTop + viewH + margin) continue;
      const sx = wx - camLeft, sy = wy - camTop;
      ctx.save();
      this._landmarkArt(ctx, l.id, sx, sy);
      ctx.restore(); }
  }

  /** Distinct per-town architectural silhouette (09 §1.3), drawn at (0,0). */
  _townArt(ctx, id, x, y) {
    switch (id) {
      case "KorenRootMarket": { // Nine living root-arches + lantern gourds.
        for (let i = 0; i < 9; i++) {
          const ax = x - 240 + i * 60, ay = y + 40;
          ctx.strokeStyle = "#3a5f4a"; ctx.lineWidth = 7; ctx.lineCap = "round";
          ctx.beginPath(); ctx.moveTo(ax - 26, ay); ctx.quadraticCurveTo(ax, ay - 110, ax + 26, ay); ctx.stroke();
          ctx.strokeStyle = "#2e8b57"; ctx.lineWidth = 2.5;
          ctx.beginPath(); ctx.moveTo(ax - 26, ay); ctx.quadraticCurveTo(ax, ay - 108, ax + 26, ay); ctx.stroke();
          ctx.fillStyle = i % 3 === 0 ? "#ffb347" : "#ffd9b3"; // lantern gourds
          ctx.beginPath(); ctx.arc(ax, ay - 70, 7, 0, 6.284); ctx.fill();
        }
        break; }
      case "MokrayaZvonnitsa": { // Stilt pier + submerged bell.
        ctx.fillStyle = "rgba(127,212,217,0.35)"; // mirror lagoon
        ctx.beginPath(); ctx.ellipse(x, y + 60, 220, 90, 0, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "#8a5a2b"; ctx.lineWidth = 5;
        for (let i = 0; i < 6; i++) { // leaning stilt houses
          const hx = x - 180 + i * 72, lean = (i % 2 ? 0.17 : -0.14);
          ctx.save(); ctx.translate(hx, y); ctx.rotate(lean);
          ctx.strokeRect(-26, -110, 52, 70); // stilted cabin
          ctx.beginPath(); ctx.moveTo(-32, -110); ctx.lineTo(0, -150); ctx.lineTo(32, -110); ctx.closePath();
          ctx.fillStyle = "#a0522d"; ctx.fill();
          ctx.beginPath(); ctx.moveTo(-20, -40); ctx.lineTo(-16, 0); ctx.moveTo(20, -40); ctx.lineTo(16, 0); ctx.stroke();
          ctx.restore();
        }
        ctx.strokeStyle = "#b8860b"; ctx.lineWidth = 6; // half-sunk bell
        ctx.beginPath(); ctx.moveTo(x, y + 20); ctx.lineTo(x, y + 70); ctx.stroke();
        ctx.beginPath(); ctx.arc(x, y + 78, 22, Math.PI, 0); ctx.stroke();
        break; }
      case "RzhavayaVetka": { // Rail ties + rusted flatcars.
        ctx.strokeStyle = "#5a4a3a"; ctx.lineWidth = 4;
        ctx.beginPath(); ctx.moveTo(x - 260, y); ctx.lineTo(x + 260, y); ctx.stroke(); // dead-straight spur
        ctx.strokeStyle = "#6e5539"; ctx.lineWidth = 3;
        for (let i = 0; i < 13; i++) { // ties
          const tx2 = x - 250 + i * 42;
          ctx.beginPath(); ctx.moveTo(tx2, y - 12); ctx.lineTo(tx2, y + 12); ctx.stroke(); }
        for (let c = 0; c < 3; c++) { // moss-sunk flatcars
          const cx2 = x - 150 + c * 160, cy2 = y - 58;
          ctx.fillStyle = "rgba(120,70,40,0.85)";
          ctx.fillRect(cx2 - 52, cy2, 104, 26);
          ctx.fillStyle = "rgba(46,139,87,0.5)"; // moss overgrowth
          ctx.fillRect(cx2 - 52, cy2 - 4, 104, 7);
          ctx.fillStyle = "#2a1a0a";
          ctx.beginPath(); ctx.arc(cx2 - 34, cy2 + 26, 7, 0, 6.284); ctx.arc(cx2 + 34, cy2 + 26, 7, 0, 6.284); ctx.fill(); }
        break; }
      case "GromovoyOutpost": { // 9-rod bronze ring + turf bothy.
        for (let i = 0; i < 9; i++) {
          const a = (i / 9) * 6.284;
          const rx = x + Math.cos(a) * 150, ry = y + Math.sin(a) * 120;
          ctx.strokeStyle = "#b8860b"; ctx.lineWidth = 4; ctx.lineCap = "round";
          ctx.beginPath(); ctx.moveTo(rx, ry); ctx.lineTo(rx, ry - 60); ctx.stroke();
          ctx.fillStyle = "#ffd700";
          ctx.beginPath(); ctx.arc(rx, ry - 62, 4, 0, 6.284); ctx.fill(); }
        ctx.fillStyle = "#5a6a5a"; // stone bothy
        ctx.fillRect(x - 60, y - 45, 120, 70);
        ctx.fillStyle = "#2e8b57"; // turf roof
        ctx.beginPath(); ctx.moveTo(x - 70, y - 45); ctx.quadraticCurveTo(x, y - 85, x + 70, y - 45); ctx.closePath(); ctx.fill();
        break; }
      case "BanyaBeloyBerezy": { // White-birch bathhouse + brook + steam.
        ctx.strokeStyle = "rgba(127,212,217,0.7)"; ctx.lineWidth = 14; // brook
        ctx.beginPath(); ctx.moveTo(x - 220, y - 60); ctx.quadraticCurveTo(x, y + 20, x + 220, y + 70); ctx.stroke();
        ctx.strokeStyle = "#e8f0e6"; ctx.lineWidth = 3; // birch trunks
        for (let i = 0; i < 4; i++) {
          const bx = x - 70 + i * 46;
          ctx.beginPath(); ctx.moveTo(bx, y); ctx.quadraticCurveTo(bx + 8, y - 60, bx + 2, y - 110); ctx.stroke();
          ctx.fillStyle = "#3a3a3a"; // birch marks
          ctx.fillRect(bx + 2, y - 40, 3, 6); ctx.fillRect(bx + 4, y - 70, 3, 5); }
        ctx.fillStyle = "#e8f0e6"; // bent bathhouse roof
        ctx.beginPath(); ctx.moveTo(x - 90, y + 10); ctx.quadraticCurveTo(x, y - 70, x + 90, y + 10); ctx.closePath(); ctx.fill();
        ctx.fillStyle = "rgba(232,240,230,0.25)"; // soft steam
        ctx.beginPath(); ctx.arc(x, y - 90, 26, 0, 6.284); ctx.fill();
        ctx.beginPath(); ctx.arc(x + 20, y - 112, 17, 0, 6.284); ctx.fill();
        break; }
      case "KuryachyaKhromushka": { // Crooked chicken-leg tavern.
        ctx.strokeStyle = "#8a5a2b"; ctx.lineWidth = 5; // lame legs
        ctx.beginPath(); ctx.moveTo(x - 30, y + 30); ctx.lineTo(x - 44, y + 80); ctx.moveTo(x + 30, y + 30); ctx.lineTo(x + 38, y + 84); ctx.stroke();
        ctx.fillStyle = "#5a3a1a"; // two-story crooked body
        ctx.save(); ctx.translate(x, y); ctx.rotate(-0.08);
        ctx.fillRect(-55, -70, 110, 100);
        ctx.fillStyle = "#8a5a2b";
        ctx.beginPath(); ctx.moveTo(-62, -70); ctx.lineTo(0, -118); ctx.lineTo(62, -70); ctx.closePath(); ctx.fill();
        ctx.fillStyle = "#ffb347"; // glowing windows
        ctx.fillRect(-38, -50, 16, 20); ctx.fillRect(20, -50, 16, 20);
        ctx.restore();
        break; }
      case "SolyanoyDvor": { // Salt-block courtyard + black brine-well.
        ctx.strokeStyle = "rgba(240,238,228,0.7)"; ctx.lineWidth = 6; // courtyard wall
        ctx.strokeRect(x - 180, y - 130, 360, 240);
        ctx.fillStyle = "rgba(250,248,240,0.4)"; // salt-block glimmer
        for (let i = 0; i < 8; i++) ctx.fillRect(x - 170 + (i % 4) * 88, y - 120 + Math.floor(i / 4) * 110, 70, 80);
        ctx.fillStyle = "#1a1a1a"; // black brine-well
        ctx.beginPath(); ctx.arc(x, y + 20, 30, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "rgba(240,238,228,0.85)"; ctx.lineWidth = 4;
        ctx.beginPath(); ctx.arc(x, y + 20, 30, 0, 6.284); ctx.stroke();
        ctx.strokeStyle = "#2f6d4f"; ctx.lineWidth = 3; // windlass frame
        ctx.beginPath(); ctx.moveTo(x - 26, y + 20); ctx.lineTo(x, y - 26); ctx.lineTo(x + 26, y + 20); ctx.stroke();
        break; }
      case "UgolnoyePrilogie": { // Clay hearth-kiln + ember spiral.
        ctx.fillStyle = "#7a4a2a"; // clay walls
        ctx.fillRect(x - 120, y - 60, 240, 120);
        ctx.fillStyle = "#5a3418";
        ctx.fillRect(x - 120, y - 60, 240, 16);
        ctx.fillStyle = "#1a1a1a"; // kiln mouth
        ctx.beginPath(); ctx.arc(x, y + 30, 26, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "#ff7b25"; ctx.lineWidth = 3; // ember spiral smoke
        ctx.beginPath();
        for (let s = 0; s <= 28; s++) {
          const th = s * 0.5, r = 4 + s * 1.5;
          const px = x + Math.cos(th) * r, py = y - 84 - s * 5;
          if (s === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py); }
        ctx.stroke();
        break; }
    }
  }

  /** Distinct per-landmark procedural decal (09 §1.3), drawn at (x, y). */
  _landmarkArt(ctx, id, x, y) {
    switch (id) {
      case "LanternCape": { // Dead lighthouse: tall ring-banded tower.
        ctx.strokeStyle = "#b0a494"; ctx.lineWidth = 3;
        ctx.beginPath(); ctx.moveTo(x - 24, y + 80); ctx.lineTo(x - 12, y - 100); ctx.moveTo(x + 24, y + 80); ctx.lineTo(x + 12, y - 100); ctx.stroke();
        for (let i = 0; i < 4; i++) { // ring bands
          const by = y + 60 - i * 45, bw = 22 - i * 3;
          ctx.beginPath(); ctx.moveTo(x - bw, by); ctx.lineTo(x + bw, by); ctx.stroke(); }
        ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 3; // lens ring
        ctx.beginPath(); ctx.arc(x, y - 108, 15, 0, 6.284); ctx.stroke();
        ctx.strokeStyle = "rgba(255,215,0,0.5)"; ctx.lineWidth = 2; // beacon halo
        ctx.beginPath(); ctx.arc(x, y - 108, 24, 0, 6.284); ctx.stroke();
        break; }
      case "QuietCommons": { // Moss chapel ring + bell-post.
        ctx.strokeStyle = "rgba(46,139,87,0.55)"; ctx.lineWidth = 5;
        ctx.beginPath(); ctx.arc(x, y, 110, 0, 6.284); ctx.stroke();
        ctx.strokeStyle = "rgba(46,139,87,0.3)"; ctx.lineWidth = 3;
        ctx.beginPath(); ctx.arc(x, y, 82, 0, 6.284); ctx.stroke();
        ctx.strokeStyle = "#5a4a3a"; ctx.lineWidth = 6; // bell-post
        ctx.beginPath(); ctx.moveTo(x, y + 20); ctx.lineTo(x, y - 90); ctx.moveTo(x - 26, y - 84); ctx.lineTo(x + 26, y - 84); ctx.stroke();
        ctx.strokeStyle = "#b8860b"; ctx.lineWidth = 4; // small bell
        ctx.beginPath(); ctx.moveTo(x, y - 84); ctx.lineTo(x, y - 70); ctx.stroke();
        ctx.beginPath(); ctx.arc(x, y - 62, 9, Math.PI, 0); ctx.stroke();
        break; }
      case "OakChainStump": { // Colossal stump + golden chain into the sea.
        ctx.fillStyle = "#5a3a1a";
        ctx.beginPath(); ctx.arc(x, y, 64, 0, 6.284); ctx.fill();
        ctx.fillStyle = "#3a2a12"; // heartwood
        ctx.beginPath(); ctx.arc(x, y, 40, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 3.5; // golden chain
        ctx.beginPath();
        for (let i = 0; i <= 16; i++) {
          const cy = y + 30 + i * 16, cx = x + Math.sin(i * 0.9) * 10;
          if (i === 0) ctx.moveTo(cx, cy); else ctx.lineTo(cx, cy); }
        ctx.stroke();
        ctx.strokeStyle = "rgba(255,215,0,0.6)"; ctx.lineWidth = 2;
        ctx.beginPath(); ctx.arc(x, y, 74, 0, 6.284); ctx.stroke();
        break; }
      case "DucksSecondPond": { // Counterclockwise ripples.
        ctx.fillStyle = "rgba(127,212,217,0.30)";
        ctx.beginPath(); ctx.ellipse(x, y, 84, 62, 0, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "rgba(232,240,230,0.55)"; ctx.lineWidth = 2;
        for (let i = 0; i < 3; i++) {
          ctx.beginPath(); ctx.ellipse(x, y, 60 - i * 18, 44 - i * 13, 0, Math.PI * 0.4, Math.PI * 1.6); ctx.stroke(); }
        break; }
      case "MileZero": { // Rail bumper & plaque at the Fiery River Line origin.
        ctx.strokeStyle = "#5a4a3a"; ctx.lineWidth = 5;
        ctx.beginPath(); ctx.moveTo(x - 110, y); ctx.lineTo(x - 8, y); ctx.moveTo(x - 110, y - 10); ctx.lineTo(x - 8, y - 10); ctx.stroke();
        ctx.strokeStyle = "#6e5539"; ctx.lineWidth = 3;
        for (let i = 0; i < 6; i++) {
          const tx2 = x - 100 + i * 20;
          ctx.beginPath(); ctx.moveTo(tx2, y - 16); ctx.lineTo(tx2, y + 6); ctx.stroke(); }
        ctx.fillStyle = "#8a5a2b"; // bumper
        ctx.fillRect(x - 10, y - 26, 14, 28);
        ctx.fillStyle = "#b8a888"; ctx.fillRect(x - 14, y - 32, 22, 8);
        ctx.fillStyle = "#d9c48a"; // plaque
        ctx.fillRect(x + 16, y - 30, 54, 26);
        ctx.strokeStyle = "#5a4a3a"; ctx.lineWidth = 1.5;
        ctx.strokeRect(x + 16, y - 30, 54, 26);
        break; }
    }
  }

  _entities(ctx, entities, shake, state, now) {
    const sorted = [...entities].sort((a, b) => (ORDER[this._orderKind(a)] ?? 5) - (ORDER[this._orderKind(b)] ?? 5) || a.y - b.y);
    for (const e of sorted) {
      const s = this.worldToScreen(e.x, e.y, shake);
      if (s.x < -160 || s.x > this.w + 160 || s.y < -120 || s.y > this.h + 120) continue;
      // Hit detection: HP drop triggers a short hit-flash + horizontal shake.
      const prevHp = this.lastHpById.get(e.id);
      if (prevHp !== undefined && e.hp < prevHp) this.hitFlashById.set(e.id, now + HIT_FLASH_MS);
      this.lastHpById.set(e.id, e.hp);
      const flashing = (this.hitFlashById.get(e.id) ?? 0) > now; if (flashing) s.x += Math.sin(now * 0.08) * 4;
      if (e.dashing) this._dashFx(ctx, e, s, now);
      if (e.shield_hp > 0) this._shieldRing(ctx, s, now);
      if (e.rooted) this._rootRing(ctx, s, now);
      if (e.kind === "Sprout" || e.kind === "PoliceOfficer" || e.kind === "Tree" || String(e.kind).includes("Lumberjack") || e.kind === "PyroSawyer" || e.kind === "ShieldHarvester") {
        const sr = (e.kind === "MegaLumberjack" || e.kind === "CeoPolluterBoss") ? 30 : e.kind === "Tree" ? 24 : 18;
        ctx.fillStyle = "rgba(0,0,0,0.28)";
        ctx.beginPath(); ctx.ellipse(s.x, s.y + 18, sr, sr * 0.42, 0, 0, 6.284); ctx.fill();
      }
      ctx.save();
      if (e.invisible) ctx.globalAlpha = 0.38; // camouflage: ghosted sprite
      const cryptid = e.kind?.Cryptid; // EntityKind::Cryptid(k) wire form
      const core = e.kind?.PowerCore; // EntityKind::PowerCore(k) wire form
      const shrine = e.kind?.QuestShrine; // EntityKind::QuestShrine(k) wire form
      const npc = e.kind?.WorldNpc; // EntityKind::WorldNpc(k) wire form (07 §1.1)
      const ambient = e.kind?.AmbientNpc; // EntityKind::AmbientNpc(k) wire form (09 §1.3, Loop 3)
      const bowl = e.kind?.OfferingBowl; // EntityKind::OfferingBowl(t) wire form (09 §1.4)
      const signpost = e.kind?.WhisperingSignpost; // EntityKind::WhisperingSignpost(t) wire form (09 §1.4)
      if (cryptid) this._cryptid(ctx, e, s, cryptid, now);
      else if (core) this._powerCore(ctx, e, s, core, now);
      else if (shrine) this._questShrine(ctx, e, s, shrine, now, state);
      else if (npc) this._worldNpc(ctx, e, s, npc, now, state);
      else if (ambient) this._ambientNpc(ctx, e, s, ambient, now, state);
      else if (bowl) this._offeringBowl(ctx, e, s, bowl, now, state);
      else if (signpost) this._whisperingSignpost(ctx, e, s, signpost, now, state);
      else switch (e.kind) {
        case "Tree": this._tree(ctx, e, s, state); break;
        case "Sprout": this._sprout(ctx, e, s, state); break;
        case "PoliceOfficer": this._officer(ctx, e, s, state); break;
        case "SolarPanel": this._solar(ctx, e, s); break;
        case "WindCapacitor": this._wind(ctx, e, s); break;
        case "Rock": this._rock(ctx, s); break;
        case "OvergrowthPatch": this._overgrowth(ctx, e, s); break;
        case "RegularLumberjack": case "ChainsawBrute": case "BulldozerMech": case "CeoPolluterBoss": case "MegaLumberjack": case "PyroSawyer": case "ShieldHarvester": this._lumberjack(ctx, e, s, now); break;
        default: this._structure(ctx, e, s, state); break; }
      ctx.restore();
      if (flashing) this._queueAura(s.x, s.y, 30, "rgba(255,255,255,0.4)");
      const damaged = e.max_hp > 0 && e.hp < e.max_hp;
      if (e.max_hp > 0 && (damaged || e.kind === "Sprout" || String(e.kind).includes("Lumberjack") || e.kind === "PyroSawyer" || e.kind === "ShieldHarvester"))
        this._hpBar(ctx, s, e.hp / e.max_hp, e.shield_hp > 0 ? e.shield_hp : null,
          damaged && BLOCKING_KINDS.has(e.kind)); // siege bar for damaged structures
      if (e.poisoned) this._dot(ctx, s, "#8a2be2", -8);
      if (e.slowed) this._dot(ctx, s, "#40E0D0", 8);
      if (e.stunned) this._stunStars(ctx, s, now); } }
  /** Sort/draw key: Cryptid(k)/PowerCore(k)/QuestShrine(k)/WorldNpc(k) collapse for the ORDER table. */
  _orderKind(e) { return e.kind?.Cryptid ? "Cryptid" : e.kind?.PowerCore ? "PowerCore" : e.kind?.QuestShrine ? "QuestShrine" : e.kind?.WorldNpc ? "WorldNpc" : e.kind?.AmbientNpc ? "AmbientNpc" : e.kind?.OfferingBowl ? "OfferingBowl" : e.kind?.WhisperingSignpost ? "WhisperingSignpost" : e.kind; }
  _dashFx(ctx, e, s, now) { // speed ring ahead + fading afterimages trailing the dash
    const dir = e.vx || e.vy ? Math.atan2(e.vy, e.vx) : (FACING_DIR[e.facing] ?? 0);
    const pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.02));
    ctx.save();
    ctx.strokeStyle = `rgba(120,220,255,${(0.55 * pulse).toFixed(2)})`; ctx.lineWidth = 2.5; ctx.lineCap = "round";
    ctx.beginPath(); ctx.arc(s.x, s.y, 30, dir - 2.2, dir + 2.2); ctx.stroke();
    for (let i = 1; i <= 3; i++) {
      const d = i * 18;
      ctx.globalAlpha = 0.30 * (1 - i / 4); ctx.fillStyle = "#9cf3ff";
      ctx.beginPath(); ctx.arc(s.x - Math.cos(dir) * d, s.y - Math.sin(dir) * d, 16 * (1 - i * 0.18), 0, 6.284); ctx.fill(); }
    ctx.restore(); }
  _shieldRing(ctx, s, now) { // cyan energy shield aura ring
    const pulse = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.005));
    ctx.save(); ctx.strokeStyle = `rgba(0,229,255,${(0.75 * pulse).toFixed(2)})`;
    ctx.lineWidth = 3; ctx.shadowColor = "#00e5ff"; ctx.shadowBlur = 10 * pulse;
    ctx.beginPath(); ctx.arc(s.x, s.y - 4, 34, 0, 6.284); ctx.stroke();
    ctx.globalAlpha = 0.12 * pulse; ctx.fillStyle = "#00e5ff";
    ctx.beginPath(); ctx.arc(s.x, s.y - 4, 34, 0, 6.284); ctx.fill();
    ctx.restore(); }
  _rootRing(ctx, s, now) { // green vine ring coiled at the feet with thorn ticks
    ctx.save(); ctx.strokeStyle = "rgba(70,180,80,0.85)"; ctx.lineWidth = 3; ctx.lineCap = "round";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 16, 26, 10, 0, 0, 6.284); ctx.stroke();
    for (let i = 0; i < 5; i++) { const a = (i / 5) * 6.284 + Math.sin(now * 0.004) * 0.3;
      const vx = s.x + Math.cos(a) * 26, vy = s.y + 16 + Math.sin(a) * 10;
      ctx.beginPath(); ctx.moveTo(vx, vy); ctx.lineTo(vx + Math.cos(a) * 5, vy - 7); ctx.stroke(); }
    ctx.restore(); }
  _stunStars(ctx, s, now) { // spinning gold star dots orbiting above the head
    ctx.save(); ctx.font = "bold 12px 'Segoe UI Emoji','Noto Color Emoji',sans-serif"; ctx.textAlign = "center";
    for (let i = 0; i < 3; i++) {
      const a = now * 0.006 + (i / 3) * 6.284;
      const x = s.x + Math.cos(a) * 16, y = s.y - 44 + Math.sin(a) * 5;
      ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3; ctx.strokeText("⭐", x, y);
      ctx.fillStyle = "#ffd700"; ctx.fillText("⭐", x, y); }
    ctx.restore(); }
  _tree(ctx, e, s, state) {
    const stage = e.tree_stage || "Sapling", size = TREE_SZ[stage] ?? 48, img = this._img("tree");
    if (e.blessed) { this._queueAura(s.x, s.y, size * 0.65, "rgba(255, 215, 0, 0.32)"); // Blessed Golden Sapling: shimmer + ✨
      ctx.save(); ctx.font = "13px 'Segoe UI Emoji','Noto Color Emoji',sans-serif"; ctx.textAlign = "center"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText("✨", s.x, s.y - size / 2 - 20); ctx.fillStyle = "#ffd700"; ctx.fillText("✨", s.x, s.y - size / 2 - 20); ctx.restore(); }
    if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) this._ownerRing(ctx, s);
    if (stage === "Sapling") { // legacy green sapling + growth countdown text (60..0)
      if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
      else { ctx.fillStyle = "#00ff00"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
      ctx.save(); ctx.globalAlpha = 0.5; ctx.fillStyle = "#00ff00"; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size);
      if (e.sapling_countdown != null) { ctx.globalAlpha = 1; ctx.font = "bold 13px monospace"; ctx.textAlign = "center";
        const cd = String(Math.max(0, e.sapling_countdown)); ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3;
        ctx.strokeText(cd, s.x, s.y - size / 2 - 6); ctx.fillStyle = "#00ff00"; ctx.fillText(cd, s.x, s.y - size / 2 - 6); }
      ctx.restore(); return; }
    if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
    else { ctx.fillStyle = "#8B4513"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
    if (stage === "AncientWorldTree") this._queueAura(s.x, s.y, size * 0.75, "rgba(255,215,0,0.35)"); // golden aura
    if (stage === "GoldenEcoShrine") {
      this._queueAura(s.x, s.y, size * 0.7, "rgba(0,255,255,0.3)"); this._queueAura(s.x, s.y, size * 0.55, "rgba(255,215,0,0.25)"); // cyan/gold aura
      { // pulsing golden concentric aura rings radiating outward
        const t = performance.now(), p = (t % 1600) / 1600;
        ctx.save(); ctx.strokeStyle = "#ffd700"; ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 8;
        for (let i = 0; i < 3; i++) { const q = (p + i / 3) % 1, r = size * 0.35 + q * size * 0.85;
          ctx.globalAlpha = 0.55 * (1 - q); ctx.lineWidth = 3;
          ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, 6.284); ctx.stroke(); }
        ctx.restore(); }
      { // Loop 5: gentle breathing golden healing aura ring hugging the shrine
        const t = performance.now(), pulse = 0.5 + 0.5 * Math.sin(t * 0.0022);
        const r = size * 0.68 + 6 * pulse;
        ctx.save(); ctx.strokeStyle = "rgba(255,223,120,0.7)"; ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 14 * pulse;
        ctx.lineWidth = 2.5 + 1.5 * pulse;
        ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, 6.284); ctx.stroke();
        ctx.globalAlpha = 0.06 + 0.05 * pulse; ctx.fillStyle = "#ffd700";
        ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, 6.284); ctx.fill();
        ctx.restore(); }
      if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) {
        // Dashed golden Sanctuary Healing Zone (180px) + Home Base label.
        ctx.save(); ctx.setLineDash([12, 10]); ctx.lineWidth = 3; ctx.strokeStyle = "rgba(255,215,0,0.55)";
        ctx.beginPath(); ctx.arc(s.x, s.y, 180, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
        ctx.fillStyle = "rgba(255,215,0,0.05)"; ctx.fill();
        const txt = "🏡 SANCTUARY CORE (+HP / +⚗)"; ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
        ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(txt, s.x, s.y - size / 2 - 14);
        ctx.fillStyle = "#ffd700"; ctx.fillText(txt, s.x, s.y - size / 2 - 14); ctx.restore(); } }
    const cos = e.owner_id != null && e.owner_id === state?.self_state?.player_id // own-grove-only Sakura / Cyber-Pine variant
      ? state?.self_state?.equipped_cosmetics?.tree : null;
    if (cos === "tree_cherry_blossom") this._canopy(ctx, s, size, "#ffb7c5"); else if (cos === "tree_cyber_pine") this._canopy(ctx, s, size, "#00f5d4");
    if (e.strain) this._strainOverlay(ctx, s, size, e.strain, now0()); }
  _canopy(ctx, s, size, color) {
    ctx.save(); ctx.globalAlpha = 0.55; ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x, s.y - size * 0.2, size * 0.55, 0, 6.284); ctx.fill(); ctx.restore(); }
  /** Mutated strain overlay (03 §6.3): tinted canopy + per-strain signature
   *  FX, all closed-form (no per-frame allocations). */
  _strainOverlay(ctx, s, size, strain, now) {
    const st = STRAIN_STYLE[strain]; if (!st) return;
    const t = now * 0.001, cx = s.x, cy = s.y - size * 0.2, r = size * 0.55;
    ctx.save();
    if (st.canopy) { // tinted canopy over the legacy sprite
      ctx.globalAlpha = 0.5; ctx.fillStyle = st.canopy;
      ctx.beginPath(); ctx.arc(cx, cy, r, 0, 6.284); ctx.fill(); }
    switch (strain) {
      case "IronbarkOak": // metallic trunk highlights + iron rib
        ctx.globalAlpha = 0.8; ctx.strokeStyle = st.accent; ctx.lineWidth = 1.5;
        for (const dx of [-2, 0, 2]) { ctx.beginPath(); ctx.moveTo(s.x + dx, s.y + size * 0.25); ctx.lineTo(s.x + dx, cy); ctx.stroke(); }
        ctx.beginPath(); ctx.arc(cx, cy, r, Math.PI * 1.15, Math.PI * 1.85); ctx.stroke();
        break;
      case "GaiaCherry": // drifting petals + heal motes
        if (Math.random() < 0.06) { ctx.globalAlpha = 0.7; ctx.fillStyle = "#ffb7c5";
          const a = t * 2 + Math.random() * 6.284; ctx.beginPath(); ctx.ellipse(cx + Math.cos(a) * r, cy + Math.sin(a) * r, 3, 2, a, 0, 6.284); ctx.fill(); }
        this._queueAura(s.x, s.y, size * 0.7, "rgba(255,183,197,0.14)");
        break;
      case "GoldenGinkgo": { // fan-leaf canopy + rotating gleam
        ctx.globalAlpha = 0.75; ctx.fillStyle = "#ffd700";
        for (let i = 0; i < 5; i++) { const a = (i / 5) * 6.284 + 0.3;
          ctx.beginPath(); ctx.moveTo(cx, cy); ctx.arc(cx, cy, r, a, a + 0.9); ctx.closePath(); ctx.fill(); }
        ctx.globalAlpha = 0.9; ctx.strokeStyle = "#fff2b3"; ctx.lineWidth = 1;
        const ga = t * 0.8; ctx.beginPath(); ctx.moveTo(cx - Math.cos(ga) * r, cy - Math.sin(ga) * r); ctx.lineTo(cx + Math.cos(ga) * r, cy + Math.sin(ga) * r); ctx.stroke();
        this._queueAura(s.x, s.y, size * 0.65, "rgba(255,215,0,0.18)"); }
        break;
      case "BrambleThorn": { // spiky 8-point star + thorns
        ctx.globalAlpha = 0.85; ctx.fillStyle = "#4a148c"; ctx.strokeStyle = "#7b2fbf"; ctx.lineWidth = 1.5;
        ctx.beginPath();
        for (let i = 0; i < 16; i++) { const a = (i / 16) * 6.284 + 0.3927, rr = i % 2 ? r * 0.5 : r;
          ctx[i ? "lineTo" : "moveTo"](cx + Math.cos(a) * rr, cy + Math.sin(a) * rr); }
        ctx.closePath(); ctx.fill(); ctx.stroke();
        this._queueAura(s.x, s.y, size * 0.6, "rgba(123,47,191,0.16)"); }
        break;
      case "VoltBirch": // cyan vein flicker
        ctx.globalAlpha = 0.6 + 0.4 * Math.abs(Math.sin(t * 40)); ctx.strokeStyle = "#40e0d0"; ctx.lineWidth = 1.5;
        for (const dx of [-3, 0, 3]) { ctx.beginPath(); ctx.moveTo(s.x + dx, s.y + size * 0.25);
          ctx.lineTo(s.x + dx + 2, s.y + size * 0.05); ctx.lineTo(s.x + dx - 2, cy); ctx.stroke(); }
        break;
      case "SporeCapAsh": { // bioluminescent dots at golden-angle positions
        ctx.globalCompositeOperation = "lighter";
        for (let i = 0; i < 12; i++) { const a = i * 2.39996, rr = r * 0.64;
          ctx.globalAlpha = 0.5 + 0.5 * Math.sin(t * 3.14 + i);
          ctx.fillStyle = "#40e0d0"; ctx.beginPath(); ctx.arc(cx + Math.cos(a) * rr, cy + Math.sin(a) * rr, 2, 0, 6.284); ctx.fill(); }
        this._queueAura(s.x, s.y, size * 0.7, "rgba(64,224,208,0.12)"); }
        break;
      case "FrostPine": // frost mist
        this._queueAura(s.x, s.y, size * 0.8, "rgba(168,216,234,0.16)");
        break;
      case "BloodAlder": { // breathing dark canopy + sap drips
        const breathe = 0.75 + 0.1 * Math.sin(t * 2.2);
        ctx.globalAlpha = breathe; ctx.fillStyle = "rgba(160,32,32,0.6)";
        ctx.beginPath(); ctx.arc(cx, cy, r, 0, 6.284); ctx.fill(); }
        break;
      case "CharcoalBonsai": // ember cracks + smog bands
        ctx.globalAlpha = 0.6 + 0.4 * Math.abs(Math.sin(t * 25)); ctx.strokeStyle = "#ff7b25"; ctx.lineWidth = 1.5;
        for (const dx of [-3, 0, 3]) { ctx.beginPath(); ctx.moveTo(s.x + dx, s.y + size * 0.25); ctx.lineTo(s.x + dx + 2, s.y + size * 0.0); ctx.lineTo(s.x + dx - 2, cy); ctx.stroke(); }
        ctx.globalAlpha = 0.35; ctx.fillStyle = "rgba(85,85,85,0.5)";
        for (const dy of [-6, 0, 6]) ctx.fillRect(cx - r * 0.8, cy + dy, r * 1.6, 3);
        break;
      case "WeepingWillow": { // 7 weeping curves swaying underwater-style
        ctx.globalAlpha = 0.9; ctx.strokeStyle = "#7fd4d9"; ctx.lineWidth = 2;
        for (let i = 0; i < 7; i++) { const bx = cx - r + (i / 6) * r * 2, sway = Math.sin(t * 2.1 + i) * r * 0.12;
          ctx.beginPath(); ctx.moveTo(bx, cy);
          ctx.quadraticCurveTo(bx + r * 0.15, cy + size * 0.3, bx + sway, cy + size * 0.55); ctx.stroke(); }
        this._queueAura(s.x, s.y, size * 0.75, "rgba(127,212,217,0.12)"); }
        break;
    }
    ctx.restore(); }
  _sprout(ctx, e, s, state) {
    const skin = e.cosmetic_skin, cls = e.sprout_class || "Sproutling";
    const size = cls === "GaiaTitan" ? 72
      : (cls === "EcoMogul" || cls === "ApexStalker") ? 66
      : (cls === "GroveWarden" || cls === "BioArchitect" || cls === "Stalker") ? 60
      : (cls === "Warden" || cls === "BioEngineer" || cls === "Raider") ? 54
      : 48;
    const isSelf = e.id === state?.self_state?.entity_id;
    if (isSelf) { // emerald ground ring + golden aim chevron
      this._queueAura(s.x, s.y + 14, size * 0.56, "rgba(80,250,123,0.18)");
      ctx.save(); ctx.strokeStyle = "rgba(80,250,123,0.9)"; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.ellipse(s.x, s.y + 14, size * 0.5, 10, 0, 0, 6.284); ctx.stroke();
      ctx.translate(s.x + Math.cos(this.aimAngle) * (size * 0.95), s.y + Math.sin(this.aimAngle) * (size * 0.95)); ctx.rotate(this.aimAngle);
      ctx.beginPath(); ctx.moveTo(8, 0); ctx.lineTo(-4, -7); ctx.lineTo(-1, 0); ctx.lineTo(-4, 7); ctx.closePath();
      ctx.fillStyle = "rgba(255,215,0,0.9)"; ctx.fill(); ctx.restore();
      if (this.swingTimer > 0) this._swingArc(ctx, s);
      // Grove Resonance (07 §4): subtle golden-emerald breathing foot ring
      // while 2+ full Quest Blessings are active.
      if (state?.self_state?.grove_resonance) this._groveResonanceRing(ctx, s, now0());
      if ((state?.self_state?.overdrive_secs_remaining ?? 0) > 0) this._overdriveAura(ctx, s, size, now0(), state.self_state.overdrive_secs_remaining); }
    if (skin === "skin_daisy") this._queueAura(s.x, s.y, 30, "rgba(255,255,200,0.35)");
    if (skin === "skin_solar_knight") this._queueAura(s.x, s.y, 32, "rgba(0,229,255,0.3)");
    if (skin === "skin_gaia_avatar") this._queueAura(s.x, s.y, 36, "rgba(80,255,120,0.35)");
    if (e.firebird_active) { const p = 0.75 + 0.25 * Math.abs(Math.sin(performance.now() * 0.006)); this._queueAura(s.x, s.y, 34 * p, "rgba(255, 123, 37, 0.35)"); // Firebird Frenzy ember-gold aura
      ctx.save(); ctx.globalAlpha = p; ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(s.x, s.y, 40 * p, 0, 6.284); ctx.stroke(); ctx.restore(); }
    this._classEvolutionBack(ctx, cls, s, size);
    const img = this._img(SPROUT_IMGS[e.facing] || "sproutFront");
    if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
    else { ctx.fillStyle = "#2e8b57"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
    this._classEvolutionFront(ctx, cls, s, size);
    if (e.hybrid) this._hybridOverlay(ctx, e, s, now0()); // secret evolution silhouette
    if (e.combo_rank) this._comboOverlays(ctx, e, s, now0()); // feet-ring + SSS aura
    if (e.relic) this._relicHolderRing(ctx, s, now0()); // hot-potato tell ring
    if (skin === "skin_solar_knight") { ctx.save(); ctx.globalAlpha = 0.8; ctx.fillStyle = "#00e5ff"; ctx.fillRect(s.x - 10, s.y - 14, 20, 5); ctx.restore(); } // visor
    if (e.label) { // floating class/level tag
      const txt = `${e.is_bot ? "[AI] " : ""}${e.label}${e.level != null ? ` Lv${e.level}` : ""}${e.sprout_class ? ` [${e.sprout_class}]` : ""}`;
      ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.fillStyle = e.is_bot ? "#9fd8b0" : "#ffffff";
      ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3;
      const tagY = s.y - size * 0.56 - 8;
      ctx.strokeText(txt, s.x, tagY); ctx.fillText(txt, s.x, tagY); ctx.restore(); }
    if (e.cosmetic_skin === "supporter") this._crown(ctx, s.x, s.y - size * 0.56 - 20); // 👑 badge
    const ownerId = e.owner_id != null ? e.owner_id : (isSelf ? state?.self_state?.player_id : null);
    const em = ownerId != null ? this.emotes.get(ownerId) : null; // white emote speech pill
    if (em && em.expires > performance.now()) {
      const bw = Math.max(26, ctx.measureText(em.icon).width + 14), bx = s.x - bw / 2, by = s.y - 70;
      ctx.save(); ctx.globalAlpha = 0.92; ctx.fillStyle = "#ffffff"; ctx.strokeStyle = "rgba(0,0,0,0.45)"; ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.roundRect(bx, by, bw, 22, 11); ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(s.x - 5, by + 21); ctx.lineTo(s.x, by + 28); ctx.lineTo(s.x + 5, by + 21); ctx.closePath(); ctx.fill();
      ctx.globalAlpha = 1; ctx.font = "18px 'Segoe UI Emoji', 'Noto Color Emoji', sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillStyle = "#1c1c1c"; ctx.fillText(em.icon, s.x, by + 12); ctx.textBaseline = "alphabetic"; ctx.restore(); } }
  _classEvolutionBack(ctx, cls, s, size) {
    if (cls === "Sproutling") return;
    const t = performance.now() * 0.0025;
    if (cls === "Warden" || cls === "GroveWarden" || cls === "GaiaTitan") {
      // Emerald guardian aura + bark/stone shoulder plates on Tier 2/3.
      this._queueAura(s.x, s.y, size * 0.62, cls === "GaiaTitan" ? "rgba(255, 215, 0, 0.28)" : "rgba(46, 204, 113, 0.26)");
      if (cls === "GroveWarden" || cls === "GaiaTitan") {
        ctx.save();
        ctx.strokeStyle = cls === "GaiaTitan" ? "#ffd700" : "#6ee7b7";
        ctx.lineWidth = cls === "GaiaTitan" ? 3 : 2;
        for (let i = 0; i < (cls === "GaiaTitan" ? 4 : 2); i++) {
          const a = t + (i * Math.PI * 2) / (cls === "GaiaTitan" ? 4 : 2);
          ctx.beginPath();
          ctx.arc(s.x, s.y, size * 0.56, a - 0.35, a + 0.35);
          ctx.stroke();
        }
        ctx.restore();
      }
    } else if (cls === "BioEngineer" || cls === "BioArchitect" || cls === "EcoMogul") {
      // Cyan/gold tech ring + orbiting capacitor drones.
      this._queueAura(s.x, s.y, size * 0.6, cls === "EcoMogul" ? "rgba(255, 215, 0, 0.28)" : "rgba(64, 224, 208, 0.25)");
      const orbs = cls === "EcoMogul" ? 3 : cls === "BioArchitect" ? 2 : 1;
      ctx.save();
      for (let i = 0; i < orbs; i++) {
        const a = t * 1.4 + (i * Math.PI * 2) / orbs;
        const ox = s.x + Math.cos(a) * (size * 0.58), oy = s.y + Math.sin(a) * (size * 0.45);
        ctx.fillStyle = cls === "EcoMogul" ? "#ffd700" : "#40e0d0";
        ctx.beginPath(); ctx.arc(ox, oy, 4, 0, 6.284); ctx.fill();
      }
      ctx.restore();
    } else if (cls === "Raider" || cls === "Stalker" || cls === "ApexStalker") {
      // Crimson/violet predator wing-fins & speed aura.
      this._queueAura(s.x, s.y, size * 0.58, cls === "ApexStalker" ? "rgba(187, 134, 252, 0.3)" : "rgba(255, 71, 87, 0.24)");
      if (cls === "Stalker" || cls === "ApexStalker") {
        ctx.save();
        ctx.fillStyle = cls === "ApexStalker" ? "rgba(187, 134, 252, 0.72)" : "rgba(255, 71, 87, 0.65)";
        const wing = size * 0.58;
        ctx.beginPath(); ctx.moveTo(s.x - size * 0.25, s.y - 4); ctx.lineTo(s.x - wing, s.y - 14); ctx.lineTo(s.x - size * 0.3, s.y + 8); ctx.closePath(); ctx.fill();
        ctx.beginPath(); ctx.moveTo(s.x + size * 0.25, s.y - 4); ctx.lineTo(s.x + wing, s.y - 14); ctx.lineTo(s.x + size * 0.3, s.y + 8); ctx.closePath(); ctx.fill();
        ctx.restore();
      }
    }
  }
  _classEvolutionFront(ctx, cls, s, size) {
    if (cls === "Sproutling") return;
    ctx.save();
    if (cls === "Warden" || cls === "GroveWarden" || cls === "GaiaTitan") {
      // Leaf-crest / crown on top of the sprite.
      ctx.fillStyle = cls === "GaiaTitan" ? "#ffd700" : "#6ee7b7";
      ctx.strokeStyle = "#0b2e1b"; ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.moveTo(s.x, s.y - size * 0.54);
      ctx.lineTo(s.x - 7, s.y - size * 0.38);
      ctx.lineTo(s.x + 7, s.y - size * 0.38);
      ctx.closePath(); ctx.fill(); ctx.stroke();
    } else if (cls === "BioEngineer" || cls === "BioArchitect" || cls === "EcoMogul") {
      // Glowing cyber-eco visor.
      ctx.fillStyle = cls === "EcoMogul" ? "#ffd700" : "#40e0d0";
      ctx.globalAlpha = 0.88;
      ctx.fillRect(s.x - size * 0.2, s.y - size * 0.16, size * 0.4, 4);
    } else if (cls === "Raider" || cls === "Stalker" || cls === "ApexStalker") {
      // Sleek crimson/violet headband.
      ctx.fillStyle = cls === "ApexStalker" ? "#bb86fc" : "#ff4757";
      ctx.globalAlpha = 0.88;
      ctx.fillRect(s.x - size * 0.22, s.y - size * 0.26, size * 0.44, 4);
    }
    ctx.restore();
  }
  /** Overdrive Power Core buff (local player): golden speed aura —
   *  racing chevron ring + additive gold glow + speed-line sparks. */
  _overdriveAura(ctx, s, size, now, secsLeft) {
    const t = now * 0.001, pulse = 0.6 + 0.4 * Math.abs(Math.sin(t * 6.0));
    this._queueAura(s.x, s.y, size * 0.62 * (0.9 + 0.1 * pulse), `rgba(255,215,0,${(0.28 * pulse).toFixed(2)})`);
    ctx.save();
    // racing chevrons: 3 gold arcs orbiting the body
    ctx.strokeStyle = `rgba(255,215,0,${(0.8 * pulse).toFixed(2)})`;
    ctx.lineWidth = 3; ctx.lineCap = "round";
    ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 10 * pulse;
    for (let i = 0; i < 3; i++) { const a = t * 5.2 + (i / 3) * 6.284;
      ctx.beginPath(); ctx.arc(s.x, s.y, size * 0.58, a, a + 0.7); ctx.stroke(); }
    // speed-line sparks racing outward
    const dir = 6.284 * ((t * 0.7) % 1.0); // rotating emission point
    for (let i = 0; i < 3; i++) {
      const a = dir + i * 2.09, d = size * (0.5 + 0.18 * ((t * 2.0 + i) % 1.0));
      ctx.globalAlpha = 0.8 * Math.max(0, 1 - d / (size * 0.7));
      ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(s.x + Math.cos(a) * d, s.y + Math.sin(a) * d);
      ctx.lineTo(s.x + Math.cos(a) * (d + 8), s.y + Math.sin(a) * (d + 8)); ctx.stroke(); }
    ctx.globalAlpha = 1;
    // compact countdown tag above the sprite
    const txt = `⚡ ${Math.max(0, secsLeft).toFixed(1)}s`;
    ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
    ctx.strokeText(txt, s.x, s.y - size * 0.56 - 26);
    ctx.fillStyle = "#ffd700"; ctx.fillText(txt, s.x, s.y - size * 0.56 - 26);
    ctx.restore(); }
  _swingArc(ctx, s) { // Animated melee slash arc + leaf-blade/axe sweeping toward the swing angle.
    const prog = 1 - this.swingTimer / SWING_MS, a = this.swingAngle, from = a - 1.1 + prog * 2.2, lead = from + 0.9;
    ctx.save(); ctx.lineCap = "round";
    ctx.strokeStyle = "#2e8b57"; ctx.lineWidth = 10; ctx.globalAlpha = 0.45; ctx.beginPath(); ctx.arc(s.x, s.y, 40, from, lead); ctx.stroke();
    ctx.strokeStyle = "rgba(190,255,170,0.95)"; ctx.lineWidth = 4; ctx.globalAlpha = 1; ctx.beginPath(); ctx.arc(s.x, s.y, 40, from, lead); ctx.stroke();
    ctx.translate(s.x + Math.cos(lead) * 46, s.y + Math.sin(lead) * 46); ctx.rotate(lead);
    ctx.strokeStyle = "#5a3a1a"; ctx.lineWidth = 4; ctx.beginPath(); ctx.moveTo(-14, 0); ctx.lineTo(2, 0); ctx.stroke(); // axe handle
    ctx.fillStyle = "#9cff6f"; ctx.beginPath(); ctx.moveTo(14, 0); ctx.quadraticCurveTo(2, -10, -8, 0); ctx.quadraticCurveTo(2, 10, 14, 0); ctx.fill(); // leaf blade
    ctx.restore(); }
  /** Secret hybrid silhouette (03 §4.3): tinted body wash + accent aura +
   *  glyph crown — the transformed Sprout reads at a glance. */
  _hybridOverlay(ctx, e, s, now) {
    const st = HYBRID_STYLE[e.hybrid]; if (!st) return;
    ctx.save(); ctx.globalAlpha = 0.28; ctx.fillStyle = st.tint;
    ctx.beginPath(); ctx.arc(s.x, s.y, 24, 0, 6.284); ctx.fill();
    ctx.restore();
    this._queueAura(s.x, s.y, 34, this._hexA(st.aura, 0.22));
    ctx.save(); ctx.font = "15px 'Segoe UI Emoji','Noto Color Emoji',sans-serif"; ctx.textAlign = "center";
    const bob = Math.sin(now * 0.004) * 2;
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(st.glyph, s.x, s.y - 50 + bob);
    ctx.fillStyle = st.aura; ctx.fillText(st.glyph, s.x, s.y - 50 + bob); ctx.restore(); }
  /** Eco-Combo rank overlays (02 §4.1): S emerald feet-ring, SSS 3-ring
   *  rotating rune aura. B/A render nothing here (badge only). */
  _comboOverlays(ctx, e, s, now) {
    const rank = String(e.combo_rank);
    if (rank === "S" || rank === "Sss") { // emerald feet-ring
      ctx.save(); ctx.strokeStyle = "rgba(80,250,123,0.75)"; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.ellipse(s.x, s.y + 16, 27, 11, 0, 0, 6.284); ctx.stroke(); ctx.restore(); }
    if (rank === "Sss") { // 3 concentric rotating rune rings (03 §6.5)
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      const t = now * 0.001, pulse = 0.7 + 0.3 * Math.sin(t * 6.284 / 1.5);
      const rings = [[22, 2, 0.5], [28, 1.5, -0.8], [34, 1, 1.2]];
      for (let i = 0; i < rings.length; i++) { const [r, w, spin] = rings[i];
        ctx.strokeStyle = `rgba(255,215,0,${(0.75 * pulse).toFixed(2)})`; ctx.lineWidth = w;
        ctx.beginPath(); ctx.arc(s.x, s.y, r, t * spin, t * spin + 5.24); ctx.stroke(); }
      ctx.restore(); } }
  /** Relic hot-potato tell: 3px accent ring arc (240°) rotating at the
   *  holder's feet (03 §6.2 shared ground-drop state). */
  _relicHolderRing(ctx, s, now) {
    ctx.save(); ctx.strokeStyle = "rgba(255,215,0,0.8)"; ctx.lineWidth = 3;
    const a0 = (now * 0.0016) % 6.284;
    ctx.beginPath(); ctx.arc(s.x, s.y + 14, 20, a0, a0 + 4.19); ctx.stroke(); ctx.restore(); }
  _officer(ctx, e, s, state) {
    const owned = e.owner_id != null && e.owner_id === state?.self_state?.player_id;
    if (owned) this._droneCosmeticRing(ctx, s, state?.self_state?.equipped_cosmetics?.drone);
    const bee = e.cosmetic_skin === "drone_bumblebee"; // Bumblebee drone skin
    ctx.save(); ctx.fillStyle = bee ? "#ffd700" : "#40E0D0"; ctx.beginPath(); ctx.arc(s.x, s.y, 12, 0, 6.284); ctx.fill();
    if (bee) { ctx.fillStyle = "#1a1a1a"; ctx.fillRect(s.x - 12, s.y - 2, 24, 4); ctx.fillRect(s.x - 9, s.y + 5, 18, 4); } else { ctx.fillStyle = "#ffffff"; ctx.fillRect(s.x - 3, s.y - 3, 6, 6); }
    ctx.restore(); }
  _droneCosmeticRing(ctx, s, drone) { // equipped drone skin tint ring on own PoliceOfficer drones
    if (!drone || drone === "drone_default") return;
    const gold = drone === "drone_bumblebee", now = performance.now();
    const pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.004));
    const color = gold ? "#ffd700" : "#00e5ff"; // gold for bumblebee, neon cyan otherwise
    ctx.save(); ctx.strokeStyle = color; ctx.globalAlpha = 0.35 + 0.45 * pulse; ctx.lineWidth = 2;
    ctx.shadowColor = color; ctx.shadowBlur = 8 * pulse;
    ctx.beginPath(); ctx.arc(s.x, s.y, 17, 0, 6.284); ctx.stroke(); ctx.restore(); }
  _solar(ctx, e, s) { // Solar Capacitor: animated cyan energy shimmer pulse over the gold grid.
    const now = performance.now(), pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.003));
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate((e.angle || 0) * 0.2);
    ctx.fillStyle = "#f1c40f"; ctx.fillRect(-24, -16, 48, 32);
    ctx.strokeStyle = "#b8860b"; ctx.lineWidth = 2;
    for (let i = 1; i < 4; i++) { ctx.beginPath(); ctx.moveTo(-24 + i * 12, -16); ctx.lineTo(-24 + i * 12, 16); ctx.stroke(); }
    ctx.globalAlpha = 0.35 * pulse; ctx.fillStyle = "#00e5ff"; ctx.fillRect(-24, -16, 48, 32); // cyan shimmer wash
    ctx.globalAlpha = 0.85 * pulse; ctx.strokeStyle = "#00e5ff"; ctx.lineWidth = 2; ctx.strokeRect(-24, -16, 48, 32); // pulsing cyan border
    ctx.globalAlpha = pulse; ctx.fillStyle = "#d0fbff";
    const sweep = ((now * 0.0006) % 1) * 48 - 24; // sweeping glint band
    ctx.fillRect(sweep - 5, -16, 10, 32);
    ctx.shadowColor = "#00e5ff"; ctx.shadowBlur = 10 * pulse;
    ctx.globalAlpha = 0.9 * pulse; ctx.fillStyle = "#a0fff0"; ctx.beginPath(); ctx.arc(0, 0, 5, 0, 6.284); ctx.fill(); // energy core
    ctx.restore(); }
  _wind(ctx, e, s) { // Wind Capacitor: tower + smoothly rotating 3-blade rotor (now * 3.0).
    const now = performance.now(), spin = now * 0.003; // 3.0 rad/s
    ctx.save(); ctx.translate(s.x, s.y);
    ctx.fillStyle = "#ecf0f1"; ctx.strokeStyle = "#95a5a6"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(-6, 26); ctx.lineTo(-4, -12); ctx.lineTo(4, -12); ctx.lineTo(6, 26); ctx.closePath(); ctx.fill(); ctx.stroke(); // tapered tower
    ctx.fillStyle = "#2c3e50"; ctx.fillRect(-3, -18, 6, 8); // nacelle
    ctx.fillStyle = "#b8860b"; ctx.fillRect(-9, 22, 18, 6); ctx.strokeStyle = "#8a6508"; ctx.strokeRect(-9, 22, 18, 6); // gold base capacitor
    ctx.translate(0, -18); ctx.rotate(spin);
    ctx.fillStyle = "#eaf6ff"; ctx.strokeStyle = "#7fb3d5"; ctx.lineWidth = 1.5; // 3 blades
    for (let i = 0; i < 3; i++) { ctx.rotate(6.284 / 3);
      ctx.beginPath(); ctx.moveTo(0, 0); ctx.quadraticCurveTo(6, -14, 4, -28); ctx.lineTo(0, -29); ctx.quadraticCurveTo(1, -14, 0, 0); ctx.closePath(); ctx.fill(); ctx.stroke(); }
    ctx.beginPath(); ctx.arc(0, 0, 4.5, 0, 6.284); ctx.fillStyle = "#ffd700"; ctx.fill(); // hub
    ctx.restore(); }
  _structure(ctx, e, s, state) {
    const st = STRUCT[e.kind] || { color: "#888888" };
    if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) this._ownerRing(ctx, s);
    ctx.save();
    if (e.kind === "PoliceStation" || e.kind === "SwatBarracks" || e.kind === "EcoRangerOutpost")
      this._station(ctx, s, e.kind === "PoliceStation" ? "#2e3d4d" : e.kind === "SwatBarracks" ? "#1b2a4a" : "#144d3e", st.badge);
    else if (e.kind === "EcoTurret" || e.kind === "SeedMortar")
      this._turret(ctx, s, e.angle || 0, e.kind === "EcoTurret" ? "#40E0D0" : "#50e07a", e.kind === "SeedMortar");
    else if (e.kind === "WindCapacitor") this._wind(ctx, e, s);
    else if (e.kind === "VineWall" || e.kind === "PoisonThornWall") this._vineWall(ctx, s, e.kind === "VineWall");
    else { ctx.fillStyle = st.color; ctx.fillRect(s.x - 24, s.y - 24, 48, 48); // generic square fallback
      ctx.strokeStyle = "rgba(0,0,0,0.6)"; ctx.lineWidth = 2; ctx.strokeRect(s.x - 24, s.y - 24, 48, 48); }
    ctx.restore(); }
  _station(ctx, s, base, badge) { // armored station w/ cyan visor + beacon light
    const x = s.x - 26, y = s.y - 26, w = 52, h = 52, now = performance.now();
    ctx.fillStyle = base; ctx.strokeStyle = "rgba(0,0,0,0.65)"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(x, y, w, h, 6); ctx.fill(); ctx.stroke();
    ctx.fillStyle = "rgba(0,0,0,0.35)"; ctx.fillRect(x, y, w, 7); // top shadow lip
    for (const [rx, ry] of [[x + 5, y + 14], [x + w - 8, y + 14], [x + 5, y + h - 8], [x + w - 8, y + h - 8]]) ctx.fillRect(rx, ry, 3, 3); // rivets
    ctx.fillStyle = "#40E0D0"; ctx.shadowColor = "#40E0D0"; ctx.shadowBlur = 5; // cyan visor window
    ctx.fillRect(s.x - 15, s.y + 2, 30, 12); ctx.shadowBlur = 0;
    ctx.fillStyle = "rgba(255,255,255,0.5)"; ctx.fillRect(s.x - 13, s.y + 4, 10, 8);
    const ph = Math.sin(now * 0.004), pulse = Math.abs(ph); // red/blue alternating roof beacon
    ctx.fillStyle = ph > 0 ? "#ff2020" : "#3060ff"; ctx.globalAlpha = 0.35 + 0.65 * pulse;
    ctx.shadowColor = ctx.fillStyle; ctx.shadowBlur = 8 * pulse; ctx.beginPath(); ctx.arc(s.x, s.y - 14, 5, 0, 6.284); ctx.fill();
    ctx.globalAlpha = 1; ctx.shadowBlur = 0;
    if (badge) { ctx.fillStyle = "#ffffff"; ctx.beginPath(); ctx.arc(s.x, s.y - 6, 9, 0, 6.284); ctx.fill();
      ctx.fillStyle = base; ctx.font = "bold 13px sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillText(badge, s.x, s.y - 5); ctx.textBaseline = "alphabetic"; } }
  _turret(ctx, s, angle, ring, isMortar = false) { // octagonal armored base, rotating dual barrels
    const R = isMortar ? 24 : 22, now = performance.now();
    ctx.translate(s.x, s.y); ctx.rotate(angle);
    ctx.strokeStyle = ring; ctx.lineWidth = isMortar ? 4 : 3; ctx.globalAlpha = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.003));
    ctx.beginPath(); ctx.arc(0, 0, R + 4, 0, 6.284); ctx.stroke(); ctx.globalAlpha = 1;
    if (isMortar) { // Loop 5: heavy dual-ring artillery base (counter-rotating second ring)
      const p2 = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.0022 + 1.5708));
      ctx.strokeStyle = ring; ctx.lineWidth = 3; ctx.globalAlpha = p2 * 0.8;
      ctx.setLineDash([10, 6]); ctx.lineDashOffset = (now * 0.02) % 16;
      ctx.beginPath(); ctx.arc(0, 0, R + 11, 0, 6.284); ctx.stroke();
      ctx.setLineDash([]); ctx.lineDashOffset = 0; ctx.globalAlpha = 1; }
    // Heavier dark-emerald octagonal plate for the mortar, steel-blue for the turret.
    ctx.fillStyle = isMortar ? "#0f3d2e" : "#2e3d4d"; ctx.strokeStyle = "rgba(0,0,0,0.65)"; ctx.lineWidth = isMortar ? 3 : 2;
    ctx.beginPath();
    for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.284 + 0.3927, p = i === 0 ? "moveTo" : "lineTo"; ctx[p](Math.cos(a) * R, Math.sin(a) * R); }
    ctx.closePath(); ctx.fill(); ctx.stroke();
    if (isMortar) {
      // Twin gold stabilizer fins bracing the heavy mortar barrel.
      ctx.fillStyle = "#b8860b"; ctx.strokeStyle = "rgba(0,0,0,0.55)"; ctx.lineWidth = 1.5;
      for (const fy of [-13, 13]) { ctx.beginPath(); ctx.moveTo(2, fy - 5); ctx.lineTo(16, fy); ctx.lineTo(2, fy + 5); ctx.closePath(); ctx.fill(); ctx.stroke(); }
      // Thick mortar barrel with a dark muzzle cup (recoil pulse when firing).
      // Loop 5: heavier artillery barrel (thicker body + twin recoil rails).
      const recoil = 2 * Math.abs(Math.sin(now * 0.003));
      ctx.fillStyle = "#1b4d38"; ctx.fillRect(4 - recoil, -8, 34, 16);
      ctx.strokeStyle = "#0a2418"; ctx.lineWidth = 2.5; ctx.strokeRect(4 - recoil, -8, 34, 16);
      ctx.strokeStyle = "#2f6d4f"; ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.moveTo(6 - recoil, -8); ctx.lineTo(6 - recoil, 8); ctx.moveTo(30 - recoil, -8); ctx.lineTo(30 - recoil, 8); ctx.stroke(); // recoil rails
      ctx.fillStyle = "#0a2418"; ctx.fillRect(28 - recoil, -9.5, 10, 19); // muzzle cup
      ctx.fillStyle = "#50e07a"; ctx.shadowColor = "#50e07a"; ctx.shadowBlur = 6; // emerald charge core
      ctx.beginPath(); ctx.arc(0, 0, 9.6, 0, 6.284); ctx.fill(); ctx.shadowBlur = 0;
      ctx.fillStyle = "#c5ffd9"; ctx.beginPath(); ctx.arc(-2, -2, 4.2, 0, 6.284); ctx.fill();
    } else {
      ctx.fillStyle = "#1b2a4a"; ctx.fillRect(4, -4, 26, 3); ctx.fillRect(4, 1, 26, 3); // dual barrels
      ctx.fillStyle = "#ffd700"; ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 5; // golden core cap
      ctx.beginPath(); ctx.arc(0, 0, 9.6, 0, 6.284); ctx.fill(); ctx.shadowBlur = 0;
      ctx.fillStyle = "#fff8d0"; ctx.beginPath(); ctx.arc(-2, -2, 4.2, 0, 6.284); ctx.fill();
    }
  }
  _vineWall(ctx, s, isVine) { // organic hedge barrier with thorns
    ctx.fillStyle = isVine ? "#1e6b3c" : "#4a154b"; ctx.strokeStyle = "rgba(0,0,0,0.55)"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(s.x - 24, s.y - 18, 48, 38, 17); ctx.fill(); ctx.stroke();
    ctx.fillStyle = isVine ? "#2a8a50" : "#5d1e5f"; // inner woven hedge body
    ctx.beginPath(); ctx.roundRect(s.x - 19, s.y - 13, 38, 30, 13); ctx.fill();
    ctx.strokeStyle = isVine ? "#6fd18b" : "#b57ce0"; ctx.lineWidth = 3; ctx.lineCap = "round"; // woven vines
    for (let i = 0; i < 3; i++) { const ox = s.x - 17 + i * 17;
      ctx.beginPath(); ctx.moveTo(ox, s.y + 12); ctx.quadraticCurveTo(ox + 6, s.y - 12, ox + 9, s.y + 6); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(ox + 4, s.y - 9); ctx.quadraticCurveTo(ox - 2, s.y + 8, ox + 2, s.y + 10); ctx.stroke(); }
    ctx.fillStyle = isVine ? "#ffffff" : "#ffd700"; ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1; // 4 sharp thorns
    for (const [tx, ty, a] of [[s.x - 14, s.y - 15, -0.5], [s.x + 14, s.y - 15, 0.5], [s.x - 17, s.y + 6, -2.6], [s.x + 17, s.y + 6, 2.6]]) {
      ctx.save(); ctx.translate(tx, ty); ctx.rotate(a); ctx.beginPath(); ctx.moveTo(0, 5); ctx.lineTo(-3.5, -1); ctx.lineTo(0, -8); ctx.lineTo(3.5, -1); ctx.closePath();
      ctx.fill(); ctx.stroke(); ctx.restore(); }
    if (!isVine) { // Loop 5: glowing violet-green thorn barbs around the wall edges
      const now = performance.now(), pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.004));
      ctx.save(); ctx.shadowColor = "#7b2fbf"; ctx.shadowBlur = 9 * pulse; ctx.lineWidth = 1;
      for (const [bx, by, a] of [[s.x - 26, s.y - 4, -1.2], [s.x - 20, s.y + 16, 2.4], [s.x, s.y - 21, -0.35], [s.x + 26, s.y - 4, 1.2], [s.x + 20, s.y + 16, -2.4], [s.x, s.y + 20, 3.0]]) {
        ctx.save(); ctx.translate(bx, by); ctx.rotate(a);
        ctx.globalAlpha = 0.75 + 0.25 * pulse;
        ctx.fillStyle = "#9acd32"; // toxic green barb core
        ctx.beginPath(); ctx.moveTo(0, 4.5); ctx.lineTo(-3, -1); ctx.lineTo(0, -8.5); ctx.lineTo(3, -1); ctx.closePath(); ctx.fill();
        ctx.strokeStyle = "rgba(181,124,224,0.9)"; // violet barb outline
        ctx.stroke(); ctx.restore(); }
      ctx.restore(); } }
  _lumberjack(ctx, e, s, now = performance.now()) {
    const [scale, tint, aura] = LJ[e.kind] || LJ.RegularLumberjack, size = 48 * scale;
    if (aura) this._queueAura(s.x, s.y, size * 0.6, this._hexA(aura, 0.3));
    const img = this._img("lumberjack");
    if (img) { ctx.save(); ctx.globalAlpha = 0.85; ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
      ctx.globalAlpha = 0.3; ctx.fillStyle = tint; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size); ctx.restore(); }
    else { ctx.fillStyle = tint; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size); }
    if (e.kind === "CeoPolluterBoss" || e.kind === "MegaLumberjack") {
      const enraged = e.max_hp > 0 && e.hp / e.max_hp <= 0.5;
      this._bossAuraRing(ctx, s, size, now, enraged, aura);
      this._bossCrown(ctx, s, size, now, e.kind); }
    else if (e.kind === "BulldozerMech") this._mechTreads(ctx, s, size, now);
    else if (e.kind === "ChainsawBrute") this._sawGleam(ctx, s, size, now);
    else if (e.kind === "PyroSawyer") this._pyroSawyer(ctx, s, size, now);
    else if (e.kind === "ShieldHarvester") this._shieldHarvester(ctx, e, s, size, now);
    if (e.label) { ctx.save(); ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.fillStyle = "#ff6b6b"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - size / 2 - 10); ctx.fillText(e.label, s.x, s.y - size / 2 - 10); ctx.restore(); } }
  _bossAuraRing(ctx, s, size, now, enraged, aura) { // pulsing double boss ring; faster + red/purple sparks when enraged
    const speed = enraged ? 0.014 : 0.007, color = enraged ? "#ff2040" : (aura || "#ffd700");
    const pulse = 0.5 + 0.5 * Math.abs(Math.sin(now * speed));
    ctx.save(); ctx.strokeStyle = color; ctx.shadowColor = color; ctx.shadowBlur = 12 * pulse; ctx.lineWidth = 3;
    ctx.globalAlpha = 0.45 + 0.55 * pulse;
    ctx.beginPath(); ctx.arc(s.x, s.y, size * 0.62, 0, 6.284); ctx.stroke();
    const p2 = 0.5 + 0.5 * Math.abs(Math.sin(now * speed + 1.5708));
    ctx.globalAlpha = 0.35 + 0.65 * p2; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(s.x, s.y, size * 0.75 + 4 * pulse, 0, 6.284); ctx.stroke();
    if (enraged) { // red/purple sparks orbiting the enraged boss
      for (let i = 0; i < 8; i++) {
        const a = now * 0.004 + (i / 8) * 6.284, r = size * 0.68 + 6 * Math.sin(now * 0.01 + i);
        ctx.globalAlpha = 1; ctx.shadowBlur = 6;
        ctx.fillStyle = i % 2 ? "#b020f0" : "#ff4020";
        ctx.beginPath(); ctx.arc(s.x + Math.cos(a) * r, s.y + Math.sin(a) * r, 2.5, 0, 6.284); ctx.fill(); } }
    ctx.restore(); }
  _bossCrown(ctx, s, size, now, kind) { // golden boss crown/emblem bobbing above the label
    const y = s.y - size / 2 - 36 - Math.sin(now * 0.004) * 2;
    ctx.save(); ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 10 * (0.5 + 0.5 * Math.abs(Math.sin(now * 0.005)));
    this._crown(ctx, s.x, y);
    if (kind === "CeoPolluterBoss") { // purple smokestack emblems flanking the crown
      ctx.shadowColor = "#a020f0"; ctx.fillStyle = "#c860ff";
      ctx.beginPath(); ctx.arc(s.x - 13, y + 8, 3, 0, 6.284); ctx.fill();
      ctx.beginPath(); ctx.arc(s.x + 13, y + 8, 3, 0, 6.284); ctx.fill(); }
    ctx.restore(); }
  _mechTreads(ctx, s, size, now) { // BulldozerMech: heavy steel tread bars under the chassis
    const w = size * 0.9, h = Math.max(8, size * 0.2), x = s.x - w / 2, y = s.y + size * 0.3;
    ctx.save();
    ctx.fillStyle = "#2f3a45"; ctx.strokeStyle = "#141a20"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(x, y, w, h, 5); ctx.fill(); ctx.stroke();
    const n = 7, gap = w / n, roll = (now * 0.002) % gap;
    for (let i = 0; i <= n; i++) { // rolling track links
      const bx = x + i * gap + roll;
      if (bx + 5 > x + w) continue;
      ctx.fillStyle = "#8e9aa6"; ctx.fillRect(bx, y + 2, 5, h - 4);
      ctx.fillStyle = "#c9d4de"; ctx.fillRect(bx, y + 2, 5, 2); }
    ctx.restore(); }
  _pyroSawyer(ctx, s, size, now) { // Pyro-Sawyer: glowing fuel tank on the back, flame nozzle + ember glow
    const t = now * 0.001, flicker = 0.7 + 0.3 * Math.abs(Math.sin(t * 9.0));
    // Back-mounted fuel tank: crimson capsule with pulsing orange fill glass.
    ctx.save();
    ctx.translate(s.x - size * 0.22, s.y - size * 0.16);
    ctx.fillStyle = "#7a1f0a"; ctx.strokeStyle = "#3a0d04"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(-size * 0.14, -size * 0.26, size * 0.28, size * 0.52, size * 0.1); ctx.fill(); ctx.stroke();
    ctx.fillStyle = `rgba(255,69,0,${(0.55 * flicker).toFixed(2)})`; // fuel glass
    ctx.beginPath(); ctx.roundRect(-size * 0.1, -size * 0.22 + size * 0.26 * (1 - flicker), size * 0.2, size * 0.44 * flicker, 3); ctx.fill();
    ctx.shadowColor = "#ff4500"; ctx.shadowBlur = 10 * flicker;
    ctx.strokeStyle = "#ff7b25"; ctx.lineWidth = 1.5;
    ctx.beginPath(); ctx.roundRect(-size * 0.14, -size * 0.26, size * 0.28, size * 0.52, size * 0.1); ctx.stroke();
    ctx.restore();
    // Front flame nozzle: short steel barrel breathing an ember cone.
    ctx.save();
    ctx.translate(s.x + size * 0.34, s.y - size * 0.06);
    ctx.fillStyle = "#2e3d4d"; ctx.strokeStyle = "#141a20"; ctx.lineWidth = 2;
    ctx.fillRect(-size * 0.08, -size * 0.07, size * 0.16, size * 0.14);
    ctx.strokeRect(-size * 0.08, -size * 0.07, size * 0.16, size * 0.14);
    const flameLen = size * (0.18 + 0.12 * flicker);
    const grad = ctx.createLinearGradient(size * 0.08, 0, size * 0.08 + flameLen, 0);
    grad.addColorStop(0, `rgba(255,215,0,${(0.9 * flicker).toFixed(2)})`);
    grad.addColorStop(0.55, `rgba(255,105,0,${(0.65 * flicker).toFixed(2)})`);
    grad.addColorStop(1, "rgba(200,40,10,0)");
    ctx.fillStyle = grad;
    ctx.beginPath(); ctx.moveTo(size * 0.08, -size * 0.05); ctx.lineTo(size * 0.08 + flameLen, -size * 0.02 * flicker);
    ctx.lineTo(size * 0.08 + flameLen, size * 0.02 * flicker); ctx.lineTo(size * 0.08, size * 0.05); ctx.closePath(); ctx.fill();
    ctx.restore();
    // Ember glow at the feet: drifting sparks rising from the nozzle side.
    for (let i = 0; i < 4; i++) {
      const ph = t * 4.0 + i * 1.7;
      const ex = s.x + size * 0.34 + Math.sin(ph) * size * 0.1, ey = s.y - size * 0.06 - ((ph % 2.0) / 2.0) * size * 0.4;
      ctx.globalAlpha = 0.55 * (1 - (ph % 2.0) / 2.0);
      ctx.fillStyle = i % 2 ? "#ffd700" : "#ff7b25";
      ctx.beginPath(); ctx.arc(ex, ey, 2, 0, 6.284); ctx.fill(); }
    ctx.globalAlpha = 1; }
  _shieldHarvester(ctx, e, s, size, now) { // Shield Harvester: steel-blue exo-frame + glowing cyan riot shield arc
    const t = now * 0.001;
    // Heavy exo-frame: steel-blue shoulder plates + leg braces over the sprite.
    ctx.save();
    ctx.strokeStyle = "#38b6ff"; ctx.lineWidth = Math.max(2, size * 0.045); ctx.globalAlpha = 0.85;
    for (const dx of [-1, 1]) { // shoulder pauldrons
      ctx.fillStyle = "#4a7089"; ctx.strokeStyle = "#22303e"; ctx.lineWidth = 2;
      ctx.beginPath(); ctx.roundRect(s.x + dx * size * 0.26 - size * 0.12, s.y - size * 0.34, size * 0.24, size * 0.2, 4); ctx.fill(); ctx.stroke(); }
    ctx.strokeStyle = "#4a7089"; ctx.lineWidth = Math.max(2, size * 0.04); // leg brace rails
    for (const dx of [-0.18, 0.18]) {
      ctx.beginPath(); ctx.moveTo(s.x + dx * size, s.y + size * 0.1); ctx.lineTo(s.x + dx * size * 1.05, s.y + size * 0.34); ctx.stroke(); }
    ctx.restore();
    // Front riot shield: glowing cyan-blue arc, only while shield_hp > 0.
    if (e.shield_hp > 0) {
      const pulse = 0.6 + 0.4 * Math.abs(Math.sin(t * 3.2));
      const r = size * 0.62;
      ctx.save();
      ctx.translate(s.x, s.y - size * 0.05);
      ctx.strokeStyle = `rgba(0,229,255,${(0.85 * pulse).toFixed(2)})`;
      ctx.lineWidth = Math.max(3, size * 0.07); ctx.lineCap = "round";
      ctx.shadowColor = "#00e5ff"; ctx.shadowBlur = 12 * pulse;
      ctx.beginPath(); ctx.arc(0, 0, r, -0.9, 0.9); ctx.stroke(); // frontal arc facing right
      ctx.globalAlpha = 0.16 * pulse; ctx.fillStyle = "#00e5ff";
      ctx.beginPath(); ctx.arc(0, 0, r, -0.9, 0.9); ctx.lineTo(0, 0); ctx.closePath(); ctx.fill();
      ctx.restore();
      this._queueAura(s.x, s.y, size * 0.5, `rgba(0,229,255,${(0.16 * pulse).toFixed(2)})`); } }
  /** Secret quest shrine (06 §7.2): 64×64 procedural silhouette per kind
   *  with the quest accent + idle animation (sway / fireflies / embers /
   *  sparks / ripples), a nameplate, and a glowing [F] Commune rune ring
   *  while the local player stands within TILE_SIZE * 2.5 (160px). */
  _questShrine(ctx, e, s, kind, now, state) {
    const t = now * 0.001;
    const acc = { DrownedBell: "#7fd4d9", AntlerGate: "#4a7c2f", AshKiln: "#808080", StormStone: "#cfe8ff", WeepingFont: "#9acd32" }[kind] ?? "#7fd4d9";
    const accA = this._hexA(acc, 0.4);
    this._queueAura(s.x, s.y, 40, this._hexA(acc, 0.12));
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.25)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 18, 24, 8, 0, 0, 6.284); ctx.fill();
    ctx.save();
    ctx.strokeStyle = "rgba(0,0,0,0.6)"; ctx.lineWidth = 2;
    switch (kind) {
      case "DrownedBell": { // cracked bronze bell in a whale-rib arch, 4s sway
        const sway = Math.sin(t * 1.57) * 0.12; // ~2s half-period => 4s full
        ctx.save(); ctx.translate(s.x, s.y - 26); ctx.rotate(sway);
        ctx.strokeStyle = "rgba(214,214,214,0.75)"; ctx.lineWidth = 3; // whale-rib arch
        ctx.beginPath(); ctx.moveTo(-24, 22); ctx.quadraticCurveTo(-26, -20, 0, -22); ctx.quadraticCurveTo(26, -20, 24, 22); ctx.stroke();
        ctx.beginPath(); ctx.moveTo(-14, 22); ctx.quadraticCurveTo(-15, -4, 0, -6); ctx.quadraticCurveTo(15, -4, 14, 22); ctx.stroke();
        ctx.fillStyle = "#8a6d3b"; ctx.strokeStyle = "#5a4a23"; // bronze bell
        ctx.beginPath(); ctx.moveTo(-12, -6); ctx.quadraticCurveTo(-14, 12, -12, 16); ctx.lineTo(12, 16); ctx.quadraticCurveTo(14, 12, 12, -6); ctx.closePath(); ctx.fill(); ctx.stroke();
        ctx.strokeStyle = acc; ctx.lineWidth = 2; ctx.beginPath(); ctx.moveTo(-3, -4); ctx.lineTo(0, 2); ctx.lineTo(-2, 8); ctx.stroke(); // crack
        ctx.beginPath(); ctx.moveTo(0, 16); ctx.lineTo(0, 22); ctx.stroke(); // clapper stem
        ctx.fillStyle = acc; ctx.beginPath(); ctx.arc(0, 23, 2.5, 0, 6.284); ctx.fill();
        ctx.restore();
        break; }
      case "AntlerGate": { // two mossy antlers arched into a gate; 0.5Hz fireflies
        ctx.strokeStyle = "#6b4f2a"; ctx.lineWidth = 3.2; ctx.lineCap = "round";
        for (const dir of [-1, 1]) {
          ctx.beginPath(); ctx.moveTo(s.x + dir * 8, s.y + 18);
          ctx.quadraticCurveTo(s.x + dir * 30, s.y - 4, s.x + dir * 20, s.y - 30); ctx.stroke();
          ctx.beginPath(); ctx.moveTo(s.x + dir * 26, s.y - 14); ctx.lineTo(s.x + dir * 36, s.y - 18); ctx.stroke();
          ctx.beginPath(); ctx.moveTo(s.x + dir * 21, s.y - 22); ctx.lineTo(s.x + dir * 30, s.y - 28); ctx.stroke();
        }
        ctx.fillStyle = "rgba(74,124,47,0.55)"; // moss on the tines
        for (const [mx, my] of [[s.x - 34, s.y - 16], [s.x + 34, s.y - 16], [s.x - 24, s.y - 27], [s.x + 24, s.y - 27]]) {
          ctx.beginPath(); ctx.arc(mx, my, 3.4, 0, 6.284); ctx.fill(); }
        ctx.save(); ctx.globalCompositeOperation = "lighter"; // 0.5 Hz fireflies
        for (let i = 0; i < 5; i++) {
          const a = t * 3.14 + i * 1.256, rr = 26 + 6 * Math.sin(t * 2 + i);
          const glow = 0.5 + 0.5 * Math.sin(t * 3.14 + i * 2.1);
          ctx.fillStyle = `rgba(154,205,50,${(0.35 + 0.5 * glow).toFixed(2)})`;
          ctx.beginPath(); ctx.arc(s.x + Math.cos(a) * rr, s.y - 12 + Math.sin(a) * rr * 0.6, 2.2, 0, 6.284); ctx.fill(); }
        ctx.restore();
        break; }
      case "AshKiln": { // ring of charred stones around a cold kiln mouth; embers
        ctx.fillStyle = "#262626";
        for (let i = 0; i < 7; i++) { const a = (i / 7) * 6.284 - 1.5708;
          ctx.save(); ctx.translate(s.x + Math.cos(a) * 22, s.y - 4 + Math.sin(a) * 14); ctx.rotate(a);
          ctx.beginPath(); ctx.moveTo(-4, -10); ctx.lineTo(4, -8); ctx.lineTo(5, 8); ctx.lineTo(-3, 9); ctx.closePath(); ctx.fill(); ctx.restore(); }
        ctx.fillStyle = "#1a1a1a"; ctx.beginPath(); ctx.ellipse(s.x, s.y + 2, 14, 8, 0, 0, 6.284); ctx.fill(); // kiln mouth
        ctx.strokeStyle = "rgba(128,128,128,0.5)"; ctx.lineWidth = 1.5;
        ctx.beginPath(); ctx.ellipse(s.x, s.y + 2, 14, 8, 0, 0, 6.284); ctx.stroke();
        ctx.save(); ctx.globalCompositeOperation = "lighter"; // rising embers
        for (let i = 0; i < 5; i++) {
          const ph = (t * 0.8 + i * 0.37) % 1, ea = i * 1.256;
          ctx.fillStyle = `rgba(255,123,37,${(0.65 * (1 - ph)).toFixed(2)})`;
          ctx.beginPath(); ctx.arc(s.x + Math.sin(ea + t) * 8, s.y - 2 - ph * 26, 2 - ph, 0, 6.284); ctx.fill(); }
        ctx.restore();
        break; }
      case "StormStone": { // granite thumb-stone + frozen lightning bolt
        ctx.fillStyle = "#7a8a94"; ctx.strokeStyle = "#4a5a64";
        ctx.beginPath(); ctx.moveTo(s.x - 16, s.y + 18); ctx.lineTo(s.x - 12, s.y - 14); ctx.lineTo(s.x, s.y - 26); ctx.lineTo(s.x + 13, s.y - 12); ctx.lineTo(s.x + 16, s.y + 18); ctx.closePath(); ctx.fill(); ctx.stroke();
        ctx.fillStyle = "#8f9fa8"; ctx.beginPath(); ctx.moveTo(s.x - 10, s.y - 8); ctx.lineTo(s.x - 4, s.y - 22); ctx.lineTo(s.x + 6, s.y - 16); ctx.lineTo(s.x + 2, s.y - 2); ctx.closePath(); ctx.fill(); // highlight facet
        ctx.strokeStyle = acc; ctx.lineWidth = 2.4; ctx.lineJoin = "round"; // frozen bolt
        ctx.beginPath(); ctx.moveTo(s.x + 2, s.y - 28); ctx.lineTo(s.x - 4, s.y - 16); ctx.lineTo(s.x + 3, s.y - 14); ctx.lineTo(s.x - 3, s.y - 2); ctx.stroke();
        this._queueAura(s.x, s.y - 14, 18, this._hexA(acc, 0.18));
        ctx.save(); ctx.globalCompositeOperation = "lighter"; // sparks on approach
        for (let i = 0; i < 4; i++) { const sa = t * 4.2 + i * 1.57;
          ctx.fillStyle = `rgba(207,232,255,${(0.4 + 0.4 * Math.abs(Math.sin(t * 7 + i))).toFixed(2)})`;
          ctx.beginPath(); ctx.arc(s.x + Math.cos(sa) * 12, s.y - 14 + Math.sin(sa) * 10, 1.6, 0, 6.284); ctx.fill(); }
        ctx.restore();
        break; }
      case "WeepingFont": { // moss basin fed by a weeping willow; 1Hz ripples
        ctx.strokeStyle = "#4a7c2f"; ctx.lineWidth = 2; // willow fronds
        for (let i = 0; i < 5; i++) { const wx = s.x - 14 + i * 7, sw = Math.sin(t * 1.8 + i) * 3;
          ctx.beginPath(); ctx.moveTo(wx, s.y - 28); ctx.quadraticCurveTo(wx + sw, s.y - 10, wx + sw, s.y + 6); ctx.stroke(); }
        ctx.fillStyle = "#3a5f4a"; ctx.strokeStyle = "#2a4034"; // basin
        ctx.beginPath(); ctx.ellipse(s.x, s.y + 12, 20, 10, 0, 0, 6.284); ctx.fill(); ctx.stroke();
        ctx.fillStyle = accA; ctx.beginPath(); ctx.ellipse(s.x, s.y + 12, 16, 7, 0, 0, 6.284); ctx.fill(); // water
        ctx.strokeStyle = acc; ctx.lineWidth = 1.5;
        for (let i = 0; i < 3; i++) { const q = (t * 1.0 + i / 3) % 1; // 1 Hz ripple rings
          ctx.globalAlpha = 0.7 * (1 - q);
          ctx.beginPath(); ctx.ellipse(s.x, s.y + 12, 4 + q * 13, 2 + q * 6, 0, 0, 6.284); ctx.stroke(); }
        ctx.globalAlpha = 1;
        break; }
      default: { // veiled fallback: rune stone
        ctx.fillStyle = "#4a5a64";
        ctx.beginPath(); ctx.moveTo(s.x - 12, s.y + 18); ctx.lineTo(s.x - 8, s.y - 16); ctx.lineTo(s.x + 8, s.y - 16); ctx.lineTo(s.x + 12, s.y + 18); ctx.closePath(); ctx.fill();
        break; }
    }
    ctx.restore();
    // Nameplate (server sets label = shrine name, 06 §3 item 8).
    if (e.label) {
      ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - 38);
      ctx.fillStyle = "#eaffea"; ctx.fillText(e.label, s.x, s.y - 38); ctx.restore(); }
    // [F] Commune rune ring: only while the LOCAL sprout is within 2.5 tiles.
    const self = state?.entities?.find?.((en) => en.id === state?.self_state?.entity_id);
    if (self && Math.hypot(self.x - e.x, self.y - e.y) <= 160) {
      const pulse = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.005));
      ctx.save(); ctx.strokeStyle = acc; ctx.shadowColor = acc; ctx.shadowBlur = 10 * pulse;
      ctx.lineWidth = 2.5; ctx.setLineDash([10, 7]); ctx.lineDashOffset = -(now * 0.02) % 17;
      ctx.beginPath(); ctx.arc(s.x, s.y, 30, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.shadowBlur = 0; ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      const txt = "[F] Commune";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(txt, s.x, s.y + 38); ctx.fillStyle = acc; ctx.fillText(txt, s.x, s.y + 38);
      ctx.restore(); }
  }

  /** World NPC (07 §1.3/§2): the Mossbound Pilgrim (hooded mossy
   *  wanderer, staff, glowing amber lantern) and the Hollowed Watchman
   *  (rusted-bark sentinel — dormant amber lantern vs awakened
   *  crimson-gold rage). Nameplate + [F] rune ring within 2.5 tiles. */
  _worldNpc(ctx, e, s, kind, now, state) {
    const t = now * 0.001;
    const self = state?.entities?.find?.((en) => en.id === state?.self_state?.entity_id);
    const near = !!self && Math.hypot(self.x - e.x, self.y - e.y) <= 160; // TILE_SIZE * 2.5
    // Awakened detect: `npc_phase` (07 §1.1 item 3) when present; the
    // director-mirrored duel HP (entity hp 1/1 while dormant, 1400 while
    // Awakened, 07 §2.4) is the fallback on wires without the phase field.
    const awakened = (e.npc_phase ?? 0) >= 2 || e.max_hp > 1;
    const acc = kind === "HollowedWatchman" ? (awakened ? "#ff7b25" : "#8a9bb5") : "#d9c48a";
    if (kind === "HollowedWatchman") this._hollowedWatchman(ctx, e, s, now, awakened);
    else this._mossboundPilgrim(ctx, e, s, now);
    // Nameplate (server sets label = npc.name(), 07 §1.1 item 3).
    const name = e.label || (kind === "HollowedWatchman" ? "Hollowed Watchman" : "Mossbound Pilgrim");
    ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
    ctx.strokeText(name, s.x, s.y - 46);
    ctx.fillStyle = "#eaffea"; ctx.fillText(name, s.x, s.y - 46); ctx.restore();
    // [F] rune ring: only while the LOCAL sprout is within 2.5 tiles.
    if (near) {
      const label = kind === "HollowedWatchman" ? "[F] Challenge" : "[F] Offer Tithe";
      const pulse = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.005));
      ctx.save(); ctx.strokeStyle = acc; ctx.shadowColor = acc; ctx.shadowBlur = 10 * pulse;
      ctx.lineWidth = 2.5; ctx.setLineDash([10, 7]); ctx.lineDashOffset = -(now * 0.02) % 17;
      ctx.beginPath(); ctx.arc(s.x, s.y, 32, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.shadowBlur = 0; ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(label, s.x, s.y + 40); ctx.fillStyle = acc; ctx.fillText(label, s.x, s.y + 40);
      ctx.restore(); } }

  /** Mossbound Pilgrim silhouette (07 §1.3, W1 — zero binary assets):
   *  hooded moss-shrouded traveler, walking staff, amber lantern that
   *  glows and sways with the 6 s shrine-pause breath. */
  _mossboundPilgrim(ctx, e, s, now) {
    const t = now * 0.001;
    const acc = "#d9c48a"; // worn-gold lichen
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.28)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 18, 20, 7, 0, 0, 6.284); ctx.fill();
    // Soft mossy presence aura
    this._queueAura(s.x, s.y, 34, this._hexA(acc, 0.14));
    ctx.save();
    const sway = Math.sin(t * 1.6) * 0.05; // slow walking sway
    ctx.translate(s.x, s.y); ctx.rotate(sway);
    // Walking staff (right hand)
    ctx.strokeStyle = "#5a4a23"; ctx.lineWidth = 3; ctx.lineCap = "round";
    ctx.beginPath(); ctx.moveTo(14, 16); ctx.lineTo(18, -34); ctx.stroke();
    // Cloak silhouette: hood + tapering robe
    ctx.fillStyle = "#3a5f4a"; ctx.strokeStyle = "#2a4034"; ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(-16, 16); ctx.quadraticCurveTo(-14, -14, -6, -26);
    ctx.quadraticCurveTo(0, -34, 6, -26); ctx.quadraticCurveTo(14, -14, 16, 16);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    // Moss patches on the cloak (the "mossbound" reading)
    ctx.fillStyle = "rgba(74,124,47,0.65)";
    for (const [mx, my, r] of [[-9, -4, 4], [8, 2, 3.5], [-4, 9, 3], [10, -12, 2.6]]) {
      ctx.beginPath(); ctx.arc(mx, my, r, 0, 6.284); ctx.fill(); }
    // Hood shadow + pale face slit
    ctx.fillStyle = "rgba(10,20,14,0.8)";
    ctx.beginPath(); ctx.ellipse(0, -24, 8, 7, 0, 0, 6.284); ctx.fill();
    ctx.fillStyle = "rgba(234,255,234,0.55)";
    ctx.fillRect(-3, -25, 6, 2.5);
    ctx.restore();
    // Glowing amber lantern on the staff (swinging softly)
    const lx = s.x + 19, ly = s.y - 30 + Math.sin(t * 2.2) * 2;
    const pulse = 0.55 + 0.45 * Math.abs(Math.sin(t * 2.2));
    this._queueAura(lx, ly, 12 * pulse, `rgba(217,196,138,${(0.30 * pulse).toFixed(2)})`);
    ctx.save();
    ctx.strokeStyle = "#5a4a23"; ctx.lineWidth = 1.6;
    ctx.beginPath(); ctx.moveTo(lx, ly - 6); ctx.lineTo(lx, ly - 10); ctx.stroke(); // lantern hook
    ctx.fillStyle = "rgba(255,223,120,0.95)"; ctx.strokeStyle = acc; ctx.lineWidth = 1.2;
    ctx.shadowColor = acc; ctx.shadowBlur = 8 * pulse;
    ctx.beginPath();
    ctx.moveTo(lx - 4, ly - 5); ctx.lineTo(lx + 4, ly - 5); ctx.lineTo(lx + 3.4, ly + 5); ctx.lineTo(lx - 3.4, ly + 5);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    ctx.restore(); }

  /** Hollowed Watchman silhouette (07 §2, W1): ancient rusted-bark
   *  sentinel kneeling dormant at the collapsed post base — dormant shows
   *  a faint amber lantern pulse; awakened (phase 2) burns crimson-gold
   *  with ember eyes and crackling bark. */
  _hollowedWatchman(ctx, e, s, now, awakened) {
    const t = now * 0.001;
    const acc = awakened ? "#ff7b25" : "#8a9bb5"; // cold iron-blue dormant / ember awake
    const lantern = awakened ? "#ffd27b" : "#c9a86a";
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.3)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 18, 26, 9, 0, 0, 6.284); ctx.fill();
    this._queueAura(s.x, s.y, 38, this._hexA(acc, awakened ? 0.22 : 0.12));
    ctx.save();
    // Collapsed watch-tower silhouette behind the sentinel (07 §2.1)
    ctx.strokeStyle = "rgba(74,90,117,0.75)"; ctx.lineWidth = 4; ctx.lineCap = "round";
    ctx.beginPath(); ctx.moveTo(-26, 18); ctx.lineTo(-20, -20); ctx.lineTo(-27, -34); ctx.stroke(); // leaning broken pillar
    ctx.beginPath(); ctx.moveTo(24, 18); ctx.lineTo(19, -12); ctx.lineTo(26, -24); ctx.stroke();
    ctx.strokeStyle = "rgba(74,90,117,0.5)"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(-23, -22); ctx.lineTo(21, -16); ctx.stroke(); // fallen crossbeam
    // Rusted-bark armored body: broad hulk with plated bark
    const breathe = awakened ? 1 + 0.04 * Math.sin(t * 6.0) : 1 + 0.015 * Math.sin(t * 1.57);
    ctx.fillStyle = awakened ? "#5a3a2a" : "#4a5a64";
    ctx.strokeStyle = "#2a3a44"; ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(-19 * breathe, 18); ctx.quadraticCurveTo(-17 * breathe, -12, -8 * breathe, -28);
    ctx.quadraticCurveTo(0, -36 * breathe, 8 * breathe, -28); ctx.quadraticCurveTo(17 * breathe, -12, 19 * breathe, 18);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    // Bark plate seams (the rusted read)
    ctx.strokeStyle = "rgba(138,155,181,0.45)"; ctx.lineWidth = 1.4;
    for (const dy of [-18, -8, 2, 12]) {
      ctx.beginPath(); ctx.moveTo(-16, dy); ctx.lineTo(16, dy); ctx.stroke(); }
    ctx.strokeStyle = "rgba(160,90,40,0.5)"; // rust streaks
    for (const [rx, ry] of [[-10, -22], [9, -14], [-6, 4]]) {
      ctx.beginPath(); ctx.moveTo(rx, ry); ctx.lineTo(rx + 1, ry + 8); ctx.stroke(); }
    // Helmet visor slit + eyes
    ctx.fillStyle = "rgba(15,22,28,0.9)";
    ctx.beginPath(); ctx.ellipse(0, -26, 8.5, 5.5, 0, 0, 6.284); ctx.fill();
    const eye = awakened ? "#ff4500" : "rgba(207,232,255,0.5)";
    ctx.fillStyle = eye;
    if (awakened) { ctx.shadowColor = "#ff4500"; ctx.shadowBlur = 8; }
    ctx.fillRect(-5.4, -27.5, 3.4, 2.6); ctx.fillRect(2.0, -27.5, 3.4, 2.6);
    ctx.shadowBlur = 0;
    ctx.restore();
    // Chest lantern: dormant amber 0.25 Hz pulse / awakened blazing
    const pulse = awakened ? 0.75 + 0.25 * Math.abs(Math.sin(t * 6.0)) : 0.45 + 0.35 * Math.abs(Math.sin(t * 1.57));
    this._queueAura(s.x, s.y - 8, 12 * pulse, `rgba(${awakened ? "255,123,37" : "201,168,106"},${(0.28 * pulse).toFixed(2)})`);
    ctx.save();
    ctx.fillStyle = lantern; ctx.strokeStyle = acc; ctx.lineWidth = 1.4;
    ctx.shadowColor = lantern; ctx.shadowBlur = (awakened ? 12 : 6) * pulse;
    ctx.beginPath();
    ctx.moveTo(s.x - 4, s.y - 11); ctx.lineTo(s.x + 4, s.y - 11);
    ctx.lineTo(s.x + 3.4, s.y - 3); ctx.lineTo(s.x - 3.4, s.y - 3);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    ctx.restore();
    // Awakened duel fury: ember sparks orbiting the body
    if (awakened) {
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      for (let i = 0; i < 6; i++) {
        const a = t * 3.0 + i * 1.047, rr = 30 + 4 * Math.sin(t * 4 + i);
        ctx.fillStyle = `rgba(255,123,37,${(0.35 + 0.4 * Math.abs(Math.sin(t * 5 + i))).toFixed(2)})`;
        ctx.beginPath(); ctx.arc(s.x + Math.cos(a) * rr, s.y - 8 + Math.sin(a) * rr * 0.7, 2, 0, 6.284); ctx.fill(); }
      ctx.restore(); } }

  /** Ambient town NPC (09 §1.3, Loop 3 — 18 named villagers): procedural
   *  folkloric villager silhouette with a town-tinted cloak + hood, a warm
   *  lantern glow and a subtle idle bob. Name label (server label or the
   *  kind) + "[F] Listen" rune ring while the local sprout is within
   *  3 tiles (TILE_SIZE * 3 = 192px). */
  _ambientNpc(ctx, e, s, kind, now, state) {
    const t = now * 0.001;
    const town = AMBIENT_NPC_TOWN[kind] ?? "KorenRootMarket";
    const acc = TOWN_ACCENT[town] ?? "#d9c48a"; // town-tinted cloak accent
    const bob = Math.sin(t * 1.8 + (e.id ?? 0)) * 1.6; // subtle idle bob
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.25)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 18, 17, 6, 0, 0, 6.284); ctx.fill();
    // Soft warm presence aura
    this._queueAura(s.x, s.y - 8, 28, this._hexA(acc, 0.12));
    ctx.save();
    ctx.translate(s.x, s.y + bob);
    // Cloaked villager silhouette: hood + tapering robe, town-tinted
    ctx.fillStyle = "#3a4a3f"; ctx.strokeStyle = "#2a352c"; ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(-13, 16); ctx.quadraticCurveTo(-11, -10, -5, -22);
    ctx.quadraticCurveTo(0, -29, 5, -22); ctx.quadraticCurveTo(11, -10, 13, 16);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    // Town tint: hem band + shoulder sash in the town accent
    ctx.strokeStyle = this._hexA(acc, 0.8); ctx.lineWidth = 2.2;
    ctx.beginPath(); ctx.moveTo(-12, 12); ctx.quadraticCurveTo(0, 15, 12, 12); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(-9, -14); ctx.lineTo(7, -6); ctx.stroke();
    // Hood: dark shadow + pale face slit
    ctx.fillStyle = "rgba(10,18,14,0.85)";
    ctx.beginPath(); ctx.ellipse(0, -23, 7.5, 6.5, 0, 0, 6.284); ctx.fill();
    ctx.fillStyle = "rgba(234,255,234,0.5)";
    ctx.fillRect(-2.6, -24, 5.2, 2.2);
    // Small hands clasped at the front
    ctx.fillStyle = "#2a4034";
    ctx.beginPath(); ctx.ellipse(0, 6, 5.5, 4, 0, 0, 6.284); ctx.fill();
    ctx.restore();
    // Warm lantern held at the side: soft glow + swinging body
    const lx = s.x + 16, ly = s.y - 14 + Math.sin(t * 2.0 + (e.id ?? 0)) * 1.5;
    const pulse = 0.55 + 0.45 * Math.abs(Math.sin(t * 2.0 + (e.id ?? 0)));
    this._queueAura(lx, ly, 11 * pulse, `rgba(255,223,120,${(0.26 * pulse).toFixed(2)})`);
    ctx.save();
    ctx.strokeStyle = "#5a4a23"; ctx.lineWidth = 1.4;
    ctx.beginPath(); ctx.moveTo(lx, ly - 5); ctx.lineTo(lx, ly - 8); ctx.stroke(); // lantern hook
    ctx.fillStyle = "rgba(255,223,120,0.95)"; ctx.strokeStyle = acc; ctx.lineWidth = 1;
    ctx.shadowColor = "#ffdf78"; ctx.shadowBlur = 7 * pulse;
    ctx.beginPath();
    ctx.moveTo(lx - 3.4, ly - 4); ctx.lineTo(lx + 3.4, ly - 4); ctx.lineTo(lx + 2.8, ly + 4); ctx.lineTo(lx - 2.8, ly + 4);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    ctx.restore();
    // Name label (server label or the 09 §1.3 villager name).
    const name = e.label || AMBIENT_NPC_NAMES[kind] || kind;
    ctx.save(); ctx.font = "bold 11px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
    ctx.strokeText(name, s.x, s.y - 40);
    ctx.fillStyle = "#eaffea"; ctx.fillText(name, s.x, s.y - 40); ctx.restore();
    // "[F] Listen" rune ring: only while the LOCAL sprout is within 3 tiles.
    const self = state?.entities?.find?.((en) => en.id === state?.self_state?.entity_id);
    if (self && Math.hypot(self.x - e.x, self.y - e.y) <= TILE * 3) {
      const pulse2 = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.005));
      ctx.save(); ctx.strokeStyle = acc; ctx.shadowColor = acc; ctx.shadowBlur = 10 * pulse2;
      ctx.lineWidth = 2.5; ctx.setLineDash([10, 7]); ctx.lineDashOffset = -(now * 0.02) % 17;
      ctx.beginPath(); ctx.arc(s.x, s.y, 30, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.shadowBlur = 0; ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText("[F] Listen", s.x, s.y + 38); ctx.fillStyle = acc; ctx.fillText("[F] Listen", s.x, s.y + 38);
      ctx.restore(); } }

  /** Town Offering Bowl (09 §1.4, Loop 3): carved stone basin on a low
   *  plinth with a glowing ember / water / salt shimmer inside. Label +
   *  "[F] Offer" rune ring while the local sprout is within 3 tiles. */
  _offeringBowl(ctx, e, s, town, now, state) {
    const t = now * 0.001;
    const acc = TOWN_ACCENT[town] ?? "#d9c48a";
    // Loop 4 (09 Part II): Thread VI resonance ≥ 6 unlocks tier-2 bowls —
    // a warm golden rim glow around the basin.
    const tier2 = (state?.climate?.thread_resonance?.[5] ?? 0) >= 6;
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.25)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 14, 20, 7, 0, 0, 6.284); ctx.fill();
    // Warm bowl aura
    this._queueAura(s.x, s.y - 6, 24, this._hexA(acc, 0.14));
    if (tier2) {
      // Tier-2 bowl: warm golden rim glow (additive breathing ellipse).
      const glow = 0.45 + 0.25 * Math.abs(Math.sin(t * 3.14)); // 1 Hz breath
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = `rgba(255,215,0,${glow.toFixed(2)})`; ctx.lineWidth = 2.5;
      ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 12 * glow;
      ctx.beginPath(); ctx.ellipse(s.x, s.y - 2, 19, 10, 0, 0, 6.284); ctx.stroke();
      ctx.restore();
    }
    ctx.save();
    // Low stone plinth
    ctx.fillStyle = "#5a5a52"; ctx.strokeStyle = "#3a3a34"; ctx.lineWidth = 1.6;
    ctx.beginPath(); ctx.moveTo(-14, 14); ctx.lineTo(-11, 2); ctx.lineTo(11, 2); ctx.lineTo(14, 14); ctx.closePath();
    ctx.fill(); ctx.stroke();
    // Carved stone basin: rim ellipse + inner bowl
    ctx.fillStyle = "#6a6a5e"; ctx.strokeStyle = "#3a3a34"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.ellipse(0, -2, 17, 8.5, 0, 0, 6.284); ctx.fill(); ctx.stroke();
    ctx.fillStyle = "#2e2e28";
    ctx.beginPath(); ctx.ellipse(0, -2, 12.5, 6, 0, 0, 6.284); ctx.fill(); // basin hollow
    // Rim notch carvings (folkloric chip marks)
    ctx.strokeStyle = "rgba(0,0,0,0.45)"; ctx.lineWidth = 1.2;
    for (const a of [0.5, 2.1, 3.6, 5.2]) {
      ctx.beginPath(); ctx.moveTo(Math.cos(a) * 13, -2 + Math.sin(a) * 6.5);
      ctx.lineTo(Math.cos(a) * 16.5, -2 + Math.sin(a) * 8); ctx.stroke(); }
    ctx.restore();
    // Glowing ember / water / salt shimmer inside (additive): slow swirl
    // motes + a 1 Hz breath ring on the hollow surface.
    const pulse = 0.55 + 0.45 * Math.abs(Math.sin(t * 3.14));
    ctx.save(); ctx.globalCompositeOperation = "lighter";
    ctx.fillStyle = this._hexA(acc, 0.30 * pulse);
    ctx.beginPath(); ctx.ellipse(s.x, s.y - 2, 12.5, 6, 0, 0, 6.284); ctx.fill();
    for (let i = 0; i < 4; i++) {
      const a = t * 1.6 + i * 1.57;
      ctx.fillStyle = `rgba(255,223,120,${(0.30 + 0.35 * Math.abs(Math.sin(t * 2.5 + i))).toFixed(2)})`;
      ctx.beginPath(); ctx.arc(s.x + Math.cos(a) * 8, s.y - 2 + Math.sin(a) * 3.5, 1.5, 0, 6.284); ctx.fill(); }
    const q = (t * 1.0) % 1; // 1 Hz shimmer ring
    ctx.strokeStyle = this._hexA(acc, 0.5 * (1 - q)); ctx.lineWidth = 1.4;
    ctx.beginPath(); ctx.ellipse(s.x, s.y - 2, 3 + q * 10, 1.5 + q * 4.5, 0, 0, 6.284); ctx.stroke();
    ctx.restore();
    // Label (server sets label = town name or bowl name).
    if (e.label) {
      ctx.save(); ctx.font = "bold 11px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - 30);
      ctx.fillStyle = "#eaffea"; ctx.fillText(e.label, s.x, s.y - 30); ctx.restore(); }
    // "[F] Offer" rune ring: only while the LOCAL sprout is within 3 tiles.
    const self = state?.entities?.find?.((en) => en.id === state?.self_state?.entity_id);
    if (self && Math.hypot(self.x - e.x, self.y - e.y) <= TILE * 3) {
      const pulse2 = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.005));
      ctx.save(); ctx.strokeStyle = acc; ctx.shadowColor = acc; ctx.shadowBlur = 10 * pulse2;
      ctx.lineWidth = 2.5; ctx.setLineDash([10, 7]); ctx.lineDashOffset = -(now * 0.02) % 17;
      ctx.beginPath(); ctx.arc(s.x, s.y, 26, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.shadowBlur = 0; ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText("[F] Offer", s.x, s.y + 36); ctx.fillStyle = acc; ctx.fillText("[F] Offer", s.x, s.y + 36);
      ctx.restore(); } }

  /** Whispering Signpost (09 §1.4, Loop 3): weathered wooden post with
   *  carved rune notches and a faint whisper shimmer when approached.
   *  Label + "[F] Read" rune ring while the local sprout is within 3 tiles. */
  _whisperingSignpost(ctx, e, s, town, now, state) {
    const t = now * 0.001;
    const acc = TOWN_ACCENT[town] ?? "#d9c48a";
    // Loop 4 capstone signposts (09 Part II): when the town's primary
    // thread's match-wide resonance reaches 6, the thread's capstone
    // signpost carries a golden halo.
    const capstone = (state?.climate?.thread_resonance?.[TOWN_THREAD_IDX[town] ?? -1] ?? 0) >= 6;
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.25)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 16, 16, 6, 0, 0, 6.284); ctx.fill();
    // Faint whisper aura
    this._queueAura(s.x, s.y - 16, 26, this._hexA(acc, 0.10));
    if (capstone) {
      // Golden capstone halo: 0.5 Hz breathing ring + a soft additive crown
      // around the post head.
      const glow = 0.55 + 0.35 * Math.abs(Math.sin(t * 3.14));
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = `rgba(255,215,0,${(0.75 * glow).toFixed(2)})`; ctx.lineWidth = 2;
      ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 10 * glow;
      ctx.beginPath(); ctx.arc(s.x, s.y - 22, 26, 0, 6.284); ctx.stroke();
      ctx.strokeStyle = `rgba(255,249,196,${(0.4 * glow).toFixed(2)})`; ctx.lineWidth = 1;
      ctx.beginPath(); ctx.arc(s.x, s.y - 22, 31, 0, 6.284); ctx.stroke();
      ctx.restore();
    }
    ctx.save();
    // Weathered post: leaning split grain silhouette
    ctx.strokeStyle = "#5a4a2a"; ctx.lineWidth = 5; ctx.lineCap = "round";
    ctx.beginPath(); ctx.moveTo(-2, 16); ctx.lineTo(2, -30); ctx.stroke();
    // Cross-arm board (two boards — the "whisper" read: second is torn)
    ctx.fillStyle = "#6a5636"; ctx.strokeStyle = "#3a2e1a"; ctx.lineWidth = 1.5;
    ctx.save(); ctx.translate(1, -24); ctx.rotate(-0.08);
    ctx.fillRect(-20, -3, 40, 6); ctx.strokeRect(-20, -3, 40, 6);
    ctx.restore();
    ctx.save(); ctx.translate(1, -14); ctx.rotate(0.12); // torn second board
    ctx.beginPath(); ctx.moveTo(-16, -3); ctx.lineTo(10, -3); ctx.lineTo(8, 3); ctx.lineTo(-16, 3);
    ctx.closePath(); ctx.fill(); ctx.stroke();
    ctx.restore();
    // Wood grain streaks
    ctx.strokeStyle = "rgba(58,46,26,0.6)"; ctx.lineWidth = 0.9;
    for (const [gx, gy] of [[-1, 12], [0, 0], [1, -12]]) {
      ctx.beginPath(); ctx.moveTo(gx, gy - 6); ctx.lineTo(gx + 1, gy + 6); ctx.stroke(); }
    // Carved rune notches up the post (glowing town accent, 0.5 Hz breath)
    const glow = 0.45 + 0.35 * Math.abs(Math.sin(t * 3.14));
    ctx.strokeStyle = this._hexA(acc, glow); ctx.lineWidth = 1.6;
    ctx.shadowColor = acc; ctx.shadowBlur = 5 * glow;
    for (let i = 0; i < 4; i++) {
      const ny = 8 - i * 7;
      ctx.beginPath(); ctx.moveTo(-4, ny); ctx.lineTo(4, ny); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(-2, ny + 3); ctx.lineTo(0, ny - 3); ctx.stroke(); }
    ctx.shadowBlur = 0;
    ctx.restore();
    // Whisper motes drifting off the boards (additive, only 3, subtle)
    ctx.save(); ctx.globalCompositeOperation = "lighter";
    for (let i = 0; i < 3; i++) {
      const ph = (t * 0.6 + i * 0.33) % 1;
      ctx.fillStyle = this._hexA(acc, 0.4 * (1 - ph));
      ctx.beginPath();
      ctx.arc(s.x - 14 + i * 12 + Math.sin(t * 3 + i) * 4, s.y - 24 - ph * 18, 1.4, 0, 6.284); ctx.fill(); }
    ctx.restore();
    // Label (server sets label = town name or signpost name).
    if (e.label) {
      ctx.save(); ctx.font = "bold 11px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - 42);
      ctx.fillStyle = "#eaffea"; ctx.fillText(e.label, s.x, s.y - 42); ctx.restore(); }
    // "[F] Read" rune ring: only while the LOCAL sprout is within 3 tiles.
    const self = state?.entities?.find?.((en) => en.id === state?.self_state?.entity_id);
    if (self && Math.hypot(self.x - e.x, self.y - e.y) <= TILE * 3) {
      const pulse2 = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.005));
      ctx.save(); ctx.strokeStyle = acc; ctx.shadowColor = acc; ctx.shadowBlur = 10 * pulse2;
      ctx.lineWidth = 2.5; ctx.setLineDash([10, 7]); ctx.lineDashOffset = -(now * 0.02) % 17;
      ctx.beginPath(); ctx.arc(s.x, s.y, 28, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.shadowBlur = 0; ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText("[F] Read", s.x, s.y + 36); ctx.fillStyle = acc; ctx.fillText("[F] Read", s.x, s.y + 36);
      ctx.restore(); } }

  /** Grove Resonance (07 §4): subtle 1.4 Hz breathing golden-emerald
   *  double ring at the local sprout's feet, driven by
   *  SelfHudState.grove_resonance. */
  _groveResonanceRing(ctx, s, now) {
    const t = (now % 714) / 714; // one 1.4 Hz breath cycle
    const breathe = 0.5 + 0.5 * Math.sin(t * 6.284);
    const alpha = (0.35 * breathe).toFixed(2);
    ctx.save();
    ctx.lineWidth = 2.5;
    // Inner gold ring hugging the feet
    ctx.strokeStyle = `rgba(255,215,0,${alpha})`;
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 16, 26 + 5 * breathe, 11 + 2 * breathe, 0, 0, 6.284); ctx.stroke();
    // Outer emerald echo ring
    ctx.strokeStyle = `rgba(80,250,123,${(0.3 * breathe).toFixed(2)})`;
    ctx.beginPath(); ctx.arc(s.x, s.y, 34 + 6 * breathe, 0, 6.284); ctx.stroke();
    ctx.restore(); }

  _powerCore(ctx, e, s, coreKind, now) { // Power Core pickup: pulsing crystal orb + rotating ring + compact label
    const st = CORE_STYLE[coreKind] || CORE_STYLE.Overdrive;
    const t = now * 0.001, pulse = 0.55 + 0.45 * Math.abs(Math.sin(t * 3.6));
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.25)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + 12, 14, 5, 0, 0, 6.284); ctx.fill();
    // Rotating ring: two arcs spinning in opposite directions.
    ctx.save();
    ctx.strokeStyle = st.ring; ctx.lineWidth = 2; ctx.shadowColor = st.ring; ctx.shadowBlur = 6 * pulse;
    const a0 = t * 2.4;
    ctx.beginPath(); ctx.arc(s.x, s.y - 6, 17, a0, a0 + 2.1); ctx.stroke();
    ctx.beginPath(); ctx.arc(s.x, s.y - 6, 17, a0 + 3.14, a0 + 3.14 + 2.1); ctx.stroke();
    ctx.restore();
    // Pulsing crystal orb: faceted rhombus core in a glowing halo.
    this._queueAura(s.x, s.y - 6, 16 * pulse, st.glow);
    ctx.save();
    ctx.translate(s.x, s.y - 6);
    ctx.fillStyle = st.orb; ctx.strokeStyle = "rgba(255,255,255,0.85)"; ctx.lineWidth = 1.5;
    ctx.shadowColor = st.orb; ctx.shadowBlur = 10 * pulse;
    ctx.beginPath();
    ctx.moveTo(0, -10 * pulse - 2); ctx.lineTo(6, 0); ctx.lineTo(0, 10 * pulse + 2); ctx.lineTo(-6, 0); ctx.closePath();
    ctx.fill(); ctx.stroke();
    ctx.fillStyle = "rgba(255,255,255,0.7)"; // facet highlight
    ctx.beginPath(); ctx.moveTo(0, -10 * pulse - 2); ctx.lineTo(6, 0); ctx.lineTo(0, 0); ctx.closePath(); ctx.fill();
    ctx.restore();
    // Compact label above the orb.
    if (e.label) {
      ctx.save(); ctx.font = "bold 11px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - 34);
      ctx.fillStyle = st.orb; ctx.fillText(e.label, s.x, s.y - 34); ctx.restore(); } }
  _sawGleam(ctx, s, size, now) { // ChainsawBrute: spinning orange saw blade with sweeping gleam
    const r = size * 0.32, x = s.x + size * 0.38, y = s.y - size * 0.18, spin = now * 0.02;
    ctx.save(); ctx.translate(x, y); ctx.rotate(spin);
    ctx.fillStyle = "#ff8c00"; ctx.shadowColor = "#ff8c00"; ctx.shadowBlur = 8;
    ctx.beginPath();
    for (let i = 0; i < 10; i++) { // toothed blade
      const a0 = (i / 10) * 6.284, a1 = a0 + 0.314, a2 = a0 + 0.628;
      ctx.lineTo(Math.cos(a0) * r, Math.sin(a0) * r);
      ctx.lineTo(Math.cos(a1) * r * 0.78, Math.sin(a1) * r * 0.78);
      ctx.lineTo(Math.cos(a2) * r, Math.sin(a2) * r); }
    ctx.closePath(); ctx.fill();
    ctx.shadowBlur = 0; ctx.fillStyle = "#5a3a1a"; ctx.beginPath(); ctx.arc(0, 0, r * 0.25, 0, 6.284); ctx.fill();
    ctx.restore();
    ctx.save(); ctx.translate(x, y); ctx.rotate(-spin * 1.7); // counter-rotating gleam sweep
    ctx.strokeStyle = "rgba(255,230,150,0.85)"; ctx.lineWidth = 2.5; ctx.lineCap = "round";
    ctx.beginPath(); ctx.arc(0, 0, r * 0.9, 0.5, 1.1); ctx.stroke();
    ctx.restore(); }
  // -- Living-world procedural renderers (03 §6.4–6.5 / 04 Part 2) --------

  /** TELEGRAPH LAYER (top priority, Erratum #5): cone / ring / diamond /
   *  charge decals fill over `fill` seconds then flash. Thread III of the
   *  six interlocking threads (09 Part II, resonance ≥ 3) adds one crisp
   *  cyan-gold outer parry-clarity ring — the defrauded lightning frame. */
  _telegraphDecals(ctx, shake, now, state) {
    const clarity = (state?.climate?.thread_resonance?.[2] ?? 0) >= 3;
    for (const d of this.decals) {
      const s = this.worldToScreen(d.x, d.y, shake);
      if (s.x < -200 || s.x > this.w + 200 || s.y < -200 || s.y > this.h + 200) continue;
      const age = (now - d.born) / 1000, prog = Math.max(0, Math.min(1, age / d.fill));
      const flash = age > d.fill; // the swing landed: bright frame
      const a = flash ? 0.85 : 0.25 + 0.45 * prog;
      const r = d.radius;
      ctx.save();
      const red = d.kind === "diamond" ? "255,60,30" : "255,80,40";
      ctx.strokeStyle = `rgba(${red},${a})`; ctx.fillStyle = `rgba(${red},${(a * 0.18).toFixed(2)})`; ctx.lineWidth = flash ? 4 : 2.5;
      if (d.kind === "cone") { // 140° frontal cleave cone
        const ang = 0; // boss facing comes via the decal center; default east
        ctx.beginPath(); ctx.moveTo(s.x, s.y);
        ctx.arc(s.x, s.y, r, ang - 1.22, ang + 1.22); ctx.closePath();
      } else if (d.kind === "diamond") { // mortar impact diamond
        ctx.beginPath(); ctx.moveTo(s.x, s.y - r * 0.6); ctx.lineTo(s.x + r * 0.6, s.y); ctx.lineTo(s.x, s.y + r * 0.6); ctx.lineTo(s.x - r * 0.6, s.y); ctx.closePath();
      } else { // radial ring / surge charge ring
        ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, 6.284);
      }
      ctx.fill(); ctx.stroke();
      // fill sweep arc (the timing read)
      if (!flash) { ctx.beginPath(); ctx.arc(s.x, s.y, r * 0.9, -1.5708, -1.5708 + prog * 6.284);
        ctx.strokeStyle = `rgba(255,215,0,${(0.35 + 0.4 * prog).toFixed(2)})`; ctx.lineWidth = 2; ctx.stroke(); }
      // Thread III (≥ 3): crisp cyan-gold outer parry-clarity pulse ring —
      // the extra visual frame that makes the timing window readable.
      if (clarity) {
        const pulse = 0.6 + 0.4 * Math.abs(Math.sin(now * 0.02));
        ctx.strokeStyle = `rgba(64,224,208,${(0.65 * pulse).toFixed(2)})`; ctx.lineWidth = 2;
        ctx.beginPath(); ctx.arc(s.x, s.y, r + 7, 0, 6.284); ctx.stroke();
        ctx.strokeStyle = `rgba(255,215,0,${(0.35 * pulse).toFixed(2)})`; ctx.lineWidth = 1;
        ctx.beginPath(); ctx.arc(s.x, s.y, r + 10, 0, 6.284); ctx.stroke(); }
      ctx.restore(); } }

  /** Domino Timber telegraph shadows (tilting ellipse under the fall line). */
  _dominoShadows(ctx, shake, now) {
    for (const d of this.dominos) {
      const age = (now - d.born) / 1000;
      if (age > 1.2) continue; // fall phase takes over
      const s = this.worldToScreen(d.x, d.y, shake);
      const prog = age / 1.2;
      ctx.save(); ctx.fillStyle = "rgba(0,0,0,0.18)";
      ctx.beginPath(); ctx.ellipse(s.x + d.dirX * 32 * prog, s.y + 16, 20 + 44 * prog, 10, 0, 0, 6.284); ctx.fill();
      ctx.restore(); } }

  /** Domino Timber falling trunk + impact shockwave (top layer with decals). */
  _dominoFalls(ctx, shake, now) {
    for (const d of this.dominos) {
      const age = (now - d.born) / 1000;
      const s = this.worldToScreen(d.x, d.y, shake);
      const ang = Math.atan2(d.dirY, d.dirX);
      if (age <= 1.2) { // telegraph lean
        const lean = 0.105 * (age / 1.2);
        this._dominoTrunk(ctx, s, ang, lean, d.size);
      } else { // fall: 0.3 s easeInQuad to 90°, then shockwave
        const p = Math.min(1, (age - 1.2) / 0.3), rot = 0.105 + (Math.PI / 2 - 0.105) * p * p;
        this._dominoTrunk(ctx, s, ang, rot, d.size);
        if (p >= 1) { const q = Math.min(1, (age - 1.5) / 0.25);
          ctx.save(); ctx.globalCompositeOperation = "lighter";
          ctx.strokeStyle = `rgba(160,82,45,${(0.7 * (1 - q)).toFixed(2)})`; ctx.lineWidth = 3;
          ctx.beginPath(); ctx.ellipse(s.x + d.dirX * d.size * 0.5, s.y + 12, 8 + 88 * q, 6 + 20 * q, ang, 0, 6.284); ctx.stroke();
          ctx.restore(); } } } }
  _dominoTrunk(ctx, s, ang, lean, size) {
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(ang + lean);
    ctx.fillStyle = "#7c521d"; ctx.strokeStyle = "#4a3728"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(-6, -size * 0.5, 12, size, 4); ctx.fill(); ctx.stroke();
    ctx.fillStyle = "#2e8b57"; ctx.beginPath(); ctx.arc(0, -size * 0.45, 10, 0, 6.284); ctx.fill();
    ctx.restore(); }

  /** Ley-Line energy arcs (02 §3.2): 3-segment jagged polylines with
   *  hop-count alpha decay (0.5/0.75/1.0). */
  _leyArcs(ctx, shake, now) {
    for (const a of this.leyArcs) {
      const sa = this.worldToScreen(a.ax, a.ay, shake), sb = this.worldToScreen(a.bx, a.by, shake);
      if (Math.max(sa.x, sb.x) < -80 || Math.min(sa.x, sb.x) > this.w + 80) continue;
      const alpha = Math.max(0.2, 0.6 - (now - a.born) / 1500) * (a.hops === 1 ? 0.5 : a.hops === 2 ? 0.75 : 1.0);
      const t = now * 0.004;
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = `rgba(255,215,0,${alpha.toFixed(2)})`; ctx.lineWidth = 2; ctx.lineJoin = "round";
      ctx.beginPath(); ctx.moveTo(sa.x, sa.y);
      for (let i = 1; i <= 2; i++) { const q = i / 3;
        const mx = sa.x + (sb.x - sa.x) * q + Math.sin(t * 9 + i * 2.1) * 6;
        const my = sa.y + (sb.y - sa.y) * q + Math.cos(t * 9 + i * 1.7) * 6;
        ctx.lineTo(mx, my); }
      ctx.lineTo(sb.x, sb.y); ctx.stroke();
      for (const p of [sa, sb]) { ctx.fillStyle = "#ffd700"; ctx.beginPath(); ctx.arc(p.x, p.y, 4, 0, 6.284); ctx.fill(); }
      ctx.restore(); } }

  /** Shimmering Stealth Vine Snares (Erratum #2): faint disturbed-earth
   *  shimmer ring; the 0.35 s snap telegraph flashes bright before the root. */
  _snareDecals(ctx, shake, now) {
    for (const sn of this.snareFx) {
      const s = this.worldToScreen(sn.x, sn.y, shake);
      if (s.x < -60 || s.x > this.w + 60 || s.y < -60 || s.y > this.h + 60) continue;
      const age = (now - sn.born) / 1000;
      ctx.save();
      if (sn.snap) { // snap telegraph: pulsing gold-green burst
        const q = Math.min(1, age / 0.35);
        ctx.strokeStyle = `rgba(255,215,0,${(0.9 * (1 - q)).toFixed(2)})`; ctx.lineWidth = 3;
        ctx.beginPath(); ctx.arc(s.x, s.y, 10 + 26 * q, 0, 6.284); ctx.stroke();
        ctx.strokeStyle = "rgba(46,204,113,0.9)"; ctx.lineWidth = 2;
        ctx.beginPath(); ctx.arc(s.x, s.y, 8, 0, 6.284); ctx.stroke();
      } else { // shimmer: breathing faint earth ripple
        const shimmer = 0.10 + 0.08 * Math.sin(now * 0.003 + sn.x);
        ctx.strokeStyle = `rgba(46,204,113,${shimmer.toFixed(2)})`; ctx.lineWidth = 1.5;
        ctx.setLineDash([4, 6]);
        ctx.beginPath(); ctx.ellipse(s.x, s.y + 8, 22, 9, 0, 0, 6.284); ctx.stroke();
        ctx.setLineDash([]); }
      ctx.restore(); } }

  /** Parry connect (02 §2.2): 1-frame white flash + 4-point spark star. */
  _parryFx(ctx, shake, now) {
    for (const p of this.parryFx) {
      const s = this.worldToScreen(p.x, p.y, shake);
      const age = now - p.born, q = Math.min(1, age / 120);
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      if (age < 17) { ctx.fillStyle = "rgba(255,255,255,0.85)"; ctx.beginPath(); ctx.arc(s.x, s.y, 24, 0, 6.284); ctx.fill(); }
      const sc = 1 + 0.8 * q, R = 6 * sc, r = 1.5 * sc;
      ctx.fillStyle = `rgba(255,255,255,${(0.95 * (1 - q)).toFixed(2)})`;
      ctx.beginPath();
      for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.284, rr = i % 2 ? r : R;
        ctx[i ? "lineTo" : "moveTo"](s.x + Math.cos(a) * rr, s.y + Math.sin(a) * rr); }
      ctx.closePath(); ctx.fill();
      ctx.restore(); } }

  /** Flow-State wind ribbon (02 §1.9): the local player's last 10 positions
   *  as a waving polyline — dimmed while combat is hot (Erratum #5). */
  _flowRibbon(ctx, shake, now) {
    if (this.flowTrail.length < 3) return;
    const mute = 1 - 0.5 * this._combatHot;
    ctx.save(); ctx.lineCap = "round"; ctx.globalCompositeOperation = "lighter";
    for (let i = 1; i < this.flowTrail.length; i++) {
      const p = this.flowTrail[i - 1], q = this.flowTrail[i];
      const sp = this.worldToScreen(p.x, p.y, shake), sq = this.worldToScreen(q.x, q.y, shake);
      const k = i / this.flowTrail.length;
      ctx.lineWidth = 6 * k; ctx.strokeStyle = `rgba(46,204,113,${(0.35 * k * mute).toFixed(2)})`;
      const wob = 4 * Math.sin(now * 0.025 + i * 0.6);
      ctx.beginPath(); ctx.moveTo(sp.x, sp.y + wob); ctx.lineTo(sq.x, sq.y + wob); ctx.stroke(); }
    ctx.restore(); }

  /** Procedural cryptid renderer (03 §6.4): cached silhouette state via
   *  closed-form animation per kind. Undiscovered (phase 0 / first sighting)
   *  renders as the dark silhouette; phases: 0 spawning, 1 active, 2 fading. */
  _cryptid(ctx, e, s, kind, now) {
    const st = CRYPTID_STYLE[kind] || CRYPTID_STYLE.ZharPtitsa;
    const t = now * 0.001;
    const phase = e.cryptid_phase ?? 1;
    ctx.save();
    if (phase === 0) ctx.globalAlpha = 0.4 + 0.3 * Math.abs(Math.sin(t * 3));
    if (phase === 2) ctx.globalAlpha = 0.4;
    // Ground shadow
    ctx.fillStyle = "rgba(0,0,0,0.25)";
    ctx.beginPath(); ctx.ellipse(s.x, s.y + st.h * 0.4, st.w * 0.35, 6, 0, 0, 6.284); ctx.fill();
    const main = st.main, acc = st.accent;
    switch (kind) {
      case "ZharPtitsa": { // plump golden bird + flapping wings + ember aura
        this._queueAura(s.x, s.y, st.w * 0.55, `rgba(255,215,0,${(0.18 + 0.14 * Math.abs(Math.sin(t * 2))).toFixed(2)})`);
        ctx.fillStyle = main; ctx.beginPath(); ctx.ellipse(s.x, s.y, 26, 16, 0, 0, 6.284); ctx.fill();
        ctx.fillStyle = acc; ctx.beginPath(); ctx.arc(s.x + 20, s.y - 10, 8, 0, 6.284); ctx.fill();
        const flap = Math.sin(t * 12.6) * 0.44;
        ctx.strokeStyle = "#fff2b3"; ctx.lineWidth = 3;
        for (const dir of [-1, 1]) { ctx.beginPath(); ctx.moveTo(s.x, s.y - 6);
          ctx.quadraticCurveTo(s.x + dir * 18, s.y - 18 - flap * 20, s.x + dir * 30, s.y - 6 + flap * 12); ctx.stroke(); }
        ctx.strokeStyle = acc; ctx.lineWidth = 4;
        ctx.beginPath(); ctx.moveTo(s.x - 26, s.y); ctx.quadraticCurveTo(s.x - 42, s.y - 8, s.x - 50, s.y + 2); ctx.stroke(); }
        break;
      case "BabaYagaHut": { // chicken-leg walking hut with IK-ish legs
        const bob = Math.sin(t * 3.9) * 2;
        ctx.fillStyle = main; ctx.strokeStyle = acc; ctx.lineWidth = 2;
        ctx.beginPath(); ctx.roundRect(s.x - 30, s.y - 70 + bob, 60, 46, 4); ctx.fill(); ctx.stroke();
        ctx.fillStyle = acc; ctx.beginPath(); ctx.moveTo(s.x - 34, s.y - 70 + bob); ctx.lineTo(s.x + 34, s.y - 70 + bob); ctx.lineTo(s.x, s.y - 92 + bob); ctx.closePath(); ctx.fill();
        ctx.fillStyle = "#ffb7c5"; ctx.beginPath(); ctx.arc(s.x, s.y - 58 + bob, 6, Math.PI, 0); ctx.fill(); // lit window
        ctx.strokeStyle = "#d4a373"; ctx.lineWidth = 5;
        for (const side of [-1, 1]) { const ph = t * 3.9 + (side > 0 ? 0 : Math.PI);
          const fx = s.x + side * 16 + Math.sin(ph) * 10, fy = s.y + Math.max(0, -8 * Math.abs(Math.sin(ph)));
          ctx.beginPath(); ctx.moveTo(s.x + side * 16, s.y - 24 + bob); ctx.lineTo(fx, fy); ctx.stroke(); } }
        break;
      case "Rusalka": { // emerging-from-water torso + weeping hair
        ctx.fillStyle = "rgba(127,212,217,0.8)"; ctx.beginPath(); ctx.ellipse(s.x, s.y - 8, 12, 20, 0, 0, 6.284); ctx.fill();
        ctx.strokeStyle = acc; ctx.lineWidth = 2;
        for (let i = 0; i < 7; i++) { const hx = s.x - 11 + (i / 6) * 22, sway = Math.sin(t * 5.2 + i) * 3;
          ctx.strokeStyle = i % 2 ? "#7fd4d9" : "#3a5f4a";
          ctx.beginPath(); ctx.moveTo(hx, s.y - 26); ctx.quadraticCurveTo(hx + 4, s.y - 8, hx + sway, s.y + 6); ctx.stroke(); }
        ctx.strokeStyle = "rgba(127,212,217,0.7)"; ctx.lineWidth = 2; // water line
        ctx.beginPath(); ctx.moveTo(s.x - 20, s.y + 8);
        ctx.quadraticCurveTo(s.x, s.y + 8 + Math.sin(t * 5.2) * 4, s.x + 20, s.y + 8); ctx.stroke(); }
        break;
      case "KoscheiDuck": { // golden duck with flee streaks
        ctx.fillStyle = main; ctx.beginPath(); ctx.ellipse(s.x, s.y, 16, 10, 0, 0, 6.284); ctx.fill();
        ctx.beginPath(); ctx.arc(s.x + 14, s.y - 8, 6, 0, 6.284); ctx.fill();
        ctx.fillStyle = acc; ctx.beginPath(); ctx.moveTo(s.x + 20, s.y - 8); ctx.lineTo(s.x + 28, s.y - 6); ctx.lineTo(s.x + 20, s.y - 4); ctx.closePath(); ctx.fill();
        ctx.strokeStyle = "rgba(218,165,32,0.4)"; ctx.lineWidth = 2;
        for (let i = 1; i <= 3; i++) { ctx.beginPath(); ctx.moveTo(s.x - 18 - i * 8, s.y - 4 + i * 3); ctx.lineTo(s.x - 6 - i * 8, s.y - 4 + i * 3); ctx.stroke(); } }
        break;
      case "Domovoi": { // glowing eyes in a shadow (full body in the Almanac)
        ctx.fillStyle = "rgba(0,0,0,0.3)"; ctx.beginPath(); ctx.ellipse(s.x, s.y, 12, 9, 0, 0, 6.284); ctx.fill();
        const blink = (t % 5) > 4.85 ? 0.2 : 1;
        ctx.globalCompositeOperation = "lighter";
        ctx.fillStyle = "#ffb347"; ctx.globalAlpha = blink;
        ctx.beginPath(); ctx.arc(s.x - 4, s.y - 2, 2, 0, 6.284); ctx.fill();
        ctx.beginPath(); ctx.arc(s.x + 4, s.y - 2, 2, 0, 6.284); ctx.fill(); }
        break;
      case "AlbinoStag": { // white stag with branching antlers
        ctx.fillStyle = main; ctx.beginPath(); ctx.ellipse(s.x, s.y - 4, 24, 13, 0, 0, 6.284); ctx.fill();
        ctx.strokeStyle = acc; ctx.lineWidth = 2;
        for (let i = 0; i < 4; i++) { const lx = s.x - 18 + i * 12, gait = Math.sin(t * 7.85 + i * 1.57) * 0.32;
          ctx.beginPath(); ctx.moveTo(lx, s.y + 6); ctx.lineTo(lx + Math.sin(gait) * 8, s.y + 22); ctx.stroke(); }
        ctx.beginPath(); ctx.moveTo(s.x + 20, s.y - 8); ctx.lineTo(s.x + 28, s.y - 24); ctx.stroke(); // neck
        ctx.fillStyle = main; ctx.beginPath(); ctx.arc(s.x + 30, s.y - 26, 6, 0, 6.284); ctx.fill(); // head
        ctx.strokeStyle = "#e8e8e8"; ctx.lineWidth = 1.5; // antlers
        for (const dir of [-1, 1]) { ctx.beginPath(); ctx.moveTo(s.x + 30 + dir * 3, s.y - 30);
          ctx.quadraticCurveTo(s.x + 30 + dir * 10, s.y - 44, s.x + 30 + dir * 16, s.y - 46);
          ctx.moveTo(s.x + 30 + dir * 6, s.y - 36); ctx.lineTo(s.x + 30 + dir * 14, s.y - 40); ctx.stroke(); }
        ctx.fillStyle = "#ffd700"; ctx.beginPath(); ctx.arc(s.x + 36, s.y - 25, 2, 0, 6.284); ctx.fill(); }
        break;
      case "BeetleSwarm": { // deterministic boid swarm (12 beetles)
        ctx.save();
        for (let i = 0; i < 12; i++) {
          const rr = 8 + (i * 37) % 21, om = 1.5 + (i % 5) * 0.4, ph = (i * 2.39996);
          const bx = s.x + Math.cos(t * om + ph) * rr, by = s.y + Math.sin(t * om * 1.3 + ph) * rr * 0.6;
          ctx.globalAlpha = 0.7 + 0.3 * Math.sin(t * 42 + i);
          ctx.fillStyle = main; ctx.beginPath(); ctx.ellipse(bx, by, 4, 3, 0, 0, 6.284); ctx.fill();
          ctx.strokeStyle = acc; ctx.lineWidth = 0.5; ctx.stroke(); }
        ctx.restore(); }
        break;
      case "MeteorCrater": { // crater + pulsing seed
        ctx.fillStyle = "rgba(58,42,26,0.8)"; ctx.beginPath(); ctx.arc(s.x, s.y, 40, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "#3a2a1a"; ctx.lineWidth = 3;
        for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.284;
          ctx.beginPath(); ctx.moveTo(s.x + Math.cos(a) * 34, s.y + Math.sin(a) * 34);
          ctx.lineTo(s.x + Math.cos(a) * 52, s.y + Math.sin(a) * 52); ctx.stroke(); }
        const pulse = 0.6 + 0.4 * Math.sin(t * 7.85);
        this._queueAura(s.x, s.y, 16 * pulse, `rgba(255,215,0,${(0.3 * pulse).toFixed(2)})`);
        ctx.fillStyle = "#ffd700"; ctx.beginPath(); ctx.arc(s.x, s.y, 6 * pulse + 3, 0, 6.284); ctx.fill(); }
        break;
      case "GhostSapling": { // translucent white sapling
        ctx.globalAlpha = 0.5; ctx.fillStyle = main;
        ctx.fillRect(s.x - 2, s.y - 6, 4, 18);
        ctx.beginPath(); ctx.arc(s.x, s.y - 10, 9, 0, 6.284); ctx.fill();
        ctx.strokeStyle = acc; ctx.lineWidth = 1;
        ctx.strokeRect(Math.floor(s.x / 64) * 64 - this.camera.x + this.w / 2 + 0.5, Math.floor(s.y / 64) * 64 - this.camera.y + this.h / 2 + 0.5, 63, 63); }
        break;
      case "LeshyShadow": { // the player's own dark silhouette
        ctx.fillStyle = "#0e2418"; ctx.beginPath(); ctx.arc(s.x, s.y, 22, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "#4a7c2f"; ctx.lineWidth = 1; ctx.stroke();
        ctx.fillStyle = "rgba(14,36,24,0.75)"; ctx.fillRect(s.x - 20, s.y, 40, 16); }
        break;
      case "Sirin": { // woman's head + bird body
        this._queueAura(s.x, s.y, 34, "rgba(123,47,191,0.16)");
        ctx.fillStyle = main; ctx.beginPath(); ctx.ellipse(s.x, s.y, 16, 12, 0, 0, 6.284); ctx.fill();
        ctx.beginPath(); ctx.arc(s.x, s.y - 16, 7, 0, 6.284); ctx.fill(); // head
        ctx.strokeStyle = acc; ctx.lineWidth = 3; const flap2 = Math.sin(t * 5) * 8;
        for (const dir of [-1, 1]) { ctx.beginPath(); ctx.moveTo(s.x, s.y - 6);
          ctx.quadraticCurveTo(s.x + dir * 16, s.y - 14 - flap2, s.x + dir * 26, s.y - 2 + flap2); ctx.stroke(); }
        ctx.strokeStyle = acc; ctx.lineWidth = 2;
        for (let i = 0; i < 3; i++) { ctx.beginPath(); ctx.moveTo(s.x - 12 + i * 12, s.y + 10);
          ctx.quadraticCurveTo(s.x - 8 + i * 12, s.y + 24, s.x - 14 + i * 12, s.y + 30); ctx.stroke(); } }
        break;
      case "Vodyanoy": { // squat frog-faced spirit + whirlpool spiral
        ctx.strokeStyle = "rgba(168,216,234,0.4)"; ctx.lineWidth = 2;
        for (let i = 0; i < 3; i++) { const a0 = t * 4.2 + i * 2.1;
          ctx.beginPath(); ctx.arc(s.x, s.y + 10, 14 + i * 10, a0, a0 + 2.4); ctx.stroke(); }
        ctx.fillStyle = main; ctx.beginPath(); ctx.ellipse(s.x, s.y - 6, 16, 13, 0, 0, 6.284); ctx.fill();
        ctx.fillStyle = acc; ctx.beginPath(); ctx.ellipse(s.x, s.y, 10, 7, 0, 0, 6.284); ctx.fill();
        ctx.strokeStyle = "#4a7c2f"; ctx.lineWidth = 2;
        for (let i = -1; i <= 1; i++) { ctx.beginPath(); ctx.moveTo(s.x + i * 6, s.y - 18); ctx.lineTo(s.x + i * 6, s.y - 26); ctx.stroke(); } }
        break;
      default:
        ctx.fillStyle = main; ctx.beginPath(); ctx.arc(s.x, s.y, 14, 0, 6.284); ctx.fill();
        break;
    }
    // ??? nameplate until first sighting within 900px
    if (e.label) { ctx.globalAlpha = 1; ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(e.label, s.x, s.y - st.h * 0.55);
      ctx.fillStyle = "#eaffea"; ctx.fillText(e.label, s.x, s.y - st.h * 0.55); }
    ctx.restore(); }

  _projectiles(ctx, projectiles, shake) { // distinct visual per ProjectileKind
    for (const p of projectiles) {
      const s = this.worldToScreen(p.x, p.y, shake), dir = Math.atan2(p.vy, p.vx), r = p.radius || 3;
      switch (p.kind) {
        case "SeedDart": this._seedDart(ctx, s, dir, r); break;
        case "PoliceLaser": case "TwinLaser": case "CryoRound": this._laserBolt(ctx, s, dir, r, p.kind); break;
        case "SeedShot": this._plasmaBolt(ctx, s, r); break;
        case "MortarShell": this._mortarShell(ctx, s, dir, r); break;
        case "SmogGlob": this._smogGlob(ctx, s, r); break;
        case "FlameWave": this._flameOrb(ctx, s, r); break;
        case "ScorchBolt": this._scorchBolt(ctx, s, dir, r, now0()); break;
        case "BossSawblade": this._bossSawblade(ctx, s, dir, r, now0()); break;
        case "ThornLance": this._thornLance(ctx, s, dir, r); break;
        case "ArcBolt": this._arcBolt(ctx, s, dir, r, now0()); break;
        case "GaleChakram": this._galeChakram(ctx, s, dir, r, now0()); break;
        default: this._tracer(ctx, s, dir, r, p.color || "#ffff00"); break; } } }
  _tracer(ctx, s, dir, r, color) { // legacy 5-segment tracer trail + bullet head (fallback)
    for (let i = 0; i < 5; i++) {
      const d = (i + 1) * 6; ctx.globalAlpha = (1 - i / 5) * 0.9; ctx.fillStyle = color; ctx.beginPath();
      ctx.arc(s.x - Math.cos(dir) * d, s.y - Math.sin(dir) * d, Math.max(1.5, r * (1 - i / 6)), 0, 6.284); ctx.fill(); }
    ctx.globalAlpha = 1; ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, 6.284); ctx.fill(); }
  _seedDart(ctx, s, dir, r) { // tapered leaf dart: green blade + stem trail
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    ctx.fillStyle = "#3fae4a"; ctx.beginPath();
    ctx.moveTo(r * 3, 0); ctx.quadraticCurveTo(0, -r * 1.4, -r * 3.2, 0); ctx.quadraticCurveTo(0, r * 1.4, r * 3, 0); ctx.fill();
    ctx.strokeStyle = "#7dffa8"; ctx.lineWidth = 1.5; ctx.beginPath(); ctx.moveTo(r * 3, 0); ctx.lineTo(-r * 3, 0); ctx.stroke();
    ctx.globalAlpha = 0.5; ctx.strokeStyle = "#3fae4a"; ctx.lineWidth = 2; ctx.beginPath(); ctx.moveTo(-r * 2, 0); ctx.lineTo(-r * 5, 0); ctx.stroke();
    ctx.restore(); }
  _laserBolt(ctx, s, dir, r, kind) { // bright cyan laser: glow beam + white-hot core
    const color = kind === "CryoRound" ? "#a8e8ff" : kind === "TwinLaser" ? "#7df9ff" : "#00e5ff";
    const len = r * 5;
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    ctx.shadowColor = color; ctx.shadowBlur = 10; ctx.strokeStyle = color; ctx.lineWidth = r * 1.6; ctx.lineCap = "round";
    ctx.beginPath(); ctx.moveTo(-len, 0); ctx.lineTo(r, 0); ctx.stroke();
    ctx.strokeStyle = "#ffffff"; ctx.lineWidth = Math.max(1, r * 0.5);
    ctx.beginPath(); ctx.moveTo(-len * 0.6, 0); ctx.lineTo(r, 0); ctx.stroke();
    ctx.restore(); }
  _plasmaBolt(ctx, s, r) { // glowing turquoise plasma bolt (Eco-Turret seed)
    ctx.save(); ctx.shadowColor = "#40E0D0"; ctx.shadowBlur = 14;
    ctx.fillStyle = "rgba(64,224,208,0.4)"; ctx.beginPath(); ctx.arc(s.x, s.y, r * 2, 0, 6.284); ctx.fill();
    ctx.fillStyle = "#a0fff0"; ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, 6.284); ctx.fill();
    ctx.restore(); }
  _mortarShell(ctx, s, dir, r) { // heavy golden-green shell: rim, nose cone, smoke puffs
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    ctx.fillStyle = "#2f7d32"; ctx.beginPath(); ctx.ellipse(0, 0, r * 2, r * 1.3, 0, 0, 6.284); ctx.fill();
    ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 2; ctx.stroke();
    ctx.fillStyle = "#ffd700"; ctx.beginPath(); ctx.moveTo(r * 2, 0); ctx.lineTo(r * 0.8, -r); ctx.lineTo(r * 0.8, r); ctx.closePath(); ctx.fill();
    ctx.globalAlpha = 0.35; ctx.fillStyle = "#7dffa8";
    for (let i = 1; i <= 3; i++) { ctx.beginPath(); ctx.arc(-r * 1.5 * i, 0, r * (1 - i * 0.2), 0, 6.284); ctx.fill(); }
    ctx.restore(); }
  _smogGlob(ctx, s, r) { // toxic purple glob: pulsing blob + inner bubbles
    const pulse = 1 + 0.15 * Math.sin(performance.now() * 0.012);
    ctx.save(); ctx.shadowColor = "#8a2be2"; ctx.shadowBlur = 10;
    ctx.fillStyle = "rgba(138,43,226,0.75)"; ctx.beginPath(); ctx.arc(s.x, s.y, r * 1.6 * pulse, 0, 6.284); ctx.fill();
    ctx.shadowBlur = 0; ctx.fillStyle = "rgba(190,120,255,0.9)";
    for (const [dx, dy, rr] of [[-r * 0.6, -r * 0.4, r * 0.45], [r * 0.5, r * 0.3, r * 0.35], [0, r * 0.5, r * 0.3]]) {
      ctx.beginPath(); ctx.arc(s.x + dx, s.y + dy, rr, 0, 6.284); ctx.fill(); }
    ctx.restore(); }
  _flameOrb(ctx, s, r) { // orange flame orb: flickering tongues + yellow core
    ctx.save(); ctx.shadowColor = "#ff8c00"; ctx.shadowBlur = 12;
    ctx.fillStyle = "rgba(255,123,37,0.8)"; ctx.beginPath(); ctx.arc(s.x, s.y, r * 1.5, 0, 6.284); ctx.fill();
    ctx.shadowBlur = 0; ctx.fillStyle = "rgba(255,215,0,0.95)";
    for (let i = 0; i < 3; i++) { const a = performance.now() * 0.01 + i * 2.1, d = r * 0.9;
      ctx.beginPath(); ctx.arc(s.x + Math.cos(a) * d, s.y + Math.sin(a) * d, r * 0.5, 0, 6.284); ctx.fill(); }
    ctx.fillStyle = "#fff3b0"; ctx.beginPath(); ctx.arc(s.x, s.y, r * 0.55, 0, 6.284); ctx.fill();
    ctx.restore(); }
  _scorchBolt(ctx, s, dir, r, now) { // Pyro-Sawyer ScorchBolt: fiery ember orb with a smoldering trail
    const t = now * 0.001;
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    // smoldering trail puffs behind the bolt
    for (let i = 1; i <= 3; i++) {
      const d = i * r * 2.2;
      ctx.globalAlpha = 0.4 * (1 - i / 4) * (0.7 + 0.3 * Math.sin(t * 20 + i));
      ctx.fillStyle = i % 2 ? "#ff7b25" : "#803018";
      ctx.beginPath(); ctx.arc(-d, 0, r * (1.4 - i * 0.3), 0, 6.284); ctx.fill(); }
    ctx.globalAlpha = 1;
    // fiery ember core: red-hot rim + yellow-white center
    ctx.shadowColor = "#ff4500"; ctx.shadowBlur = 14;
    ctx.fillStyle = "rgba(255,69,0,0.9)"; ctx.beginPath(); ctx.arc(0, 0, r * 1.7, 0, 6.284); ctx.fill();
    ctx.shadowBlur = 0;
    ctx.fillStyle = "#ffd700"; ctx.beginPath(); ctx.arc(0, 0, r * 1.05, 0, 6.284); ctx.fill();
    ctx.fillStyle = "#fff3b0"; ctx.beginPath(); ctx.arc(r * 0.3, 0, r * 0.55, 0, 6.284); ctx.fill();
    // flickering ember tips
    for (let i = 0; i < 3; i++) {
      const a = t * 14 + i * 2.09, d = r * 1.1;
      ctx.globalAlpha = 0.7 + 0.3 * Math.sin(t * 22 + i);
      ctx.fillStyle = "#ff7b25";
      ctx.beginPath(); ctx.arc(Math.cos(a) * d, Math.sin(a) * d, r * 0.45, 0, 6.284); ctx.fill(); }
    ctx.globalAlpha = 1; ctx.restore(); }
  _bossSawblade(ctx, s, dir, r, now) { // Boss-faction sawblade: red-hot spinning toothed disc
    const spin = now * 0.02, R = r * 2.6;
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir); // motion streaks
    ctx.globalAlpha = 0.35; ctx.strokeStyle = "#ff4500"; ctx.lineWidth = 2; ctx.lineCap = "round";
    for (const dy of [-r, r]) { ctx.beginPath(); ctx.moveTo(-R * 1.1, dy); ctx.lineTo(-R * 0.4, dy); ctx.stroke(); }
    ctx.globalAlpha = 1; ctx.restore();
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(spin);
    // red-hot glow behind the blade
    ctx.shadowColor = "#ff2040"; ctx.shadowBlur = 12;
    ctx.fillStyle = "rgba(255,32,64,0.35)"; ctx.beginPath(); ctx.arc(0, 0, R, 0, 6.284); ctx.fill();
    ctx.shadowBlur = 0;
    // toothed steel blade
    ctx.fillStyle = "#c0c0c0"; ctx.strokeStyle = "#7a1f0a"; ctx.lineWidth = 1.5;
    ctx.beginPath();
    for (let i = 0; i < 10; i++) { // teeth
      const a0 = (i / 10) * 6.284, a1 = a0 + 0.314, a2 = a0 + 0.628;
      ctx.lineTo(Math.cos(a0) * R, Math.sin(a0) * R);
      ctx.lineTo(Math.cos(a1) * R * 0.8, Math.sin(a1) * R * 0.8);
      ctx.lineTo(Math.cos(a2) * R, Math.sin(a2) * R); }
    ctx.closePath(); ctx.fill(); ctx.stroke();
    // heat shimmer rim + glowing hub
    ctx.strokeStyle = "rgba(255,105,0,0.8)"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(0, 0, R * 0.86, 0, 6.284); ctx.stroke();
    ctx.fillStyle = "#ff2040"; ctx.shadowColor = "#ff2040"; ctx.shadowBlur = 8;
    ctx.beginPath(); ctx.arc(0, 0, R * 0.22, 0, 6.284); ctx.fill();
    ctx.restore(); }
  _thornLance(ctx, s, dir, r) { // Guardian-line Thorn Lance: emerald piercing spear with barbed head
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    const L = r * 6;
    // shaft: layered green vine segments
    ctx.fillStyle = "#2e8b57"; ctx.strokeStyle = "#1b5e3b"; ctx.lineWidth = 1.5;
    ctx.beginPath(); ctx.roundRect(-L * 0.7, -r * 0.55, L * 0.9, r * 1.1, r * 0.55); ctx.fill(); ctx.stroke();
    ctx.strokeStyle = "#7cfc00"; ctx.lineWidth = 1; // vine wraps
    for (let i = 0; i < 4; i++) { const wx = -L * 0.6 + i * L * 0.24;
      ctx.beginPath(); ctx.moveTo(wx, -r * 0.5); ctx.quadraticCurveTo(wx + r * 0.4, 0, wx, r * 0.5); ctx.stroke(); }
    // piercing head: emerald barbed tip
    ctx.fillStyle = "#7cfc00"; ctx.shadowColor = "#7cfc00"; ctx.shadowBlur = 10;
    ctx.beginPath(); ctx.moveTo(L * 0.35, 0); ctx.lineTo(r * 0.8, -r * 1.1); ctx.lineTo(r * 0.2, 0); ctx.lineTo(r * 0.8, r * 1.1); ctx.closePath(); ctx.fill();
    ctx.shadowBlur = 0;
    // trailing leaf motes
    ctx.globalAlpha = 0.5; ctx.fillStyle = "#9fff9f";
    for (let i = 1; i <= 3; i++) { ctx.beginPath(); ctx.arc(-L * 0.7 - i * r * 1.4, (i % 2 ? -1 : 1) * r * 0.6, r * 0.4, 0, 6.284); ctx.fill(); }
    ctx.globalAlpha = 1; ctx.restore(); }
  _arcBolt(ctx, s, dir, r, now) { // Bio-line Arc Bolt: crackling electric bolt with jittering forks
    const t = now * 0.001, len = r * 5;
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    // crackling forked trail behind the bolt (jitter via closed-form sin)
    ctx.globalCompositeOperation = "lighter";
    ctx.strokeStyle = "rgba(0,229,255,0.85)"; ctx.lineWidth = r * 0.9; ctx.lineJoin = "round";
    ctx.beginPath(); ctx.moveTo(r, 0);
    for (let i = 1; i <= 4; i++) {
      const q = i / 4, jx = -len * q, jy = Math.sin(t * 45 + i * 2.7) * r * 0.9;
      ctx.lineTo(jx, jy); }
    ctx.stroke();
    // thin white-hot core
    ctx.strokeStyle = "rgba(255,255,255,0.95)"; ctx.lineWidth = Math.max(1, r * 0.35);
    ctx.beginPath(); ctx.moveTo(r * 0.8, 0);
    for (let i = 1; i <= 3; i++) {
      const q = i / 3, jx = -len * 0.7 * q, jy = Math.cos(t * 52 + i * 3.1) * r * 0.5;
      ctx.lineTo(jx, jy); }
    ctx.stroke();
    // side forks snapping off the main trail
    ctx.strokeStyle = "rgba(0,229,255,0.6)"; ctx.lineWidth = Math.max(1, r * 0.3);
    for (let i = 0; i < 2; i++) {
      const fx = -len * (0.25 + i * 0.35), fy = Math.sin(t * 45 + i * 4.2) * r * 0.9;
      ctx.beginPath(); ctx.moveTo(fx, fy);
      ctx.lineTo(fx - r * 1.4, fy + (i % 2 ? -1 : 1) * r * 1.6); ctx.stroke(); }
    // leading head: electric orb
    ctx.shadowColor = "#00e5ff"; ctx.shadowBlur = 12;
    ctx.fillStyle = "#00e5ff"; ctx.beginPath(); ctx.arc(0, 0, r * 1.3, 0, 6.284); ctx.fill();
    ctx.shadowBlur = 0; ctx.fillStyle = "#ffffff";
    ctx.beginPath(); ctx.arc(r * 0.2, 0, r * 0.6, 0, 6.284); ctx.fill();
    ctx.restore(); }
  _galeChakram(ctx, s, dir, r, now) { // Stalker-line Gale Chakram: spinning cyan/emerald boomerang disc
    const spin = now * 0.024, R = r * 2.2;
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(dir);
    // motion ghost ring: faint disc trail along the flight line
    ctx.globalAlpha = 0.3; ctx.strokeStyle = "#b0e0e6"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(-R * 1.3, 0); ctx.lineTo(-R * 0.4, 0); ctx.stroke();
    ctx.globalAlpha = 1; ctx.restore();
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(spin);
    // outer cyan ring
    ctx.strokeStyle = "#b0e0e6"; ctx.lineWidth = r * 0.9; ctx.lineCap = "round";
    ctx.shadowColor = "#b0e0e6"; ctx.shadowBlur = 8;
    ctx.beginPath(); ctx.arc(0, 0, R, 0, 6.284); ctx.stroke();
    ctx.shadowBlur = 0;
    // emerald notched blades (3-fold boomerang)
    ctx.fillStyle = "#2e8b57"; ctx.strokeStyle = "#7cfc00"; ctx.lineWidth = 1.5;
    for (let i = 0; i < 3; i++) { const a = (i / 3) * 6.284;
      ctx.save(); ctx.rotate(a);
      ctx.beginPath(); ctx.moveTo(R * 0.55, 0); ctx.lineTo(R * 1.25, -r * 0.55); ctx.lineTo(R * 1.25, r * 0.55); ctx.closePath();
      ctx.fill(); ctx.stroke(); ctx.restore(); }
    // spinning hub
    ctx.fillStyle = "#b0e0e6"; ctx.shadowColor = "#b0e0e6"; ctx.shadowBlur = 6;
    ctx.beginPath(); ctx.arc(0, 0, R * 0.3, 0, 6.284); ctx.fill();
    ctx.restore(); }
  _ghost(ctx, ghost, state) {
    // Build preview: dashed 480px-range style rings, hovered-tile validity
    // (green = buildable / red = blocked or out of BUILD_RANGE), a translucent
    // ghost icon of the selected structure, and a per-structure effect ring.
    const selfId = state?.self_state?.entity_id, pid = state?.self_state?.player_id;
    const self = selfId != null && state?.entities?.find ? state.entities.find((e) => e.id === selfId) : null;
    const px = self ? self.x : this.camera.x, py = self ? self.y : this.camera.y, w = this.screenToWorld(ghost.screenX, ghost.screenY);
    const tileX = Math.floor(w.x / TILE), tileY = Math.floor(w.y / TILE);
    const tx = tileX * TILE + TILE / 2, ty = tileY * TILE + TILE / 2;
    const s = this.worldToScreen(tx, ty), c = this.worldToScreen(px, py);
    const inRange = Math.hypot(tx - px, ty - py) <= BUILD_RANGE;
    // Occupied tile check: Rocks, bushes, any structure, or any Tree blocks —
    // except your own Mature Tree with Slot 1 (the Ancient/Shrine upgrade path).
    let blocked = false, upgrade = false;
    if (state?.entities) for (const e of state.entities) {
      if (Math.floor(e.x / TILE) !== tileX || Math.floor(e.y / TILE) !== tileY) continue;
      if (ghost.slot === 0 && e.kind === "Tree" && e.owner_id != null && e.owner_id === pid && e.tree_stage === "Mature") { upgrade = true; break; }
      if (BLOCKING_KINDS.has(e.kind) || e.kind === "Tree") { blocked = true; break; } }
    const ok = inRange && !blocked, color = ok ? "#00ff00" : "#ff0000";
    // Loop 6: affordability tint — red if `ghost.affordable === false`, emerald
    // when affordable; falls back to the legacy placement-validity colors when
    // the caller doesn't supply an affordability flag.
    const affordTint = ghost.affordable === false ? "#ff4757" : ghost.affordable === true ? "#50fa7b" : null;
    const unaffordable = affordTint === "#ff4757";
    const affordColor = affordTint || color;
    ctx.save(); ctx.setLineDash([10, 8]); ctx.lineWidth = 2; ctx.strokeStyle = inRange ? "rgba(0,255,0,0.6)" : "rgba(255,0,0,0.6)";
    ctx.beginPath(); ctx.arc(c.x, c.y, BUILD_RANGE, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
    // Loop 6: smart placement effect-range preview — actual effect radii keyed
    // by structure kind, 16-tile turret range when TECH >= 3 pips are unlocked.
    const tech = state?.self_state?.unlocked_pips?.tech ?? 0;
    const rangeKind = { 1: "PoliceStation", 2: "SolarPanel", 4: "EcoTurret" }[ghost.slot];
    if (rangeKind) {
      const rangePx = (rangeKind === "EcoTurret" && tech >= 3 ? 16 : GHOST_RANGE_TILES[ghost.slot]) * TILE;
      const rgba = GHOST_RANGE_RGBA[ghost.slot];
      ctx.setLineDash([12, 9]); ctx.strokeStyle = rgba; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(s.x, s.y, rangePx, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.globalAlpha = 0.05; ctx.fillStyle = rgba; ctx.beginPath(); ctx.arc(s.x, s.y, rangePx, 0, 6.284); ctx.fill();
      ctx.globalAlpha = 1; }
    // Legacy per-structure effect radius (sapling growth ring), centered on the hovered tile.
    const ring = GHOST_RINGS[ghost.slot];
    if (ring) { ctx.setLineDash([12, 9]); ctx.strokeStyle = ring.rgba; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(s.x, s.y, ring.r, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
      ctx.globalAlpha = 0.05; ctx.fillStyle = ring.rgba; ctx.beginPath(); ctx.arc(s.x, s.y, ring.r, 0, 6.284); ctx.fill(); }
    ctx.globalAlpha = 0.45; ctx.strokeStyle = affordTint || color; ctx.lineWidth = 3; ctx.strokeRect(s.x - TILE / 2, s.y - TILE / 2, TILE, TILE);
    ctx.globalAlpha = 0.15; ctx.fillStyle = affordTint || color; ctx.fillRect(s.x - TILE / 2, s.y - TILE / 2, TILE, TILE);
    ctx.globalAlpha = 1;
    this._ghostIcon(ctx, s, ghost.slot, affordTint || color);
    const label = upgrade ? (GHOST_LABELS[0] + " → upgrade") : (GHOST_LABELS[ghost.slot] || "");
    ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(label, s.x, s.y - TILE / 2 - 8);
    ctx.fillStyle = affordTint || color; ctx.fillText(label, s.x, s.y - TILE / 2 - 8);
    if (unaffordable) { // Loop 6: unaffordable cost hint under the ghost label
      const warn = "✖ Not enough resources";
      ctx.strokeText(warn, s.x, s.y + TILE / 2 + 16);
      ctx.fillStyle = affordColor; ctx.fillText(warn, s.x, s.y + TILE / 2 + 16); }
    ctx.restore(); }
  _ghostIcon(ctx, s, slot, color) { // translucent preview of the structure inside the hovered tile
    ctx.save(); ctx.globalAlpha = 0.5; ctx.translate(s.x, s.y);
    ctx.strokeStyle = color; ctx.lineWidth = 2;
    switch (slot) {
      case 0: // sapling: trunk + round canopy
        ctx.fillStyle = "#7c521d"; ctx.fillRect(-3, -2, 6, 18);
        ctx.fillStyle = "#2ecc71"; ctx.beginPath(); ctx.arc(0, -9, 13, 0, 6.284); ctx.fill(); ctx.stroke(); break;
      case 1: // station: rounded armored box + badge
        ctx.fillStyle = "#2e3d4d"; ctx.beginPath(); ctx.roundRect(-22, -22, 44, 44, 6); ctx.fill(); ctx.stroke();
        ctx.fillStyle = "#40E0D0"; ctx.fillRect(-13, 2, 26, 10);
        ctx.fillStyle = "#ffffff"; ctx.beginPath(); ctx.arc(0, -8, 8, 0, 6.284); ctx.fill();
        ctx.fillStyle = "#2e3d4d"; ctx.font = "bold 11px sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle"; ctx.fillText("P", 0, -7); ctx.textBaseline = "alphabetic"; break;
      case 2: // solar capacitor: gold grid panel
        ctx.fillStyle = "#f1c40f"; ctx.fillRect(-24, -16, 48, 32); ctx.strokeRect(-24, -16, 48, 32);
        ctx.beginPath(); for (let i = 1; i < 4; i++) { ctx.moveTo(-24 + i * 12, -16); ctx.lineTo(-24 + i * 12, 16); } ctx.stroke(); break;
      case 3: // wall: rounded organic hedge
        ctx.fillStyle = "#1e6b3c"; ctx.beginPath(); ctx.roundRect(-24, -18, 48, 38, 17); ctx.fill(); ctx.stroke(); break;
      case 4: // turret: octagon plate + barrels
        ctx.fillStyle = "#2e3d4d"; ctx.beginPath();
        for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.284 + 0.3927, p = i === 0 ? "moveTo" : "lineTo"; ctx[p](Math.cos(a) * 18, Math.sin(a) * 18); }
        ctx.closePath(); ctx.fill(); ctx.stroke();
        ctx.fillStyle = "#1b2a4a"; ctx.fillRect(3, -3, 20, 2.5); ctx.fillRect(3, 1, 20, 2.5);
        ctx.fillStyle = "#ffd700"; ctx.beginPath(); ctx.arc(0, 0, 7, 0, 6.284); ctx.fill(); break; }
    ctx.restore(); }
  _rock(ctx, s) { // 3D facets: light top-left, dark bottom-right
    ctx.save();
    const pts = [[s.x - 20, s.y + 16], [s.x - 10, s.y - 16], [s.x + 12, s.y - 12], [s.x + 20, s.y + 16]];
    const trace = () => { ctx.beginPath(); ctx.moveTo(pts[0][0], pts[0][1]); for (let i = 1; i < 4; i++) ctx.lineTo(pts[i][0], pts[i][1]); ctx.closePath(); };
    trace(); ctx.fillStyle = "#808080"; ctx.fill();
    ctx.beginPath(); ctx.moveTo(pts[0][0], pts[0][1]); ctx.lineTo(pts[1][0], pts[1][1]); ctx.lineTo(s.x, s.y + 2); ctx.closePath(); ctx.fillStyle = "#a6a6a6"; ctx.fill(); // highlight facet
    ctx.beginPath(); ctx.moveTo(pts[2][0], pts[2][1]); ctx.lineTo(pts[3][0], pts[3][1]); ctx.lineTo(s.x, s.y + 2); ctx.closePath(); ctx.fillStyle = "#5c5c5c"; ctx.fill(); // shadow facet
    ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1.5; trace(); ctx.stroke(); ctx.restore(); }
  _overgrowth(ctx, e, s) { // wild berry/biomass bush + 🌿 +12 harvest tag
    this._queueAura(s.x, s.y, 26, "rgba(46,204,113,0.22)"); for (const [x, y, r, c] of [[s.x - 7, s.y + 3, 18, "#1b7a43"], [s.x + 8, s.y + 2, 17, "#27ae60"], [s.x, s.y - 5, 16, "#2ecc71"]]) { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x, y, r, 0, 6.284); ctx.fill(); }
    ctx.save(); ctx.shadowColor = "rgba(0,245,212,0.8)"; ctx.shadowBlur = 6; for (const [x, y, c] of [[s.x - 10, s.y - 4, "#00f5d4"], [s.x + 11, s.y - 2, "#ffd700"], [s.x - 2, s.y + 8, "#00f5d4"], [s.x + 4, s.y - 12, "#ffd700"]]) { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x, y, 3.5, 0, 6.284); ctx.fill(); } ctx.restore();
    const bob = Math.sin(performance.now() * 0.005) * 3; // bobbing golden "?" — Leshy's Lucky Stump badge
    ctx.font = "bold 11px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText("🌿 +12", s.x - 8, s.y - 24); ctx.fillStyle = "#7dffa8"; ctx.fillText("🌿 +12", s.x - 8, s.y - 24);
    ctx.font = "bold 16px 'Segoe UI', sans-serif"; ctx.strokeText("?", s.x + 18, s.y - 25 + bob); ctx.fillStyle = "#ffd700"; ctx.fillText("?", s.x + 18, s.y - 25 + bob); }
  _meleeTargetRing(ctx, state, shake) { // dashed gold ring on nearest Tree/Overgrowth/Lumberjack within 200px
    const self = state.entities.find((e) => e.id === state.self_state.entity_id); if (!self) return; let best = null, bestD = 200;
    for (const e of state.entities) if (e.id !== self.id && (e.kind === "Tree" || e.kind === "OvergrowthPatch" || String(e.kind).includes("Lumberjack"))) { const d = Math.hypot(e.x - self.x, e.y - self.y); if (d < bestD) { best = e; bestD = d; } }
    if (!best) return; const s = this.worldToScreen(best.x, best.y, shake);
    ctx.save(); ctx.setLineDash([8, 6]); ctx.lineWidth = 2.5; ctx.strokeStyle = "rgba(255,215,0,0.55)"; ctx.beginPath(); ctx.arc(s.x, s.y, 28, 0, 6.284); ctx.stroke(); ctx.restore(); }
  /** HP bar. `siege` (damaged BLOCKING_KINDS structure) draws a wider, taller
   *  bar with a hard dark backing and an amber→red fill so turret-vs-building
   *  sieges read clearly; everything else keeps the legacy green dynamic-hsl bar. */
  _hpBar(ctx, s, frac, shield, siege = false) {
    const w = siege ? 54 : 44, h = siege ? 7 : 5, x = s.x - w / 2, y = s.y + 28;
    if (siege) { // dark armored backing + crisp border
      ctx.fillStyle = "rgba(0,0,0,0.75)"; ctx.fillRect(x - 2, y - 2, w + 4, h + 4);
      ctx.strokeStyle = "rgba(255,255,255,0.35)"; ctx.lineWidth = 1;
      ctx.strokeRect(x - 1.5, y - 1.5, w + 3, h + 3);
      ctx.fillStyle = "rgba(30,20,10,0.9)"; ctx.fillRect(x, y, w, h); // empty track
      ctx.fillStyle = `hsl(${Math.round(Math.max(0, Math.min(1, frac)) * 45)},100%,50%)`; // amber (full) → red (low)
      ctx.fillRect(x, y, w * Math.max(0, Math.min(1, frac)), h);
    } else {
      ctx.fillStyle = "rgba(0,0,0,0.6)"; ctx.fillRect(x - 1, y - 1, w + 2, h + 2);
      ctx.fillStyle = `hsl(${Math.max(0, Math.min(120, Math.round(frac * 120)))},80%,45%)`; ctx.fillRect(x, y, w * Math.max(0, Math.min(1, frac)), h); // dynamic hsl
    }
    if (shield != null && shield > 0) { ctx.fillStyle = "#40E0D0"; ctx.fillRect(x, y - 4, w, 2); } }
  _dot(ctx, s, color, dx) { ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x + dx, s.y + 34, 3, 0, 6.284); ctx.fill(); }
  _aura(ctx, x, y, r, rgba) { ctx.save(); ctx.fillStyle = rgba; ctx.beginPath(); ctx.arc(x, y, r, 0, 6.284); ctx.fill(); ctx.restore(); }
  /** Erratum #5: entity auras enqueue into the post-entity additive pass so
   *  boss telegraphs always render ABOVE every `lighter` aura. */
  _queueAura(x, y, r, rgba) { if (this._auraQueue) this._auraQueue.push({ x, y, r, rgba }); else this._aura(this.ctx, x, y, r, rgba); }
  _auraPass(ctx, now) {
    if (!this._auraQueue || !this._auraQueue.length) return;
    // Dim ally glow while combat is hot near the player (Erratum #5).
    const mute = 1 - 0.45 * this._combatHot;
    ctx.save(); ctx.globalCompositeOperation = "lighter";
    for (const a of this._auraQueue) {
      ctx.globalAlpha = 0.85 * mute;
      ctx.fillStyle = a.rgba;
      ctx.beginPath(); ctx.arc(a.x, a.y, a.r, 0, 6.284); ctx.fill(); }
    ctx.restore(); }
  _hexA(hex, a) { const n = hex.replace("#", ""); return `rgba(${parseInt(n.slice(0, 2), 16)},${parseInt(n.slice(2, 4), 16)},${parseInt(n.slice(4, 6), 16)},${a})`; }
  _ownerRing(ctx, s) { ctx.save(); ctx.strokeStyle = "rgba(80,250,123,0.55)"; ctx.lineWidth = 2; ctx.beginPath(); ctx.ellipse(s.x, s.y + 20, 26, 10, 0, 0, 6.284); ctx.stroke(); ctx.restore(); }
  _crown(ctx, x, y) { // 👑 supporter badge
    ctx.save(); ctx.fillStyle = "#ffd700"; ctx.beginPath();
    ctx.moveTo(x - 8, y + 4); ctx.lineTo(x - 8, y - 4); ctx.lineTo(x - 4, y); ctx.lineTo(x, y - 7); ctx.lineTo(x + 4, y); ctx.lineTo(x + 8, y - 4); ctx.lineTo(x + 8, y + 4); ctx.closePath(); ctx.fill(); ctx.restore(); }
  _offscreenBossArrows(ctx, state, camX, camY, w, h) { // edge-clamped pulsing arrows pointing at off-screen bosses
    const ents = state?.entities; if (!ents) return;
    const now = performance.now(), margin = 36;
    for (const e of ents) {
      if (e.kind !== "CeoPolluterBoss" && e.kind !== "MegaLumberjack") continue;
      const sx = e.x - camX + w / 2, sy = e.y - camY + h / 2;
      const onScreen = sx >= 0 && sx <= w && sy >= 0 && sy <= h;
      if (onScreen) continue;
      const cx = Math.max(margin, Math.min(w - margin, sx)), cy = Math.max(margin, Math.min(h - margin, sy));
      const ang = Math.atan2(sy - h / 2, sx - w / 2);
      const pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.008));
      const color = e.kind === "MegaLumberjack" ? "#ff2020" : "#b020f0";
      ctx.save(); ctx.translate(cx, cy); ctx.rotate(ang);
      ctx.shadowColor = color; ctx.shadowBlur = 10 * pulse; ctx.globalAlpha = 0.5 + 0.5 * pulse;
      ctx.beginPath(); ctx.moveTo(14, 0); ctx.lineTo(-8, -10); ctx.lineTo(-3, 0); ctx.lineTo(-8, 10); ctx.closePath();
      ctx.fillStyle = color; ctx.fill();
      ctx.strokeStyle = "rgba(255,255,255,0.8)"; ctx.lineWidth = 1.5; ctx.stroke();
      ctx.restore();
      const icon = e.kind === "MegaLumberjack" ? "🔥" : "🏭"; // boss icon tag beside the arrow
      ctx.save(); ctx.font = "bold 14px 'Segoe UI Emoji','Noto Color Emoji',sans-serif"; ctx.textAlign = "center";
      ctx.globalAlpha = 0.55 + 0.45 * pulse;
      ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(icon, cx - Math.cos(ang) * 26, cy - Math.sin(ang) * 26 + 5);
      ctx.fillText(icon, cx - Math.cos(ang) * 26, cy - Math.sin(ang) * 26 + 5);
      ctx.restore(); } }
  _compass(ctx, state) {
    // Raid radar: green/gold Home pointer when the player's Sanctuary is
    // off-screen, plus a pulsing red chevron toward the nearest Lumberjack.
    const selfId = state?.self_state?.entity_id, pid = state?.self_state?.player_id;
    const ents = state?.entities, self = ents?.find((e) => e.id === selfId); if (!self) return;
    let home = null, homeD = Infinity, threat = null, threatD = THREAT_RANGE;
    for (const e of ents) { const d = Math.hypot(e.x - self.x, e.y - self.y);
      if (e.kind === "Tree" && e.tree_stage === "GoldenEcoShrine" && e.owner_id === pid && d < homeD) { home = e; homeD = d; }
      if (String(e.kind).includes("Lumberjack") && d < threatD) { threat = e; threatD = d; } }
    const cx = this.w / 2, cy = this.h / 2;
    if (home && homeD > HOME_OFFSCREEN)
      this._pointer(ctx, cx, cy, Math.atan2(home.y - self.y, home.x - self.x), HOME_ARROW_DIST, "rgba(80,250,123,0.95)", "rgba(255,215,0,0.9)", "🏡 Home");
    if (threat) { const pulse = 0.55 + 0.45 * Math.abs(Math.sin(performance.now() * 0.006));
      this._pointer(ctx, cx, cy, Math.atan2(threat.y - self.y, threat.x - self.x), THREAT_ARROW_DIST, `rgba(255,60,60,${pulse.toFixed(2)})`, null, null); } }
  _pointer(ctx, cx, cy, ang, dist, fill, stroke, label) {
    ctx.save(); ctx.translate(cx + Math.cos(ang) * dist, cy + Math.sin(ang) * dist); ctx.rotate(ang);
    ctx.beginPath(); ctx.moveTo(11, 0); ctx.lineTo(-6, -8); ctx.lineTo(-2, 0); ctx.lineTo(-6, 8); ctx.closePath(); ctx.fillStyle = fill;
    if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = 2; ctx.stroke(); }
    ctx.fill(); ctx.restore();
    if (!label) return;
    const lx = cx + Math.cos(ang) * (dist + 40), ly = cy + Math.sin(ang) * (dist + 40);
    ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(label, lx, ly + 4);
    ctx.fillStyle = "#7dffa8"; ctx.fillText(label, lx, ly + 4); ctx.restore(); }
}
