// 60 FPS canvas renderer: legacy PNG sprites, structures, projectiles,
// climate-tinted world, tile grid, aim/swing combat feedback, build ghost,
// and Sanctuary Core / raid-radar compass visuals.

const TILE = 64;
const IMG_PATHS = { tree: "assets/img/tree.png", lumberjack: "assets/img/lumberjack.png", sproutFront: "assets/img/sproutFront.png", sproutBack: "assets/img/sproutBack.png", sproutLeft: "assets/img/sproutLeft.png", sproutRight: "assets/img/sproutRight.png" };
const SPROUT_IMGS = { Front: "sproutFront", Back: "sproutBack", Left: "sproutLeft", Right: "sproutRight" };
const CLIMATE_TINTS = { GaiaBloom: "rgba(160,255,170,0.10)", Cool: null, SmogHaze: "rgba(90,90,80,0.16)", AcidRain: "rgba(140,200,60,0.14)", MegaLumberjackBoss: "rgba(120,60,0,0.12)", ClimateCatastrophe: "rgba(200,60,20,0.22)" };
// Lumberjack faction visuals: [scale, tint, aura].
const LJ = { RegularLumberjack: [1, "#808080", null], ChainsawBrute: [1.35, "#a0522d", "#ff8c00"], BulldozerMech: [1.7, "#4a4a5a", "#ff4500"], CeoPolluterBoss: [2.1, "#1a1a2e", "#a020f0"], MegaLumberjack: [2.8, "#3a3a3a", "#ff0000"] };
const STRUCT = { PoliceStation: { color: "#ff0000", badge: "P" }, SwatBarracks: { color: "#00008b", badge: "S" }, EcoRangerOutpost: { color: "#0e7c66", badge: "E" }, SolarPanel: { color: "#f1c40f" }, VineWall: { color: "#2e8b57" }, PoisonThornWall: { color: "#8a2be2" }, EcoTurret: { color: "#40E0D0" }, SeedMortar: { color: "#228b22" }, Rock: { color: "#808080" }, OvergrowthPatch: { color: "#1e7a4a" } };
const TREE_SZ = { Sapling: 24, Young: 40, Mature: 56, AncientWorldTree: 76, GoldenEcoShrine: 70 };
const ORDER = { Rock: 0, VineWall: 1, PoisonThornWall: 1, OvergrowthPatch: 1, SolarPanel: 2, EcoTurret: 2, SeedMortar: 2, PoliceStation: 3, SwatBarracks: 3, EcoRangerOutpost: 3, Tree: 4, PoliceOfficer: 5, Sprout: 6, RegularLumberjack: 6, ChainsawBrute: 6, BulldozerMech: 6, CeoPolluterBoss: 7, MegaLumberjack: 8 };
const GHOST_LABELS = ["1: Sapling (2🪵)", "2: Police Station (50🪵)", "3: Solar Panel (25🪵 10🌿)", "4: Vine Wall (12🪵 4🌿)", "5: Eco-Turret (70🪵 30🌿)"];
const SWING_MS = 300, HIT_FLASH_MS = 160, BUILD_RANGE = 896, HOME_ARROW_DIST = 70, THREAT_ARROW_DIST = 60, HOME_OFFSCREEN = 450, THREAT_RANGE = 900;

export class Renderer {
  constructor(canvasId = "game-canvas") {
    this.canvas = typeof canvasId === "string" ? document.getElementById(canvasId) : canvasId;
    this.ctx = this.canvas.getContext("2d"); this.images = {};
    this.camera = { x: 6400, y: 6400 }; this.aimAngle = 0; this.swingTimer = 0; this.swingAngle = 0;
    this.lastHpById = new Map(); this.hitFlashById = new Map(); this._lastDraw = performance.now();
    for (const [key, path] of Object.entries(IMG_PATHS)) { const img = new Image(); img.src = path; this.images[key] = img; }
    this.resize(); addEventListener("resize", () => this.resize()); }
  resize() { this.canvas.width = innerWidth; this.canvas.height = innerHeight; this.w = this.canvas.width; this.h = this.canvas.height; }
  worldToScreen(x, y, sh = { x: 0, y: 0 }) { return { x: x - this.camera.x + this.w / 2 + sh.x, y: y - this.camera.y + this.h / 2 + sh.y }; }
  screenToWorld(sx, sy) { return { x: sx + this.camera.x - this.w / 2, y: sy + this.camera.y - this.h / 2 }; }
  setCamera(x, y) { this.camera.x = x; this.camera.y = y; }
  setAim(angle) { this.aimAngle = angle; } // live aim angle for the local player's chevron
  triggerSwing(angle) { this.swingTimer = SWING_MS; this.swingAngle = angle; }
  _img(key) { const i = this.images[key]; return i && i.complete && i.naturalWidth > 0 ? i : null; }

  /** Main frame draw. state: renderState; opts: { ghost, bossBar }. */
  draw(state, particles, shake = { x: 0, y: 0 }, opts = {}) {
    const ctx = this.ctx, now = performance.now();
    this.swingTimer = Math.max(0, this.swingTimer - Math.max(0, now - this._lastDraw)); this._lastDraw = now;
    if (this.lastHpById.size > 500) { this.lastHpById.clear(); this.hitFlashById.clear(); }
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = "#1c6340"; // dark forest green world
    ctx.fillRect(0, 0, this.w, this.h);
    if (!state) return;
    this._gridLines(shake);
    if (state.entities) this._entities(ctx, state.entities, shake, state, now);
    if (state.projectiles) this._projectiles(ctx, state.projectiles, shake);
    if (opts.ghost) this._ghost(ctx, opts.ghost, state);
    if (particles) { ctx.save(); ctx.translate(-this.camera.x + this.w / 2 + shake.x, -this.camera.y + this.h / 2 + shake.y); particles.draw(ctx); ctx.restore(); }
    const tint = state.climate && CLIMATE_TINTS[state.climate.active_event];
    if (tint) { ctx.fillStyle = tint; ctx.fillRect(0, 0, this.w, this.h); }
    if (opts.bossBar) this._bossBar(ctx, opts.bossBar);
    this._compass(ctx, state); }
  _gridLines(shake) {
    // Legacy 1px black grid, matching reference/green-tech/sketch.js.
    const ctx = this.ctx;
    ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1;
    const offX = ((this.camera.x - this.w / 2 + shake.x) % TILE + TILE) % TILE;
    const offY = ((this.camera.y - this.h / 2 + shake.y) % TILE + TILE) % TILE;
    ctx.beginPath();
    for (let x = -offX; x <= this.w; x += TILE) { ctx.moveTo(x + 0.5, 0); ctx.lineTo(x + 0.5, this.h); }
    for (let y = -offY; y <= this.h; y += TILE) { ctx.moveTo(0, y + 0.5); ctx.lineTo(this.w, y + 0.5); }
    ctx.stroke(); }
  _entities(ctx, entities, shake, state, now) {
    const sorted = [...entities].sort((a, b) => (ORDER[a.kind] ?? 5) - (ORDER[b.kind] ?? 5) || a.y - b.y);
    for (const e of sorted) {
      const s = this.worldToScreen(e.x, e.y, shake);
      if (s.x < -100 || s.x > this.w + 100 || s.y < -100 || s.y > this.h + 100) continue;
      // Hit detection: HP drop triggers a short hit-flash + horizontal shake.
      const prevHp = this.lastHpById.get(e.id);
      if (prevHp !== undefined && e.hp < prevHp) this.hitFlashById.set(e.id, now + HIT_FLASH_MS);
      this.lastHpById.set(e.id, e.hp);
      const flashing = (this.hitFlashById.get(e.id) ?? 0) > now;
      if (flashing) s.x += Math.sin(now * 0.08) * 4;
      switch (e.kind) {
        case "Tree": this._tree(ctx, e, s, state); break;
        case "Sprout": this._sprout(ctx, e, s, state); break;
        case "PoliceOfficer": this._officer(ctx, e, s); break;
        case "SolarPanel": this._solar(ctx, e, s); break;
        case "Rock": this._rock(ctx, s); break;
        case "RegularLumberjack": case "ChainsawBrute": case "BulldozerMech": case "CeoPolluterBoss": case "MegaLumberjack": this._lumberjack(ctx, e, s); break;
        default: this._structure(ctx, e, s, state); break;
      }
      if (flashing) this._aura(ctx, s.x, s.y, 30, "rgba(255,255,255,0.4)");
      if (e.max_hp > 0 && (e.hp < e.max_hp || e.kind === "Sprout" || String(e.kind).includes("Lumberjack")))
        this._hpBar(ctx, s, e.hp / e.max_hp, e.shield_hp > 0 ? e.shield_hp : null);
      if (e.poisoned) this._dot(ctx, s, "#8a2be2", -8);
      if (e.slowed) this._dot(ctx, s, "#40E0D0", 8);
      if (e.stunned) this._dot(ctx, s, "#ffff00", 0);
    } }
  _tree(ctx, e, s, state) {
    const stage = e.tree_stage || "Sapling";
    const size = TREE_SZ[stage] ?? 48;
    if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) this._ownerRing(ctx, s);
    const img = this._img("tree");
    if (stage === "Sapling") { // legacy green sapling + growth countdown text (60..0)
      if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
      else { ctx.fillStyle = "#00ff00"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
      ctx.save(); ctx.globalAlpha = 0.5; ctx.fillStyle = "#00ff00";
      ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size);
      if (e.sapling_countdown != null) { ctx.globalAlpha = 1; ctx.font = "bold 13px monospace"; ctx.textAlign = "center";
        const cd = String(Math.max(0, e.sapling_countdown));
        ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3; ctx.strokeText(cd, s.x, s.y - size / 2 - 6);
        ctx.fillStyle = "#00ff00"; ctx.fillText(cd, s.x, s.y - size / 2 - 6); }
      ctx.restore(); return; }
    if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
    else { ctx.fillStyle = "#8B4513"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
    if (stage === "AncientWorldTree") this._aura(ctx, s.x, s.y, size * 0.75, "rgba(255,215,0,0.35)"); // golden aura
    if (stage === "GoldenEcoShrine") {
      this._aura(ctx, s.x, s.y, size * 0.7, "rgba(0,255,255,0.3)"); // cyan/gold aura
      this._aura(ctx, s.x, s.y, size * 0.55, "rgba(255,215,0,0.25)");
      if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) {
        // Dashed golden Sanctuary Healing Zone (180px) + Home Base label.
        ctx.save(); ctx.setLineDash([12, 10]); ctx.lineWidth = 3; ctx.strokeStyle = "rgba(255,215,0,0.55)";
        ctx.beginPath(); ctx.arc(s.x, s.y, 180, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
        ctx.fillStyle = "rgba(255,215,0,0.05)"; ctx.fill();
        const txt = "🏡 SANCTUARY CORE (+HP / +⚗)";
        ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
        ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(txt, s.x, s.y - size / 2 - 14);
        ctx.fillStyle = "#ffd700"; ctx.fillText(txt, s.x, s.y - size / 2 - 14); ctx.restore(); } }
    const cos = state?.self_state?.equipped_cosmetics?.tree; // Sakura / Cyber-Pine variants
    if (cos === "tree_cherry_blossom") this._canopy(ctx, s, size, "#ffb7c5");
    else if (cos === "tree_cyber_pine") this._canopy(ctx, s, size, "#00f5d4"); }
  _canopy(ctx, s, size, color) {
    ctx.save(); ctx.globalAlpha = 0.55; ctx.fillStyle = color;
    ctx.beginPath(); ctx.arc(s.x, s.y - size * 0.2, size * 0.55, 0, 6.284); ctx.fill(); ctx.restore(); }
  _sprout(ctx, e, s, state) {
    const skin = e.cosmetic_skin, size = 48;
    const isSelf = e.id === state?.self_state?.entity_id;
    if (isSelf) { // emerald ground ring + golden aim chevron
      this._aura(ctx, s.x, s.y + 14, 27, "rgba(80,250,123,0.18)");
      ctx.save(); ctx.strokeStyle = "rgba(80,250,123,0.9)"; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.ellipse(s.x, s.y + 14, 24, 10, 0, 0, 6.284); ctx.stroke();
      ctx.translate(s.x + Math.cos(this.aimAngle) * 46, s.y + Math.sin(this.aimAngle) * 46); ctx.rotate(this.aimAngle);
      ctx.beginPath(); ctx.moveTo(8, 0); ctx.lineTo(-4, -7); ctx.lineTo(-1, 0); ctx.lineTo(-4, 7); ctx.closePath();
      ctx.fillStyle = "rgba(255,215,0,0.9)"; ctx.fill(); ctx.restore();
      if (this.swingTimer > 0) this._swingArc(ctx, s); }
    if (skin === "skin_daisy") this._aura(ctx, s.x, s.y, 30, "rgba(255,255,200,0.35)");
    if (skin === "skin_solar_knight") this._aura(ctx, s.x, s.y, 32, "rgba(0,229,255,0.3)");
    if (skin === "skin_gaia_avatar") this._aura(ctx, s.x, s.y, 36, "rgba(80,255,120,0.35)");
    const img = this._img(SPROUT_IMGS[e.facing] || "sproutFront");
    if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
    else { ctx.fillStyle = "#2e8b57"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
    if (skin === "skin_solar_knight") { ctx.save(); ctx.globalAlpha = 0.8; ctx.fillStyle = "#00e5ff"; ctx.fillRect(s.x - 10, s.y - 14, 20, 5); ctx.restore(); } // visor
    if (e.label) { // floating class/level tag
      const txt = `${e.is_bot ? "[AI] " : ""}${e.label}${e.level != null ? ` Lv${e.level}` : ""}${e.sprout_class ? ` [${e.sprout_class}]` : ""}`;
      ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.fillStyle = e.is_bot ? "#9fd8b0" : "#ffffff";
      ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3;
      ctx.strokeText(txt, s.x, s.y - 34); ctx.fillText(txt, s.x, s.y - 34); ctx.restore(); }
    if (e.cosmetic_skin === "supporter") this._crown(ctx, s.x, s.y - 44); // 👑 badge
  }
  _swingArc(ctx, s) {
    // Animated melee slash arc + leaf-blade/axe sweeping toward the swing angle.
    const prog = 1 - this.swingTimer / SWING_MS, a = this.swingAngle;
    const from = a - 1.1 + prog * 2.2, lead = from + 0.9;
    ctx.save(); ctx.lineCap = "round";
    ctx.strokeStyle = "#2e8b57"; ctx.lineWidth = 10; ctx.globalAlpha = 0.45;
    ctx.beginPath(); ctx.arc(s.x, s.y, 40, from, lead); ctx.stroke();
    ctx.strokeStyle = "rgba(190,255,170,0.95)"; ctx.lineWidth = 4; ctx.globalAlpha = 1;
    ctx.beginPath(); ctx.arc(s.x, s.y, 40, from, lead); ctx.stroke();
    ctx.translate(s.x + Math.cos(lead) * 46, s.y + Math.sin(lead) * 46); ctx.rotate(lead);
    ctx.strokeStyle = "#5a3a1a"; ctx.lineWidth = 4; // axe handle
    ctx.beginPath(); ctx.moveTo(-14, 0); ctx.lineTo(2, 0); ctx.stroke();
    ctx.fillStyle = "#9cff6f"; // leaf blade
    ctx.beginPath(); ctx.moveTo(14, 0); ctx.quadraticCurveTo(2, -10, -8, 0); ctx.quadraticCurveTo(2, 10, 14, 0); ctx.fill();
    ctx.restore(); }
  _officer(ctx, e, s) {
    const bee = e.cosmetic_skin === "drone_bumblebee"; // Bumblebee drone skin
    ctx.save(); ctx.fillStyle = bee ? "#ffd700" : "#40E0D0";
    ctx.beginPath(); ctx.arc(s.x, s.y, 12, 0, 6.284); ctx.fill();
    if (bee) { ctx.fillStyle = "#1a1a1a"; ctx.fillRect(s.x - 12, s.y - 2, 24, 4); ctx.fillRect(s.x - 9, s.y + 5, 18, 4); }
    else { ctx.fillStyle = "#ffffff"; ctx.fillRect(s.x - 3, s.y - 3, 6, 6); }
    ctx.restore(); }
  _solar(ctx, e, s) {
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate((e.angle || 0) * 0.2);
    ctx.fillStyle = "#f1c40f"; ctx.fillRect(-24, -16, 48, 32);
    ctx.strokeStyle = "#b8860b"; ctx.lineWidth = 2;
    for (let i = 1; i < 4; i++) { ctx.beginPath(); ctx.moveTo(-24 + i * 12, -16); ctx.lineTo(-24 + i * 12, 16); ctx.stroke(); }
    ctx.restore(); }
  _structure(ctx, e, s, state) {
    const st = STRUCT[e.kind] || { color: "#888888" };
    if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) this._ownerRing(ctx, s);
    ctx.save(); ctx.fillStyle = st.color; ctx.fillRect(s.x - 24, s.y - 24, 48, 48);
    ctx.strokeStyle = "rgba(0,0,0,0.6)"; ctx.lineWidth = 2; ctx.strokeRect(s.x - 24, s.y - 24, 48, 48);
    if (e.kind === "EcoTurret" || e.kind === "SeedMortar") { // aimed barrel
      ctx.translate(s.x, s.y); ctx.rotate(e.angle || 0); ctx.fillRect(0, -5, 30, 10); ctx.translate(-s.x, -s.y); }
    if (st.badge) { // police badge emblem
      ctx.fillStyle = "#ffffff"; ctx.beginPath(); ctx.arc(s.x, s.y, 14, 0, 6.284); ctx.fill();
      ctx.fillStyle = st.color; ctx.font = "bold 16px sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillText(st.badge, s.x, s.y + 1); ctx.textBaseline = "alphabetic"; }
    if (e.kind === "VineWall" || e.kind === "PoisonThornWall") {
      ctx.strokeStyle = e.kind === "VineWall" ? "#1e6b3c" : "#6a1be2";
      for (let i = 0; i < 3; i++) { ctx.beginPath(); ctx.moveTo(s.x - 20 + i * 18, s.y + 18);
        ctx.quadraticCurveTo(s.x - 12 + i * 18, s.y - 10, s.x - 18 + i * 18, s.y - 20); ctx.stroke(); } }
    ctx.restore(); }
  _lumberjack(ctx, e, s) {
    const [scale, tint, aura] = LJ[e.kind] || LJ.RegularLumberjack;
    const size = 48 * scale;
    if (aura) this._aura(ctx, s.x, s.y, size * 0.6, this._hexA(aura, 0.3));
    const img = this._img("lumberjack");
    if (img) { ctx.save(); ctx.globalAlpha = 0.85; ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
      ctx.globalAlpha = 0.3; ctx.fillStyle = tint; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size); ctx.restore(); }
    else { ctx.fillStyle = tint; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size); }
    if (e.label) { ctx.save(); ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.fillStyle = "#ff6b6b"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - size / 2 - 10); ctx.fillText(e.label, s.x, s.y - size / 2 - 10); ctx.restore(); }
  }
  _projectiles(ctx, projectiles, shake) {
    for (const p of projectiles) {
      const s = this.worldToScreen(p.x, p.y, shake);
      const dir = Math.atan2(p.vy, p.vx), color = p.color || "#ffff00";
      for (let i = 0; i < 5; i++) { // 5-segment legacy tracer trail behind the bullet head
        const d = (i + 1) * 6;
        ctx.globalAlpha = (1 - i / 5) * 0.9; ctx.fillStyle = color; ctx.beginPath();
        ctx.arc(s.x - Math.cos(dir) * d, s.y - Math.sin(dir) * d, Math.max(1.5, (p.radius || 3) * (1 - i / 6)), 0, 6.284); ctx.fill(); }
      ctx.globalAlpha = 1; ctx.fillStyle = color;
      ctx.beginPath(); ctx.arc(s.x, s.y, p.radius || 3, 0, 6.284); ctx.fill(); }
  }
  _ghost(ctx, ghost, state) {
    // Build preview: dashed 480px (7.5 tile) range ring around the player,
    // hovered tile highlight (green in range / red out of range), slot cost label.
    const selfId = state?.self_state?.entity_id;
    const self = selfId != null && state?.entities?.find ? state.entities.find((e) => e.id === selfId) : null;
    const px = self ? self.x : this.camera.x, py = self ? self.y : this.camera.y;
    const w = this.screenToWorld(ghost.screenX, ghost.screenY);
    const tx = Math.floor(w.x / TILE) * TILE + TILE / 2, ty = Math.floor(w.y / TILE) * TILE + TILE / 2;
    const s = this.worldToScreen(tx, ty), c = this.worldToScreen(px, py);
    const inRange = Math.hypot(tx - px, ty - py) <= BUILD_RANGE, color = inRange ? "#00ff00" : "#ff0000";
    ctx.save(); ctx.setLineDash([10, 8]); ctx.lineWidth = 2;
    ctx.strokeStyle = inRange ? "rgba(0,255,0,0.6)" : "rgba(255,0,0,0.6)";
    ctx.beginPath(); ctx.arc(c.x, c.y, BUILD_RANGE, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
    ctx.globalAlpha = 0.45; ctx.strokeStyle = color; ctx.lineWidth = 3;
    ctx.strokeRect(s.x - TILE / 2, s.y - TILE / 2, TILE, TILE);
    ctx.globalAlpha = 0.15; ctx.fillStyle = color; ctx.fillRect(s.x - TILE / 2, s.y - TILE / 2, TILE, TILE);
    const label = GHOST_LABELS[ghost.slot] || "";
    ctx.globalAlpha = 1; ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(label, s.x, s.y - TILE / 2 - 8);
    ctx.fillStyle = color; ctx.fillText(label, s.x, s.y - TILE / 2 - 8); ctx.restore(); }
  _bossBar(ctx, b) {
    const w = Math.min(520, this.w * 0.5), x = (this.w - w) / 2, y = 64;
    ctx.save(); ctx.fillStyle = "rgba(0,0,0,0.6)"; ctx.fillRect(x - 4, y - 4, w + 8, 28);
    ctx.fillStyle = "#3a0000"; ctx.fillRect(x, y, w, 20);
    ctx.fillStyle = "#ff2222"; ctx.fillRect(x, y, w * Math.max(0, Math.min(1, b.hp / b.maxHp)), 20);
    ctx.font = "bold 14px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.fillStyle = "#ffffff";
    ctx.fillText(`${b.label}  ${Math.max(0, b.hp)} / ${b.maxHp}`, this.w / 2, y + 15); ctx.restore(); }
  _rock(ctx, s) {
    ctx.save(); ctx.fillStyle = "#808080"; ctx.beginPath();
    ctx.moveTo(s.x - 20, s.y + 16); ctx.lineTo(s.x - 10, s.y - 16); ctx.lineTo(s.x + 12, s.y - 12); ctx.lineTo(s.x + 20, s.y + 16);
    ctx.closePath(); ctx.fill(); ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.stroke(); ctx.restore(); }
  _hpBar(ctx, s, frac, shield) {
    const w = 44, h = 5, x = s.x - w / 2, y = s.y + 28;
    ctx.fillStyle = "rgba(0,0,0,0.6)"; ctx.fillRect(x - 1, y - 1, w + 2, h + 2);
    ctx.fillStyle = `hsl(${Math.max(0, Math.min(120, Math.round(frac * 120)))},80%,45%)`; // dynamic hsl
    ctx.fillRect(x, y, w * Math.max(0, Math.min(1, frac)), h);
    if (shield != null && shield > 0) { ctx.fillStyle = "#40E0D0"; ctx.fillRect(x, y - 4, w, 2); } }
  _dot(ctx, s, color, dx) { ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x + dx, s.y + 34, 3, 0, 6.284); ctx.fill(); }
  _aura(ctx, x, y, r, rgba) { ctx.save(); ctx.fillStyle = rgba; ctx.beginPath(); ctx.arc(x, y, r, 0, 6.284); ctx.fill(); ctx.restore(); }
  _ownerRing(ctx, s) { ctx.save(); ctx.strokeStyle = "rgba(80,250,123,0.55)"; ctx.lineWidth = 2; ctx.beginPath(); ctx.ellipse(s.x, s.y + 20, 26, 10, 0, 0, 6.284); ctx.stroke(); ctx.restore(); }
  _hexA(hex, a) { const n = hex.replace("#", ""); return `rgba(${parseInt(n.slice(0, 2), 16)},${parseInt(n.slice(2, 4), 16)},${parseInt(n.slice(4, 6), 16)},${a})`; }
  _crown(ctx, x, y) {
    ctx.save(); ctx.fillStyle = "#ffd700"; ctx.beginPath();
    ctx.moveTo(x - 8, y + 4); ctx.lineTo(x - 8, y - 4); ctx.lineTo(x - 4, y); ctx.lineTo(x, y - 7);
    ctx.lineTo(x + 4, y); ctx.lineTo(x + 8, y - 4); ctx.lineTo(x + 8, y + 4);
    ctx.closePath(); ctx.fill(); ctx.restore(); }
  _compass(ctx, state) {
    // Raid radar: green/gold Home pointer when the player's Sanctuary is
    // off-screen, plus a pulsing red chevron toward the nearest Lumberjack.
    const selfId = state?.self_state?.entity_id, pid = state?.self_state?.player_id;
    const ents = state?.entities, self = ents?.find((e) => e.id === selfId);
    if (!self) return;
    let home = null, homeD = Infinity, threat = null, threatD = THREAT_RANGE;
    for (const e of ents) {
      const d = Math.hypot(e.x - self.x, e.y - self.y);
      if (e.kind === "Tree" && e.tree_stage === "GoldenEcoShrine" && e.owner_id === pid && d < homeD) { home = e; homeD = d; }
      if (String(e.kind).includes("Lumberjack") && d < threatD) { threat = e; threatD = d; } }
    const cx = this.w / 2, cy = this.h / 2;
    if (home && homeD > HOME_OFFSCREEN)
      this._pointer(ctx, cx, cy, Math.atan2(home.y - self.y, home.x - self.x), HOME_ARROW_DIST, "rgba(80,250,123,0.95)", "rgba(255,215,0,0.9)", "🏡 Home");
    if (threat) {
      const pulse = 0.55 + 0.45 * Math.abs(Math.sin(performance.now() * 0.006));
      this._pointer(ctx, cx, cy, Math.atan2(threat.y - self.y, threat.x - self.x), THREAT_ARROW_DIST, `rgba(255,60,60,${pulse.toFixed(2)})`, null, null); } }
  _pointer(ctx, cx, cy, ang, dist, fill, stroke, label) {
    ctx.save();
    ctx.translate(cx + Math.cos(ang) * dist, cy + Math.sin(ang) * dist); ctx.rotate(ang);
    ctx.beginPath(); ctx.moveTo(11, 0); ctx.lineTo(-6, -8); ctx.lineTo(-2, 0); ctx.lineTo(-6, 8); ctx.closePath();
    ctx.fillStyle = fill;
    if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = 2; ctx.stroke(); }
    ctx.fill(); ctx.restore();
    if (!label) return;
    const lx = cx + Math.cos(ang) * (dist + 40), ly = cy + Math.sin(ang) * (dist + 40);
    ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(label, lx, ly + 4);
    ctx.fillStyle = "#7dffa8"; ctx.fillText(label, lx, ly + 4); ctx.restore(); }
}
