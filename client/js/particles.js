// Pooled particle system: bursts, floating combat text, and screen shake.

import { T } from "./telemetry.js?v=5";

const POOL_SIZE = 512;
const PARTICLE_STYLES = {
  wood: { color: "#7c521d", gravity: 340, life: 0.7, size: 4 },
  leaf: { color: "#2e8b57", gravity: 60, life: 1.1, size: 3.5 },
  petal: { color: "#ffb7c5", gravity: 25, life: 1.6, size: 4 },
  tracer: { color: "#ffff00", gravity: 0, life: 0.25, size: 2.5 },
  acid: { color: "#a0ff2e", gravity: 480, life: 0.5, size: 3 },
  pollen: { color: "#f5e050", gravity: -20, life: 2.0, size: 2.5 },
  spark: { color: "#ffd700", gravity: 120, life: 0.9, size: 2 },
  smoke: { color: "#555555", gravity: -30, life: 1.4, size: 6 },
  // Firestorm embers: rise against gravity with a hard brightness flicker.
  ember: { color: "#ff5a1f", gravity: -70, life: 1.3, size: 3.5, flicker: true },
  // Acid rain drops: drawn as diagonal streaks along their velocity.
  rain: { color: "#a0ff2e", gravity: 300, life: 0.8, size: 2, streak: true },
};

export class ParticleSystem {
  constructor() {
    this.pool = [];
    for (let i = 0; i < POOL_SIZE; i++) {
      this.pool.push({ active: false, x: 0, y: 0, vx: 0, vy: 0, life: 0, maxLife: 1, style: null });
    }
    this.maxParticles = POOL_SIZE; // safety cap: never exceed the pool budget
    this.next = 0;
    this.texts = [];
    this.shockwaves = []; // Loop 4: level-up expanding glowing rings
    this.shakeTime = 0;
    this.shakeDuration = 0;
    this.shakeIntensity = 0;
  }

  _acquire() {
    // Ring allocation: overwrite the oldest slot when the pool saturates.
    for (let i = 0; i < POOL_SIZE; i++) {
      const p = this.pool[this.next];
      this.next = (this.next + 1) % POOL_SIZE;
      if (!p.active) return p;
    }
    return this.pool[this.next]; // reuse
  }

  _activeCount() {
    let n = 0;
    for (const p of this.pool) if (p.active) n++;
    return n;
  }

  /** Backwards-compatible burst: (x, y, kind, count, color, speed) plus an
   *  optional `scale` multiplier on particle size. Safety: `count` is clamped
   *  to the remaining `maxParticles` budget so one burst cannot flood the pool. */
  addBurst(x, y, kind = "wood", count = 8, color = null, speed = 160, scale = 1) {
    const style = PARTICLE_STYLES[kind] || PARTICLE_STYLES.spark;
    const budget = Math.max(0, this.maxParticles - this._activeCount());
    const n = Math.max(0, Math.min(Math.floor(count) || 0, budget));
    for (let i = 0; i < n; i++) {
      const p = this._acquire();
      const angle = (Math.PI * 2 * i) / count + Math.random() * 0.5;
      const mag = speed * (0.5 + Math.random() * 0.7);
      p.active = true;
      p.x = x;
      p.y = y;
      p.vx = Math.cos(angle) * mag;
      p.vy = Math.sin(angle) * mag;
      p.maxLife = style.life * (0.8 + Math.random() * 0.4);
      p.life = p.maxLife;
      p.style = { ...style, color: color || style.color, size: style.size * (0.7 + Math.random() * 0.6) * scale };
    }
    T.recordParticles(n);
  }

  /** Diagonal rain streaks falling top-left -> bottom-right (screen-space direction). */
  addRain(x, y, count = 1) {
    const style = PARTICLE_STYLES.rain;
    const budget = Math.max(0, this.maxParticles - this._activeCount());
    const n = Math.max(0, Math.min(Math.floor(count) || 0, budget));
    for (let i = 0; i < n; i++) {
      const p = this._acquire();
      p.active = true; p.x = x; p.y = y;
      p.vx = 90 * (0.8 + Math.random() * 0.4);
      p.vy = 300 * (0.8 + Math.random() * 0.4);
      p.maxLife = style.life * (0.8 + Math.random() * 0.4);
      p.life = p.maxLife;
      p.style = { ...style, size: style.size * (0.7 + Math.random() * 0.6) };
    }
    T.recordParticles(n);
  }

  /** Loop 4: crisp expanding glowing ring that fades out smoothly
   *  (level-up shockwave; also usable for any radial burst tell). */
  addShockwave(x, y, color = "#ffd700", maxRadius = 140, duration = 0.6) {
    if (this.shockwaves.length > 8) this.shockwaves.shift(); // rate cap
    this.shockwaves.push({ x, y, color, maxRadius, life: duration, maxLife: duration });
  }

  /** Level-up ring: gold shockwave centered on the evolving Sprout. */
  triggerLevelUpRing(x, y) {
    this.addShockwave(x, y, "#ffd700", 160, 0.7);
  }

  addFloatingText(x, y, text, color = "#ffffff") {
    this.texts.push({ x, y, text, color, life: 1.0, maxLife: 1.0 });
    if (this.texts.length > 48) this.texts.shift();
    T.recordFloatingText();
  }

  triggerShake(intensity = 6, duration = 0.25) {
    T.recordShake();
    if (intensity >= this.shakeIntensity || this.shakeTime <= 0) {
      this.shakeIntensity = intensity;
      this.shakeDuration = duration;
      this.shakeTime = duration;
    }
  }

  update(dt) {
    for (const p of this.pool) {
      if (!p.active) continue;
      p.life -= dt;
      if (p.life <= 0) { p.active = false; continue; }
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      if (p.style) p.vy += p.style.gravity * dt;
      p.vx *= 1 - 2.0 * dt;
      // Rising embers wander laterally so the firestorm flickers naturally.
      if (p.style?.flicker) p.vx += Math.sin(p.life * 18 + p.y * 0.05) * 6 * dt;
    }
    for (let i = this.texts.length - 1; i >= 0; i--) {
      const t = this.texts[i];
      t.life -= dt;
      t.y -= 34 * dt;
      if (t.life <= 0) this.texts.splice(i, 1);
    }
    for (let i = this.shockwaves.length - 1; i >= 0; i--) {
      this.shockwaves[i].life -= dt;
      if (this.shockwaves[i].life <= 0) this.shockwaves.splice(i, 1);
    }
    if (this.shakeTime > 0) this.shakeTime -= dt;
  }

  shakeOffset() {
    if (this.shakeTime <= 0) return { x: 0, y: 0 };
    const decay = this.shakeTime / Math.max(0.001, this.shakeDuration);
    const amp = this.shakeIntensity * decay;
    return {
      x: (Math.random() * 2 - 1) * amp,
      y: (Math.random() * 2 - 1) * amp,
    };
  }

  /** Draw all particles/texts in world space; `ctx` transform is already camera-applied. */
  draw(ctx) {
    for (const sw of this.shockwaves) { // Loop 4: shockwave rings
      const q = 1 - sw.life / sw.maxLife;            // progress 0..1
      const ease = 1 - (1 - q) * (1 - q);            // ease-out expansion
      const r = 10 + (sw.maxRadius - 10) * ease;
      const alpha = sw.life / sw.maxLife;            // smooth fade-out
      ctx.globalAlpha = alpha;
      ctx.strokeStyle = sw.color;
      ctx.shadowColor = sw.color; ctx.shadowBlur = 10 * alpha;
      ctx.lineWidth = 1 + 4 * alpha;                 // crisp ring, thinning as it fades
      ctx.beginPath(); ctx.arc(sw.x, sw.y, r, 0, 6.284); ctx.stroke();
      ctx.shadowBlur = 0;
    }
    ctx.globalAlpha = 1;
    for (const p of this.pool) {
      if (!p.active || !p.style) continue;
      const alpha = Math.max(0, p.life / p.maxLife);
      if (p.style.flicker) { // ember brightness flicker
        ctx.globalAlpha = Math.max(0, Math.min(1, alpha * (0.55 + 0.45 * Math.sin(p.life * 30 + p.x * 0.1))));
        ctx.shadowColor = p.style.color; ctx.shadowBlur = 6;
      } else ctx.globalAlpha = alpha;
      ctx.fillStyle = p.style.color;
      if (p.style.streak) { // rain: line segment along the velocity vector
        const len = 10;
        const sp = Math.max(1, Math.hypot(p.vx, p.vy));
        const nx = p.vx / sp, ny = p.vy / sp;
        ctx.strokeStyle = p.style.color; ctx.lineWidth = p.style.size;
        ctx.beginPath(); ctx.moveTo(p.x, p.y); ctx.lineTo(p.x - nx * len, p.y - ny * len); ctx.stroke();
      } else {
        const s = p.style.size * (0.5 + 0.5 * alpha);
        ctx.fillRect(p.x - s / 2, p.y - s / 2, s, s);
      }
      ctx.shadowBlur = 0;
    }
    ctx.globalAlpha = 1;
    ctx.textAlign = "center";
    ctx.font = "bold 14px 'Segoe UI', sans-serif";
    for (const t of this.texts) {
      const alpha = Math.min(1, t.life / t.maxLife);
      const tNorm = t.life / t.maxLife;
      const scale = tNorm > 0.82 ? 1 + (tNorm - 0.82) * 2.2 : 1; // pop-in punch
      ctx.globalAlpha = alpha;
      ctx.save(); ctx.translate(t.x, t.y - 40); ctx.scale(scale, scale);
      ctx.strokeStyle = "rgba(0,0,0,0.7)";
      ctx.lineWidth = 3;
      ctx.strokeText(t.text, 0, 0);
      ctx.fillStyle = t.color;
      ctx.fillText(t.text, 0, 0);
      ctx.restore();
    }
    ctx.globalAlpha = 1;
  }

  clear() {
    for (const p of this.pool) p.active = false;
    this.texts.length = 0;
    this.shockwaves.length = 0;
    this.shakeTime = 0;
  }
}
