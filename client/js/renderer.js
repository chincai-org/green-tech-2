// 60 FPS canvas renderer: legacy PNG sprites, rich structure/rock art, projectiles,
// climate-tinted world, tile grid, aim/swing combat, build ghost, emote bubbles,
// Sanctuary Core / raid-radar compass visuals.

const TILE = 64;
const IMG_PATHS = { tree: "assets/img/tree.png", lumberjack: "assets/img/lumberjack.png", sproutFront: "assets/img/sproutFront.png", sproutBack: "assets/img/sproutBack.png", sproutLeft: "assets/img/sproutLeft.png", sproutRight: "assets/img/sproutRight.png" };
const SPROUT_IMGS = { Front: "sproutFront", Back: "sproutBack", Left: "sproutLeft", Right: "sproutRight" };
const CLIMATE_TINTS = { GaiaBloom: "rgba(160,255,170,0.10)", Cool: null, SmogHaze: "rgba(90,90,80,0.16)", AcidRain: "rgba(140,200,60,0.14)", MegaLumberjackBoss: "rgba(120,60,0,0.12)", ClimateCatastrophe: "rgba(200,60,20,0.22)" };
// Lumberjack faction visuals: [scale, tint, aura].
const LJ = { RegularLumberjack: [1, "#808080", null], ChainsawBrute: [1.35, "#a0522d", "#ff8c00"], BulldozerMech: [1.7, "#4a4a5a", "#ff4500"], CeoPolluterBoss: [2.1, "#1a1a2e", "#a020f0"], MegaLumberjack: [2.8, "#3a3a3a", "#ff0000"] };
const STRUCT = { PoliceStation: { color: "#ff0000", badge: "P" }, SwatBarracks: { color: "#00008b", badge: "S" }, EcoRangerOutpost: { color: "#0e7c66", badge: "E" }, SolarPanel: { color: "#f1c40f" }, VineWall: { color: "#2e8b57" }, PoisonThornWall: { color: "#8a2be2" }, EcoTurret: { color: "#40E0D0" }, SeedMortar: { color: "#228b22" }, Rock: { color: "#808080" }, OvergrowthPatch: { color: "#1e7a4a" } };
const TREE_SZ = { Sapling: 24, Young: 40, Mature: 56, AncientWorldTree: 76, GoldenEcoShrine: 70 };
const EMOTE_ICONS = { emote_wave: "👋", emote_laugh: "😂", emote_cry: "😢", emote_salute: "🫡", emote_nature_salute: "🌿🫡" };
const ORDER = { Rock: 0, VineWall: 1, PoisonThornWall: 1, OvergrowthPatch: 1, SolarPanel: 2, EcoTurret: 2, SeedMortar: 2, PoliceStation: 3, SwatBarracks: 3, EcoRangerOutpost: 3, Tree: 4, PoliceOfficer: 5, Sprout: 6, RegularLumberjack: 6, ChainsawBrute: 6, BulldozerMech: 6, CeoPolluterBoss: 7, MegaLumberjack: 8 };
const GHOST_LABELS = ["1: Sapling (2🪵)", "2: Police Station (50🪵)", "3: Solar Panel (25🪵 10🌿)", "4: Vine Wall (12🪵 4🌿)", "5: Eco-Turret (70🪵 30🌿)"];
const SWING_MS = 300, HIT_FLASH_MS = 160, BUILD_RANGE = 896, HOME_ARROW_DIST = 70, THREAT_ARROW_DIST = 60, HOME_OFFSCREEN = 450, THREAT_RANGE = 900;

export class Renderer {
  constructor(canvasId = "game-canvas") {
    this.canvas = typeof canvasId === "string" ? document.getElementById(canvasId) : canvasId;
    this.ctx = this.canvas.getContext("2d"); this.images = {}; this.camera = { x: 6400, y: 6400 };
    this.aimAngle = 0; this.swingTimer = 0; this.swingAngle = 0;
    this.lastHpById = new Map(); this.hitFlashById = new Map(); this.emotes = new Map(); this._lastDraw = performance.now();
    for (const [key, path] of Object.entries(IMG_PATHS)) { const img = new Image(); img.src = path; this.images[key] = img; }
    this.resize(); addEventListener("resize", () => this.resize()); }
  resize() { this.canvas.width = innerWidth; this.canvas.height = innerHeight; this.w = this.canvas.width; this.h = this.canvas.height; }
  worldToScreen(x, y, sh = { x: 0, y: 0 }) { return { x: x - this.camera.x + this.w / 2 + sh.x, y: y - this.camera.y + this.h / 2 + sh.y }; }
  screenToWorld(sx, sy) { return { x: sx + this.camera.x - this.w / 2, y: sy + this.camera.y - this.h / 2 }; }
  setCamera(x, y) { this.camera.x = x; this.camera.y = y; }
  setAim(angle) { this.aimAngle = angle; } // live aim angle for the local player's chevron
  triggerSwing(angle) { this.swingTimer = SWING_MS; this.swingAngle = angle; }
  _img(key) { const i = this.images[key]; return i && i.complete && i.naturalWidth > 0 ? i : null; }
  showEmote(playerId, emoteId) { // canvas speech bubble for ~2.8s
    this.emotes.set(playerId, { icon: EMOTE_ICONS[emoteId] ?? "🌱", expires: performance.now() + 2800 }); }

  /** Main frame draw. state: renderState; opts: { ghost, bossBar }. */
  draw(state, particles, shake = { x: 0, y: 0 }, opts = {}) {
    const ctx = this.ctx, now = performance.now();
    this.swingTimer = Math.max(0, this.swingTimer - Math.max(0, now - this._lastDraw)); this._lastDraw = now;
    if (this.lastHpById.size > 500) { this.lastHpById.clear(); this.hitFlashById.clear(); }
    ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.fillStyle = "#1c6340"; ctx.fillRect(0, 0, this.w, this.h); // dark forest green
    if (!state) return;
    this._gridLines(shake);
    if (state.entities) this._entities(ctx, state.entities, shake, state, now);
    if (state.projectiles) this._projectiles(ctx, state.projectiles, shake);
    if (!opts.ghost && state?.entities && state?.self_state) this._meleeTargetRing(ctx, state, shake);
    if (opts.ghost) this._ghost(ctx, opts.ghost, state);
    if (particles) { ctx.save(); ctx.translate(-this.camera.x + this.w / 2 + shake.x, -this.camera.y + this.h / 2 + shake.y); particles.draw(ctx); ctx.restore(); }
    const tint = state.climate && CLIMATE_TINTS[state.climate.active_event];
    if (tint) { ctx.fillStyle = tint; ctx.fillRect(0, 0, this.w, this.h); }
    if (opts.bossBar) this._bossBar(ctx, opts.bossBar);
    this._compass(ctx, state); }
  _gridLines(shake) { // Legacy 1px black grid, matching reference/green-tech/sketch.js.
    const ctx = this.ctx, offX = ((this.camera.x - this.w / 2 + shake.x) % TILE + TILE) % TILE, offY = ((this.camera.y - this.h / 2 + shake.y) % TILE + TILE) % TILE;
    ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1; ctx.beginPath();
    for (let x = -offX; x <= this.w; x += TILE) { ctx.moveTo(x + 0.5, 0); ctx.lineTo(x + 0.5, this.h); }
    for (let y = -offY; y <= this.h; y += TILE) { ctx.moveTo(0, y + 0.5); ctx.lineTo(this.w, y + 0.5); }
    ctx.stroke(); }
  _entities(ctx, entities, shake, state, now) {
    const sorted = [...entities].sort((a, b) => (ORDER[a.kind] ?? 5) - (ORDER[b.kind] ?? 5) || a.y - b.y);
    for (const e of sorted) {
      const s = this.worldToScreen(e.x, e.y, shake);
      if (s.x < -80 || s.x > this.w + 80 || s.y < -60 || s.y > this.h + 16) continue;
      // Hit detection: HP drop triggers a short hit-flash + horizontal shake.
      const prevHp = this.lastHpById.get(e.id);
      if (prevHp !== undefined && e.hp < prevHp) this.hitFlashById.set(e.id, now + HIT_FLASH_MS);
      this.lastHpById.set(e.id, e.hp);
      const flashing = (this.hitFlashById.get(e.id) ?? 0) > now; if (flashing) s.x += Math.sin(now * 0.08) * 4;
      switch (e.kind) {
        case "Tree": this._tree(ctx, e, s, state); break;
        case "Sprout": this._sprout(ctx, e, s, state); break;
        case "PoliceOfficer": this._officer(ctx, e, s); break;
        case "SolarPanel": this._solar(ctx, e, s); break;
        case "Rock": this._rock(ctx, s); break;
        case "OvergrowthPatch": this._overgrowth(ctx, e, s); break;
        case "RegularLumberjack": case "ChainsawBrute": case "BulldozerMech": case "CeoPolluterBoss": case "MegaLumberjack": this._lumberjack(ctx, e, s); break;
        default: this._structure(ctx, e, s, state); break; }
      if (flashing) this._aura(ctx, s.x, s.y, 30, "rgba(255,255,255,0.4)");
      if (e.max_hp > 0 && (e.hp < e.max_hp || e.kind === "Sprout" || String(e.kind).includes("Lumberjack")))
        this._hpBar(ctx, s, e.hp / e.max_hp, e.shield_hp > 0 ? e.shield_hp : null);
      if (e.poisoned) this._dot(ctx, s, "#8a2be2", -8);
      if (e.slowed) this._dot(ctx, s, "#40E0D0", 8);
      if (e.stunned) this._dot(ctx, s, "#ffff00", 0); } }
  _tree(ctx, e, s, state) {
    const stage = e.tree_stage || "Sapling", size = TREE_SZ[stage] ?? 48, img = this._img("tree");
    if (e.blessed) { this._aura(ctx, s.x, s.y, size * 0.65, "rgba(255, 215, 0, 0.32)"); // Blessed Golden Sapling: shimmer + ✨
      ctx.save(); ctx.font = "13px 'Segoe UI Emoji','Noto Color Emoji',sans-serif"; ctx.textAlign = "center"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText("✨", s.x, s.y - size / 2 - 20); ctx.fillStyle = "#ffd700"; ctx.fillText("✨", s.x, s.y - size / 2 - 20); ctx.restore(); }
    if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) this._ownerRing(ctx, s);
    if (stage === "Sapling") { // legacy green sapling + growth countdown text (60..0)
      if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
      else { ctx.fillStyle = "#00ff00"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
      ctx.save(); ctx.globalAlpha = 0.5; ctx.fillStyle = "#00ff00"; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size);
      if (e.sapling_countdown != null) { ctx.globalAlpha = 1; ctx.font = "bold 13px monospace"; ctx.textAlign = "center";
        const cd = String(Math.max(0, e.sapling_countdown)); ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3;
        ctx.strokeText(cd, s.x, s.y - size / 2 - 6); ctx.fillStyle = "#00ff00"; ctx.fillText(cd, s.x, s.y - size / 2 - 6); }
      ctx.restore(); return; }
    if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
    else { ctx.fillStyle = "#8B4513"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
    if (stage === "AncientWorldTree") this._aura(ctx, s.x, s.y, size * 0.75, "rgba(255,215,0,0.35)"); // golden aura
    if (stage === "GoldenEcoShrine") {
      this._aura(ctx, s.x, s.y, size * 0.7, "rgba(0,255,255,0.3)"); this._aura(ctx, s.x, s.y, size * 0.55, "rgba(255,215,0,0.25)"); // cyan/gold aura
      if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) {
        // Dashed golden Sanctuary Healing Zone (180px) + Home Base label.
        ctx.save(); ctx.setLineDash([12, 10]); ctx.lineWidth = 3; ctx.strokeStyle = "rgba(255,215,0,0.55)";
        ctx.beginPath(); ctx.arc(s.x, s.y, 180, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
        ctx.fillStyle = "rgba(255,215,0,0.05)"; ctx.fill();
        const txt = "🏡 SANCTUARY CORE (+HP / +⚗)"; ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
        ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(txt, s.x, s.y - size / 2 - 14);
        ctx.fillStyle = "#ffd700"; ctx.fillText(txt, s.x, s.y - size / 2 - 14); ctx.restore(); } }
    const cos = state?.self_state?.equipped_cosmetics?.tree; // Sakura / Cyber-Pine variants
    if (cos === "tree_cherry_blossom") this._canopy(ctx, s, size, "#ffb7c5"); else if (cos === "tree_cyber_pine") this._canopy(ctx, s, size, "#00f5d4"); }
  _canopy(ctx, s, size, color) {
    ctx.save(); ctx.globalAlpha = 0.55; ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x, s.y - size * 0.2, size * 0.55, 0, 6.284); ctx.fill(); ctx.restore(); }
  _sprout(ctx, e, s, state) {
    const skin = e.cosmetic_skin, size = 48, isSelf = e.id === state?.self_state?.entity_id;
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
    if (e.firebird_active) { const p = 0.75 + 0.25 * Math.abs(Math.sin(performance.now() * 0.006)); this._aura(ctx, s.x, s.y, 34 * p, "rgba(255, 123, 37, 0.35)"); // Firebird Frenzy ember-gold aura
      ctx.save(); ctx.globalAlpha = p; ctx.strokeStyle = "#ffd700"; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(s.x, s.y, 40 * p, 0, 6.284); ctx.stroke(); ctx.restore(); }
    const img = this._img(SPROUT_IMGS[e.facing] || "sproutFront");
    if (img) ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
    else { ctx.fillStyle = "#2e8b57"; ctx.beginPath(); ctx.arc(s.x, s.y, size / 2, 0, 6.284); ctx.fill(); }
    if (skin === "skin_solar_knight") { ctx.save(); ctx.globalAlpha = 0.8; ctx.fillStyle = "#00e5ff"; ctx.fillRect(s.x - 10, s.y - 14, 20, 5); ctx.restore(); } // visor
    if (e.label) { // floating class/level tag
      const txt = `${e.is_bot ? "[AI] " : ""}${e.label}${e.level != null ? ` Lv${e.level}` : ""}${e.sprout_class ? ` [${e.sprout_class}]` : ""}`;
      ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.fillStyle = e.is_bot ? "#9fd8b0" : "#ffffff";
      ctx.strokeStyle = "rgba(0,0,0,0.8)"; ctx.lineWidth = 3;
      ctx.strokeText(txt, s.x, s.y - 34); ctx.fillText(txt, s.x, s.y - 34); ctx.restore(); }
    if (e.cosmetic_skin === "supporter") this._crown(ctx, s.x, s.y - 44); // 👑 badge
    const ownerId = e.owner_id != null ? e.owner_id : (isSelf ? state?.self_state?.player_id : null);
    const em = ownerId != null ? this.emotes.get(ownerId) : null; // white emote speech pill
    if (em && em.expires > performance.now()) {
      const bw = Math.max(26, ctx.measureText(em.icon).width + 14), bx = s.x - bw / 2, by = s.y - 70;
      ctx.save(); ctx.globalAlpha = 0.92; ctx.fillStyle = "#ffffff"; ctx.strokeStyle = "rgba(0,0,0,0.45)"; ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.roundRect(bx, by, bw, 22, 11); ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(s.x - 5, by + 21); ctx.lineTo(s.x, by + 28); ctx.lineTo(s.x + 5, by + 21); ctx.closePath(); ctx.fill();
      ctx.globalAlpha = 1; ctx.font = "18px 'Segoe UI Emoji', 'Noto Color Emoji', sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillStyle = "#1c1c1c"; ctx.fillText(em.icon, s.x, by + 12); ctx.textBaseline = "alphabetic"; ctx.restore(); } }
  _swingArc(ctx, s) { // Animated melee slash arc + leaf-blade/axe sweeping toward the swing angle.
    const prog = 1 - this.swingTimer / SWING_MS, a = this.swingAngle, from = a - 1.1 + prog * 2.2, lead = from + 0.9;
    ctx.save(); ctx.lineCap = "round";
    ctx.strokeStyle = "#2e8b57"; ctx.lineWidth = 10; ctx.globalAlpha = 0.45; ctx.beginPath(); ctx.arc(s.x, s.y, 40, from, lead); ctx.stroke();
    ctx.strokeStyle = "rgba(190,255,170,0.95)"; ctx.lineWidth = 4; ctx.globalAlpha = 1; ctx.beginPath(); ctx.arc(s.x, s.y, 40, from, lead); ctx.stroke();
    ctx.translate(s.x + Math.cos(lead) * 46, s.y + Math.sin(lead) * 46); ctx.rotate(lead);
    ctx.strokeStyle = "#5a3a1a"; ctx.lineWidth = 4; ctx.beginPath(); ctx.moveTo(-14, 0); ctx.lineTo(2, 0); ctx.stroke(); // axe handle
    ctx.fillStyle = "#9cff6f"; ctx.beginPath(); ctx.moveTo(14, 0); ctx.quadraticCurveTo(2, -10, -8, 0); ctx.quadraticCurveTo(2, 10, 14, 0); ctx.fill(); // leaf blade
    ctx.restore(); }
  _officer(ctx, e, s) {
    const bee = e.cosmetic_skin === "drone_bumblebee"; // Bumblebee drone skin
    ctx.save(); ctx.fillStyle = bee ? "#ffd700" : "#40E0D0"; ctx.beginPath(); ctx.arc(s.x, s.y, 12, 0, 6.284); ctx.fill();
    if (bee) { ctx.fillStyle = "#1a1a1a"; ctx.fillRect(s.x - 12, s.y - 2, 24, 4); ctx.fillRect(s.x - 9, s.y + 5, 18, 4); } else { ctx.fillStyle = "#ffffff"; ctx.fillRect(s.x - 3, s.y - 3, 6, 6); }
    ctx.restore(); }
  _solar(ctx, e, s) {
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate((e.angle || 0) * 0.2); ctx.fillStyle = "#f1c40f"; ctx.fillRect(-24, -16, 48, 32);
    ctx.strokeStyle = "#b8860b"; ctx.lineWidth = 2;
    for (let i = 1; i < 4; i++) { ctx.beginPath(); ctx.moveTo(-24 + i * 12, -16); ctx.lineTo(-24 + i * 12, 16); ctx.stroke(); }
    ctx.restore(); }
  _structure(ctx, e, s, state) {
    const st = STRUCT[e.kind] || { color: "#888888" };
    if (e.owner_id != null && e.owner_id === state?.self_state?.player_id) this._ownerRing(ctx, s);
    ctx.save();
    if (e.kind === "PoliceStation" || e.kind === "SwatBarracks" || e.kind === "EcoRangerOutpost")
      this._station(ctx, s, e.kind === "PoliceStation" ? "#2e3d4d" : e.kind === "SwatBarracks" ? "#1b2a4a" : "#144d3e", st.badge);
    else if (e.kind === "EcoTurret" || e.kind === "SeedMortar")
      this._turret(ctx, s, e.angle || 0, e.kind === "EcoTurret" ? "#40E0D0" : "#50e07a");
    else if (e.kind === "VineWall" || e.kind === "PoisonThornWall") this._vineWall(ctx, s, e.kind === "VineWall");
    else { ctx.fillStyle = st.color; ctx.fillRect(s.x - 24, s.y - 24, 48, 48); // generic square fallback
      ctx.strokeStyle = "rgba(0,0,0,0.6)"; ctx.lineWidth = 2; ctx.strokeRect(s.x - 24, s.y - 24, 48, 48); }
    ctx.restore(); }
  _station(ctx, s, base, badge) { // armored station w/ cyan visor + beacon light
    const x = s.x - 26, y = s.y - 26, w = 52, h = 52, now = performance.now();
    ctx.fillStyle = base; ctx.strokeStyle = "rgba(0,0,0,0.65)"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(x, y, w, h, 6); ctx.fill(); ctx.stroke();
    ctx.fillStyle = "rgba(0,0,0,0.35)"; ctx.fillRect(x, y, w, 7); // top shadow lip
    for (const [rx, ry] of [[x + 5, y + 14], [x + w - 8, y + 14], [x + 5, y + h - 8], [x + w - 8, y + h - 8]]) ctx.fillRect(rx, ry, 3, 3); // rivets
    ctx.fillStyle = "#40E0D0"; ctx.shadowColor = "#40E0D0"; ctx.shadowBlur = 5; // cyan visor window
    ctx.fillRect(s.x - 15, s.y + 2, 30, 12); ctx.shadowBlur = 0;
    ctx.fillStyle = "rgba(255,255,255,0.5)"; ctx.fillRect(s.x - 13, s.y + 4, 10, 8);
    const ph = Math.sin(now * 0.004), pulse = Math.abs(ph); // red/blue alternating roof beacon
    ctx.fillStyle = ph > 0 ? "#ff2020" : "#3060ff"; ctx.globalAlpha = 0.35 + 0.65 * pulse;
    ctx.shadowColor = ctx.fillStyle; ctx.shadowBlur = 8 * pulse; ctx.beginPath(); ctx.arc(s.x, s.y - 14, 5, 0, 6.284); ctx.fill();
    ctx.globalAlpha = 1; ctx.shadowBlur = 0;
    if (badge) { ctx.fillStyle = "#ffffff"; ctx.beginPath(); ctx.arc(s.x, s.y - 6, 9, 0, 6.284); ctx.fill();
      ctx.fillStyle = base; ctx.font = "bold 13px sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillText(badge, s.x, s.y - 5); ctx.textBaseline = "alphabetic"; } }
  _turret(ctx, s, angle, ring) { // octagonal armored base, rotating dual barrels
    const R = 22, now = performance.now();
    ctx.translate(s.x, s.y); ctx.rotate(angle);
    ctx.strokeStyle = ring; ctx.lineWidth = 3; ctx.globalAlpha = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.003));
    ctx.beginPath(); ctx.arc(0, 0, R + 4, 0, 6.284); ctx.stroke(); ctx.globalAlpha = 1;
    ctx.fillStyle = "#2e3d4d"; ctx.strokeStyle = "rgba(0,0,0,0.65)"; ctx.lineWidth = 2; // octagon plate
    ctx.beginPath();
    for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.284 + 0.3927, p = i === 0 ? "moveTo" : "lineTo"; ctx[p](Math.cos(a) * R, Math.sin(a) * R); }
    ctx.closePath(); ctx.fill(); ctx.stroke();
    ctx.fillStyle = "#1b2a4a"; ctx.fillRect(4, -4, 26, 3); ctx.fillRect(4, 1, 26, 3); // dual barrels
    ctx.fillStyle = "#ffd700"; ctx.shadowColor = "#ffd700"; ctx.shadowBlur = 5; // golden core cap
    ctx.beginPath(); ctx.arc(0, 0, 9.6, 0, 6.284); ctx.fill(); ctx.shadowBlur = 0;
    ctx.fillStyle = "#fff8d0"; ctx.beginPath(); ctx.arc(-2, -2, 4.2, 0, 6.284); ctx.fill(); }
  _vineWall(ctx, s, isVine) { // organic hedge barrier with thorns
    ctx.fillStyle = isVine ? "#1e6b3c" : "#4a154b"; ctx.strokeStyle = "rgba(0,0,0,0.55)"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.roundRect(s.x - 24, s.y - 18, 48, 38, 17); ctx.fill(); ctx.stroke();
    ctx.fillStyle = isVine ? "#2a8a50" : "#5d1e5f"; // inner woven hedge body
    ctx.beginPath(); ctx.roundRect(s.x - 19, s.y - 13, 38, 30, 13); ctx.fill();
    ctx.strokeStyle = isVine ? "#6fd18b" : "#b57ce0"; ctx.lineWidth = 3; ctx.lineCap = "round"; // woven vines
    for (let i = 0; i < 3; i++) { const ox = s.x - 17 + i * 17;
      ctx.beginPath(); ctx.moveTo(ox, s.y + 12); ctx.quadraticCurveTo(ox + 6, s.y - 12, ox + 9, s.y + 6); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(ox + 4, s.y - 9); ctx.quadraticCurveTo(ox - 2, s.y + 8, ox + 2, s.y + 10); ctx.stroke(); }
    ctx.fillStyle = isVine ? "#ffffff" : "#ffd700"; ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1; // 4 sharp thorns
    for (const [tx, ty, a] of [[s.x - 14, s.y - 15, -0.5], [s.x + 14, s.y - 15, 0.5], [s.x - 17, s.y + 6, -2.6], [s.x + 17, s.y + 6, 2.6]]) {
      ctx.save(); ctx.translate(tx, ty); ctx.rotate(a); ctx.beginPath(); ctx.moveTo(0, 5); ctx.lineTo(-3.5, -1); ctx.lineTo(0, -8); ctx.lineTo(3.5, -1); ctx.closePath();
      ctx.fill(); ctx.stroke(); ctx.restore(); } }
  _lumberjack(ctx, e, s) {
    const [scale, tint, aura] = LJ[e.kind] || LJ.RegularLumberjack, size = 48 * scale;
    if (aura) this._aura(ctx, s.x, s.y, size * 0.6, this._hexA(aura, 0.3));
    const img = this._img("lumberjack");
    if (img) { ctx.save(); ctx.globalAlpha = 0.85; ctx.drawImage(img, s.x - size / 2, s.y - size / 2, size, size);
      ctx.globalAlpha = 0.3; ctx.fillStyle = tint; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size); ctx.restore(); }
    else { ctx.fillStyle = tint; ctx.fillRect(s.x - size / 2, s.y - size / 2, size, size); }
    if (e.label) { ctx.save(); ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
      ctx.fillStyle = "#ff6b6b"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3;
      ctx.strokeText(e.label, s.x, s.y - size / 2 - 10); ctx.fillText(e.label, s.x, s.y - size / 2 - 10); ctx.restore(); } }
  _projectiles(ctx, projectiles, shake) {
    for (const p of projectiles) { const s = this.worldToScreen(p.x, p.y, shake), dir = Math.atan2(p.vy, p.vx), color = p.color || "#ffff00";
      for (let i = 0; i < 5; i++) { // 5-segment legacy tracer trail behind the bullet head
        const d = (i + 1) * 6; ctx.globalAlpha = (1 - i / 5) * 0.9; ctx.fillStyle = color; ctx.beginPath();
        ctx.arc(s.x - Math.cos(dir) * d, s.y - Math.sin(dir) * d, Math.max(1.5, (p.radius || 3) * (1 - i / 6)), 0, 6.284); ctx.fill(); }
      ctx.globalAlpha = 1; ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x, s.y, p.radius || 3, 0, 6.284); ctx.fill(); } }
  _ghost(ctx, ghost, state) {
    // Build preview: dashed 480px (7.5 tile) range ring around the player,
    // hovered tile highlight (green in range / red out of range), slot cost label.
    const selfId = state?.self_state?.entity_id, self = selfId != null && state?.entities?.find ? state.entities.find((e) => e.id === selfId) : null;
    const px = self ? self.x : this.camera.x, py = self ? self.y : this.camera.y, w = this.screenToWorld(ghost.screenX, ghost.screenY);
    const tx = Math.floor(w.x / TILE) * TILE + TILE / 2, ty = Math.floor(w.y / TILE) * TILE + TILE / 2;
    const s = this.worldToScreen(tx, ty), c = this.worldToScreen(px, py);
    const inRange = Math.hypot(tx - px, ty - py) <= BUILD_RANGE, color = inRange ? "#00ff00" : "#ff0000";
    ctx.save(); ctx.setLineDash([10, 8]); ctx.lineWidth = 2; ctx.strokeStyle = inRange ? "rgba(0,255,0,0.6)" : "rgba(255,0,0,0.6)";
    ctx.beginPath(); ctx.arc(c.x, c.y, BUILD_RANGE, 0, 6.284); ctx.stroke(); ctx.setLineDash([]);
    ctx.globalAlpha = 0.45; ctx.strokeStyle = color; ctx.lineWidth = 3; ctx.strokeRect(s.x - TILE / 2, s.y - TILE / 2, TILE, TILE);
    ctx.globalAlpha = 0.15; ctx.fillStyle = color; ctx.fillRect(s.x - TILE / 2, s.y - TILE / 2, TILE, TILE);
    const label = GHOST_LABELS[ghost.slot] || "";
    ctx.globalAlpha = 1; ctx.font = "bold 13px 'Segoe UI', sans-serif"; ctx.textAlign = "center";
    ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(label, s.x, s.y - TILE / 2 - 8);
    ctx.fillStyle = color; ctx.fillText(label, s.x, s.y - TILE / 2 - 8); ctx.restore(); }
  _bossBar(ctx, b) {
    const w = Math.min(520, this.w * 0.5), x = (this.w - w) / 2, y = 64;
    ctx.save(); ctx.fillStyle = "rgba(0,0,0,0.6)"; ctx.fillRect(x - 4, y - 4, w + 8, 28); ctx.fillStyle = "#3a0000"; ctx.fillRect(x, y, w, 20);
    ctx.fillStyle = "#ff2222"; ctx.fillRect(x, y, w * Math.max(0, Math.min(1, b.hp / b.maxHp)), 20);
    ctx.font = "bold 14px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.fillStyle = "#ffffff";
    ctx.fillText(`${b.label}  ${Math.max(0, b.hp)} / ${b.maxHp}`, this.w / 2, y + 15); ctx.restore(); }
  _rock(ctx, s) { // 3D facets: light top-left, dark bottom-right
    ctx.save();
    const pts = [[s.x - 20, s.y + 16], [s.x - 10, s.y - 16], [s.x + 12, s.y - 12], [s.x + 20, s.y + 16]];
    const trace = () => { ctx.beginPath(); ctx.moveTo(pts[0][0], pts[0][1]); for (let i = 1; i < 4; i++) ctx.lineTo(pts[i][0], pts[i][1]); ctx.closePath(); };
    trace(); ctx.fillStyle = "#808080"; ctx.fill();
    ctx.beginPath(); ctx.moveTo(pts[0][0], pts[0][1]); ctx.lineTo(pts[1][0], pts[1][1]); ctx.lineTo(s.x, s.y + 2); ctx.closePath(); ctx.fillStyle = "#a6a6a6"; ctx.fill(); // highlight facet
    ctx.beginPath(); ctx.moveTo(pts[2][0], pts[2][1]); ctx.lineTo(pts[3][0], pts[3][1]); ctx.lineTo(s.x, s.y + 2); ctx.closePath(); ctx.fillStyle = "#5c5c5c"; ctx.fill(); // shadow facet
    ctx.strokeStyle = "rgba(0,0,0,0.5)"; ctx.lineWidth = 1.5; trace(); ctx.stroke(); ctx.restore(); }
  _overgrowth(ctx, e, s) { // wild berry/biomass bush + 🌿 +12 harvest tag
    this._aura(ctx, s.x, s.y, 26, "rgba(46,204,113,0.22)"); for (const [x, y, r, c] of [[s.x - 7, s.y + 3, 18, "#1b7a43"], [s.x + 8, s.y + 2, 17, "#27ae60"], [s.x, s.y - 5, 16, "#2ecc71"]]) { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x, y, r, 0, 6.284); ctx.fill(); }
    ctx.save(); ctx.shadowColor = "rgba(0,245,212,0.8)"; ctx.shadowBlur = 6; for (const [x, y, c] of [[s.x - 10, s.y - 4, "#00f5d4"], [s.x + 11, s.y - 2, "#ffd700"], [s.x - 2, s.y + 8, "#00f5d4"], [s.x + 4, s.y - 12, "#ffd700"]]) { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x, y, 3.5, 0, 6.284); ctx.fill(); } ctx.restore();
    const bob = Math.sin(performance.now() * 0.005) * 3; // bobbing golden "?" — Leshy's Lucky Stump badge
    ctx.font = "bold 11px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText("🌿 +12", s.x - 8, s.y - 24); ctx.fillStyle = "#7dffa8"; ctx.fillText("🌿 +12", s.x - 8, s.y - 24);
    ctx.font = "bold 16px 'Segoe UI', sans-serif"; ctx.strokeText("?", s.x + 18, s.y - 25 + bob); ctx.fillStyle = "#ffd700"; ctx.fillText("?", s.x + 18, s.y - 25 + bob); }
  _meleeTargetRing(ctx, state, shake) { // dashed gold ring on nearest Tree/Overgrowth/Lumberjack within 200px
    const self = state.entities.find((e) => e.id === state.self_state.entity_id); if (!self) return; let best = null, bestD = 200;
    for (const e of state.entities) if (e.id !== self.id && (e.kind === "Tree" || e.kind === "OvergrowthPatch" || String(e.kind).includes("Lumberjack"))) { const d = Math.hypot(e.x - self.x, e.y - self.y); if (d < bestD) { best = e; bestD = d; } }
    if (!best) return; const s = this.worldToScreen(best.x, best.y, shake);
    ctx.save(); ctx.setLineDash([8, 6]); ctx.lineWidth = 2.5; ctx.strokeStyle = "rgba(255,215,0,0.55)"; ctx.beginPath(); ctx.arc(s.x, s.y, 28, 0, 6.284); ctx.stroke(); ctx.restore(); }
  _hpBar(ctx, s, frac, shield) {
    const w = 44, h = 5, x = s.x - w / 2, y = s.y + 28;
    ctx.fillStyle = "rgba(0,0,0,0.6)"; ctx.fillRect(x - 1, y - 1, w + 2, h + 2);
    ctx.fillStyle = `hsl(${Math.max(0, Math.min(120, Math.round(frac * 120)))},80%,45%)`; ctx.fillRect(x, y, w * Math.max(0, Math.min(1, frac)), h); // dynamic hsl
    if (shield != null && shield > 0) { ctx.fillStyle = "#40E0D0"; ctx.fillRect(x, y - 4, w, 2); } }
  _dot(ctx, s, color, dx) { ctx.fillStyle = color; ctx.beginPath(); ctx.arc(s.x + dx, s.y + 34, 3, 0, 6.284); ctx.fill(); }
  _aura(ctx, x, y, r, rgba) { ctx.save(); ctx.fillStyle = rgba; ctx.beginPath(); ctx.arc(x, y, r, 0, 6.284); ctx.fill(); ctx.restore(); }
  _hexA(hex, a) { const n = hex.replace("#", ""); return `rgba(${parseInt(n.slice(0, 2), 16)},${parseInt(n.slice(2, 4), 16)},${parseInt(n.slice(4, 6), 16)},${a})`; }
  _ownerRing(ctx, s) { ctx.save(); ctx.strokeStyle = "rgba(80,250,123,0.55)"; ctx.lineWidth = 2; ctx.beginPath(); ctx.ellipse(s.x, s.y + 20, 26, 10, 0, 0, 6.284); ctx.stroke(); ctx.restore(); }
  _crown(ctx, x, y) { // 👑 supporter badge
    ctx.save(); ctx.fillStyle = "#ffd700"; ctx.beginPath();
    ctx.moveTo(x - 8, y + 4); ctx.lineTo(x - 8, y - 4); ctx.lineTo(x - 4, y); ctx.lineTo(x, y - 7); ctx.lineTo(x + 4, y); ctx.lineTo(x + 8, y - 4); ctx.lineTo(x + 8, y + 4); ctx.closePath(); ctx.fill(); ctx.restore(); }
  _compass(ctx, state) {
    // Raid radar: green/gold Home pointer when the player's Sanctuary is
    // off-screen, plus a pulsing red chevron toward the nearest Lumberjack.
    const selfId = state?.self_state?.entity_id, pid = state?.self_state?.player_id;
    const ents = state?.entities, self = ents?.find((e) => e.id === selfId); if (!self) return;
    let home = null, homeD = Infinity, threat = null, threatD = THREAT_RANGE;
    for (const e of ents) { const d = Math.hypot(e.x - self.x, e.y - self.y);
      if (e.kind === "Tree" && e.tree_stage === "GoldenEcoShrine" && e.owner_id === pid && d < homeD) { home = e; homeD = d; }
      if (String(e.kind).includes("Lumberjack") && d < threatD) { threat = e; threatD = d; } }
    const cx = this.w / 2, cy = this.h / 2;
    if (home && homeD > HOME_OFFSCREEN)
      this._pointer(ctx, cx, cy, Math.atan2(home.y - self.y, home.x - self.x), HOME_ARROW_DIST, "rgba(80,250,123,0.95)", "rgba(255,215,0,0.9)", "🏡 Home");
    if (threat) { const pulse = 0.55 + 0.45 * Math.abs(Math.sin(performance.now() * 0.006));
      this._pointer(ctx, cx, cy, Math.atan2(threat.y - self.y, threat.x - self.x), THREAT_ARROW_DIST, `rgba(255,60,60,${pulse.toFixed(2)})`, null, null); } }
  _pointer(ctx, cx, cy, ang, dist, fill, stroke, label) {
    ctx.save(); ctx.translate(cx + Math.cos(ang) * dist, cy + Math.sin(ang) * dist); ctx.rotate(ang);
    ctx.beginPath(); ctx.moveTo(11, 0); ctx.lineTo(-6, -8); ctx.lineTo(-2, 0); ctx.lineTo(-6, 8); ctx.closePath(); ctx.fillStyle = fill;
    if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = 2; ctx.stroke(); }
    ctx.fill(); ctx.restore();
    if (!label) return;
    const lx = cx + Math.cos(ang) * (dist + 40), ly = cy + Math.sin(ang) * (dist + 40);
    ctx.save(); ctx.font = "bold 12px 'Segoe UI', sans-serif"; ctx.textAlign = "center"; ctx.strokeStyle = "rgba(0,0,0,0.85)"; ctx.lineWidth = 3; ctx.strokeText(label, lx, ly + 4);
    ctx.fillStyle = "#7dffa8"; ctx.fillText(label, lx, ly + 4); ctx.restore(); }
}
