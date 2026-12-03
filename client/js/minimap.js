// 200×200 tile minimap: trees, player faction, lumberjack faction, self marker.

const MINIMAP_SIZE = 200; // canvas pixels == 200 tiles (1 px per tile)
const TILE_WORLD = 64; // world units per tile (must match crates/sim TILE_SIZE)
const LUMBERJACK_KINDS = new Set([
  "RegularLumberjack", "ChainsawBrute", "BulldozerMech",
  "CeoPolluterBoss", "MegaLumberjack",
]);
const TREE_KINDS = new Set(["Tree"]);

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
    if (this.ctx && this.cacheCtx) this._raf = requestAnimationFrame(this._loop.bind(this));
  }

  /** 60 FPS composite: cached static layer + pulsing local-player ring. */
  _loop(now) {
    const ctx = this.ctx;
    ctx.clearRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);
    ctx.drawImage(this.cache, 0, 0);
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

  update(minimapPoints, selfState, climateState, selfPos = null) {
    if (!this.cacheCtx) return;
    const ctx = this.cacheCtx;
    const now = performance.now();

    // Base terrain.
    ctx.fillStyle = "#1c6340";
    ctx.fillRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);

    // Pollution heat overlay keyed to the global carbon meter.
    const carbon = climateState?.carbon ?? 0;
    if (carbon > 600) {
      ctx.fillStyle = `hsla(8, 85%, 45%, ${Math.min(0.5, (carbon - 600) / 800)})`;
      ctx.fillRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);
    }

    // Local player marker: gold/white 3×3 dot (pulse ring animates in _loop).
    if (selfPos) {
      const sx = Math.max(0, Math.min(199, Math.floor(selfPos.x / TILE_WORLD)));
      const sy = Math.max(0, Math.min(199, Math.floor(selfPos.y / TILE_WORLD)));
      this.self = { x: sx, y: sy };
      ctx.fillStyle = "#ffd700";
      ctx.fillRect(sx - 1, sy - 1, 3, 3);
      ctx.fillStyle = "#ffffff";
      ctx.fillRect(sx, sy, 1, 1);
    } else {
      this.self = null;
    }

    for (const p of minimapPoints ?? []) {
      const x = p.tile_x ?? 0;
      const y = p.tile_y ?? 0;
      if (x < 0 || x >= 200 || y < 0 || y >= 200) continue;
      const kind = p.kind;
      // Skip the tile the self dot occupies so the marker stays crisp.
      if (this.self && x === this.self.x && y === this.self.y) continue;

      if (TREE_KINDS.has(kind)) {
        ctx.fillStyle = "#2ecc71";
        ctx.fillRect(x, y, 1, 1);
      } else if (kind === "Sprout") {
        ctx.fillStyle = "#40E0D0";
        ctx.fillRect(x, y, 2, 2);
      } else if (LUMBERJACK_KINDS.has(kind)) {
        if (kind === "CeoPolluterBoss") { // purple diamond
          ctx.fillStyle = "#b020f0";
          this._diamond(ctx, x, y, 3);
        } else if (kind === "MegaLumberjack") { // pulsing red diamond
          const pulse = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.006));
          ctx.fillStyle = `rgba(255,32,32,${pulse.toFixed(2)})`;
          this._diamond(ctx, x, y, 3 + Math.round(pulse * 2));
        } else {
          // Lumberjack / polluter dots.
          ctx.fillStyle = "#ff4757";
          const big = kind === "BulldozerMech";
          ctx.fillRect(x, y, big ? 3 : 2, big ? 3 : 2);
        }
      } else if (p.team === 1) {
        // Player faction structures / units.
        ctx.fillStyle = "#40E0D0";
        ctx.fillRect(x, y, 2, 2);
      } else if (p.team === 2) {
        ctx.fillStyle = "#ff4757";
        ctx.fillRect(x, y, 2, 2);
      }
    }
  }
}
