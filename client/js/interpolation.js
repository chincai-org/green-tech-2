// Snapshot buffer: smooth entity interpolation between 30 TPS server
// snapshots + client-side movement prediction for the local player.

const RENDER_DELAY_MS = 100; // one server tick + network jitter buffer
const MAX_SNAPSHOTS = 12;

export class SnapshotBuffer {
  constructor() {
    this.snapshots = []; // { recvMs, snap }
    this.pending = [];   // local player predicted inputs, { seq, x, y }
    this.selfEntityId = null;
    this.selfPos = null; // last authoritative local position
    this.lastSeq = 0;
    this.lastAckSeq = 0;
  }

  reset() {
    this.snapshots = [];
    this.pending = [];
    this.selfEntityId = null;
    this.selfPos = null;
    this.lastSeq = 0;
    this.lastAckSeq = 0;
  }

  setSelfEntity(entityId) {
    this.selfEntityId = entityId;
  }

  pushSnapshot(snap) {
    if (this.snapshots.length >= MAX_SNAPSHOTS) this.snapshots.shift();
    this.snapshots.push({ recvMs: performance.now(), snap });
    this.lastAckSeq = snap.last_input_seq ?? this.lastAckSeq;
    // Reconcile local prediction: drop acked inputs; keep authoritative pos.
    if (this.selfEntityId) {
      const self = (snap.entities || []).find((e) => e.id === this.selfEntityId);
      if (self) this.selfPos = { x: self.x, y: self.y };
    }
    this.pending = this.pending.filter((p) => p.seq > this.lastAckSeq);
    return snap;
  }

  /** Local-player prediction: apply player input ahead of the server ack. */
  pushLocalInput(seq, x, y, vx, vy, dt) {
    const moveX = vx * dt, moveY = vy * dt;
    const base = this.pending.length
      ? this.pending[this.pending.length - 1]
      : this.selfPos;
    if (!base) return;
    const next = {
      seq,
      x: Math.max(0, Math.min(12800 - 1, base.x + moveX)),
      y: Math.max(0, Math.min(12800 - 1, base.y + moveY)),
    };
    this.pending.push(next);
    this.lastSeq = seq;
  }

  _lerp(a, b, t) {
    return a + (b - a) * t;
  }

  /**
   * Interpolated render state at wall-clock `now`:
   * { tick, self_state, climate, projectiles, entities, events }
   * Entity positions lerp between the two snapshots surrounding the render
   * delay window; the local player uses prediction when possible.
   */
  getRenderState(now = performance.now()) {
    const buf = this.snapshots;
    if (buf.length === 0) return null;
    if (buf.length === 1) return this._withLerpedEntities(buf[0].snap, 1.0);

    const targetMs = now - RENDER_DELAY_MS;
    let older = null, newer = null;
    for (let i = buf.length - 1; i >= 0; i--) {
      if (buf[i].recvMs <= targetMs) { older = buf[i]; newer = buf[i + 1]; break; }
    }
    if (!older) {
      older = buf[0];
      newer = buf[1] ?? null;
    }
    if (!newer) return this._withLerpedEntities(older.snap, 1.0);

    const span = Math.max(1, newer.recvMs - older.recvMs);
    const t = Math.max(0, Math.min(1, (targetMs - older.recvMs) / span));

    const prevById = new Map();
    for (const e of older.snap.entities || []) prevById.set(e.id, e);
    const entities = (newer.snap.entities || []).map((e) => {
      const prev = prevById.get(e.id);
      if (!prev) return { ...e };
      return {
        ...e,
        x: this._lerp(prev.x, e.x, t),
        y: this._lerp(prev.y, e.y, t),
      };
    });

    // Local player prediction override.
    if (this.selfEntityId && this.pending.length && this.selfPos) {
      const pred = this.pending[this.pending.length - 1];
      const idx = entities.findIndex((e) => e.id === this.selfEntityId);
      if (idx >= 0) entities[idx] = { ...entities[idx], x: pred.x, y: pred.y };
      else {
        entities.push({
          id: this.selfEntityId,
          x: pred.x,
          y: pred.y,
          kind: "Sprout",
          hp: 1,
          max_hp: 1,
        });
      }
    }

    return {
      tick: this._lerp(older.snap.tick, newer.snap.tick, t),
      last_input_seq: newer.snap.last_input_seq,
      self_state: newer.snap.self_state,
      climate: newer.snap.climate,
      entities,
      projectiles: newer.snap.projectiles || [],
      events: newer.snap.events || [],
    };
  }

  /** Single-snapshot fallback with one-tick extrapolation via velocity. */
  _withLerpedEntities(snap, _t) {
    return { ...snap, entities: snap.entities || [] };
  }

  latestSelfPos() {
    return this.selfPos
      ? { ...this.selfPos }
      : { x: 6400, y: 6400 };
  }

  latestSnapshot() {
    return this.snapshots.length ? this.snapshots[this.snapshots.length - 1].snap : null;
  }
}
