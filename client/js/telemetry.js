// Zero-overhead gameplay experience telemetry, exposed as
// `window.__GT2.telemetry` for the headless playtest harness.
// Every hook writes into preallocated typed arrays / counters: no allocation
// in hot loops, no behavior change to the game itself. Safe when audio is
// unavailable (headless Chromium): counters record attempts, never throw.

const FRAME_RING = 180;  // last 180 frame times (~3s @60fps)
const SAMPLE_RING = 240; // network/ack samples (~8s @30Hz)
const LOG_RING = 600;    // bounded chronological event log entries
const PROGRESSION_RING = 300; // bounded progression samples (2s cadence)

class Telemetry {
  constructor() {
    this.frameTimesMs = new Float32Array(FRAME_RING); // ms per frame, ring
    this.frameCount = 0;
    this.jankFrames = 0; // frames slower than 33ms total, monotonic
    // Input round-trip: send timestamp per seq (ms), ack latency samples (ms).
    this.inputSendTs = new Float64Array(SAMPLE_RING); // [seq % RING] = send ms (0 = unset)
    this.ackLatenciesMs = new Float32Array(SAMPLE_RING);
    this.ackCount = 0;
    // Snapshot cadence + viewport density.
    this.snapshotRecvMs = new Float64Array(SAMPLE_RING);
    this.snapshotEntities = new Uint16Array(SAMPLE_RING);
    this.snapshotCount = 0;
    this.lastSnapshotEntities = 0;
    this.lastInputSeqAcked = 0;
    // Experience counters (monotonic).
    this.audioEvents = {};      // cue name -> times triggered (at playCue entry)
    this.audioDropped = 0;      // playCue early-return (no ctx / suspended)
    this.audioUnlocked = false; // ctx reached "running" at least once
    this.eventsByType = {};     // server game event type -> count
    this.particlesSpawned = 0;
    this.floatingTextsSpawned = 0;
    this.shakes = 0;
    this.startMs = performance.now();
    // Round-capture telemetry: chronological events, sent actions,
    // progression samples, climate transitions, and experience counters.
    this.eventLog = [];          // bounded ring: { t, type, detail }
    this.actions = {
      primaryActionSent: 0, placeStructureSent: 0, abilitySent: 0,
      techPipSent: 0, evolutionSent: 0, bountySent: 0, emoteSent: 0,
      checkoutAttempts: 0, checkoutSuccess: 0,
    };
    this.progression = [];       // bounded: { t, level, xp, wood, ... }
    this.climateTransitions = []; // { t, from, to, carbon, temp }
    this.counters = {
      levelUps: 0, deaths: 0, respawns: 0, evolutionsChosen: 0,
      techPipsBought: 0, reconnects: 0, welcomes: 0,
    };
  }

  // -- Recording hooks (call sites keep their existing behavior) ----------

  /** One rAF frame; `dtMs` is the raw frame delta in milliseconds. */
  recordFrame(dtMs) {
    this.frameTimesMs[this.frameCount++ % FRAME_RING] = dtMs;
    if (dtMs > 33) this.jankFrames++;
  }

  /** One authoritative snapshot received; `entityCount` = viewport entities. */
  recordSnapshot(entityCount) {
    const i = this.snapshotCount % SAMPLE_RING;
    this.snapshotRecvMs[i] = performance.now();
    this.snapshotEntities[i] = entityCount;
    this.snapshotCount++;
    this.lastSnapshotEntities = entityCount;
  }

  /** Server acked our input up to `seq` (snapshot.last_input_seq). */
  noteAck(seq) {
    if (typeof seq !== "number" || seq <= this.lastInputSeqAcked) return;
    this.lastInputSeqAcked = seq;
    const sent = this.inputSendTs[seq % SAMPLE_RING];
    if (sent > 0) {
      this.ackLatenciesMs[this.ackCount++ % SAMPLE_RING] = performance.now() - sent;
    }
  }

  /** We just sent input packet `seq` over the WebSocket. */
  markInputSent(seq) {
    this.inputSendTs[seq % SAMPLE_RING] = performance.now();
  }

  /** A server game event arrived (floating_text, sound_cue, kill_feed, ...). */
  recordEvent(type) {
    this.eventsByType[type] = (this.eventsByType[type] || 0) + 1;
  }

  /** A procedural audio cue was requested (counted before the early-return). */
  recordAudioCue(cue) {
    this.audioEvents[cue] = (this.audioEvents[cue] || 0) + 1;
  }

  recordAudioDropped() { this.audioDropped++; }
  markAudioUnlocked() { this.audioUnlocked = true; }

  recordParticles(count) { this.particlesSpawned += count; }
  recordFloatingText() { this.floatingTextsSpawned++; }
  recordShake() { this.shakes++; }

  /** Append `{ t, type, detail }` to the bounded chronological event log. */
  recordLog(type, detail) {
    this.eventLog.push({ t: Number((performance.now() / 1000).toFixed(2)), type, detail });
    if (this.eventLog.length > LOG_RING) this.eventLog.splice(0, this.eventLog.length - LOG_RING);
  }

  /** Count a player action; `kind` must match an `actions` key when present. */
  recordAction(kind, detail) {
    if (kind in this.actions) this.actions[kind]++;
    this.recordLog("action", { kind, detail });
  }

  /** Append a progression sample to the bounded ring (cadence set by caller). */
  recordProgression(sample) {
    const s = { ...sample };
    s.t = Number((performance.now() / 1000).toFixed(2));
    this.progression.push(s);
    if (this.progression.length > PROGRESSION_RING) {
      this.progression.splice(0, this.progression.length - PROGRESSION_RING);
    }
  }

  /** Record one climate event transition with the meter values at switch time. */
  recordClimateTransition(from, to, carbon, temp) {
    this.climateTransitions.push({
      t: Number((performance.now() / 1000).toFixed(2)),
      from, to,
      carbon: carbon == null ? null : Math.round(carbon * 10) / 10,
      temp: temp == null ? null : Math.round(temp * 10) / 10,
    });
  }

  // -- Computed accessors (pure; allocate only on the stat call) ----------

  /** Frame pacing stats over the last FRAME_RING frames. */
  getFrameStats() {
    const n = Math.min(this.frameCount, FRAME_RING);
    const frames = [];
    for (let i = 0; i < FRAME_RING; i++) {
      const v = this.frameTimesMs[i];
      if (v > 0) frames.push(v);
    }
    if (!frames.length) {
      return { avgFps: 0, p95FrameMs: 0, maxFrameMs: 0, jankFramesOver33ms: this.jankFrames };
    }
    const mean = frames.reduce((a, b) => a + b, 0) / frames.length;
    const sorted = [...frames].sort((a, b) => a - b);
    const p95 = sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95))];
    return {
      avgFps: Math.round(1000 / mean),
      p95FrameMs: Math.round(p95 * 10) / 10,
      maxFrameMs: Math.round(sorted[sorted.length - 1] * 10) / 10,
      jankFramesOver33ms: this.jankFrames,
    };
  }

  /** Snapshot rate (Hz) over the sampled window. */
  snapshotHz() {
    const n = Math.min(this.snapshotCount, SAMPLE_RING);
    if (n < 2) return 0;
    const first = this.snapshotRecvMs[(this.snapshotCount - n) % SAMPLE_RING];
    const last = this.snapshotRecvMs[(this.snapshotCount - 1) % SAMPLE_RING];
    const span = last - first;
    return span > 0 ? Math.round(((n - 1) * 1000) / span) : 0;
  }

  /** Mean viewport entity count over the sampled window. */
  viewportDensity() {
    const n = Math.min(this.snapshotCount, SAMPLE_RING);
    if (n === 0) return 0;
    let sum = 0;
    for (let i = 0; i < n; i++) sum += this.snapshotEntities[(this.snapshotCount - n + i) % SAMPLE_RING];
    return Math.round((sum / n) * 10) / 10;
  }

  /** p95 of the recorded ack latencies, in ms (0 when no samples). */
  ackLatencyP95Ms() {
    const vals = [];
    for (let i = 0; i < SAMPLE_RING; i++) {
      const v = this.ackLatenciesMs[i];
      if (v > 0) vals.push(v);
    }
    if (!vals.length) return 0;
    const sorted = [...vals].sort((a, b) => a - b);
    return Math.round(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95))] * 10) / 10;
  }

  /** Full round summary: stats + counters + actions + logs (for deep audits). */
  roundSummary() {
    return {
      stats: this.stats(),
      counters: { ...this.counters },
      actions: { ...this.actions },
      eventLog: [...this.eventLog],
      progression: [...this.progression],
      climateTransitions: [...this.climateTransitions],
    };
  }

  /** Full one-shot experience snapshot for `page.evaluate`. */
  stats() {
    return {
      ...this.getFrameStats(),
      snapshotHz: this.snapshotHz(),
      snapshotCount: this.snapshotCount,
      lastSnapshotEntities: this.lastSnapshotEntities,
      viewportDensity: this.viewportDensity(),
      ackLatencyP95Ms: this.ackLatencyP95Ms(),
      ackCount: this.ackCount,
      audioEvents: { ...this.audioEvents },
      audioDropped: this.audioDropped,
      audioUnlocked: this.audioUnlocked,
      eventsByType: { ...this.eventsByType },
      particlesSpawned: this.particlesSpawned,
      floatingTextsSpawned: this.floatingTextsSpawned,
      shakes: this.shakes,
      sessionSecs: Math.round(((performance.now() - this.startMs) / 1000) * 10) / 10,
    };
  }
}

/** Single shared instance, hung off `window.__GT2.telemetry` in main.js. */
export const T = new Telemetry();
