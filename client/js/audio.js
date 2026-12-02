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
    this._step = 0;
    this._unlock();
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
    this.master = this.ctx.createGain();
    this.master.gain.value = 0.35;
    this.master.connect(this.ctx.destination);
  }

  _now() {
    return this.ctx ? this.ctx.currentTime : 0;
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
    o.connect(g).connect(this.master);
    o.start(start);
    o.stop(start + dur + 0.02);
  }

  _noise(start, dur, gain, filterFreq = 2000) {
    if (!this.ctx || !this.enabled) return;
    const len = Math.max(1, Math.floor(this.ctx.sampleRate * dur));
    const buf = this.ctx.createBuffer(1, len, this.ctx.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / len);
    const src = this.ctx.createBufferSource();
    src.buffer = buf;
    const f = this.ctx.createBiquadFilter();
    f.type = "lowpass";
    f.frequency.value = filterFreq;
    const g = this.ctx.createGain();
    g.gain.value = gain;
    src.connect(f).connect(g).connect(this.master);
    src.start(start);
  }

  /** Procedural cue dispatch: chop, plant, laser, upgrade, bounty, thunder, ability, evolve. */
  playCue(cue) {
    T.recordAudioCue(cue);
    if (!this.ctx || !this.enabled || this.ctx.state !== "running") { T.recordAudioDropped(); return; }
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
      case "evolve": // rising major arpeggio: C5 -> E5 -> G5 -> C6 shimmer
        this._osc("sine", 523.25, t, 0.5, 0.26, 1046.5);
        [659.25, 783.99, 1046.5, 1318.5].forEach((f, i) =>
          this._osc("triangle", f, t + 0.09 + i * 0.09, 0.35, 0.2));
        this._osc("sine", 2093.0, t + 0.45, 0.4, 0.1);
        break;
      default:
        break;
    }
  }

  /** Footstep loop while the local player moves (original footstep.mp3). */
  updateFootsteps(moving, sprint = false, dt = 0) {
    if (!this.enabled) return;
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
    if (this.master) this.master.gain.value = on ? 0.35 : 0;
  }
}
