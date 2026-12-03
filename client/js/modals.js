// Account / Store / Cosmetics Locker / Battle Pass modal controller.
// Talks to the server only through the injected NetClient (net.js).

import { T } from "./telemetry.js?v=5";

const EQUIP_SLOT_BY_CATEGORY = {
  skin: "skin", tree: "tree", drone: "drone", kill: "kill", emote: "emote",
};
const el = (id) => document.getElementById(id);
const uuid = () => (crypto.randomUUID && crypto.randomUUID())
  || `${Date.now()}-${Math.random().toString(16).slice(2)}`;
// P1 XSS fix: catalog/profile strings are server data — escape before innerHTML.
const esc = (s) => String(s ?? "")
  .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
  .replace(/"/g, "&quot;").replace(/'/g, "&#39;");

export class ModalController {
  constructor(netClient, onProfileUpdated, almanacStore = null) {
    this.net = netClient;
    this.onProfileUpdated = onProfileUpdated;
    this.almanac = almanacStore; // optional AlmanacStore (almanac.js)
    this.authConfig = null;
    this.modal = el("store-modal");
    this._toastTimer = null;
    this._wireTabs();
    this._wireActions();
    this._buildMuteToggle();
    el("store-close")?.addEventListener("click", () => this.close());
    this.modal?.addEventListener("click", (e) => { if (e.target === this.modal) this.close(); });
  }

  /** Mute/Unmute pill in the Hub modal header. Uses the AudioEngine via
   *  window.__GT2.audio when available (isMuted/setMuted, Loop 8 persisted
   *  localStorage state); hidden entirely when no audio controller exists. */
  _buildMuteToggle() {
    const right = this.modal?.querySelector(".modal-header-right");
    if (!right || el("hub-audio-toggle")) return;
    const audio = () => window.__GT2?.audio;
    const btn = document.createElement("button");
    btn.id = "hub-audio-toggle";
    btn.className = "store-close hub-audio-toggle";
    btn.title = "Mute / Unmute audio";
    // Only show once an audio controller exists (main.js wires __GT2.audio
    // before first open, so in practice it is visible immediately).
    const paint = () => {
      const a = audio();
      btn.style.display = a ? "inline-block" : "none";
      if (a) btn.textContent = a.isMuted() ? "🔇" : "🔊";
    };
    paint();
    btn.addEventListener("click", () => {
      const a = audio();
      if (!a) return;
      a.setMuted(!a.isMuted());
      paint();
      this._toast(a.isMuted() ? "Audio muted 🔇" : "Audio on 🔊");
    });
    // Re-sync the icon each time the Hub opens (open and openTab share this)
    // in case mute state changed elsewhere (persisted localStorage flag).
    right.prepend(btn);
    for (const name of ["open", "openTab"]) {
      const original = this[name].bind(this);
      this[name] = (...args) => { paint(); return original(...args); };
    }
  }

  async init() {
    this.authConfig = await this.net.getAuthConfig().catch(() => null);
    await this.net.getCatalog().catch(() => null);
    await this.net.ensureSession().catch(() => null);
    this._applyGoogleMode();
    this.renderAll();
  }

  _applyGoogleMode() {
    const realGoogle = this.authConfig?.data?.google_client_id;
    const btn = el("btn-google-signin");
    if (btn) btn.textContent = realGoogle ? "🔵 Google Sign-In" : "🔵 One-Click Google Sign-In";
    const fields = el("mock-login-fields");
    if (fields) fields.style.display = realGoogle ? "none" : "flex";
  }

  renderAll() {
    this.renderAccountBadge();
    this.renderAccountTab();
    this.renderWalletPill();
    this.renderStore();
    this.renderLocker();
    this.renderBattlePass();
    this.almanac?.render?.().catch(() => {});
  }

  _rerender() {
    this.renderAll();
    this.onProfileUpdated?.();
  }

  renderAccountBadge() {
    const badge = el("account-badge");
    if (!badge) return;
    const user = this.net.user, profile = this.net.profile;
    if (!user) { badge.textContent = "[GUEST] Sprout · 0 ⚗"; return; }
    const tag = user.is_guest ? "[GUEST]"
      : (profile?.supporter_pass ? "[👑 FOUNDER]" : "[GOOGLE]");
    badge.textContent = `${tag} ${user.display_name} · ${profile?.carbon_credits ?? 0} ⚗`;
  }

  /** Live wallet pill in the modal header: balance always visible in Store/Locker. */
  renderWalletPill() {
    const pill = el("hub-wallet-pill");
    if (!pill) return;
    const credits = this.net.profile?.carbon_credits ?? 0;
    pill.textContent = `⚗ ${credits} Credits`;
  }

  renderAccountTab() {
    const info = el("account-info");
    if (!info) return;
    const user = this.net.user, profile = this.net.profile;
    if (!user || !profile) {
      info.innerHTML = "<em>Not signed in. Play as Guest to start instantly.</em>";
      return;
    }
    const type = user.is_guest ? "🌱 Guest session" : "🔵 Google account";
    const statusLine = [
      profile.supporter_pass ? "👑 Supporter Pass active" : "",
      profile.battle_pass_premium ? "🎖 Battle Pass premium" : "",
    ].filter(Boolean).join(" · ");
    info.innerHTML = `
      <div class="account-identity">
        <div class="account-avatar">${user.is_guest ? "🌱" : "🔵"}</div>
        <div>
          <div class="account-name"><strong>${esc(user.display_name)}</strong></div>
          <div class="account-type">${type}${user.email ? ` · 📧 ${esc(user.email)}` : ""}</div>
        </div>
      </div>
      <div class="account-stats">
        <div class="stat-cell"><span class="stat-value">⚗ ${profile.carbon_credits}</span><span class="stat-label">Carbon Credits</span></div>
        <div class="stat-cell"><span class="stat-value">${profile.lifetime_xp}</span><span class="stat-label">Lifetime XP</span></div>
        <div class="stat-cell"><span class="stat-value">${profile.matches_played}</span><span class="stat-label">Matches</span></div>
        <div class="stat-cell"><span class="stat-value">${profile.high_eco_score}</span><span class="stat-label">Best Eco Score</span></div>
      </div>
      ${statusLine ? `<div class="account-pass">${esc(statusLine)}</div>` : ""}`;
    if (el("btn-guest-login")) {
      el("btn-guest-login").style.display = user.is_guest ? "none" : "inline-block";
    }
  }

  renderStore() {
    const grid = el("sku-grid");
    if (!grid) return;
    const skus = this.net.catalog?.skus ?? [];
    grid.innerHTML = "";
    if (skus.length === 0) { grid.innerHTML = "<em>Catalog unavailable.</em>"; return; }
    for (const sku of skus) {
      const card = document.createElement("div");
      card.className = "sku-card";
      const usd = sku.price_usd_cents != null
        ? `$${(sku.price_usd_cents / 100).toFixed(2)} (Sandbox Card)` : "";
      const credits = sku.price_credits != null ? `${sku.price_credits} ⚗` : "";
      const catChip = sku.category ? `<span class="sku-cat">${esc(sku.category)}</span>` : "";
      card.innerHTML = `
        <h4>${esc(sku.display_name)}${catChip}</h4>
        <div class="sku-desc">${esc(sku.description)}</div>
        <div class="sku-price">${esc(usd)} ${esc(credits)}</div>`;
      const buy = document.createElement("button");
      buy.className = "btn-buy";
      buy.textContent = sku.price_usd_cents != null ? "Buy (Sandbox Card)" : "Buy";
      buy.addEventListener("click", () => this._checkoutSandbox(sku));
      card.appendChild(buy);
      if (sku.price_credits != null) {
        const buyCredits = document.createElement("button");
        buyCredits.className = "btn-buy btn-credits";
        buyCredits.textContent = `Buy with ${sku.price_credits} ⚗`;
        buyCredits.addEventListener("click", () => this._checkoutCredits(sku));
        card.appendChild(buyCredits);
      }
      grid.appendChild(card);
    }
  }

  renderLocker() {
    const grid = el("locker-grid");
    if (!grid) return;
    const profile = this.net.profile;
    const owned = new Set(profile?.owned_cosmetics ?? []);
    const equipped = profile?.equipped_cosmetics ?? {};
    const cosmetics = (this.net.catalog?.skus ?? [])
      .filter((s) => EQUIP_SLOT_BY_CATEGORY[s.category]);
    grid.innerHTML = "";
    if (cosmetics.length === 0) {
      grid.innerHTML = "<em>No cosmetics available — check the Store.</em>";
      return;
    }
    for (const sku of cosmetics) {
      const isOwned = owned.has(sku.sku);
      const isEquipped = equipped[EQUIP_SLOT_BY_CATEGORY[sku.category]] === sku.sku;
      const card = document.createElement("div");
      card.className = "locker-card";
      const catChip = sku.category ? `<span class="sku-cat">${esc(sku.category)}</span>` : "";
      card.innerHTML = `<h4>${esc(sku.display_name)}${catChip}</h4>
        <div class="sku-desc">${esc(sku.description)}</div>`;
      const btn = document.createElement("button");
      btn.className = "btn-equip" + (isEquipped ? " equipped" : "");
      btn.textContent = !isOwned ? "🔒 Locked (buy in Store)"
        : isEquipped ? "✔ Equipped" : "Equip";
      btn.disabled = !isOwned;
      if (isOwned && !isEquipped) btn.addEventListener("click", () => this._equip(sku));
      card.appendChild(btn);
      grid.appendChild(card);
    }
  }

  renderBattlePass() {
    const header = el("battlepass-header");
    const tiersEl = el("battlepass-tiers");
    if (!header || !tiersEl) return;
    const cat = this.net.catalog, profile = this.net.profile;
    if (!cat) { header.textContent = "Battle Pass unavailable."; tiersEl.innerHTML = ""; return; }
    header.textContent = `${cat.battle_pass_season} — XP ${profile?.battle_pass_xp ?? 0}`
      + (profile?.battle_pass_premium ? " (Premium 🎖)" : "");
    tiersEl.innerHTML = "";
    for (const tier of cat.battle_pass_tiers ?? []) {
      const div = document.createElement("div");
      div.className = "bp-tier";
      div.innerHTML = `<span class="tier-no">Tier ${tier.tier}</span>
        <div>${esc(tier.reward_name)}</div>`;
      const btn = document.createElement("button");
      btn.className = "btn-claim";
      btn.textContent = "Claim";
      btn.addEventListener("click", async () => {
        const res = await this.net.claimBattlePassTier(tier.tier).catch(() => null);
        this._toast(res?.ok ? `Claimed Tier ${tier.tier}!` : "Tier locked or already claimed.");
        await this.net.getProfile().catch(() => {});
        this._rerender();
      });
      div.appendChild(btn);
      tiersEl.appendChild(div);
    }
  }

  _wireTabs() {
    for (const btn of document.querySelectorAll(".tab-btn")) {
      btn.addEventListener("click", () => this._activateTab(btn.dataset.tab));
    }
  }

  /** Activate a tab page by data-tab name (tab clicks and openTab share it). */
  _activateTab(name) {
    for (const b of document.querySelectorAll(".tab-btn")) {
      b.classList.toggle("active", b.dataset.tab === name);
    }
    for (const p of document.querySelectorAll(".tab-page")) {
      p.classList.toggle("active", p.dataset.tab === name);
    }
    if (name === "almanac") this.almanac?.render?.().catch(() => {}); // live refetch on tab open
  }

  /** Open the Hub Menu directly on a given tab (e.g. "guide" from the H hotkey). */
  openTab(name) {
    this.renderAll();
    this._activateTab(name);
    this.modal?.classList.remove("hidden");
  }

  _wireActions() {
    el("btn-google-signin")?.addEventListener("click", async () => {
      const email = el("mock-email")?.value?.trim()
        || `sprout${Math.floor(Math.random() * 9999)}@gmail.com`;
      const name = el("mock-name")?.value?.trim() || "Eco Sprout";
      const res = await this.net.loginGoogleMock(email, name).catch(() => null);
      this._toast(res?.ok ? `Signed in as ${name} (Google).` : "Google sign-in failed.");
      this._rerender();
    });
    el("btn-guest-login")?.addEventListener("click", async () => {
      await this.net.loginGuest().catch(() => null);
      this._rerender();
    });
    el("btn-logout")?.addEventListener("click", async () => {
      await this.net.logout().catch(() => {});
      this._rerender();
    });
  }

  async _checkoutSandbox(sku) {
    const card = el("sandbox-card")?.value ?? "4242424242424242";
    T.actions.checkoutAttempts++;
    const res = await this.net.checkout({
      sku: sku.sku, idem_key: uuid(),
      payment_method: "sandbox_card", card_number: card,
    }).catch(() => null);
    if (res?.ok) {
      T.actions.checkoutSuccess++;
      T.recordLog("checkout", { sku: sku.sku, method: "sandbox_card", ok: true });
      if (res.data?.status === "checkout_url" && res.data?.checkout_url) {
        window.location.href = res.data.checkout_url;
        return;
      }
      this._toast(`Purchased ${sku.display_name}! +${res.data?.credits_granted ?? 0} ⚗`);
    } else {
      T.recordLog("checkout", { sku: sku.sku, method: "sandbox_card", ok: false,
        reason: res?.data?.message ?? "card_declined" });
      this._toast(`Purchase failed: ${res?.data?.message ?? "Card declined (4000...0002)."}`);
    }
    await this.net.getProfile().catch(() => {});
    this._rerender();
  }

  async _checkoutCredits(sku) {
    T.actions.checkoutAttempts++;
    const res = await this.net.checkout({
      sku: sku.sku, idem_key: uuid(), payment_method: "credits",
    }).catch(() => null);
    if (res?.ok) {
      T.actions.checkoutSuccess++;
      T.recordLog("checkout", { sku: sku.sku, method: "credits", ok: true });
      this._toast(`Purchased ${sku.display_name} with credits!`);
    } else {
      T.recordLog("checkout", { sku: sku.sku, method: "credits", ok: false,
        reason: res?.data?.message ?? "insufficient_credits" });
      this._toast("Not enough Carbon Credits.");
    }
    await this.net.getProfile().catch(() => {});
    this._rerender();
  }

  async _equip(sku) {
    const res = await this.net.equipCosmetic(sku.category, sku.sku).catch(() => null);
    this._toast(res?.ok ? `Equipped ${sku.display_name}.` : "Equip failed — do you own this item?");
    this._rerender();
  }

  _toast(message) {
    let toast = document.querySelector(".store-toast");
    if (!toast) {
      toast = document.createElement("div");
      toast.className = "store-toast";
      document.body.appendChild(toast);
    }
    toast.textContent = message;
    toast.style.display = "block";
    clearTimeout(this._toastTimer);
    this._toastTimer = setTimeout(() => { toast.style.display = "none"; }, 3500);
  }

  open() { this.renderAll(); this.modal.classList.remove("hidden"); }
  close() { this.modal.classList.add("hidden"); }
  toggle() { this.modal.classList.contains("hidden") ? this.open() : this.close(); }
}

export { EQUIP_SLOT_BY_CATEGORY };
