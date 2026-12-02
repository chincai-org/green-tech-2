// Living-world HUD trio (04 §4.1–§4.3): the Eco-Combo badge (#combo-badge,
// hidden below rank B — casual invisibility G7), the Active Relic slot
// (#relic-slot with Drop G / Break-Bargain), the discovery toast
// (#discovery-toast, non-blocking queue), and the hybrid-offer whisper
// banner (03 §4.2). All zero-overlap with the 9 protected HUD elements.

import { RELICS, HYBRIDS } from "./almanac.js?v=5";

const el = (id) => document.getElementById(id);
const COMBO_RANKS = ["D", "C", "B", "A", "S", "Sss"]; // wire ComboRank names

/** Wire enum -> { index, letter } ; null/unknown => sub-B invisible. */
export function comboRankInfo(rank) {
  const idx = COMBO_RANKS.indexOf(String(rank ?? ""));
  return idx >= 2 ? { index: idx, letter: COMBO_RANKS[idx] } : null;
}

// -- §4.1 Eco-Combo Badge ---------------------------------------------------
export class ComboBadge {
  constructor({ onCue } = {}) {
    this.onCue = onCue;
    this.root = el("combo-badge");
    this.rankEl = el("combo-rank");
    this.multEl = el("combo-mult");
    this.timerEl = el("combo-timer-fill");
    this._shownRank = null;
  }

  /** Per-frame update from SelfHudState (snapshot-direct, no interpolation
   *  guessing): rank B+ shows the badge; the 2px drain bar tracks the
   *  6.0 s chain window; sub-B hides it fully (visibility:hidden box). */
  update(selfState) {
    if (!this.root || !selfState) return;
    const info = comboRankInfo(selfState.combo_rank);
    const window = Math.max(0, Math.min(6, selfState.combo_window_secs ?? 0));
    if (!info) {
      // Rank decay to sub-B / window expiry: fade out, keep the box reserved.
      if (this._shownRank != null) { this.root.classList.add("veiled"); this.root.classList.remove("visible"); this._shownRank = null; }
      return;
    }
    const first = this._shownRank == null;
    const upgraded = this._shownRank != null && info.index > this._shownRank;
    this._shownRank = info.index;
    // Rebuild the rank class atomically; keep `visible` for the transition.
    for (const r of ["B", "A", "S", "Sss"]) this.root.classList.remove(`rank-${r}`);
    this.root.classList.remove("veiled", "expiring");
    this.root.classList.add("visible", `rank-${info.letter}`);
    this.rankEl.textContent = info.letter;
    const mult = selfState.combo_multiplier ?? 1;
    this.multEl.textContent = `×${mult.toFixed(2)}`;
    this.timerEl.style.width = `${((window / 6) * 100).toFixed(1)}%`;
    if (upgraded || (first && info.index > 2)) {
      // Rank-up: replay the slide with a rank-tinted flash + soft chime.
      this.root.classList.remove("rankup");
      void this.root.offsetWidth; // restart the CSS animation
      this.root.classList.add("rankup");
      this.onCue?.(info.index >= 5 ? "sss" : "combo_rank");
    }
    if (window <= 0.6) this.root.classList.add("expiring");
  }

  /** True while the badge is displayed (rank >= B). */
  isVisible() { return this._shownRank != null; }
}

// -- §4.2 Active Relic Slot --------------------------------------------------
export class RelicSlot {
  constructor({ onDrop, onBreakBargain } = {}) {
    this.onDrop = onDrop;
    this.onBreakBargain = onBreakBargain;
    this.root = el("relic-slot");
    this.iconEl = el("relic-icon");
    this.chargesEl = el("relic-charges");
    this.sweepEl = el("relic-sweep");
    this._relic = null;
    this._holdTimer = null;
    if (this.root) {
      this.root.addEventListener("click", (e) => { e.stopPropagation(); this._tap(); });
      this.root.addEventListener("mousedown", () => this._holdStart());
      this.root.addEventListener("mouseup", () => this._holdEnd());
      this.root.addEventListener("mouseleave", () => this._holdEnd());
    }
  }

  /** Per-frame from SelfHudState: shows the equipped relic (1-slot), rarity
   *  glow, cursed red-thread tell, Lightning-Jar charge pips, and the
   *  Break-Bargain conic sweep while the server roots the channel. */
  update(selfState) {
    if (!this.root || !selfState) return;
    const relic = selfState.relic ?? null;
    if (relic !== this._relic) {
      this._relic = relic;
      this._paint();
    }
    const charges = selfState.relic_charges ?? 0;
    const text = this._relic === "LightningJar" ? "⚡".repeat(Math.max(0, Math.min(3, charges))) : "";
    if (this.chargesEl && this.chargesEl.textContent !== text) this.chargesEl.textContent = text;
    // Break-Bargain channel: rooted => server-side 2.0s sweep.
    if (this.sweepEl) {
      const pct = selfState.rooted && this._relic && RELICS[this._relic]?.cursed ? 100 : 0;
      this.sweepEl.style.setProperty("--sweep", `${pct * 3.6}deg`);
    }
  }

  _paint() {
    if (!this.root || !this.iconEl) return;
    if (!this._relic) {
      this.root.classList.remove("visible", "cursed", "rarity-Rare", "rarity-Epic", "rarity-Legendary");
      this.iconEl.innerHTML = "";
      this.root.dataset.tip = "";
      return;
    }
    const meta = RELICS[this._relic];
    this.root.classList.add("visible");
    this.root.classList.toggle("cursed", !!meta?.cursed);
    this.root.classList.remove("rarity-Rare", "rarity-Epic", "rarity-Legendary");
    if (meta?.rarity) this.root.classList.add(`rarity-${meta.rarity}`);
    this.iconEl.innerHTML = this._relicSvg(this._relic, meta);
    const price = meta?.cursed ? "\n⚠ Cursed — Break: hold Q/G 2.0s" : "\nDrop: tap Q/G";
    this.root.dataset.tip = meta ? `${meta.name}\n${meta.quip}${price}` : "";
  }

  /** Compact procedural SVG silhouette per relic (03 §6.2 geometry family). */
  _relicSvg(relic, meta) {
    const accent = meta?.accent ?? "#4a7c2f";
    const a = accent;
    const shapes = {
      HollowNeedle: `<line x1="12" y1="20" x2="12" y2="4" stroke="#c0c0c0" stroke-width="1.5"/><ellipse cx="12" cy="12" rx="8" ry="10" stroke="#6e3b1f" stroke-width="1.5" fill="none"/><ellipse cx="12" cy="19" rx="2" ry="3" stroke="#c0c0c0" fill="none"/>`,
      FirebirdFeather: `<line x1="12" y1="21" x2="12" y2="8" stroke="#8a5a2b" stroke-width="2.5"/><path d="M12 8 Q 7 6 12 3 Q 17 6 12 8" fill="${a}"/><line x1="12" y1="18" x2="12" y2="6" stroke="#ffd700" stroke-width="1"/>`,
      LeshyCompass: `<circle cx="12" cy="12" r="7" fill="rgba(20,32,24,0.9)" stroke="#daa520" stroke-width="2"/><line x1="12" y1="12" x2="16" y2="6" stroke="#ffd700" stroke-width="1.5"/>`,
      EchoingAcorn: `<ellipse cx="12" cy="15" rx="5" ry="6" fill="#8a5a2b"/><path d="M7 10 A 5 5 0 0 1 17 10 Z" fill="#4a7c2f"/>`,
      WitchToll: `<circle cx="12" cy="12" r="6" stroke="${a}" stroke-width="2" fill="none"/><circle cx="12" cy="12" r="2" fill="#ffd700"/>`,
      HourglassBark: `<path d="M7 5 L17 5 L12 12 Z" fill="rgba(74,55,40,0.85)" stroke="#4a3728"/><path d="M7 19 L17 19 L12 12 Z" fill="rgba(74,55,40,0.85)" stroke="#4a3728"/>`,
      BottledAcidCloud: `<rect x="9" y="7" width="6" height="12" rx="2" fill="rgba(124,252,0,0.2)" stroke="#9ad14a" stroke-width="1.5"/><rect x="10" y="4" width="4" height="3" fill="#8a5a2b"/>`,
      ChainsawTooth: `<rect x="6" y="10" width="12" height="6" rx="2" fill="#808080"/><line x1="9" y1="16" x2="9" y2="21" stroke="#808080" stroke-width="3"/><line x1="15" y1="16" x2="15" y2="21" stroke="#808080" stroke-width="3"/><line x1="12" y1="10" x2="12" y2="15" stroke="#6e3b1f" stroke-width="1.5"/>`,
      SingingBirchBark: `<rect x="5" y="7" width="14" height="12" rx="2" fill="#e8f0e6"/><rect x="8" y="10" width="2" height="1" fill="#3a3a3a"/><rect x="8" y="13" width="2" height="1" fill="#3a3a3a"/><rect x="8" y="16" width="2" height="1" fill="#3a3a3a"/>`,
      UpsideDownAcorn: `<ellipse cx="12" cy="10" rx="5" ry="6" fill="#8a5a2b"/><path d="M7 17 A 5 5 0 0 0 17 17 Z" fill="#9acd32"/>`,
      LightningJar: `<rect x="8" y="7" width="8" height="11" rx="2" fill="rgba(207,232,255,0.25)" stroke="#cfe8ff" stroke-width="1.5"/><path d="M10 13 L11.5 11 L10.5 10" stroke="#ffffff" stroke-width="1" fill="none"/><path d="M12 15 L13.5 13 L12.5 12" stroke="#ffffff" stroke-width="1" fill="none"/>`,
      VodyanoyMirror: `<circle cx="12" cy="9" r="5" fill="rgba(127,212,217,0.35)" stroke="#7fd4d9" stroke-width="2"/><line x1="12" y1="14" x2="12" y2="20" stroke="#8a5a2b" stroke-width="2"/>`,
      YagaStupa: `<path d="M6 14 A 6 6 0 0 0 18 14 Z" fill="#8a5a2b" stroke="#5a3a1a" stroke-width="1.5"/><line x1="14" y1="6" x2="11" y2="13" stroke="#d4a373" stroke-width="2.5" stroke-linecap="round"/>`,
      HearthDebt: `<circle cx="12" cy="13" r="5" fill="#ff4500"/><circle cx="12" cy="13" r="2" fill="#ffe4b3"/><path d="M8 20 A 4 4 0 0 1 16 20" stroke="#808080" stroke-width="1.5" fill="none"/>`,
      SilkRibbon: `<path d="M12 10 Q 6 5 8 11 Q 11 13 12 10" fill="rgba(127,212,217,0.6)" stroke="#7fd4d9" stroke-width="1.5"/><path d="M12 10 Q 18 5 16 11 Q 13 13 12 10" fill="rgba(127,212,217,0.6)" stroke="#7fd4d9" stroke-width="1.5"/>`,
      MidnightFern: `<line x1="12" y1="21" x2="12" y2="7" stroke="#1a1424" stroke-width="2"/><path d="M12 10 Q 8 9 7 11 M12 13 Q 8 12 7 14 M12 16 Q 16 15 17 17 M12 19 Q 16 18 17 20" stroke="#5d2a6b" stroke-width="1.5" fill="none"/><circle cx="12" cy="6" r="1" fill="#ffd700"/>`,
    };
    return `<svg viewBox="0 0 24 24"><rect x="1" y="1" width="22" height="22" rx="5" fill="rgba(20,32,24,0.85)" stroke="${a}" stroke-width="1.5"/>${shapes[relic] ?? `<circle cx="12" cy="12" r="5" fill="${a}"/>`}</svg>`;
  }

  /** G-key tap: drop a non-cursed relic (cursed rejects server-side). */
  _tap() { this.onDrop?.(); }
  /** G-key / mouse hold: after 2.0 s on a cursed relic, break the bargain. */
  _holdStart() {
    if (!this._relic || !RELICS[this._relic]?.cursed) return;
    this._holdTimer = setTimeout(() => { this._holdTimer = null; this.onBreakBargain?.(); }, 2000);
  }
  _holdEnd() { if (this._holdTimer) { clearTimeout(this._holdTimer); this._holdTimer = null; } }

  /** True while the G hold is arming a Break-Bargain (main.js key path). */
  holdActive() { return this._holdTimer != null; }
}

// -- §4.3 Discovery / Boss-bark toast ----------------------------------------
// Queue (max 3, overflow dropped), wall-clock timer, pointer-events none.
export class DiscoveryToast {
  constructor({ onCue } = {}) {
    this.onCue = onCue;
    this.root = el("discovery-toast");
    this.queue = [];
    this.showing = false;
  }

  /** Queue an Almanac discovery / boss bark toast. Payload:
   *  { glyph, name, quip } or a plain string. */
  push(payload) {
    if (!this.root || !payload) return;
    if (this.queue.length >= 3) return; // silent drop: no spam on triple encounters
    this.queue.push(payload);
    this._next();
  }

  _next() {
    if (this.showing || !this.queue.length) return;
    const item = this.queue.shift();
    this.showing = true;
    if (typeof item === "string") this.root.innerHTML = item;
    else this.root.innerHTML = `<span class="toast-glyph">${item.glyph ?? "📖"}</span><b>${item.name}</b> — ${item.quip ?? ""}`;
    this.root.classList.add("visible");
    this.onCue?.("almanac");
    // Hold 3.0s exactly (wall-clock), fade 300 ms.
    setTimeout(() => {
      this.root.classList.remove("visible");
      setTimeout(() => { this.showing = false; this._next(); }, 300);
    }, 3000);
  }
}

// -- Hybrid offer whisper banner (03 §4.2, ServerMsg::HybridOffer) ----------
export class HybridOfferBanner {
  constructor({ onAccept } = {}) {
    this.onAccept = onAccept;
    this.root = el("hybrid-offer-banner");
    this.kindEl = el("hybrid-offer-kind");
    el("hybrid-accept")?.addEventListener("click", () => this._answer(true));
    el("hybrid-decline")?.addEventListener("click", () => this._answer(false));
    this._active = false;
  }

  /** Show while SelfHudState.hybrid_offer is present; Space accepts, E (or
   *  the decline button) declines — routed by main.js key handling. */
  update(hybridOffer) {
    if (!this.root) return;
    const meta = hybridOffer ? HYBRIDS[hybridOffer] : null;
    const active = !!meta;
    if (active !== this._active) {
      this._active = active;
      this.root.classList.toggle("hidden", !active);
    }
    if (meta && this.kindEl && this.kindEl.textContent !== meta.name) this.kindEl.textContent = meta.name;
  }

  isActive() { return this._active; }
  /** Answer the pending offer (Space/E key or button). No-op when inactive. */
  answer(accept) { if (this._active) this._answer(accept); }
  _answer(accept) {
    if (!this._active) return;
    this._active = false;
    this.root.classList.add("hidden");
    this.onAccept?.(accept);
  }
}
