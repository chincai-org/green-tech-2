// 200×200 tile minimap: trees, player faction, lumberjack faction, self marker.

const MINIMAP_SIZE = 200; // canvas pixels == 200 tiles (1 px per tile)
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
  }

  /**
   * @param {Array} minimapPoints  MinimapPointDto[] { tile_x, tile_y, kind, team }
   * @param {object} selfState     SelfHudState (unused marker source; kept for API)
   * @param {object} climateState  ClimateStateDto for heat overlay
   */
  update(minimapPoints, selfState, climateState) {
    if (!this.ctx) return;
    const ctx = this.ctx;

    // Base terrain.
    ctx.fillStyle = "#1c6340";
    ctx.fillRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);

    // Pollution heat overlay keyed to the global carbon meter.
    const carbon = climateState?.carbon ?? 0;
    if (carbon > 600) {
      ctx.fillStyle = `hsla(8, 85%, 45%, ${Math.min(0.5, (carbon - 600) / 800)})`;
      ctx.fillRect(0, 0, MINIMAP_SIZE, MINIMAP_SIZE);
    }

    const selfId = selfState?.player_id ?? null;

    for (const p of minimapPoints ?? []) {
      const x = p.tile_x ?? 0;
      const y = p.tile_y ?? 0;
      if (x < 0 || x >= 200 || y < 0 || y >= 200) continue;
      const kind = p.kind;

      if (TREE_KINDS.has(kind)) {
        ctx.fillStyle = "#2ecc71";
        ctx.fillRect(x, y, 1, 1);
      } else if (kind === "Sprout" || (selfId !== null && p.player_id === selfId)) {
        // Local player: white/gold 3×3 indicator.
        if (selfId !== null && p.player_id === selfId) {
          ctx.fillStyle = "#ffd700";
          ctx.fillRect(x - 1, y - 1, 3, 3);
          ctx.fillStyle = "#ffffff";
          ctx.fillRect(x, y, 1, 1);
        } else {
          ctx.fillStyle = "#40E0D0";
          ctx.fillRect(x, y, 2, 2);
        }
      } else if (LUMBERJACK_KINDS.has(kind)) {
        // Lumberjack / polluter dots.
        const big = kind === "CeoPolluterBoss" || kind === "MegaLumberjack";
        ctx.fillStyle = "#ff4757";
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
  }
}
