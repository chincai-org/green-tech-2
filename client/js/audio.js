// Hybrid audio engine: legacy footstep.mp3 + procedural WebAudio synthesis.
// Handles browser autoplay policy by deferring AudioContext resume to the
// first user gesture.

import { T } from "./telemetry.js?v=5";

export class AudioEngine {
  constructor() {
    this.ctx = null;
    this.master = null;
    this.enabled = true;
    this.footstep = new Audio("assets/audio/footstep.mp3");
    this.footstep.loop = false;
    this.footstep.volume = 0.25;
    this.footstepTimer = 0;
    this.ambient = null;
    this.ambientNodes = null;
    this._noiseBuf = null;
    this._step = 0;
    this.ducked = false; // one master-gain duck at a time (04 §4.5.2)
    // Spatial listener position (world units) for distance/pan attenuation.
    this.listenerX = 0;
    this.listenerY = 0;
    this._spatialOut = null; // temporary cue-local gain/pan chain while playCue runs
    // Persisted mute toggle (Loop 8): "1" = muted, anything else = audible.
    this.muted = false;
    try { this.muted = localStorage.getItem("gt2_muted") === "1"; } catch (_) { /* storage blocked */ }
    this._unlock();
  }

  isMuted() {
    return !!this.muted;
  }

  /** Persisted mute toggle: silences cues, footsteps and the ambient pad.
   *  Telemetry (T.recordAudioCue) still fires so playtest traces stay honest. */
  setMuted(muted) {
    this.muted = !!muted;
    try { localStorage.setItem("gt2_muted", this.muted ? "1" : "0"); } catch (_) { /* storage blocked */ }
    if (this.master) this.master.gain.value = this.muted ? 0 : (this.enabled ? 0.35 : 0);
    if (this.muted) { try { this.footstep.pause(); } catch (_) { /* not playing */ } }
  }

  _unlock() {
    const start = () => {
      if (!this.ctx) this._initCtx();
      if (this.ctx && this.ctx.state === "suspended")
        this.ctx.resume().then(() => T.markAudioUnlocked()).catch(() => {});
      if (this.ctx && this.ctx.state === "running") T.markAudioUnlocked();
      this._startAmbient();
    };
    window.addEventListener("pointerdown", start, { once: true });
    window.addEventListener("keydown", start, { once: true });
    // Try immediately; headless tests may already have audio allowed.
    try { start(); } catch (_) { /* autoplay blocked until gesture */ }
  }

  _initCtx() {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    this.ctx = new AC();
    // Master compressor: overlapping turret/boss/chop cues never clip.
    this.compressor = this.ctx.createDynamicsCompressor();
    this.compressor.threshold.value = -14;
    this.compressor.ratio.value = 6;
    this.master = this.ctx.createGain();
    this.master.gain.value = 0.35;
    this.master.connect(this.compressor);
    this.compressor.connect(this.ctx.destination);
  }

  /** Lazily pre-baked 0.5s white-noise buffer, reused by every noise cue. */
  _noiseBuffer() {
    if (this._noiseBuf) return this._noiseBuf;
    const len = Math.max(1, Math.floor(this.ctx.sampleRate * 0.5));
    const buf = this.ctx.createBuffer(1, len, this.ctx.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
    this._noiseBuf = buf;
    return buf;
  }

  _now() {
    return this.ctx ? this.ctx.currentTime : 0;
  }

  /** Update the world-space listener position used for cue panning/attenuation. */
  setListener(x, y) {
    this.listenerX = x;
    this.listenerY = y;
  }

  /** Loop 4 (09 Part II, Thread V ≥ 3): the Silent Choir's hidden key —
   *  while the listener stands inside MarshHollows (tx 156..256, ty 156..256
   *  of the 64-unit tile grid), war-banner audio is muted into peaceful
   *  quiet. Marsh bounds mirror the spec band; main.js calls this every
   *  frame right after setListener. */
  setMarshQuiet(quiet) {
    this.marshQuiet = !!quiet;
  }
  _inMarsh(x, y) {
    const tx = x / 64, ty = y / 64;
    return tx >= 156 && tx < 256 && ty >= 156 && ty < 256;
  }

  _osc(type, freq, start, dur, gain, freqEnd = null) {
    if (!this.ctx || !this.enabled) return;
    const o = this.ctx.createOscillator();
    const g = this.ctx.createGain();
    o.type = type;
    o.frequency.setValueAtTime(freq, start);
    if (freqEnd != null) o.frequency.exponentialRampToValueAtTime(Math.max(1, freqEnd), start + dur);
    g.gain.setValueAtTime(gain, start);
    g.gain.exponentialRampToValueAtTime(0.001, start + dur);
    o.connect(g).connect(this._spatialOut || this.master);
    o.start(start);
    o.stop(start + dur + 0.02);
  }

  _noise(start, dur, gain, filterFreq = 2000) {
    if (!this.ctx || !this.enabled) return;
    const src = this.ctx.createBufferSource();
    src.buffer = this._noiseBuffer();
    const f = this.ctx.createBiquadFilter();
    f.type = "lowpass";
    f.frequency.value = filterFreq;
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(gain, start);
    g.gain.exponentialRampToValueAtTime(0.001, start + dur);
    src.connect(f).connect(g).connect(this._spatialOut || this.master);
    // Random offset into the shared 0.5s buffer keeps each cue varied.
    const offset = Math.random() * Math.max(0, 0.5 - dur);
    src.start(start, offset, dur);
    src.stop(start + dur);
  }

  /** Bandpass noise variant (03 §6.6): metallic clang / lightning crackle —
   *  the lowpass-only `_noise` cannot do resonant sweeps. */
  _noiseBP(start, dur, gain, freq, q = 8, freqEnd = null) {
    if (!this.ctx || !this.enabled) return;
    const src = this.ctx.createBufferSource();
    src.buffer = this._noiseBuffer();
    const f = this.ctx.createBiquadFilter();
    f.type = "bandpass";
    f.Q.value = q;
    f.frequency.setValueAtTime(freq, start);
    if (freqEnd != null) f.frequency.exponentialRampToValueAtTime(Math.max(1, freqEnd), start + dur);
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(gain, start);
    g.gain.exponentialRampToValueAtTime(0.001, start + dur);
    src.connect(f).connect(g).connect(this._spatialOut || this.master);
    const offset = Math.random() * Math.max(0, 0.5 - dur);
    src.start(start, offset, dur);
    src.stop(start + dur);
  }

  /** Audio ducking (04 §4.5 discipline): master dips toward `floor` for
   *  `ms` (never below 0.20, never longer than 200 ms), then ramps back —
   *  the silence frames the next cue. No zipper noise (linear ramps). */
  duck(floor = 0.22, ms = 100) {
    if (!this.ctx || !this.master || !this.enabled) return;
    if (this.ducked) return; // one duck at a time; overlapping big hits coalesce
    this.ducked = true;
    const t = this._now();
    const clamped = Math.max(0.20, Math.min(0.35, floor));
    const dur = Math.min(0.2, Math.max(0.02, ms / 1000));
    this.master.gain.cancelScheduledValues(t);
    this.master.gain.setValueAtTime(this.master.gain.value, t);
    this.master.gain.linearRampToValueAtTime(clamped, t + dur * 0.3);
    this.master.gain.linearRampToValueAtTime(0.35, t + dur);
    setTimeout(() => { this.ducked = false; }, dur * 1000);
  }

  /** Procedural cue dispatch: chop, plant, laser, upgrade, bounty, thunder, ability,
   *  evolve, boss, turret, class abilities. Optional world-space (x, y) enables
   *  distance attenuation + stereo panning relative to the listener. */
  playCue(cue, x = null, y = null) {
    // Thread V (09 Part II): boss war-horn cues fall silent inside the marsh
    // (the drowned choir sings in one hidden key). Telemetry still records
    // the drop so playtest traces stay honest.
    if (cue === "boss_alert" && this.marshQuiet && this._inMarsh(this.listenerX, this.listenerY)) {
      T.recordAudioCue(cue);
      T.recordAudioDropped();
      return;
    }
    T.recordAudioCue(cue);
    if (this.muted) { T.recordAudioDropped(); return; }
    if (!this.ctx || !this.enabled || this.ctx.state !== "running") { T.recordAudioDropped(); return; }
    // Spatial routing: temporary GainNode(distance) -> StereoPanner(pan) -> master.
    if (x != null && y != null && Number.isFinite(x) && Number.isFinite(y)) {
      const NEAR_DIST = 200;
      const MAX_HEAR_DIST = 1450;
      const dist = Math.hypot(x - this.listenerX, y - this.listenerY);
      if (dist > MAX_HEAR_DIST) { T.recordAudioDropped(); return; } // out of earshot
      const t01 = Math.max(0, Math.min(1, (dist - NEAR_DIST) / (MAX_HEAR_DIST - NEAR_DIST)));
      const gainMul = Math.pow(1 - t01, 1.85);
      const pan = Math.max(-0.85, Math.min(0.85, (x - this.listenerX) / 680));
      const g = this.ctx.createGain();
      g.gain.value = gainMul;
      let tail = g;
      let panner = null;
      if (typeof this.ctx.createStereoPanner === "function") {
        panner = this.ctx.createStereoPanner();
        panner.pan.value = pan;
        g.connect(panner);
        tail = panner;
      }
      tail.connect(this.master);
      this._spatialOut = g;
      // Detach the temporary chain once every scheduled voice has finished.
      setTimeout(() => {
        try { g.disconnect(); if (panner) panner.disconnect(); } catch (_) { /* already gone */ }
      }, 2600);
    }
    const t = this._now();
    switch (cue) {
      case "chop":
        this._noise(t, 0.09, 0.5, 900);
        this._osc("square", 180, t, 0.08, 0.25, 90);
        break;
      case "plant":
        this._osc("triangle", 320, t, 0.18, 0.25, 640);
        this._osc("sine", 480, t + 0.1, 0.2, 0.2, 960);
        break;
      case "laser":
        this._osc("sawtooth", 1400, t, 0.12, 0.22, 300);
        this._osc("square", 900, t, 0.1, 0.12, 200);
        break;
      case "upgrade":
        [440, 554, 659, 880].forEach((f, i) =>
          this._osc("triangle", f, t + i * 0.08, 0.22, 0.22));
        break;
      case "bounty":
        this._osc("square", 660, t, 0.1, 0.2);
        this._osc("square", 990, t + 0.11, 0.16, 0.2);
        break;
      case "thunder":
        this._noise(t, 1.1, 0.7, 400);
        this._osc("sine", 60, t, 0.9, 0.3, 30);
        break;
      case "ability":
        this._osc("sawtooth", 220, t, 0.35, 0.25, 880);
        this._osc("triangle", 330, t + 0.05, 0.3, 0.18, 1320);
        break;
      case "hurt":
        this._osc("square", 200, t, 0.12, 0.25, 80);
        break;
      case "lucky":
        [1046.5, 1318.5, 1568.0].forEach((f, i) => this._osc("sine", f, t + i * 0.07, 0.3, 0.22)); // C6 -> E6 -> G6
        break;
      case "frenzy":
        [1046.5, 1318.5, 1568.0].forEach((f, i) => this._osc("sine", f, t + i * 0.07, 0.3, 0.22)); // C6 -> E6 -> G6
        break;
      case "evolve": // rising major-9th arpeggio: C5 -> E5 -> G5 -> B5 -> D6 shimmer
        [523.25, 659.25, 783.99, 987.77, 1174.66].forEach((f, i) =>
          this._osc("triangle", f, t + i * 0.08, 0.35, 0.2));
        this._osc("sine", 523.25, t, 0.5, 0.24, 1046.5);
        this._osc("sine", 2093.0, t + 0.45, 0.4, 0.1);
        break;
      case "level_up": // bright ascending 4-note arpeggio: C5 -> E5 -> G5 -> C6
        [523.25, 659.25, 783.99, 1046.5].forEach((f, i) =>
          this._osc("triangle", f, t + i * 0.09, 0.28, 0.24));
        this._osc("sine", 2093.0, t + 0.30, 0.35, 0.09); // sparkle tail on the octave
        break;
      case "crit": // crisp high-pitched sparkle chime
        [2637.0, 3520.0, 4186.0].forEach((f, i) =>
          this._osc("sine", f, t + i * 0.03, 0.18, 0.16, f * 0.8));
        this._noiseBP(t, 0.06, 0.25, 6000, 12, 3000);
        break;
      case "boss_alert": // deep dramatic low-brass warning chord
        [65.41, 82.41, 98.0, 130.81].forEach((f, i) => {
          this._osc("sawtooth", f, t, 0.85, 0.26 - i * 0.03, f * 0.98);
          this._osc("square", f / 2, t, 0.85, 0.14, f * 0.49);
        });
        this._osc("sine", 32.7, t, 0.9, 0.34, 30);
        this.duck(0.22, 200);
        break;
      case "streak": // triumphant 3-note fanfare: C5 -> E5 -> G5 (held)
        [523.25, 659.25, 783.99].forEach((f, i) => {
          const dur = i === 2 ? 0.55 : 0.22;
          this._osc("sawtooth", f, t + i * 0.12, dur, 0.16);
          this._osc("triangle", f, t + i * 0.12, dur, 0.2);
        });
        this._osc("sine", 1567.98, t + 0.30, 0.4, 0.08); // G6 shine on the final note
        break;
      case "boss": // low pulsing warning horn
        for (let i = 0; i < 3; i++) {
          const p = t + i * 0.42;
          this._osc("sawtooth", 82, p, 0.3, 0.34, 74);
          this._osc("sine", 41, p, 0.32, 0.3, 37);
        }
        break;
      case "turret": // short crisp plasma zap
        this._osc("sawtooth", 2600, t, 0.06, 0.2, 400);
        this._osc("square", 1600, t, 0.05, 0.1, 600);
        this._noise(t, 0.03, 0.12, 4000);
        break;
      // -- Living-world cues (03 §6.6 / 04 §4.5; all procedural, C8) -------
      case "parry": // metallic clang + deflection whoosh + return ping
        this._noiseBP(t, 0.06, 0.55, 2600, 14);
        this._noiseBP(t + 0.02, 0.10, 0.30, 3600, 18);
        this._osc("square", 1450, t, 0.12, 0.20, 1420);
        this._noiseBP(t + 0.06, 0.28, 0.40, 500, 2.5, 3200);
        this._osc("sine", 880, t + 0.10, 0.14, 0.14, 1244.5);
        this.duck(0.22, 80);
        break;
      case "knock_surf": // Doppler wind-rush pass-by
        this._noiseBP(t, 0.40, 0.50, 2200, 3, 400);
        this._noise(t, 0.35, 0.35, 700);
        this._osc("sine", 160, t, 0.20, 0.30, 70);
        this._osc("triangle", 2400, t + 0.25, 0.12, 0.08, 900);
        break;
      case "chain": // staggered crackle ticks + pitch-stepped saw ladder
        for (let i = 0; i < 3; i++) this._noiseBP(t + i * 0.03, 0.05, 0.45 - i * 0.1, 5200 - i * 1400, 16);
        [1800, 1350, 1012].forEach((f, i) => this._osc("sawtooth", f, t + i * 0.09, 0.09, 0.16, f * 0.6));
        this._osc("sine", 90, t, 0.16, 0.28, 45);
        break;
      case "domino": // creak telegraph + heavy impact
        this._noiseBP(t, 0.12, 0.30, 700, 6, 400);
        this._osc("square", 120, t, 0.10, 0.15, 90);
        this._noise(t + 0.15, 0.25, 0.60, 500);
        this._osc("sine", 70, t + 0.15, 0.30, 0.40, 34);
        this._noiseBP(t + 0.17, 0.08, 0.30, 2000, 4);
        break;
      case "boss_bark": // low boss-theatre bark pulse
        this._osc("sawtooth", 82, t, 0.3, 0.30, 74);
        this._osc("sine", 41, t, 0.32, 0.26, 37);
        this.duck(0.20, 200);
        break;
      case "cryptid": // Sirin motif: two falling minor thirds
        this._osc("triangle", 440, t, 0.30, 0.12, 415.3);
        this._osc("triangle", 523.25, t + 0.35, 0.40, 0.10, 493.88);
        break;
      case "almanac": // Slavic minor-to-major discovery resolve
        [293.66, 349.23, 440].forEach((f, i) => this._osc("triangle", f, t + i * 0.09, 0.28, 0.18));
        this._osc("triangle", 369.99, t + 0.30, 0.22, 0.14);
        [587.33, 739.99, 880].forEach((f, i) => this._osc("triangle", f, t + 0.42 + i * 0.05, 0.34, 0.20));
        this._osc("sine", 1174.66, t + 0.72, 0.40, 0.09);
        this._noiseBP(t + 0.42, 0.06, 0.06, 6000, 12);
        break;
      case "hybrid": // private whisper: D2 pedal + falling triangle
        this._osc("sine", 146.83, t, 1.2, 0.14);
        this._osc("triangle", 440, t, 0.6, 0.08, 369.99);
        break;
      case "combo_rank": // soft badge chime
        this._osc("sine", 660, t, 0.12, 0.10, 880);
        break;
      case "sss": // ascension fanfare: stacked rising fifths + shimmer
        [146.83, 220, 293.66, 440, 587.33].forEach((f, i) => {
          this._osc("sawtooth", f, t + i * 0.09, 0.30, 0.18);
          this._osc("triangle", f * 2, t + i * 0.09, 0.24, 0.12);
        });
        this._noiseBP(t + 0.45, 0.08, 0.20, 7000, 10);
        this._osc("sine", 2349.3, t + 0.45, 0.50, 0.10);
        this._osc("sine", 73.42, t, 0.80, 0.32, 58.27);
        this.duck(0.35, 150);
        break;
      case "relic": // rarity-tuned pickup arpeggio
        [440, 554, 659, 880].forEach((f, i) => this._osc("triangle", f * 1.5, t + i * 0.07, 0.25, 0.18));
        break;
      case "relic_drop":
        this._osc("triangle", 392, t, 0.18, 0.20, 261.63);
        this._noise(t, 0.08, 0.18, 1200);
        break;
      // -- Class-evolution ability cues (crisp, distinct synth identities) --
      case "thorn_lance": // organic whoosh + trailing chime
        this._noiseBP(t, 0.18, 0.45, 2600, 2.5, 500);
        this._osc("triangle", 240, t, 0.16, 0.22, 720);
        this._noiseBP(t + 0.02, 0.05, 0.2, 6000, 10);
        this._osc("sine", 1318.5, t + 0.14, 0.22, 0.16, 1567.98);
        break;
      case "arc_bolt": // electric zap + sputtering crackle
        this._osc("sawtooth", 3200, t, 0.08, 0.24, 200);
        this._osc("square", 1800, t + 0.02, 0.06, 0.12, 900);
        for (let i = 0; i < 3; i++)
          this._noiseBP(t + 0.05 + i * 0.03, 0.04, 0.30 - i * 0.08, 5200 - i * 1200, 16);
        break;
      case "chakram": { // fast spinning blade whirr: detune-LFO'd saw + airy band noise
        const out = this._spatialOut || this.master;
        const o = this.ctx.createOscillator();
        o.type = "sawtooth";
        o.frequency.setValueAtTime(520, t);
        const lfo = this.ctx.createOscillator();
        lfo.frequency.value = 34; // spin rate
        const lfoG = this.ctx.createGain();
        lfoG.gain.value = 260;
        lfo.connect(lfoG).connect(o.frequency);
        const g = this.ctx.createGain();
        g.gain.setValueAtTime(0.22, t);
        g.gain.linearRampToValueAtTime(0.22, t + 0.24);
        g.gain.exponentialRampToValueAtTime(0.001, t + 0.45);
        o.connect(g).connect(out);
        o.start(t); o.stop(t + 0.5);
        lfo.start(t); lfo.stop(t + 0.5);
        this._noiseBP(t, 0.4, 0.2, 3000, 4, 900);
        break;
      }
      case "scorch": // fiery burst + lingering sizzle
        this._noise(t, 0.3, 0.5, 900);
        this._osc("sawtooth", 160, t, 0.2, 0.15, 70);
        this._noiseBP(t + 0.05, 0.45, 0.3, 3600, 6, 1200);
        break;
      case "slam": // deep bass thud + expanding shockwave
        this._osc("sine", 60, t, 0.4, 0.5, 28);
        this._noise(t, 0.12, 0.5, 500);
        this._noiseBP(t + 0.05, 0.35, 0.35, 300, 2, 2400);
        this.duck(0.22, 120);
        break;
      case "power_core": // bright ascending power-up arpeggio + sparkle
        [523.25, 659.25, 783.99, 1046.5, 1318.5].forEach((f, i) =>
          this._osc("triangle", f, t + i * 0.07, 0.24, 0.22));
        this._osc("sine", 2093.0, t + 0.40, 0.5, 0.12);
        this._noiseBP(t + 0.35, 0.08, 0.18, 7000, 12);
        break;
      default:
        break;
    }
    this._spatialOut = null;
  }

  /** Footstep loop while the local player moves (original footstep.mp3). */
  updateFootsteps(moving, sprint = false, dt = 0) {
    if (!this.enabled || this.muted) return;
    if (!moving) { this.footstepTimer = 0; return; }
    this.footstepTimer -= dt;
    if (this.footstepTimer <= 0) {
      this.footstepTimer = sprint ? 0.24 : 0.36;
      this._step = (this._step + 1) % 2;
      try {
        this.footstep.currentTime = 0;
        this.footstep.volume = sprint ? 0.32 : 0.22;
        this.footstep.play().then(() => T.recordAudioCue("footstep")).catch(() => {});
      } catch (_) { /* missing/blocked audio */ }
    }
  }

  /** Gentle ambient eco-synth pad: two detuned sines + slow LFO filter. */
  _startAmbient() {
    if (!this.ctx || this.ambient || !this.enabled) return;
    const t = this._now();
    const g = this.ctx.createGain();
    g.gain.value = 0;
    g.gain.linearRampToValueAtTime(0.05, t + 3);
    const o1 = this.ctx.createOscillator();
    o1.type = "sine";
    o1.frequency.value = 174; // F3
    const o2 = this.ctx.createOscillator();
    o2.type = "sine";
    o2.frequency.value = 261.6; // C4
    o2.detune.value = 4;
    const lfo = this.ctx.createOscillator();
    lfo.frequency.value = 0.08;
    const lfoGain = this.ctx.createGain();
    lfoGain.gain.value = 60;
    lfo.connect(lfoGain).connect(o1.frequency);
    o1.connect(g);
    o2.connect(g);
    g.connect(this.master);
    o1.start(t);
    o2.start(t);
    lfo.start(t);
    this.ambient = g;
    this.ambientNodes = { o1, o2, lfo };
  }

  setEnabled(on) {
    this.enabled = !!on;
    if (this.master) this.master.gain.value = (on && !this.muted) ? 0.35 : 0;
  }
}
