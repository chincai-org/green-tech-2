// HUD controller: stat bars, hotbar selection, tech pips, evolution prompt,
// radar/leaderboard, kill feed, climate banners, and boss HP banner.

const CLASS_EMOJI = {
  Sproutling: "🌱",
  Warden: "🛡️", BioEngineer: "🧬", Raider: "🗡️",
  GroveWarden: "🌳", BioArchitect: "🔬", Stalker: "🐾",
  GaiaTitan: "🌍", EcoMogul: "💰", ApexStalker: "🦅",
};
const CLASS_ABILITY = {
  Sproutling: "Dash", Warden: "Overgrowth", BioEngineer: "EMP Vine-Net",
  Raider: "Razor Dash", GroveWarden: "Overgrowth+", BioArchitect: "EMP+",
  Stalker: "Razor Dash+", GaiaTitan: "Titan Stomp", EcoMogul: "EMP+",
  ApexStalker: "Razor Dash++",
};
const CLIMATE_LABEL = {
  GaiaBloom: "Gaia Bloom ✨", Cool: "Temperate (Cool) 🌤️",
  SmogHaze: "Smog Haze 💨", AcidRain: "Acid Rain 🌧️",
  MegaLumberjackBoss: "⚠ Mega-Lumberjack Alert! ⚠",
  ClimateCatastrophe: "🚨 CLIMATE CATASTROPHE 🚨",
};
const PIPE_BRANCHES = ["Grove", "Law", "Tech"];
const CONTROLS_LINE = "WASD Move · Shift Sprint · Hold Click / E Chop & Attack · 1–5 Build (Right-Click Cancel) · Space Ability · B Store";
const BOSS_KINDS = new Set(["CeoPolluterBoss", "MegaLumberjack"]);
const el = (id) => document.getElementById(id);

// 14..=30 C -> hue 210 (blue) .. 8 (red).
function tempToColor(tempC) {
  const t = Math.max(0, Math.min(1, (tempC - 14) / 16));
  return `hsl(${(210 - t * 202).toFixed(0)}, 80%, 45%)`;
}

export class HudController {
  constructor({ onSelectSlot, onBuyTechPip, onSelectEvolution, onPlaceBounty, onToggleMenu }) {
    this.onSelectSlot = onSelectSlot; this.onBuyTechPip = onBuyTechPip;
    this.onSelectEvolution = onSelectEvolution; this.onPlaceBounty = onPlaceBounty;
    this.onToggleMenu = onToggleMenu; this.selectedSlot = null; this._climateBannerTimer = null;
    this._buildControlsGuide();
    for (const box of document.querySelectorAll(".inventory-box")) {
      box.addEventListener("click", () => this.setSelectedSlot(Number(box.dataset.slot))); }
    for (const pip of document.querySelectorAll(".box")) {
      pip.addEventListener("click", () => this.onBuyTechPip?.(pip.dataset.branch)); }
    // Side-box collapse toggle (open by default like the original).
    const sideBox = el("side-box-container");
    sideBox.classList.add("open");
    el("side-box-button").addEventListener("click", () => {
      const willOpen = !sideBox.classList.contains("open");
      sideBox.classList.toggle("open", willOpen);
      sideBox.classList.toggle("closed", !willOpen); });
    if (this.onToggleMenu) el("menu-button").addEventListener("click", this.onToggleMenu);
  }

  _buildControlsGuide() {
    // Compact top-center pill: static controls line + live objective line.
    if (el("controls-guide")) return;
    const guide = document.createElement("div");
    guide.id = "controls-guide";
    const controls = document.createElement("div");
    controls.className = "guide-controls";
    controls.textContent = CONTROLS_LINE;
    const objective = document.createElement("div");
    objective.className = "guide-objective";
    objective.textContent = "🌱 Chop trees to gather wood";
    guide.append(controls, objective);
    document.body.appendChild(guide); this._objectiveEl = objective;
  }

  _objectiveLine(s) {
    if (!s) return null;
    const p = s.unlocked_pips ?? { grove: 0, law: 0, tech: 0 };
    const anyPip = (p.grove || 0) + (p.law || 0) + (p.tech || 0) > 0;
    if (s.wood < 2) return "🌱 Hold Click or E near trees to chop wood";
    if (s.wood < 25) return "🪵 Keep chopping — aim for 25 wood to build";
    if (s.wood >= 70 && s.biomass >= 30) return "🔫 [5] Place an Eco-Turret to defend your grove";
    if (s.wood >= 50) return "🚓 [2] Build a Police Station or [3] Solar Panel near your trees";
    if (s.wood >= 25) return "☀️ [3] Place a Solar Panel (25🪵 10🌿) to earn passive credits";
    if (s.level >= 5) return anyPip ? "🌟 Press Space to use your class ability — survive the Lumberjacks!"
      : "🌟 Spend Carbon Credits on a GROVE/LAW/TECH pip in the right panel";
    return s.xp > 0 ? "⭐ Reach Lv.5 to evolve your class — keep chopping and fighting" : "🌱 Chop trees and fight Lumberjacks to earn XP";
  }

  _updateControlsGuide(selfState) {
    if (!this._objectiveEl) return;
    const line = this._objectiveLine(selfState);
    if (line && line !== this._objectiveEl.textContent) this._objectiveEl.textContent = line; }

  update(selfState, climateState, selectedSlot, entities) {
    if (!selfState) return;
    this._setBar("resources", `${selfState.wood}/999`,
      `Wood 🪵 | Biomass 🌿 ${selfState.biomass} | ⚡ ${selfState.energy}`,
      Math.min(100, (selfState.wood / 999) * 100));
    this._setBar("carbon-emmision", `${Math.round(climateState?.carbon ?? 500)}/1000`,
      "Carbon emission", ((climateState?.carbon ?? 500) / 1000) * 100);
    const tempC = climateState?.temperature ?? 22;
    const eventName = climateState?.active_event ?? "Cool";
    el("temp").dataset.number = `${tempC.toFixed(1)}°C`;
    el("temp").dataset.label = CLIMATE_LABEL[eventName] ?? eventName;
    el("temp").style.setProperty("--temp-color", tempToColor(tempC));
    el("temp").style.setProperty("--width", (((tempC - 14) / 16) * 100).toFixed(1));

    // Health bar with dynamic hue (green -> yellow -> red).
    const hpPct = Math.max(0, selfState.hp / Math.max(1, selfState.max_hp));
    const healthBar = el("health-bar");
    healthBar.dataset.number = `${selfState.hp}/${selfState.max_hp}`;
    healthBar.dataset.label = "Health";
    healthBar.style.setProperty("--health-color", `hsl(${(hpPct * 120).toFixed(0)}, 55%, 40%)`);
    healthBar.style.setProperty("--width", (hpPct * 100).toFixed(1));
    this._setBar("energy-bar", `${selfState.energy}/${selfState.max_energy}`,
      "Energy 🔋", (selfState.energy / Math.max(1, selfState.max_energy)) * 100);

    // XP bar: xp progress toward the next-level threshold.
    const xpPct = Math.max(0, Math.min(100,
      (selfState.xp / Math.max(1, selfState.next_level_xp)) * 100));
    const xpBar = el("xp-bar");
    xpBar.dataset.number = `Lv.${selfState.level} (${selfState.xp}/${selfState.next_level_xp} XP)`;
    xpBar.dataset.label = this._className(selfState);
    xpBar.style.setProperty("--width", xpPct.toFixed(1));
    this._updateHotbar(selfState);
    this._updateControlsGuide(selfState);
    this._updatePips(selfState.unlocked_pips);
    this._updateClassShowcase(selfState);
    this._updateBossBanner(entities);
    if (selectedSlot !== undefined && selectedSlot !== this.selectedSlot) {
      const prevSlot = this.selectedSlot;
      this.selectedSlot = selectedSlot;
      this._paintSlot(prevSlot); this._paintSlot(selectedSlot); }
  }

  _className(selfState) {
    const raw = selfState.sprout_class;
    return typeof raw === "string" ? raw : (raw?.name ?? String(raw ?? "Sproutling"));
  }
  _setBar(id, number, label, pct) {
    const bar = el(id);
    bar.dataset.number = number; bar.dataset.label = label;
    bar.style.setProperty("--width", Math.max(0, Math.min(100, pct)).toFixed(1));
  }

  _updateHotbar(selfState) {
    for (let i = 0; i < 5; i++) {
      const box = document.querySelector(`.inventory-box[data-slot="${i}"]`);
      if (!box) continue;
      let sweep = box.querySelector(".cooldown-sweep");
      if (!sweep) {
        sweep = document.createElement("div");
        sweep.className = "cooldown-sweep";
        box.appendChild(sweep);
      }
      const cd = selfState.hotbar_cooldowns?.[i] ?? 0;
      if (cd > 0) {
        sweep.style.background = "hsla(0, 0%, 0%, 0.55)";
        sweep.style.clipPath = `inset(0 0 ${Math.min(100, cd * 20)}% 0)`;
      } else { sweep.style.background = "none"; sweep.style.clipPath = "none"; }
    }
  }

  _updatePips(pips) {
    const p = pips ?? { grove: 0, law: 0, tech: 0 };
    const counts = { Grove: p.grove, Law: p.law, Tech: p.tech };
    for (const branch of PIPE_BRANCHES) {
      const unlocked = counts[branch] ?? 0;
      for (let i = 1; i <= 3; i++) {
        const box = document.querySelector(`.box[data-branch="${branch}"][data-pip="${i}"]`);
        if (box) box.classList.toggle("unlocked", i <= unlocked); }
    }
  }

  _updateClassShowcase(selfState) {
    const name = this._className(selfState);
    const showcase = el("class-showcase");
    showcase.querySelector(".class-emoji").textContent = CLASS_EMOJI[name] ?? "🌱";
    showcase.querySelector(".class-title").textContent = name;
    const badge = el("ability-badge");
    const remaining = selfState.ability_cooldown_remaining ?? 0;
    const ability = CLASS_ABILITY[name] ?? "Ability";
    badge.textContent = remaining > 0
      ? `[Space] ${ability} ${remaining.toFixed(1)}s` : `[Space] ${ability}`;
    badge.classList.toggle("on-cooldown", remaining > 0);
  }

  _updateBossBanner(entities) {
    const banner = el("boss-hp-banner");
    const boss = entities?.find ? entities.find((e) => BOSS_KINDS.has(e.kind)) : null;
    if (!boss) { banner.classList.add("hidden"); return; }
    banner.classList.remove("hidden");
    el("boss-hp-name").textContent = boss.label || boss.kind;
    el("boss-hp-fill").style.width =
      `${Math.max(0, (boss.hp / Math.max(1, boss.max_hp)) * 100).toFixed(1)}%`;
  }

  updateRadar(leaderboard, activeBounties, selfPlayerId) {
    const list = el("leaderboard-list");
    list.innerHTML = "";
    for (const entry of (leaderboard ?? []).slice(0, 10)) {
      const li = document.createElement("li");
      if (entry.player_id === selfPlayerId) li.classList.add("self");
      li.innerHTML = `<span class="lb-rank">${entry.rank}.</span>
        <span>${entry.supporter_badge ? "👑 " : ""}${entry.display_name}</span>
        <span>${entry.eco_score}</span>`;
      if (this.onPlaceBounty && entry.player_id !== selfPlayerId) {
        const btn = document.createElement("button");
        btn.className = "btn-bounty"; btn.textContent = "+💰";
        btn.title = `Place bounty on ${entry.display_name}`;
        btn.addEventListener("click", () => this.onPlaceBounty(entry.player_id));
        li.appendChild(btn);
      }
      list.appendChild(li);
    }

    const bountyList = el("bounty-list");
    bountyList.innerHTML = "";
    const bounties = activeBounties ?? [];
    if (bounties.length === 0) { bountyList.innerHTML = "<li>No active bounties</li>"; return; }
    for (const b of bounties) {
      const li = document.createElement("li");
      li.textContent = `💰 ${b.target_name} — ${b.amount} credits`;
      bountyList.appendChild(li);
    }
  }

  showEvolutionPrompt(level, options) {
    const modal = el("evolution-modal");
    const cards = el("evolution-cards");
    cards.innerHTML = "";
    el("evolution-title").textContent = `Level ${level} — Evolution Available!`;
    for (const opt of options ?? []) {
      const name = typeof opt === "string" ? opt : (opt?.name ?? String(opt));
      const card = document.createElement("div");
      card.className = "evo-card";
      card.innerHTML = `<div class="evo-emoji">${CLASS_EMOJI[name] ?? "🌱"}</div>
        <h3>${name}</h3>
        <p>Tier ${level === 5 ? 1 : level === 10 ? 2 : 3} evolution — permanent choice.</p>`;
      card.addEventListener("click", () => {
        this.onSelectEvolution?.(opt);
        modal.classList.add("hidden");
      });
      cards.appendChild(card);
    }
    modal.classList.remove("hidden");
  }

  pushEvent(ev) {
    if (!ev) return;
    if (ev.type === "notice") { this._showNotice(ev.message ?? String(ev)); return; }
    if (ev.type === "boss") { this._showNotice(ev.kind ? `⚠ Boss incoming: ${ev.kind}` : "⚠ Boss incoming!"); return; }

    if (ev.type === "kill_feed" || (ev.killer !== undefined && ev.victim !== undefined)) {
      this._pushKillLine(ev);
    } else if (ev.type === "climate_banner" || ev.event !== undefined) {
      this._showClimateBanner(ev);
    }
  }
  _showNotice(message) {
    const feed = el("kill-feed");
    if (!feed) return;
    const line = document.createElement("div");
    line.className = "feed-line notice-line";
    line.textContent = `ℹ️ ${message}`;
    feed.appendChild(line);
    while (feed.children.length > 6) feed.removeChild(feed.firstChild);
    setTimeout(() => line.remove(), 6000); }
  _pushKillLine(ev) {
    const feed = el("kill-feed");
    const line = document.createElement("div");
    line.className = "feed-line";
    line.innerHTML = `<b>${ev.killer ?? "?"}</b> eliminated ${ev.victim ?? "?"} ${ev.cause ? `(${ev.cause})` : ""}`;
    feed.appendChild(line);
    while (feed.children.length > 6) feed.removeChild(feed.firstChild);
    setTimeout(() => line.remove(), 6000);
  }

  _showClimateBanner(ev) {
    const banner = el("climate-banner");
    const eventName = typeof ev.event === "string" ? ev.event
      : (ev.event?.name ?? String(ev.event ?? ""));
    banner.textContent = ev.message ?? CLIMATE_LABEL[eventName] ?? eventName;
    banner.classList.remove("hidden");
    clearTimeout(this._climateBannerTimer);
    this._climateBannerTimer = setTimeout(() => banner.classList.add("hidden"), 5000);
  }
  getSelectedSlot() { return this.selectedSlot; }

  setSelectedSlot(slot) {
    const next = slot === null || slot === undefined ? null
      : (slot === this.selectedSlot ? null : Math.max(0, Math.min(4, Number(slot))));
    const prev = this.selectedSlot;
    this.selectedSlot = next;
    this._paintSlot(prev); this._paintSlot(next);
    if (next !== prev) this.onSelectSlot?.(next);
  }

  _paintSlot(slot) {
    if (slot === null || slot === undefined) return;
    const box = document.querySelector(`.inventory-box[data-slot="${slot}"]`);
    if (box) box.classList.toggle("selected", slot === this.selectedSlot);
  }
}

export { CLASS_EMOJI, CLIMATE_LABEL, tempToColor };
