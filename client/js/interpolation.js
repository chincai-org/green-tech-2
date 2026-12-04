// Snapshot buffer: smooth entity interpolation between 30 TPS server
// snapshots + continuous 60 FPS local movement prediction for the local
// player with soft reconciliation toward the authoritative server position.

// Interpolation delay for REMOTE entities only; the local player renders from
// its own predicted position every frame, so this no longer adds input lag.
const RENDER_DELAY_MS = 85; // ~2.5 server ticks of jitter buffer for remote entities
const MAX_SNAPSHOTS = 12;
// Entity kinds that block Sprout movement (must mirror `EntityKind::blocks_tiles`
// exactly, including Trees).
const BLOCKING_KINDS = new Set([
  "Rock",
  "Tree",
  "PoliceStation",
  "SwatBarracks",
  "EcoRangerOutpost",
  "SolarPanel",
  "VineWall",
  "PoisonThornWall",
  "EcoTurret",
  "SeedMortar",
]);
const PREDICT_RADIUS = 28.8; // local prediction collision radius (SPROUT_RADIUS = TILE_SIZE * 0.45)
const PREDICT_MIN = 28.8;    // world clamp low (SPROUT_RADIUS)
// World clamp high (WORLD_SIZE - SPROUT_RADIUS). The Welcome handshake
// (window.__GT2.worldTiles) re-binds this to the live grid size, so the
// constant is just the pre-handshake default (320 * 64 - 28.8).
let PREDICT_MAX = 20451.2;

/** Re-bind the world clamp to the live grid (Welcome.grid_width * TILE_SIZE). */
export function setWorldTiles(worldTiles) {
  const n = Number(worldTiles);
  if (!Number.isFinite(n) || n <= 1) return;
  PREDICT_MAX = n * 64 - PREDICT_MIN; // 64 == TILE_SIZE
}
const BLOCKER_RADIUS = 32; // TILE_SIZE / 2 default body radius

export class SnapshotBuffer {
  constructor() {
    this.snapshots = []; // { recvMs, snap }
    this.selfEntityId = null;
    this.localPos = null;       // continuous 60 FPS predicted local position
    this.localFacing = null;    // instant client-side facing direction
    this.serverSelfPos = null;  // authoritative position co-advanced at 60 FPS
    this.lastSeq = 0;
    this.lastAckSeq = 0;
    this.dashImpulse = null; // { vx, vy, remaining } client-side dash prediction
  }

  /** Apply a short local velocity impulse (Dash ability prediction). */
  applyDashImpulse(vx, vy, duration = 0.24) {
    this.dashImpulse = { vx, vy, remaining: duration };
  }

  reset() {
    this.snapshots = [];
    this.selfEntityId = null;
    this.localPos = null;
    this.serverSelfPos = null;
    this.lastSeq = 0;
    this.lastAckSeq = 0;
    this.dashImpulse = null;
  }

  setSelfEntity(entityId) {
    this.selfEntityId = entityId;
  }

  /** Re-bind the prediction world clamp to the server's live grid size. */
  setWorldTiles(worldTiles) {
    setWorldTiles(worldTiles);
  }

  pushSnapshot(snap) {
    if (this.snapshots.length >= MAX_SNAPSHOTS) this.snapshots.shift();
    this.snapshots.push({ recvMs: performance.now(), snap });
    this.lastAckSeq = snap.last_input_seq ?? this.lastAckSeq;
    // Re-bind self on EVERY snapshot: the server reassigns a brand-new
    // entity_id on respawn, and reports entity_id 0 while the player is dead.
    const nextSelfId = snap.self_state?.entity_id ?? 0;
    if (nextSelfId === 0) {
      // DEAD on the server: drop all prediction state and bail out so we
      // never fabricate a ghost Sprout while waiting for respawn.
      this.selfEntityId = 0;
      this.localPos = null;
      this.serverSelfPos = null;
      this.dashImpulse = null;
      return snap;
    }
    if (nextSelfId !== this.selfEntityId) {
      // Initial spawn OR respawn with a brand-new entity_id: reset the
      // prediction so localPos re-seeds to the new Sprout's exact spot below.
      this.selfEntityId = nextSelfId;
      this.localPos = null;
      this.serverSelfPos = null;
      this.dashImpulse = null;
    }
    {
      const self = (snap.entities || []).find((e) => e.id === this.selfEntityId);
      if (self) {
        this.serverSelfPos = { x: self.x, y: self.y };
        // Snap the predicted position on spawn/teleport/large divergence;
        // small gaps are absorbed smoothly by the reconciliation pull.
        if (
          !this.localPos ||
          Math.hypot(self.x - this.localPos.x, self.y - this.localPos.y) > 220
        ) {
          this.localPos = { x: self.x, y: self.y };
        }
      }
    }
    return snap;
  }

  /**
   * Continuous local prediction: advance the local player by (mx, my) * speed
   * over dt seconds, slide-collide against blocking entities in the latest
   * snapshot, then softly reconcile toward the authoritative server position.
   * Called EVERY 60 FPS frame from main.js.
   */
  stepLocalPrediction(mx, my, speed, dt) {
    if (!this.localPos) return;
    if (!this.serverSelfPos) {
      this.serverSelfPos = { x: this.localPos.x, y: this.localPos.y };
    }
    if (mx !== 0 || my !== 0) {
      this.localFacing = Math.abs(mx) > Math.abs(my)
        ? (mx > 0 ? "Right" : "Left")
        : (my > 0 ? "Front" : "Back");
    }
    const stepX = mx * speed * dt;
    const stepY = my * speed * dt;
    // Dash impulse: extra predicted movement while the impulse is active.
    let dashX = 0, dashY = 0;
    if (this.dashImpulse && this.dashImpulse.remaining > 0) {
      const ddt = Math.min(dt, this.dashImpulse.remaining);
      this.dashImpulse.remaining -= ddt;
      dashX = this.dashImpulse.vx * ddt;
      dashY = this.dashImpulse.vy * ddt;
    }
    let nx = Math.max(PREDICT_MIN, Math.min(PREDICT_MAX, this.localPos.x + stepX + dashX));
    let ny = Math.max(PREDICT_MIN, Math.min(PREDICT_MAX, this.localPos.y + stepY + dashY));
    // Co-advance serverSelfPos at the same velocity between 30Hz snapshots so
    // reconciliation never pulls toward a stationary 30Hz staircase!
    this.serverSelfPos.x = Math.max(PREDICT_MIN, Math.min(PREDICT_MAX, this.serverSelfPos.x + stepX + dashX));
    this.serverSelfPos.y = Math.max(PREDICT_MIN, Math.min(PREDICT_MAX, this.serverSelfPos.y + stepY + dashY));

    // Axis-separated slide collision against latest-snapshot blockers.
    const blockers = this._latestBlockers();
    if (blockers.length) {
      if (!this._circleBlocked(nx, this.localPos.y, this.localPos.x, this.localPos.y, blockers)) this.localPos.x = nx;
      if (!this._circleBlocked(this.localPos.x, ny, this.localPos.x, this.localPos.y, blockers)) this.localPos.y = ny;
    } else {
      this.localPos.x = nx;
      this.localPos.y = ny;
    }
    // Smoothly absorb any true server/client drift without 30Hz ripple.
    const errX = this.serverSelfPos.x - this.localPos.x;
    const errY = this.serverSelfPos.y - this.localPos.y;
    const errDist = Math.hypot(errX, errY);
    if (errDist > 0.5) {
      const pull = (mx === 0 && my === 0)
        ? Math.min(1, 12 * dt)
        : Math.min(1, 8 * dt);
      this.localPos.x = Math.max(PREDICT_MIN, Math.min(PREDICT_MAX, this.localPos.x + errX * pull));
      this.localPos.y = Math.max(PREDICT_MIN, Math.min(PREDICT_MAX, this.localPos.y + errY * pull));
    }
  }

  /** Blocking entity positions from the newest snapshot, excluding self. */
  _latestBlockers() {
    const snap = this.latestSnapshot();
    if (!snap) return [];
    const out = [];
    for (const e of snap.entities || []) {
      if (e.id === this.selfEntityId) continue;
      if (BLOCKING_KINDS.has(e.kind)) out.push({ x: e.x, y: e.y, r: BLOCKER_RADIUS });
    }
    return out;
  }

  _circleBlocked(x, y, curX, curY, blockers) {
    for (const b of blockers) {
      const minDist = PREDICT_RADIUS + b.r;
      const minDistSq = minDist * minDist;
      const dx = x - b.x;
      const dy = y - b.y;
      const newDistSq = dx * dx + dy * dy;
      if (newDistSq < minDistSq) {
        const cdx = curX - b.x;
        const cdy = curY - b.y;
        const curDistSq = cdx * cdx + cdy * cdy;
        if (curDistSq < minDistSq && newDistSq > curDistSq) continue;
        return true;
      }
    }
    return false;
  }

  _lerp(a, b, t) {
    return a + (b - a) * t;
  }

  /**
   * Interpolated render state at wall-clock `now`:
   * { tick, self_state, climate, projectiles, entities, events }
   * Remote entities are interpolated with a 60 ms render delay; the local
   * player ALWAYS renders at its continuously predicted position.
   */
  getRenderState(now = performance.now()) {
    const buf = this.snapshots;
    if (buf.length === 0) return null;
    if (buf.length === 1) return this._withSelfOverride(buf[0].snap);

    const targetMs = now - RENDER_DELAY_MS;
    let older = null, newer = null;
    for (let i = buf.length - 1; i >= 0; i--) {
      if (buf[i].recvMs <= targetMs) { older = buf[i]; newer = buf[i + 1]; break; }
    }
    if (!older) {
      older = buf[0];
      newer = buf[1] ?? null;
    }
    if (!newer) {
      older = buf[buf.length - 2];
      newer = buf[buf.length - 1];
    }

    const span = Math.max(1, newer.recvMs - older.recvMs);
    const t = Math.max(0, Math.min(1.12, (targetMs - older.recvMs) / span));

    const prevById = new Map();
    for (const e of older.snap.entities || []) prevById.set(e.id, e);
    const entities = (newer.snap.entities || []).map((e) => {
      const prev = prevById.get(e.id);
      if (!prev) return { ...e };
      const a0 = prev.angle ?? e.angle ?? 0;
      const a1 = e.angle ?? 0;
      const da = Math.atan2(Math.sin(a1 - a0), Math.cos(a1 - a0));
      return {
        ...e,
        x: this._lerp(prev.x, e.x, t),
        y: this._lerp(prev.y, e.y, t),
        angle: a0 + da * t,
      };
    });

    return this._applyLocalPlayer({
      tick: this._lerp(older.snap.tick, newer.snap.tick, t),
      last_input_seq: newer.snap.last_input_seq,
      self_state: newer.snap.self_state,
      climate: newer.snap.climate,
      entities,
      projectiles: newer.snap.projectiles || [],
      events: newer.snap.events || [],
    });
  }

  /** Force the local player entity onto the predicted position. */
  _applyLocalPlayer(state) {
    if (!this.selfEntityId || !this.localPos) return state; // dead: no ghost Sprout
    const idx = (state.entities || []).findIndex((e) => e.id === this.selfEntityId);
    if (idx >= 0) {
      state.entities[idx] = {
        ...state.entities[idx],
        x: this.localPos.x,
        y: this.localPos.y,
        facing: this.localFacing || state.entities[idx].facing,
      };
    } else {
      state.entities.push({
        id: this.selfEntityId,
        kind: "Sprout",
        x: this.localPos.x,
        y: this.localPos.y,
        hp: 1,
        max_hp: 1,
      });
    }
    return state;
  }

  /** Single-snapshot fallback, still pinned to the predicted local position. */
  _withSelfOverride(snap) {
    return this._applyLocalPlayer({ ...snap, entities: (snap.entities || []).slice() });
  }

  latestSelfPos() {
    return this.localPos
      ? { ...this.localPos }
      : this.serverSelfPos
        ? { ...this.serverSelfPos }
        : { x: 10240, y: 10240 }; // world center fallback (320 * 64 / 2)
  }

  latestSnapshot() {
    return this.snapshots.length ? this.snapshots[this.snapshots.length - 1].snap : null;
  }
}
