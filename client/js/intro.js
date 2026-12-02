// Zero-tutorial onboarding: a single one-time intro card that dismisses on the
// player's first meaningful input (WASD / digits / Space / E / click) without
// ever swallowing the event, so the first keypress moves the player instantly.

const INTRO_SEEN_KEY = "gt2_intro_seen";
const DISMISS_KEYS = new Set([
  "KeyW", "KeyA", "KeyS", "KeyD", "KeyE", "Space",
  "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
  "Digit1", "Digit2", "Digit3", "Digit4", "Digit5",
]);

export class IntroOverlay {
  constructor() {
    this._card = null;
    this._dismissed = false;
    this._timer = null;
    this._boundKey = null;
    this._boundClick = null;
  }

  show() {
    if (localStorage.getItem(INTRO_SEEN_KEY) === "1") return;
    const card = document.createElement("div");
    card.id = "intro-card";
    card.innerHTML = `
      <h2>🌿 LUKOMORYE'S LAST GROVE</h2>
      <p>Koschei's Iron-Tooth Lumberjacks are burning Leshy's forest. Chop, build, and evolve!</p>
      <div class="intro-step"><span>🪓</span><span><b>1. CHOP TREES &amp; [?] STUMPS</b><br><small>Left-Click or E — 15% Lucky Crit + Mystery Jackpots!</small></span></div>
      <div class="intro-step"><span>🏗️</span><span><b>2. BUILD YOUR BASE</b><br><small>Keys 1–5 — Plant Oaks, Guards, Solar, Walls &amp; Turrets</small></span></div>
      <div class="intro-step"><span>🔥</span><span><b>3. SURVIVE &amp; EVOLVE</b><br><small>WASD Move · Shift Sprint · Space Ability · Lv.5 Evolve!</small></span></div>
      <p class="intro-hint">Click anywhere or press WASD / 1–5 to enter the forest</p>`;
    document.body.appendChild(card);
    this._card = card;

    // Never stopPropagation/preventDefault: the first WASD press must both
    // dismiss this card and move the player in the same keystroke.
    this._boundKey = (e) => { if (DISMISS_KEYS.has(e.code)) this._dismiss(); };
    this._boundClick = () => this._dismiss();
    window.addEventListener("keydown", this._boundKey);
    card.addEventListener("click", this._boundClick);
    this._timer = setTimeout(() => this._dismiss(), 10000);
  }

  _dismiss() {
    if (this._dismissed) return;
    this._dismissed = true;
    localStorage.setItem(INTRO_SEEN_KEY, "1");
    window.removeEventListener("keydown", this._boundKey);
    clearTimeout(this._timer);
    if (!this._card) return;
    this._card.removeEventListener("click", this._boundClick);
    this._card.classList.add("fading");
    setTimeout(() => this._card?.remove(), 450);
  }
}
