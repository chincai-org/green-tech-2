// 200×200 canvas minimap: trees, player faction, lumberjack faction, self marker.
// World points arrive in 0..gridWidth tile coordinates and are scaled onto the
// 200px canvas ((tile / gridWidth) * MINIMAP_SIZE); gridWidth re-binds from the
// Welcome handshake and defaults to 320 (Loop 1 world size).

import { TOWNS } from "./renderer.js?v=5";

const MINIMAP_SIZE = 200; // canvas pixels; world scales onto it via gridWidth
const DEFAULT_GRID_WIDTH = 320; // Loop 1 world (320×320 tiles); re-bound on Welcome
const TILE_WORLD = 64; // world units per tile (must match crates/sim TILE_SIZE)
const LUMBERJACK_KINDS = new Set([
  "RegularLumberjack", "ChainsawBrute", "BulldozerMech",
  "CeoPolluterBoss", "MegaLumberjack",
]);
const TREE_KINDS = new Set(["Tree"]);
const BOSS_KINDS = new Set(["CeoPolluterBoss", "MegaLumberjack"]);
const HALO_STAGES = new Set(["GoldenEcoShrine", "AncientWorldTree"]);
// Discovered-shrine accents (07 §3): the same per-kind accents hud.js
// BLESSING_META / almanac.js SECRET_QUESTS carry, keyed by QuestShrineKind.
const SHRINE_ACCENTS = { DrownedBell: "#7fd4d9", AntlerGate: "#4a7c2f", AshKiln: "#808080", StormStone: "#cfe8ff", WeepingFont: "#9acd32" };
// Tooltip for the minimap legend (hover).
const MINIMAP_TITLE =
  "Minimap — Yellow: You · Cyan: Structures · Gold: Ancient/Shrine · Red: Lumberjacks/Bosses · ◆ Accent: Discovered Shrine";
// Subtle minimap mood tints at the heart of each town diamond (09 §1.3).
const TOWN_MOOD_TINTS = {
  Weary: "rgba(201,168,106,0.6)",
  Bracing: "rgba(160,216,234,0.6)",
  Grieving: "rgba(123,47,191,0.5)",
  Silent: "rgba(150,150,150,0.5)",
};
// Loop 4 (09 Part II, Thread VI ≥ 3): Koschei's Rail-Scar band (SW/S/SE
// claw) — the rust tint appears across the dead Fiery River Line territory
// once the Deathless' accounting thread resonates. Tile bands mirror
// `09` §1.2 region 7 exactly.
const RAIL_SCAR_RUST = "rgba(194,133,74,0.20)";
function railScarRects(gridWidth) {
  const px = (t) => (t / gridWidth) * MINIMAP_SIZE;
  // (12≤tx<56 ∧ 160≤ty<308) — SW claw
  // (256≤ty<308 ∧ 12≤tx<308) — S band
  // (256≤tx<308 ∧ 160≤ty<256) — SE claw
  return [
    { x: px(12), y: px(160), w: px(56) - px(12), h: px(308) - px(160) },
    { x: px(12), y: px(256), w: px(308) - px(12), h: px(308) - px(256) },
    { x: px(256), y: px(160), w: px(308) - px(256), h: px(256) - px(160) },
  ];
};

export class Minimap {
  constructor(canvasId = "minimap-canvas") {
    this.canvas =
      typeof document !== "undefined" ? document.getElementById(canvasId) : null;
    this.ctx = this.canvas ? this.canvas.getContext("2d") : null;
    // Static layer (terrain + points + self dot) is redrawn only when radar
    // data arrives (~2 Hz); a private rAF loop composites it plus the animated
    // self pulse ring at 60 FPS so the pulse breathes smoothly.
    this.cache =
      typeof document !== "undefined" ? document.createElement("canvas") : null;
    this.cacheCtx = this.cache ? this.cache.getContext("2d") : null;
    if (this.cache) { this.cache.width = MINIMAP_SIZE; this.cache.height = MINIMAP_SIZE; }
    this.self = null; // { x, y } tile coords of the local player (null when dead/unknown)
    this.bosses = []; // [{ x, y }] boss tile coords from the latest radar sweep
    // Discovered quest shrines riding the radar (07 §3): "x,y" -> accent.
    // Pruned when the gated minimap point disappears.
    this.shrinePins = new Map();
    // High-value groves discovered from viewport snapshots: "x,y" -> tree stage.
    // MinimapPointDto carries no tree stage, so golden/ancient trees are learned
    // from EntityDto.tree_stage when they enter the viewport and remembered
    // (pruned when their tile no longer has a Tree radar point).
    this.haloTiles = new Map();
    this.gridWidth = DEFAULT_GRID_WIDTH;
    if (this.canvas) this.canvas.title = MINIMAP_TITLE;
    if (this.ctx && this.cacheCtx) this._raf = requestAnimationFrame(this._loop.bind(this));
  }

  /** Re-bind the tile-domain extent from the Welcome handshake (grid_width). */
  setGridWidth(gridWidth) {
    const n = Number(gridWidth);
    if (Number.isFinite(n) && n > 1) this.gridWidth = n;
  }

  /** Scale a 0..gridWidth tile coordinate onto the 200px minimap canvas. */
  _mapPx(tile) {
    return Math.max(0, Math.min(MINIMAP_SIZE - 1, Math.floor((tile / this.gridWidth) * MINIMAP_SIZE)));
  }

  /** 60 FPS composite: cached static layer + animated overlays. */
  _loop(now) {
    const ctx = this.ctx;
    ctx.clearRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);
    ctx.drawImage(this.cache, 0, 0);
    for (const b of this.bosses) this._bossRing(ctx, b.x, b.y, now);
    for (const [key, accent] of this.shrinePins) {
      const [x, y] = key.split(",").map(Number);
      this._shrineHalo(ctx, x, y, accent, now);
    }
    for (const [key, stage] of this.haloTiles) {
      const [x, y] = key.split(",").map(Number);
      this._groveHalo(ctx, x, y, stage, now);
    }
    if (this.self) this._playerPulseRing(ctx, this.self.x, this.self.y, now);
    this._raf = requestAnimationFrame(this._loop.bind(this));
  }

  /**
   * @param {Array} minimapPoints  MinimapPointDto[] { tile_x, tile_y, kind, team }
   * @param {object} selfState     SelfHudState (unused marker source; kept for API)
   * @param {object} climateState  ClimateStateDto for heat overlay
   * @param {?{x:number,y:number}} selfPos  Local player world position
   *   (units; e.g. snapshots.latestSelfPos()) or null when dead/not joined.
   *   MinimapPointDto carries no player_id, so the self marker comes from here.
   */
  _diamond(ctx, x, y, r) { // rotated square centered on tile (x, y)
    ctx.beginPath();
    ctx.moveTo(x, y - r); ctx.lineTo(x + r, y); ctx.lineTo(x, y + r); ctx.lineTo(x - r, y);
    ctx.closePath(); ctx.fill(); }

  _playerPulseRing(ctx, x, y, now) { // pulsing gold/white ring around the local player dot
    const t = (now % 1200) / 1200; // one 1.2s breath cycle
    const r = 3 + t * 5;
    ctx.save();
    ctx.strokeStyle = "rgba(255,215,0,0.9)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r, 0, 6.284); ctx.stroke();
    ctx.strokeStyle = `rgba(255,255,255,${(0.7 * (1 - t)).toFixed(2)})`;
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r + 1, 0, 6.284); ctx.stroke();
    ctx.restore(); }

  _bossRing(ctx, x, y, now) { // pulsing red-gold ring so bosses are locatable map-wide
    const t = (now % 1400) / 1400; // one 1.4s cycle
    const r = 4 + t * 6;
    ctx.save();
    ctx.lineWidth = 1;
    ctx.strokeStyle = "rgba(255,215,0,0.85)"; // gold leading ring
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r, 0, 6.284); ctx.stroke();
    ctx.strokeStyle = `rgba(255,45,45,${(0.9 * (1 - t)).toFixed(2)})`; // red fading ring
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r + 1.5, 0, 6.284); ctx.stroke();
    ctx.restore(); }

  _groveHalo(ctx, x, y, stage, now) { // golden/emerald halo on high-value groves
    const t = (now % 2000) / 2000; // one 2s breath cycle
    const r = 3 + t * 4;
    ctx.save();
    ctx.lineWidth = 1;
    // Gold ring for the Shrine, emerald for the Ancient World Tree.
    ctx.strokeStyle = stage === "GoldenEcoShrine"
      ? `rgba(255,215,0,${(0.9 - 0.5 * t).toFixed(2)})`
      : `rgba(80,250,123,${(0.9 - 0.5 * t).toFixed(2)})`;
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r, 0, 6.284); ctx.stroke();
    ctx.strokeStyle = `rgba(255,215,0,${(0.6 * (1 - t)).toFixed(2)})`; // faint gold echo
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r + 1.5, 0, 6.284); ctx.stroke();
    ctx.restore(); }

  _shrineHalo(ctx, x, y, accent, now) { // Site-of-Grace breathing ring (07 §3)
    const t = (now % 2400) / 2400; // one 2.4s breath cycle
    const r = 2 + 3 * t;
    ctx.save();
    ctx.lineWidth = 1;
    // Hex accent -> rgba with the 0.8 -> 0.3 alpha falloff.
    const n = String(accent).replace("#", "");
    const rgb = n.length === 6
      ? `${parseInt(n.slice(0, 2), 16)},${parseInt(n.slice(2, 4), 16)},${parseInt(n.slice(4, 6), 16)}` : "127,212,217";
    ctx.strokeStyle = `rgba(${rgb},${(0.8 - 0.5 * t).toFixed(2)})`;
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r, 0, 6.284); ctx.stroke();
    ctx.strokeStyle = `rgba(255,215,0,${(0.5 * (1 - t)).toFixed(2)})`; // faint gold echo
    ctx.beginPath(); ctx.arc(x + 0.5, y + 0.5, r + 1.5, 0, 6.284); ctx.stroke();
    ctx.restore(); }

  /** Amber/ivory town diamonds (09 §1.3, Loop 2): static town centers from
   *  the renderer's TOWNS table, subtly tinted by the live TownMood. */
  _townMarkers(ctx, climateState) {
    for (let i = 0; i < TOWNS.length; i++) {
      const t = TOWNS[i];
      if (t.tx < 0 || t.tx >= this.gridWidth || t.ty < 0 || t.ty >= this.gridWidth) continue;
      const x = this._mapPx(t.tx), y = this._mapPx(t.ty);
      const mood = climateState?.town_moods?.[i];
      ctx.save();
      ctx.fillStyle = "rgba(240,238,228,0.55)"; // ivory base diamond
      this._diamond(ctx, x, y, 2.5);
      ctx.strokeStyle = "rgba(201,168,106,0.85)"; ctx.lineWidth = 1; // amber outline
      ctx.beginPath();
      ctx.moveTo(x + 0.5, y - 3.5); ctx.lineTo(x + 3.5, y + 0.5);
      ctx.lineTo(x + 0.5, y + 3.5); ctx.lineTo(x - 2.5, y + 0.5);
      ctx.closePath(); ctx.stroke();
      if (mood && mood !== "Bloom") { // subtle mood tint at the heart
        ctx.fillStyle = TOWN_MOOD_TINTS[mood] ?? "rgba(201,168,106,0.5)";
        ctx.fillRect(x, y - 0.5, 1.5, 1.5); }
      ctx.restore(); }
  }

  update(minimapPoints, selfState, climateState, selfPos = null) {
    if (!this.cacheCtx) return;
    const ctx = this.cacheCtx;
    const now = performance.now();
    this.bosses.length = 0;
    this._discoverHighValueGroves();

    // Base terrain.
    ctx.fillStyle = "#1c6340";
    ctx.fillRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);

    // Pollution heat overlay keyed to the global carbon meter.
    const carbon = climateState?.carbon ?? 0;
    if (carbon > 600) {
      ctx.fillStyle = `hsla(8, 85%, 45%, ${Math.min(0.5, (carbon - 600) / 800)})`;
      ctx.fillRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);
    }

    // Thread VI (09 Part II, Loop 4): resonance ≥ 3 paints a subtle warm
    // rust tint across Koschei's Rail-Scar band (the SW/S/SE claw) before
    // any town or radar marker, so pins still read on top.
    if ((climateState?.thread_resonance?.[5] ?? 0) >= 3) {
      ctx.save();
      ctx.fillStyle = RAIL_SCAR_RUST;
      for (const r of railScarRects(this.gridWidth)) ctx.fillRect(r.x, r.y, r.w, r.h);
      ctx.restore();
    }

    // Subtle quadrant grid (tactical reference lines) mapped onto the canvas.
    ctx.save();
    ctx.strokeStyle = "rgba(110, 231, 183, 0.12)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    const quadrants = Math.max(1, Math.round(this.gridWidth / 50));
    for (let g = 1; g < quadrants; g++) {
      const line = Math.round((g / quadrants) * MINIMAP_SIZE) + 0.5;
      ctx.moveTo(line, 0); ctx.lineTo(line, MINIMAP_SIZE);
      ctx.moveTo(0, line); ctx.lineTo(MINIMAP_SIZE, line);
    }
    ctx.stroke();
    ctx.restore();

    // Subtle amber/ivory diamond markers for the 8 regional towns (09 §1.3,
    // Loop 2), tinted by live TownMood. Painted before every radar point so
    // player/boss/shrine pins always read on top.
    this._townMarkers(ctx, climateState);

    // Local player marker: gold/white 3×3 dot (pulse ring animates in _loop).
    if (selfPos) {
      const sx = this._mapPx(selfPos.x / TILE_WORLD);
      const sy = this._mapPx(selfPos.y / TILE_WORLD);
      this.self = { x: sx, y: sy };
      ctx.fillStyle = "#ffd700";
      ctx.fillRect(sx - 1, sy - 1, 3, 3);
      ctx.fillStyle = "#ffffff";
      ctx.fillRect(sx, sy, 1, 1);
    } else {
      this.self = null;
    }

    const treeTiles = new Set(); // live Tree tiles, for grove pruning
    const shrineTiles = new Set(); // live discovered-shrine pins, for halo pruning
    for (const p of minimapPoints ?? []) {
      const tx = p.tile_x ?? 0;
      const ty = p.tile_y ?? 0;
      if (tx < 0 || tx >= this.gridWidth || ty < 0 || ty >= this.gridWidth) continue;
      // Scale the 0..gridWidth tile domain onto the 200px canvas.
      const x = this._mapPx(tx);
      const y = this._mapPx(ty);
      const kind = p.kind;
      // Bare variant stems: data-carrying EntityKind variants arrive as the
      // tagged wire form { QuestShrine: "DrownedBell" } / { WorldNpc: k },
      // while unit variants arrive as plain strings ("Tree", "Sprout").
      const stem = kind && typeof kind === "object" ? (kind.QuestShrine != null ? "QuestShrine"
        : kind.WorldNpc != null ? "WorldNpc" : null) : kind;
      // Skip the tile the self dot occupies so the marker stays crisp.
      if (this.self && x === this.self.x && y === this.self.y) continue;

      if (TREE_KINDS.has(kind)) {
        ctx.fillStyle = "#2ecc71";
        ctx.fillRect(x, y, 1, 1);
        treeTiles.add(`${x},${y}`);
      } else if (stem === "QuestShrine") { // Site-of-Grace pin (07 §3)
        const inner = kind?.QuestShrine;
        const accent = SHRINE_ACCENTS[inner] ?? "#7fd4d9";
        // Golden/accent diamond with a 1px gold outline.
        ctx.save();
        ctx.fillStyle = accent;
        this._diamond(ctx, x, y, 2);
        ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(x + 0.5, y - 2.5); ctx.lineTo(x + 2.5, y + 0.5);
        ctx.lineTo(x + 0.5, y + 2.5); ctx.lineTo(x - 1.5, y + 0.5);
        ctx.closePath(); ctx.stroke();
        ctx.restore();
        this.shrinePins.set(`${x},${y}`, accent);
        shrineTiles.add(`${x},${y}`);
      } else if (stem === "WorldNpc") { // world NPCs (07 §1.1 item 5)
        if (kind.WorldNpc === "MossboundPilgrim") {
          // Pale-jade wandering dot: the Pilgrim is always visible world life.
          ctx.fillStyle = "#a8d8b5";
          ctx.fillRect(x, y, 2, 2);
          ctx.fillStyle = "#d9c48a"; // faint amber lantern pixel
          ctx.fillRect(x + 1, y + 1, 1, 1);
        } else {
          // Amber/crimson Watchman diamond (amber fill, crimson outline) with
          // a static cold lantern dot; while Awakened it also reuses the
          // _bossRing overlay (07 §3).
          ctx.fillStyle = "#c9a86a"; // amber
          this._diamond(ctx, x, y, 2);
          ctx.strokeStyle = "#ff4757"; ctx.lineWidth = 1; // crimson outline
          ctx.beginPath();
          ctx.moveTo(x + 0.5, y - 2.5); ctx.lineTo(x + 2.5, y + 0.5);
          ctx.lineTo(x + 0.5, y + 2.5); ctx.lineTo(x - 1.5, y + 0.5);
          ctx.closePath(); ctx.stroke();
          ctx.fillStyle = "#cfe8ff"; // static lantern dot
          ctx.fillRect(x, y, 1, 1);
        }
        // While Awakened the Watchman reuses the boss ring overlay (07 §3):
        // discovered via the live snapshot (the radar point carries no phase;
        // the director mirrors duel HP into the entity while Awakened).
        const snap = typeof window !== "undefined" && window.__GT2?.snapshots?.latestSnapshot?.();
        const npcEnt = snap?.entities?.find?.((en) => en.kind?.WorldNpc === "HollowedWatchman");
        if (npcEnt && ((npcEnt.npc_phase ?? 0) >= 2 || npcEnt.max_hp > 1)) this.bosses.push({ x, y });
      } else if (BOSS_KINDS.has(kind)) {
        this.bosses.push({ x, y });
        // Bright marker so bosses stand out; pulsing ring animates in _loop.
        if (kind === "CeoPolluterBoss") {
          ctx.fillStyle = "#b020f0";
          this._diamond(ctx, x, y, 3);
        } else {
          const pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.006));
          ctx.fillStyle = `rgba(255,32,32,${pulse.toFixed(2)})`;
          this._diamond(ctx, x, y, 3 + Math.round(pulse * 2));
        }
        ctx.fillStyle = "#ffd700";
        ctx.fillRect(x - 1, y - 1, 3, 3);
        ctx.fillStyle = "#ffffff";
        ctx.fillRect(x, y, 1, 1);
      } else if (kind === "Sprout") {
        ctx.fillStyle = "#40E0D0";
        ctx.fillRect(x, y, 2, 2);
      } else if (LUMBERJACK_KINDS.has(kind)) {
        // Lumberjack / polluter dots (bosses handled above).
        ctx.fillStyle = "#ff4757";
        const big = kind === "BulldozerMech";
        ctx.fillRect(x, y, big ? 3 : 2, big ? 3 : 2);
      } else if (p.team === 1) {
        // Player faction structures / units.
        ctx.fillStyle = "#40E0D0";
        ctx.fillRect(x, y, 2, 2);
      } else if (p.team === 2) {
        ctx.fillStyle = "#ff4757";
        ctx.fillRect(x, y, 2, 2);
      }
    }

    // Prune remembered groves whose tile no longer holds a Tree radar point.
    for (const key of this.haloTiles.keys()) {
      if (!treeTiles.has(key)) this.haloTiles.delete(key);
    }
    // Prune shrine halos whose gated radar point disappeared (07 §3).
    for (const key of this.shrinePins.keys()) {
      if (!shrineTiles.has(key)) this.shrinePins.delete(key);
    }
  }

  /**
   * Learns Golden Eco-Shrine / Ancient World Tree tiles from the newest
   * viewport snapshot (EntityDto carries tree_stage; MinimapPointDto does
   * not). main.js exposes the live SnapshotBuffer as window.__GT2.snapshots.
   */
  _discoverHighValueGroves() {
    const snap = typeof window !== "undefined" && window.__GT2?.snapshots?.latestSnapshot?.();
    if (!snap?.entities) return;
    for (const e of snap.entities) {
      if (e.kind !== "Tree" || !HALO_STAGES.has(e.tree_stage)) continue;
      const x = this._mapPx(e.x / TILE_WORLD);
      const y = this._mapPx(e.y / TILE_WORLD);
      this.haloTiles.set(`${x},${y}`, e.tree_stage);
    }
  }
}
