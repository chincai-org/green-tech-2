// Network client: REST (auth/profile/shop) + authoritative game WebSocket.
// Wire enums must match `crates/protocol` snake_case-variant JSON exactly.

export class NetClient {
  constructor() {
    this.sessionToken = localStorage.getItem("gt2_session_token") || null;
    this.user = null;
    this.profile = null;
    this.catalog = null;
    this.ws = null;
    this.wsHandlers = null;
    // Auto-reconnect state: exponential backoff 1s -> 2s -> 4s -> 8s (cap).
    this._wsBackoffMs = 0;
    this._wsBackoffTimer = null;
    this._wsIntentionalClose = false;
  }

  // -- REST core -----------------------------------------------------------

  async _rest(method, path, body, auth = true) {
    const headers = { "Content-Type": "application/json" };
    if (auth && this.sessionToken) headers.Authorization = `Bearer ${this.sessionToken}`;
    const res = await fetch(path, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    let data = null;
    try { data = await res.json(); } catch (_) { /* empty body */ }
    return { ok: res.ok, status: res.status, data };
  }

  _saveSession(authDto) {
    if (!authDto) return;
    this.sessionToken = authDto.session_token ?? this.sessionToken;
    this.user = authDto.user ?? this.user;
    this.profile = authDto.profile ?? this.profile;
    localStorage.setItem("gt2_session_token", this.sessionToken);
  }

  async getAuthConfig() {
    return this._rest("GET", "/api/auth/config", undefined, false);
  }

  async ensureSession() {
    if (this.sessionToken) {
      const res = await this.getProfile();
      if (res.ok) return res;
    }
    return this.loginGuest();
  }

  async loginGuest(displayName) {
    const res = await this._rest("POST", "/api/auth/guest", {
      display_name: displayName || "Sprout",
    });
    if (res.ok) this._saveSession(res.data);
    return res;
  }

  async loginGoogleMock(mockEmail, mockName) {
    const res = await this._rest("POST", "/api/auth/google", {
      mock_email: mockEmail,
      mock_name: mockName,
      link_session_token: this.sessionToken,
    });
    if (res.ok) this._saveSession(res.data);
    return res;
  }

  async logout() {
    if (this.sessionToken) {
      await this._rest("POST", "/api/auth/logout", {}).catch(() => {});
    }
    this.sessionToken = null;
    this.user = null;
    this.profile = null;
    localStorage.removeItem("gt2_session_token");
    return this.loginGuest();
  }

  async getProfile() {
    const res = await this._rest("GET", "/api/profile");
    if (res.ok && res.data) {
      this.user = res.data.user ?? this.user;
      this.profile = res.data.profile ?? this.profile;
    }
    return res;
  }

  async getCatalog() {
    const res = await this._rest("GET", "/api/shop/catalog");
    if (res.ok && res.data) this.catalog = res.data;
    return res;
  }

  async checkout({ sku, idem_key, payment_method, card_number }) {
    return this._rest("POST", "/api/shop/checkout", {
      sku,
      idem_key,
      payment_method,
      card_number: card_number ?? null,
    });
  }

  async equipCosmetic(category, item_id) {
    const res = await this._rest("POST", "/api/shop/equip", {
      category,
      item_id,
    });
    if (res.ok) await this.getProfile();
    return res;
  }

  async claimBattlePassTier(tier) {
    return this._rest("POST", "/api/shop/battle-pass/claim", { tier });
  }

  // -- Game WebSocket ------------------------------------------------------

  connectWs(handlers) {
    this.wsHandlers = handlers || {};
    this._wsIntentionalClose = false;
    return this._connectWs();
  }

  _connectWs() {
    const proto = location.protocol === "https:" ? "wss:" : "ws:";
    this.ws = new WebSocket(`${proto}//${location.host}/ws`);
    this.ws.onopen = () => {
      // Re-join on every (re)connect with the current name & session token.
      this.sendJoin();
      this._send({
        type: "viewport",
        width: window.innerWidth,
        height: window.innerHeight,
      });
      this.wsHandlers.onOpen?.();
    };
    this.ws.onmessage = (ev) => {
      let msg = null;
      try { msg = JSON.parse(ev.data); } catch (_) { return; }
      if (msg?.type === "welcome") this._wsBackoffMs = 0; // server accepted us: reset backoff
      this.wsHandlers.onMessage?.(msg);
    };
    this.ws.onclose = () => {
      this.wsHandlers.onClose?.();
      if (!this._wsIntentionalClose) this._scheduleReconnect();
    };
    this.ws.onerror = () => this.wsHandlers.onError?.();
    return this.ws;
  }

  _scheduleReconnect() {
    if (this._wsBackoffTimer) return; // a reconnect is already pending
    const delay = this._wsBackoffMs || 1000;
    this._wsBackoffMs = Math.min(delay * 2, 8000);
    this._wsBackoffTimer = setTimeout(() => {
      this._wsBackoffTimer = null;
      this._connectWs();
    }, delay);
  }

  /** Intentional teardown: no auto-reconnect is scheduled. */
  disconnectWs() {
    this._wsIntentionalClose = true;
    clearTimeout(this._wsBackoffTimer);
    this._wsBackoffTimer = null;
    if (this.ws) { try { this.ws.close(); } catch (_) { /* already closed */ } }
  }

  sendJoin() {
    this._send({
      type: "join",
      display_name: this.user?.display_name || "Sprout",
      session_token: this.sessionToken,
      // Capability flag (05 §0.2 C10): gates the server's living-world event
      // emission + the DropRelic / BreakBargain / AcceptHybridEvo verbs.
      features: ["living_world"],
    });
  }

  _send(obj) {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(obj));
    }
  }

  sendInput(seq, move_x, move_y, sprint, aim_angle) {
    this._send({ type: "input", seq, move_x, move_y, sprint, aim_angle });
  }

  sendPrimaryAction(world_x, world_y) {
    this._send({ type: "primary_action", world_x, world_y });
  }

  sendPlaceStructure(slot, tile_x, tile_y) {
    // Accept either a 0..4 slot index or an exact protocol variant string
    // (main.js passes `slotName(selectedSlot)`, e.g. "Slot2PoliceStation").
    const resolved = typeof slot === "number"
      ? (HOTBAR_SLOT_NAMES[slot] ?? HOTBAR_SLOT_NAMES[0])
      : (HOTBAR_SLOT_NAMES.includes(slot) ? slot : HOTBAR_SLOT_NAMES[0]);
    this._send({
      type: "place_structure",
      slot: resolved,
      tile_x,
      tile_y,
    });
  }

  sendUseAbility(world_x, world_y) {
    this._send({ type: "use_ability", world_x, world_y });
  }

  sendUseSecondaryPower(world_x, world_y) {
    this._send({ type: "use_secondary_power", world_x, world_y });
  }

  sendBuyTechPip(branch) {
    // Accept either a 0..2 branch index or "Grove" | "Law" | "Tech".
    const resolved = typeof branch === "number"
      ? (TECH_BRANCH_NAMES[branch] ?? branch)
      : (TECH_BRANCH_NAMES.includes(branch) ? branch : TECH_BRANCH_NAMES[0]);
    this._send({ type: "buy_tech_pip", branch: resolved });
  }

  sendSelectEvolution(target_class) {
    this._send({ type: "select_evolution", target_class });
  }

  sendPlaceBounty(target_player_id) {
    this._send({ type: "place_bounty", target_player_id });
  }

  sendEmote(emote_id) {
    this._send({ type: "send_emote", emote_id });
  }

  sendViewport(width, height) {
    this._send({ type: "viewport", width, height });
  }

  sendPing() {
    this._send({ type: "ping", client_ts: Date.now() });
  }

  // -- Living-world input verbs (03; server validates + gates on the
  // "living_world" feature flag advertised in sendJoin). ----------------

  /** Q tap: drop the active non-cursed relic at the player's feet. */
  sendDropRelic() {
    this._send({ type: "drop_relic" });
  }

  /** Q/G hold (2 s): begin the rooted "Break the Bargain" channel. */
  sendBreakBargain() {
    this._send({ type: "break_bargain" });
  }

  /** Answer a pending secret hybrid offer (03 §4.2 rule 1). */
  sendAcceptHybridEvo(accept) {
    this._send({ type: "accept_hybrid_evo", accept: !!accept });
  }

  /** [F] commune with a secret quest shrine (06 §1): advances the
   *  player's stage when the server-authoritative condition holds. */
  sendCommune(shrineId) {
    this._send({ type: "commune", shrine_id: shrineId });
  }

  /** GET /api/almanac — 60-entry book + 16 trophies (cosmetic flags only). */
  async getAlmanac() {
    return this._rest("GET", "/api/almanac");
  }
}

// Slot index 0..4 -> exact protocol HotbarSlot variant strings.
export const HOTBAR_SLOT_NAMES = [
  "Slot1Sapling",
  "Slot2PoliceStation",
  "Slot3SolarPanel",
  "Slot4Wall",
  "Slot5Turret",
];

export const TECH_BRANCH_NAMES = ["Grove", "Law", "Tech"];

export function slotName(index) {
  return HOTBAR_SLOT_NAMES[index] ?? HOTBAR_SLOT_NAMES[0];
}
