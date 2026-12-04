// Main game loop: wires NetClient, SnapshotBuffer, Renderer, ParticleSystem,
// AudioEngine, HudController, Minimap, and ModalController into the 60 FPS loop.

import { NetClient, slotName } from "./net.js?v=5";
import { SnapshotBuffer, setWorldTiles as setWorldTilesClamp } from "./interpolation.js?v=5";
import { Renderer } from "./renderer.js?v=5";
import { ParticleSystem } from "./particles.js?v=5";
import { AudioEngine } from "./audio.js?v=5";
import { HudController } from "./hud.js?v=5";
import { Minimap } from "./minimap.js?v=5";
import { ModalController } from "./modals.js?v=5";
import { IntroOverlay } from "./intro.js?v=5";
import { ComboBadge, RelicSlot, DiscoveryToast, HybridOfferBanner, comboRankInfo } from "./combo.js?v=5";
import { AlmanacStore, SECRET_QUESTS, shrineSilhouetteSvg } from "./almanac.js?v=5";
import { T } from "./telemetry.js?v=5";

const TICK_SEND_HZ = 30;
const PING_MS = 2000;
const EMOTES = ["emote_wave", "emote_laugh", "emote_cry", "emote_salute"];
// Keys 1-5 plus classic T (slot 0) and P (slot 1) aliases. KeyR is
// intentionally unmapped for slot selection: R is the Secondary Power key and
// key auto-repeat must not re-select slots.
const KEY_TO_SLOT = { Digit1: 0, Digit2: 1, Digit3: 2, Digit4: 3, Digit5: 4, KeyT: 0, KeyP: 1 };
// Must exactly match crates/sim/src/config.rs (WALK_SPEED: 180.0, SPRINT_SPEED: 320.0).
const SPRINT_SPEED = 320, WALK_SPEED = 180;
// Sprint speed bonuses, matching crates/sim/src/config.rs:
// RAIDER_SPEED_BONUS 0.15 (Raider lineage, sprint only), FIREBIRD_SPEED_BONUS 0.35,
// additive and hard-capped at SPEED_BONUS_CAP 0.50.
const RAIDER_SPEED_BONUS = 0.15;
const FIREBIRD_SPEED_BONUS = 0.35;
const SPEED_BONUS_CAP = 0.50;
const DASH_SPEED_MULTIPLIER = 3.0; // DASH_SPEED_MULTIPLIER * WALK_SPEED dash impulse (server begin_dash)
const SLOWED_SPEED_FACTOR = 0.6;   // client-side slow prediction when selfState.slowed
const MOVE_KEYS = ["KeyW", "KeyA", "KeyS", "KeyD", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"];
const CHOP_FIRE_INTERVAL_MS = 260; // hold-to-chop auto-fire cadence
// RelicId wire name -> roster index (relic_01..relic_16 display order).
const RELIC_INDEX = { HollowNeedle: 0, FirebirdFeather: 1, LeshyCompass: 2, EchoingAcorn: 3, WitchToll: 4, HourglassBark: 5, BottledAcidCloud: 6, ChainsawTooth: 7, SingingBirchBark: 8, UpsideDownAcorn: 9, LightningJar: 10, VodyanoyMirror: 11, YagaStupa: 12, HearthDebt: 13, SilkRibbon: 14, MidnightFern: 15 };
// B-series boss barks (04 §3.2): id -> feed line. Rate-capped to 1/1.5 s.
const BOSS_BARKS = [
  "🎩 \"Quarterly targets won't hit themselves.\"",
  "🎩 \"Fine. We do this the hostile way.\"",
  "🎩 \"Audit… this… later—\" 💥",
  "🔥 \"THE GROVE BURNS WELL TONIGHT.\"",
  "🔥 \"FURNACE. OVERDRIVE. MORE HEAT.\"",
  "🔥 \"MY AXE! WHO TAUGHT YOU THAT?!\"",
  "🔥 \"…the oak… remembers…\" 🌳💥",
  "⚡ \"WORLD FEVER CRITICAL. 30 SECONDS.\"",
  "🌲 \"The Grove breathes. You bought it time.\"",
  "🌲 \"The fire came. Begin again, little ones.\"",
];
const HITSTOP_CAP_MS = 300, HITSTOP_MAX_FRAMES = 4; // 04 §4.5.2 budget
// CryptidKind wire name -> roster index (cryptid_01..cryptid_12 order).
const CRYPTID_INDEX = { ZharPtitsa: 0, BabaYagaHut: 1, Rusalka: 2, KoscheiDuck: 3, Domovoi: 4, AlbinoStag: 5, BeetleSwarm: 6, MeteorCrater: 7, GhostSapling: 8, LeshyShadow: 9, Sirin: 10, Vodyanoy: 11 };
// Loop 4 (09 Part II): the six interlocking threads — atmospheric toast
// copy when a thread's match-wide resonance crosses 3 (deepening) or 6
// (capstone armed).
const THREAD_TOASTS = {
  0: { glyph: "🔥", name: "The Debt of Warmth", deep3: "Somewhere, a hearth is counting hours…", cap: "Warmth has a lender now." },
  1: { glyph: "🔔", name: "The Salt & Bell", deep3: "A drowned bell turns over in its sleep…", cap: "The sea remembers every promise." },
  2: { glyph: "⚡", name: "The Stolen Lightning", deep3: "The smoke grounds what the sky is owed…", cap: "Perun's bolts find their marks again." },
  3: { glyph: "🌱", name: "The Turncoat Seed", deep3: "Warm murmurs stir in every town…", cap: "The scar forgives what was planted in bad faith." },
  4: { glyph: "🎶", name: "The Silent Choir", deep3: "The marsh hums a single hidden key…", cap: "The drowned voices sing in unison." },
  5: { glyph: "📒", name: "Koschei's Accounting", deep3: "A payroll ledger opens somewhere…", cap: "The Deathless cannot be killed — only bankrupted." },
};
// Cursed relics (03 §1.3): G hold = Break the Bargain channel.
const RELIC_CURSED = new Set(["HollowNeedle", "FirebirdFeather", "WitchToll", "ChainsawTooth", "VodyanoyMirror", "HearthDebt", "SilkRibbon", "MidnightFern"]);
// Quest shrine commune range: TILE_SIZE (64) * 2.5 (06 §1.3).
const COMMUNE_RANGE = 160;
const TOWN_COMMUNE_RANGE = 210; // Loop 3 (09 §1.3/§1.4): town NPC/prop commune range (~3.3 tiles)
const QUEST_DIALOGUE_MS = 12000;
const QUEST_BANNER_MS = 3000;

class Game {
  constructor() {
    this.net = new NetClient(); this.snapshots = new SnapshotBuffer(); this.renderer = new Renderer("game-canvas");
    this.particles = new ParticleSystem(); this.audio = new AudioEngine();
    this.hud = new HudController({
      onSelectSlot: (s) => { this.selectedSlot = s; },
      onUseAbility: () => this.useAbility(),
      onBuyTechPip: (b) => { T.recordAction("techPipSent", { branch: b }); this.net.sendBuyTechPip(b); },
      onSelectEvolution: (c) => this._onEvolve(c),
      onPlaceBounty: (p) => { T.recordAction("bountySent", { target: p }); this.net.sendPlaceBounty(p); },
      onToggleMenu: () => this.modals.toggle(),
      onUseSecondaryPower: () => this.useSecondaryPower(),
    });
    this.minimap = new Minimap("minimap-canvas");
    this.modals = new ModalController(this.net, () => this.onProfileUpdated());
    this.almanac = new AlmanacStore(this.net);
    this.modals = new ModalController(this.net, () => this.onProfileUpdated(), this.almanac);
    this.comboBadge = new ComboBadge({ onCue: (c) => this.audio.playCue(c) });
    this.relicSlot = new RelicSlot({
      onDrop: () => this.net.sendDropRelic(),
      onBreakBargain: () => { this.net.sendBreakBargain(); this.audio.playCue("parry"); },
    });
    this.toast = new DiscoveryToast({ onCue: (c) => this.audio.playCue(c) });
    this.hybridOffer = new HybridOfferBanner({ onAccept: (a) => this.net.sendAcceptHybridEvo(a) });
    // JuiceDirector state (04 §4.5): single hit-stop budget (<= 4 frames per
    // 300 ms rolling window, visual-time only) + directional camera punch.
    this.freezeFrames = 0; this._freezeWindow = [];
    this.punch = null; // { dx, dy, life } decays over 180 ms
    this._bossBarkAt = 0;
    this._buildQuestDialogue(); // #quest-dialogue-box (06 §7.2)
    this._questDialogueTimer = null;
    this.keys = new Set();
    this.intro = new IntroOverlay();
    this.mouse = { x: innerWidth / 2, y: innerHeight / 2, worldX: 6400, worldY: 6400 }; this.selectedSlot = null;
    this.mouseDown = false; this.lastPlacedTile = null; // { tx, ty, time } for continuous drag-to-build
    this.lastActionFire = 0; this.inputSeq = 0; this.lastInputSent = 0; this.lastPing = 0;
    this.lastFrame = performance.now(); this.selfState = null; this.climate = null;
    this.camera = { x: 10240, y: 10240 }; this.lastSelfHp = null; this.joined = false; // world center (320 * 64 / 2)
    // Round-progression tracking (main.js owns the edge detection; telemetry
    // only stores the samples): last-seen level/pips/climate, progression
    // sampling cadence, own kill count, and WebSocket reconnect detection.
    this.lastLevel = null; this.lastPips = 0; this.lastClimateEvent = null;
    this.lastProgressionSampleMs = 0; this.kills = 0; this._wsClosed = false;
    this._bindInput();
    // Live client state for automated end-to-end tests.
    window.__GT2 = { net: this.net, hud: this.hud, modals: this.modals, snapshots: this.snapshots,
      renderer: this.renderer, particles: this.particles, audio: this.audio, game: this, telemetry: T };
  }

  async start() {
    await this.net.ensureSession();
    await this.net.getCatalog().catch(() => {}); await this.modals.init().catch(() => {});
    await this.almanac.load().catch(() => {}); // 60-entry book (degrades to static on old servers)
    this.net.connectWs({ onMessage: (m) => this.onServerMsg(m), onClose: () => { this.joined = false; this._wsClosed = true; } });
    requestAnimationFrame((t) => this.frame(t));
  }
  onServerMsg(msg) {
    switch (msg.type) {
      case "welcome":
        this.joined = true; this.snapshots.setSelfEntity(msg.entity_id); this.intro?.show();
        // Live world geometry: re-bind prediction/minimap world clamps to the
        // server grid (320×320 tiles × 64 units in Loop 1, dynamic on Welcome).
        setWorldTilesClamp(msg.grid_width);
        this.minimap.setGridWidth(msg.grid_width);
        window.__GT2.worldTiles = msg.grid_width;
        // A welcome after an observed close means the auto-reconnect succeeded.
        if (this._wsClosed) { this._wsClosed = false; T.counters.reconnects++; T.recordLog("reconnect", { entity_id: msg.entity_id, player_id: msg.player_id }); }
        T.counters.welcomes++; T.recordLog("welcome", { entity_id: msg.entity_id, player_id: msg.player_id });
        break;
      case "snapshot": this._snapshot(msg); break;
      case "radar_and_leaderboard":
        window.__GT2.lastRadar = { minimap_points: msg.minimap_points || [], t: performance.now() };
        this.hud.updateRadar(msg.leaderboard || [], msg.active_bounties || [], this.selfState?.player_id);
        this.minimap.update(msg.minimap_points || [], this.selfState, this.climate,
        this.isDead() ? null : this.snapshots.latestSelfPos());
        break;
      case "evolution_available":
        this.hud.showEvolutionPrompt(msg.level, msg.options || []);
        T.recordLog("evolution_available", { level: msg.level, options: msg.options || [] });
        break;
      case "hybrid_offer": this.hybridOffer.update(msg.kind); break;
      case "notice": this.hud.pushEvent({ type: "notice", message: msg.message }); break;
      default: break;
    }
  }

  _snapshot(snap) {
    const wasDead = this.isDead();
    T.recordSnapshot((snap.entities?.length) || 0);
    T.noteAck(snap.last_input_seq);
    this.snapshots.pushSnapshot(snap);
    this.selfState = snap.self_state ?? this.selfState;
    this.climate = snap.climate ?? this.climate;
    for (const ev of snap.events || []) this._gameEvent(ev);
    this._trackRound(wasDead);
    const s = this.selfState;
    if (s && s.relic === undefined) {
      const selfEnt = snap.entities?.find((e) => e.id === this.snapshots.selfEntityId);
      if (selfEnt) s.relic = selfEnt.relic ?? null;
    }
    // Living-world HUD state (snapshot-direct, 60 FPS updates in frame()).
    this.comboBadge.update(s);
    this.relicSlot.update(s);
    this.hybridOffer.update(s?.hybrid_offer ?? null);
    // 07 §3/§4: discovered-shrine mask feeds the Almanac Shrine Discoveries
    // ledger strip (when present) and grove_resonance feeds the HUD pill.
    this.almanac.setDiscoveredShrines?.(s?.discovered_shrines ?? 0);
    this.hud.setGroveResonance?.(!!s?.grove_resonance);
    // Just respawned: reseed HP tracking so the drop to 0 doesn't replay a false hurt cue.
    if (wasDead && !this.isDead()) {
      this.lastSelfHp = s ? s.hp : null;
      // Respawn edge: wipe any pre-death build mode, held mouse and chop
      // auto-fire cadence so chopping/breaking works immediately after respawn.
      this.mouseDown = false;
      this.selectSlot(null);
      this.lastActionFire = 0;
    }
    if (s && this.lastSelfHp != null && s.hp < this.lastSelfHp) { this.particles.triggerShake(5, 0.2); this.audio.playCue("hurt"); }
    if (s) this.lastSelfHp = s.hp;
  }

  /** True while the local player is dead (no self state, 0 HP, or 0 entity_id). */
  isDead() { return !this.selfState || this.selfState.hp <= 0 || this.selfState.entity_id === 0; }

  /**
   * Edge-detect gameplay progression once per snapshot (30 Hz): level-ups,
   * tech pips, deaths/respawns, climate transitions, and a 2s-cadence
   * progression sample ring. Pure telemetry: no gameplay side effects.
   */
  _trackRound(wasDead) {
    const s = this.selfState, c = this.climate, now = performance.now();
    if (wasDead && !this.isDead()) { T.counters.respawns++; T.recordLog("respawn", { level: s?.level }); }
    else if (!wasDead && this.isDead()) { T.counters.deaths++; T.recordLog("death", { level: this.selfState?.level }); }
    if (s) {
      if (this.lastLevel != null && s.level > this.lastLevel) {
        T.counters.levelUps++; T.recordLog("level_up", { from: this.lastLevel, to: s.level, xp: s.xp });
        this.particles.addShockwave?.(this.camera.x, this.camera.y, "#ffd700", 110);
        this.audio.playCue("level_up");
      }
      this.lastLevel = this.lastLevel == null ? s.level : Math.max(this.lastLevel, s.level);
      const p = s.unlocked_pips ?? {};
      const totalPips = (p.grove || 0) + (p.law || 0) + (p.tech || 0);
      if (totalPips > this.lastPips) {
        T.counters.techPipsBought += totalPips - this.lastPips;
        T.recordLog("tech_pip", { pips: s.unlocked_pips });
      }
      this.lastPips = Math.max(this.lastPips, totalPips);
    }
    if (c) {
      const ev = c.active_event ?? "Cool";
      if (ev !== this.lastClimateEvent) {
        if (this.lastClimateEvent != null) {
          T.recordClimateTransition(this.lastClimateEvent, ev, c.carbon, c.temperature);
          T.recordLog("climate_change", { from: this.lastClimateEvent, to: ev, carbon: c.carbon, temp: c.temperature });
        }
        this.lastClimateEvent = ev;
      }
    }
    if (s && now - this.lastProgressionSampleMs >= 2000) {
      this.lastProgressionSampleMs = now;
      T.recordProgression({
        level: s.level, xp: s.xp, wood: s.wood, biomass: s.biomass,
        credits: s.carbon_credits, hp: s.hp, maxHp: s.max_hp, energy: s.energy,
        sproutClass: s.sprout_class, pips: s.unlocked_pips,
        kills: this.kills, deaths: T.counters.deaths,
        climateEvent: c?.active_event, carbon: c?.carbon, temp: c?.temperature,
      });
    }
  }

  /** Camera-distance falloff (0..1) for juice scaling: full 1.0 within
   *  200 px of the camera, smoothstep-decayed to 0.0 at `maxDist`.
   *  Coordinate-less events (x/y null/undefined) count as on-camera (1.0). */
  _proximity(x, y, maxDist = 1400) {
    if (x == null || y == null) return 1.0;
    const d = Math.hypot(x - this.camera.x, y - this.camera.y);
    if (d <= 200) return 1.0;
    if (d >= maxDist) return 0.0;
    const t = (d - 200) / (maxDist - 200);
    return 1.0 - t * t * (3 - 2 * t); // smoothstep
  }

  _gameEvent(ev) {
    if (!ev) return;
    T.recordEvent(ev.type);
    switch (ev.type) {
      case "floating_text":
        // Off-camera text is invisible clutter: cull beyond 1600 px.
        if (ev.x != null && ev.y != null &&
            Math.hypot(ev.x - this.camera.x, ev.y - this.camera.y) > 1600) break;
        this.particles.addFloatingText(ev.x, ev.y, ev.text, ev.color || "#ffffff"); break;
      case "particle_burst": {
        // Off-camera bursts are skipped entirely; near-camera bursts keep
        // full juice, distant theatre is scaled down by proximity falloff.
        if (ev.x != null && ev.y != null &&
            Math.hypot(ev.x - this.camera.x, ev.y - this.camera.y) > 1800) break;
        const prox = this._proximity(ev.x, ev.y, 1300);
        const scaled = Math.max(1, Math.round((ev.count || 8) * (0.25 + 0.75 * prox)));
        this.particles.addBurst(ev.x, ev.y, ev.particle, scaled, ev.color);
        { // scale screen shake to burst size: crisp melee, heavy Titan Stomp
          const c = ev.count || 8;
          if (c >= 20) this.particles.triggerShake(7 * prox, 0.25);
          else if (c >= 8) this.particles.triggerShake(3 * prox, 0.12); }
        break; }
      case "sound_cue": this.audio.playCue(ev.cue, ev.x ?? null, ev.y ?? null); break;
      case "kill_feed":
        // Own kills (Sprouts and lumberjack-faction victims, DESIGN.md §5.2 names).
        if (this.selfState && ev.killer === this.selfState.display_name) this.kills++;
        T.recordLog("kill_feed", { killer: ev.killer, victim: ev.victim, cause: ev.cause });
        this.hud.pushEvent({ type: "kill", killer: ev.killer, victim: ev.victim, cause: ev.cause });
        break;
      case "climate_banner":
        T.recordLog("climate_banner", { event: ev.event, message: ev.message });
        this.hud.pushEvent({ type: "climate", message: ev.message, event: ev.event });
        if (ev.event === "AcidRain") this.audio.playCue("thunder");
        break;
      case "boss_alert":
        T.recordLog("boss_alert", { kind: ev.kind, x: ev.x, y: ev.y });
        // Thread V (09 Part II): the war-horn falls silent inside the marsh
        // (AudioEngine.setMarshQuiet gates the cue; the banner + shake stay
        // so the alert still reads visually).
        this.audio.playCue("boss_alert");
        this.hud.pushEvent({ type: "boss", kind: ev.kind, x: ev.x, y: ev.y });
        // Boss theatre stays imposing even far away, but ramps up close.
        this.particles.triggerShake(10 * (0.25 + 0.75 * this._proximity(ev.x, ev.y, 1800)), 0.5); break;
      case "emote_bubble":
        T.recordLog("emote_bubble", { player_id: ev.player_id, emote_id: ev.emote_id });
        this.hud.pushEvent({ type: "emote", player_id: ev.player_id, emote_id: ev.emote_id });
        this.renderer.showEmote?.(ev.player_id, ev.emote_id); break;
      // -- Loop 2: kinetic & mastery (02) --------------------------------------
      case "combo_rank_up":
        if (ev.player_id === this.selfState?.player_id) {
          const info = comboRankInfo(ev.rank);
          if (info) this.hud.pushEvent({ type: "notice", message: `✦ ${info.letter}-RANK — ×${(this.selfState.combo_multiplier ?? 1).toFixed(2)}` });
          this.audio.playCue(info?.letter === "Sss" ? "sss" : "combo_rank"); }
        break;
      case "flow_state":
        if (ev.active) { this.audio.playCue("ability"); this.particles.addFloatingText(this.camera.x, this.camera.y - 40, "FLOW", "#7cf7a5"); }
        break;
      case "parry_landed":
        this.renderer.addParry(ev.x, ev.y);
        this.audio.playCue("parry", ev.x, ev.y);
        this.hitStop(3); // 50 ms — the crunch window
        this.punchTo(ev.x, ev.y, 6 * this._proximity(ev.x, ev.y, 1300));
        this.particles.addBurst(ev.x, ev.y, "spark", 8, "#ffffff", 220);
        break;
      case "wall_slam":
        this.audio.playCue("domino");
        this.hitStop(4);
        const slamProx = this._proximity(ev.x, ev.y, 1300);
        this.punchTo(ev.x, ev.y, 8 * slamProx);
        this.particles.triggerShake(7 * slamProx, 0.25);
        this.particles.addFloatingText(ev.x ?? this.camera.x, ev.y ?? this.camera.y, "SLAM!", "#ffd700");
        break;
      case "domino_telegraph":
        this.renderer.addDomino(ev.x, ev.y, ev.dir_x, ev.dir_y, ev.stage);
        this.audio.playCue("domino", ev.x, ev.y);
        break;
      case "domino_crush":
        this.audio.playCue("domino", ev.x, ev.y);
        this.hitStop(2);
        this.particles.triggerShake(4 * this._proximity(ev.x, ev.y, 1300), 0.15);
        this.particles.addBurst(ev.x, ev.y, "wood", 10, "#7c521d", 240);
        this.particles.addBurst(ev.x, ev.y, "leaf", 6, "#2e8b57", 160);
        break;
      case "sss_broadcast":
        this.hud.pushEvent({ type: "kill", killer: ev.name, victim: "became Leshy's Avatar", cause: "sss" });
        this.audio.playCue("sss");
        this.particles.addBurst(this.camera.x, this.camera.y, "spark", 16, "#ffd700", 260);
        break;
      // -- Loop 3: living world (03) --------------------------------------------
      case "relic_picked_up":
        if (ev.player_id === this.selfState?.player_id) {
          this.audio.playCue("relic");
          const t = this.almanac.discoveryToastText(`relic_${String(1 + (RELIC_INDEX[ev.relic] ?? 0)).padStart(2, "0")}`);
          if (t) this.toast.push(t);
        }
        this.particles.addBurst(ev.x, ev.y, "spark", 6, "#ffd700", 160);
        break;
      case "relic_dropped":
        this.audio.playCue("relic_drop", ev.x, ev.y);
        this.particles.addBurst(ev.x, ev.y, "spark", 4, "#ffd700", 120);
        break;
      case "relic_proc": {
        const isSelf = ev.player_id === this.selfState?.player_id;
        const px = ev.x ?? (isSelf ? this.camera.x : null);
        const py = ev.y ?? (isSelf ? this.camera.y - 36 : null);
        if (px != null && py != null) this.particles.addFloatingText(px, py, ev.text, "#ffd700");
        break;
      }
      case "bargain_broken":
        this.audio.playCue("parry"); this.hitStop(2);
        this.particles.addBurst(this.camera.x, this.camera.y, "spark", 6, "#ffffff", 200);
        break;
      case "strain_cross_bred":
        this.audio.playCue("almanac");
        this.particles.addBurst(ev.x, ev.y, "leaf", 8, "#9acd32", 140);
        this.particles.addFloatingText(ev.x, ev.y, "MUTATION", "#9acd32");
        break;
      case "cryptid_event":
        this._cryptidEvent(ev);
        break;
      case "almanac_discovery":
        if (ev.player_id === this.selfState?.player_id) {
          const t = this.almanac.discoveryToastText(ev.entry_id);
          if (t) { this.toast.push(t); this.audio.playCue("almanac"); } }
        break;
      case "hybrid_transformed":
        this.audio.playCue("hybrid");
        this.hitStop(2);
        if (ev.player_id === this.selfState?.player_id) this.particles.addBurst(this.camera.x, this.camera.y, "petal", 18, "#b57ce0", 220);
        break;
      // -- Loop 4: boss theatre & interactive events (04) ------------------------
      case "boss_phase_change":
        this.renderer.addBossPhase(ev.x, ev.y, ev.new_phase);
        this.audio.playCue("boss", ev.x, ev.y); this.hitStop(3);
        this.particles.triggerShake(10 * (0.25 + 0.75 * this._proximity(ev.x, ev.y, 1800)), 0.5);
        this.particles.addBurst(ev.x, ev.y, "spark", 12, "#ffd700", 240);
        break;
      case "boss_bark":
        this._bossBark(ev.id);
        break;
      case "telegraph_painted":
        this.renderer.paintTelegraph(ev.kind, ev.x, ev.y, ev.radius, ev.fill_secs);
        // Vine Snare snap/shimmer telegraphs (00 Erratum #2) may arrive as a
        // `telegraph_painted` snare-kind decal — feed the shimmer too so the
        // Three-Tell snap windup reads on the ground layer.
        if (ev.kind === "vine_snare" || ev.kind === "snare" || ev.kind === "VineSnare") {
          this.renderer.addSnare(ev.x, ev.y, ev.snap === true || ev.fill_secs != null && ev.fill_secs <= 0.35);
        }
        break;
      // Vine Snare lifecycle (02 §1.8.1, Erratum #2): placement shimmer and
      // the 0.35 s pre-root snap tell. Accepted spellings: vine_snare /
      // snare_painted (kind codes are future-wire-tolerant).
      case "vine_snare": case "snare_painted": {
        const x = ev.x ?? (ev.tx != null ? ev.tx * 64 + 32 : this.camera.x);
        const y = ev.y ?? (ev.ty != null ? ev.ty * 64 + 32 : this.camera.y);
        const snap = ev.snap === true || ev.phase === "snap" || ev.phase === 2;
        this.renderer.addSnare(x, y, snap);
        break;
      }
      case "ley_node_captured": case "ley_spring_planted":
        this.audio.playCue("upgrade");
        this.particles.addBurst(ev.x, ev.y, "spark", 10, "#7fd4d9", 200);
        break;
      case "era_averted":
        this.hud.pushEvent({ type: "climate", message: "🌲 The Grove breathes. You bought it time.", event: "GaiaBloom" });
        this.audio.playCue("evolve");
        break;
      // -- Loop 6: secret quest shrines (06) ----------------------------------
      case "quest_dialogue":
        if (ev.player_id === this.selfState?.player_id) this._showQuestDialogue(ev);
        break;
      case "quest_stage_cleared":
        if (ev.player_id === this.selfState?.player_id) {
          const q = SECRET_QUESTS[ev.quest];
          if (q) this.particles.addFloatingText(this.camera.x, this.camera.y - 60,
            `✦ ${q.name} — riddle ${Math.min(3, ev.stage)}/3`, q.accent); }
        break;
      case "quest_completed":
        if (ev.player_id === this.selfState?.player_id) this._onQuestCompleted(ev);
        break;
      case "lucky_stump":
        if (ev.player_id === this.selfState?.player_id) this.audio.playCue("lucky");
        break;
      // -- Loop 7: wandering NPCs & world secrets (07) ----------------------
      case "pilgrim_dialogue":
        if (ev.player_id === this.selfState?.player_id) this._showPilgrimDialogue(ev);
        break;
      case "watchman_challenge":
        if (ev.player_id === this.selfState?.player_id) this._showWatchmanChallenge(ev);
        break;
      case "watchman_defeated":
        this._onWatchmanDefeated(ev);
        break;
      case "shrine_discovered":
        if (ev.player_id === this.selfState?.player_id) this._onShrineDiscovered(ev);
        break;
      // -- Loop 3: ambient town NPCs & props (09 §1.3/§1.4) -------------
      case "town_dialogue":
        if (ev.player_id === this.selfState?.player_id) this._showTownDialogue(ev);
        break;
      case "offering_accepted":
        if (ev.player_id === this.selfState?.player_id) this._onOfferingAccepted(ev);
        break;
      // -- Loop 4 of 09: six interlocking threads (09 Part II) -------------
      case "thread_resonance_raised":
        this._onThreadResonanceRaised(ev);
        break;
      default: break;
    }
  }

  // -- Loop 6: secret quest shrine UI (06 §7.2) -----------------------------

  /** Build the #quest-dialogue-box DOM once (bottom-center, above the hotbar). */
  _buildQuestDialogue() {
    if (document.getElementById("quest-dialogue-box")) return;
    const box = document.createElement("div");
    box.id = "quest-dialogue-box"; box.className = "hidden";
    box.innerHTML = `
      <div class="quest-dialogue-head">
        <div class="quest-dialogue-portrait" id="quest-dialogue-portrait"></div>
        <span class="quest-dialogue-title" id="quest-dialogue-title"></span>
        <div class="quest-pips"><span class="pip"></span><span class="pip"></span><span class="pip"></span></div>
      </div>
      <div class="quest-riddle" id="quest-riddle"></div>
      <div class="quest-hint">Move to dismiss · [F] to commune again</div>`;
    document.body.appendChild(box);
  }

  /** QuestDialogue event: riddle card with stage pips; auto-dismiss after
   *  12 s or on movement (frame() checks the move vector). */
  _showQuestDialogue(ev) {
    const q = SECRET_QUESTS[ev.quest];
    if (!q) return;
    const box = document.getElementById("quest-dialogue-box");
    if (!box) return;
    box.classList.remove("hidden", "blessed");
    document.getElementById("quest-dialogue-portrait").innerHTML = shrineSilhouetteSvg(ev.quest, q.accent);
    const stage = Math.max(0, Math.min(3, ev.stage ?? 0));
    const line = q.riddles[Math.max(0, stage - 1)] ?? q.riddles[2] ?? "";
    document.getElementById("quest-dialogue-title").textContent = q.name;
    const riddle = document.getElementById("quest-riddle");
    riddle.textContent = line;
    // Reset Loop 3 signpost torn-riddle styling (showTownDialogue) so the
    // quest card always reads crisp.
    riddle.style.letterSpacing = ""; riddle.style.opacity = "";
    const pips = box.querySelectorAll(".quest-pips .pip");
    pips.forEach((p, i) => p.classList.toggle("lit", i < stage));
    clearTimeout(this._questDialogueTimer);
    this._questDialogueTimer = setTimeout(() => this._dismissQuestDialogue(), QUEST_DIALOGUE_MS);
    this.audio.playCue("almanac");
  }

  _dismissQuestDialogue() {
    clearTimeout(this._questDialogueTimer);
    this._questDialogueTimer = null;
    document.getElementById("quest-dialogue-box")?.classList.add("hidden");
  }

  /** QuestCompleted event: full-width banner 3 s + upgrade audio cue +
   *  Almanac Secret Deeds toast + refetch (almanac.onQuestCompleted). */
  _onQuestCompleted(ev) {
    const q = SECRET_QUESTS[ev.quest];
    if (!q) return;
    const banner = document.createElement("div");
    banner.id = "quest-completed-banner";
    banner.textContent = `✦ ${q.name} — BLESSED`;
    banner.style.color = q.accent;
    document.body.appendChild(banner);
    setTimeout(() => banner.remove(), QUEST_BANNER_MS);
    this.audio.playCue("upgrade");
    const t = this.almanac.onQuestCompleted?.(ev.quest);
    if (t) this.toast.push(t);
    this.particles.triggerShake(6, 0.3);
    this.particles.addBurst(this.camera.x, this.camera.y, "spark", 20, q.accent, 260);
    this._dismissQuestDialogue();
  }

  /** Nearest live interactable (06 §1 / 07 §6.2) within COMMUNE_RANGE of
   *  the local sprout: a QuestShrine, the Mossbound Pilgrim, or the
   *  (Dormant) Hollowed Watchman. Loop 3 (09 §1.3/§1.4) adds AmbientNpc,
   *  OfferingBowl and WhisperingSignpost targets at TOWN_COMMUNE_RANGE
   *  (~3.3 tiles — the prompt-ring render uses 3 tiles / 192px). Returns
   *  the entity or null. Kind wire forms: { QuestShrine: "<Kind>" } /
   *  { WorldNpc: "<Kind>" } / { AmbientNpc: "<Kind>" } /
   *  { OfferingBowl: "<TownId>" } / { WhisperingSignpost: "<TownId>" }. */
  _nearestCommuneTarget() {
    if (this.isDead()) return null;
    const state = this.snapshots.latestSnapshot();
    const selfId = this.selfState?.entity_id;
    if (!state?.entities || selfId == null) return null;
    const self = state.entities.find((e) => e.id === selfId);
    if (!self) return null;
    let best = null, bestD = Infinity;
    for (const e of state.entities) {
      const k = e.kind?.QuestShrine ? "shrine"
        : e.kind?.WorldNpc === "MossboundPilgrim" ? "pilgrim"
        : e.kind?.WorldNpc === "HollowedWatchman" ? "watchman"
        // Loop 3 (09 §1.3/§1.4): ambient villagers + town props commune via
        // the same Commune { shrine_id } verb (Listen / Offer / Read).
        : e.kind?.AmbientNpc ? "ambient"
        : e.kind?.OfferingBowl ? "bowl"
        : e.kind?.WhisperingSignpost ? "signpost" : null;
      if (!k) continue;
      const range = k === "ambient" || k === "bowl" || k === "signpost" ? TOWN_COMMUNE_RANGE : COMMUNE_RANGE;
      const d = Math.hypot(e.x - self.x, e.y - self.y);
      if (d <= range && d < bestD) { best = e; bestD = d; best._communeKind = k; } }
    return best;
  }

  /** Back-compat alias: the [F] handler routes through the unified target. */
  _nearestQuestShrine() {
    const e = this._nearestCommuneTarget();
    return e?._communeKind === "shrine" ? e : null;
  }

  /** [F]: commune with the nearest interactable in range (06 §1, 07 §1.1
   *  item 7 — one Commune { shrine_id } verb routes to all three). */
  _commune() {
    const target = this._nearestCommuneTarget();
    if (!target) return;
    T.recordAction("communeSent", {
      shrine_id: target.id,
      quest: target.kind?.QuestShrine,
      npc: target.kind?.WorldNpc ?? null,
      ambient: target.kind?.AmbientNpc ?? null,
      town_prop: target.kind?.OfferingBowl ?? target.kind?.WhisperingSignpost ?? null,
    });
    this.net.sendCommune(target.id);
  }

  // -- Loop 7: world NPC / shrine-secret UI (07 §6.2) -----------------------

  /** Pilgrim flavor lines (07 §1.3): 4-entry table, riddle-free (Q7). The
   *  protocol carries no `line` index (07 §1.1 item 6 shipped
   *  `offered_tithe` instead), so the client cycles the table per commune. */
  _pilgrimLine() {
    const LINES = [
      "“I walk the ring of five, little seed. The road remembers more than the walker.”",
      "“Tithe where the old bells rest, and the forest pays its debts slowly, gladly.”",
      "“The moss is heavy today. So is the debt I carry. Keep walking.”",
      "“A shrine stirs when footsteps stay long enough. Softly, now.”",
    ];
    this._pilgrimLineIdx = ((this._pilgrimLineIdx ?? -1) + 1) & 3;
    return LINES[this._pilgrimLineIdx];
  }

  /** PilgrimDialogue (07 §1.1 item 6): the quest dialogue overlay reused in
   *  “no pips” mode (silhouette + line). `offered_tithe` marks the Tithe
   *  resolution — the sim grants it in the same commune turn, so the event
   *  can arrive twice (grant + commune reply); the banner is deduped. */
  _showPilgrimDialogue(ev) {
    const box = document.getElementById("quest-dialogue-box");
    if (!box) return;
    box.classList.remove("hidden", "blessed");
    document.getElementById("quest-dialogue-portrait").innerHTML =
      this._pilgrimPortrait();
    document.getElementById("quest-dialogue-title").textContent = "Mossbound Pilgrim";
    document.getElementById("quest-riddle").textContent = this._pilgrimLine();
    const pips = box.querySelectorAll(".quest-pips .pip");
    pips.forEach((p) => p.classList.remove("lit"));
    const hint = box.querySelector(".quest-hint");
    if (hint) hint.textContent = "Move to dismiss · [F] to speak again";
    clearTimeout(this._questDialogueTimer);
    this._questDialogueTimer = setTimeout(() => this._dismissQuestDialogue(), QUEST_DIALOGUE_MS);
    this.audio.playCue("almanac");
    // Tithe banner (07 §6.2): full-width 3 s — the upgrade cue + pollen burst
    // ride the server events; the banner is client-side and deduped.
    if (ev.offered_tithe && !this._titheBannedAt) {
      this._titheBannedAt = true;
      document.getElementById("quest-completed-banner")?.remove();
      const banner = document.createElement("div");
      banner.id = "quest-completed-banner";
      banner.textContent = "✦ The Pilgrim's Tithe — blessed";
      banner.style.color = "#d9c48a";
      document.body.appendChild(banner);
      setTimeout(() => { banner.remove(); this._titheBannedAt = false; }, QUEST_BANNER_MS);
    }
  }

  /** Procedural staff-and-cloak Pilgrim portrait (07 §6.2, W1): 24×24 SVG
   *  silhouette in the worn-gold lichen accent. */
  _pilgrimPortrait() {
    return `<svg viewBox="0 0 24 24" aria-hidden="true">` +
      `<path d="M8 22 C 8 12, 6 10, 7 4 M10 22 C 10 14, 8 11, 9 7" stroke="#d9c48a" stroke-width="1.8" fill="none" stroke-linecap="round"/>` +
      `<path d="M17 22 L18 8" stroke="#5a4a23" stroke-width="1.8" stroke-linecap="round"/>` +
      `<path d="M6 22 C 6 12, 9 6, 12 4 C 15 6, 18 12, 18 22 Z" fill="#3a5f4a" stroke="#2a4034"/>` +
      `<ellipse cx="12" cy="8" rx="4" ry="3.2" fill="#0a140e"/>` +
      `<rect x="10.4" y="7.4" width="3.2" height="1.4" fill="#eaffea" opacity="0.6"/>` +
      `<path d="M17.4 6 L17.4 3.6 M16 6 L16 3.6" stroke="#5a4a23" stroke-width="0.8"/>` +
      `<rect x="16.2" y="3.6" width="2.6" height="2.8" fill="#ffdf78" stroke="#d9c48a" stroke-width="0.8"/></svg>`;
  }

  /** WatchmanChallenge (07 §1.1 item 6): the rouse/awaken beat — the duel
   *  oath line in the dialogue overlay (no pips) + thunder cue + shake on
   *  the awaken edge. */
  _showWatchmanChallenge(ev) {
    const box = document.getElementById("quest-dialogue-box");
    if (box) {
      box.classList.remove("hidden", "blessed");
      document.getElementById("quest-dialogue-portrait").innerHTML = this._watchmanPortrait();
      document.getElementById("quest-dialogue-title").textContent = "Hollowed Watchman";
      document.getElementById("quest-riddle").textContent = ev.awakened
        ? "“The Watchman's Oath: none shall pass untested.”"
        : "“The lantern flares. Iron remembers its duty. Stand, or turn back.”";
      const pips = box.querySelectorAll(".quest-pips .pip");
      pips.forEach((p) => p.classList.remove("lit"));
      const hint = box.querySelector(".quest-hint");
      if (hint) hint.textContent = "Move to dismiss · [F] to commune again";
      clearTimeout(this._questDialogueTimer);
      this._questDialogueTimer = setTimeout(() => this._dismissQuestDialogue(), QUEST_DIALOGUE_MS);
    }
    this.audio.playCue("thunder");
    if (ev.awakened) {
      this.particles.triggerShake(8, 0.4); // camera shake 0.4 s on the awaken edge
    }
  }

  /** Cold-iron lantern portrait for the Watchman (07 §5.2 lantern glyph). */
  _watchmanPortrait() {
    return `<svg viewBox="0 0 24 24" aria-hidden="true">` +
      `<path d="M12 3 L12 5 M9 5 L15 5" stroke="#8a9bb5" stroke-width="1.6" stroke-linecap="round"/>` +
      `<path d="M9 5 L9 16 L15 16 L15 5 Z" fill="#2a3a44" stroke="#8a9bb5" stroke-width="1.2"/>` +
      `<path d="M7 16 L17 16 L16 19 L8 19 Z" fill="#3a4a54" stroke="#8a9bb5" stroke-width="1"/>` +
      `<circle cx="12" cy="10.5" r="2.6" fill="#ffd27b" opacity="0.9"/>` +
      `<circle cx="12" cy="10.5" r="4.2" fill="none" stroke="#cfe8ff" stroke-width="0.8" opacity="0.5"/></svg>`;
  }

  /** WatchmanDefeated (07 §6.2): full-width banner + Almanac Secret Deeds
   *  badge toast via almanac.onQuestCompleted("HollowedWatchman") + refetch
   *  so the 6th badge lights up (the exact 06 §7.1 pattern). */
  _onWatchmanDefeated(ev) {
    const isSelf = ev.player_id === this.selfState?.player_id;
    const banner = document.createElement("div");
    banner.id = "quest-completed-banner";
    banner.textContent = isSelf
      ? "✦ Watchman's Oath — KEPT"
      : "✦ The Hollowed Watchman falls";
    banner.style.color = "#8a9bb5";
    document.body.appendChild(banner);
    setTimeout(() => banner.remove(), QUEST_BANNER_MS);
    if (!isSelf) return;
    this.audio.playCue("upgrade");
    this.particles.triggerShake(6, 0.3);
    this.particles.addBurst(this.camera.x, this.camera.y, "spark", 24, "#cfe8ff", 280);
    const t = this.almanac.onQuestCompleted?.("HollowedWatchman");
    if (t) this.toast.push(t);
  }

  /** ShrineDiscovered (07 §3): toast ("✦ A shrine stirs from the fog", no
   *  name — Q7 until communed) in the shrine accent; the minimap pin paints
   *  simultaneously from the gated radar point. */
  _onShrineDiscovered(ev) {
    const q = SECRET_QUESTS[ev.quest];
    const accent = q?.accent ?? "#7fd4d9";
    this.toast.push({ glyph: "✦", name: "A shrine stirs from the fog", quip: "" });
    this.audio.playCue("almanac");
    this.particles.addFloatingText(this.camera.x, this.camera.y - 60,
      "✦ A shrine stirs from the fog", accent);
  }

  /** Loop 3 of 09 §1.3/§1.4: ambient villagers, Offering Bowls and
   *  Whispering Signposts all answer one Commune verb; the replies
   *  (TownDialogue / OfferingAccepted) land here. */

  /** TownDialogue (09 §1.3): folkloric murmur or signpost riddle — the
   *  card painting (speaker, mood, echo gating) lives in
   *  HudController.showTownDialogue; this owns timing + dismissal (the
   *  same 12 s / move-to-dismiss contract as the quest riddle card). */
  _showTownDialogue(ev) {
    this.hud.showTownDialogue?.(ev);
    clearTimeout(this._questDialogueTimer);
    this._questDialogueTimer = setTimeout(() => this._dismissQuestDialogue(), QUEST_DIALOGUE_MS);
    this.audio.playCue("almanac");
  }

  /** OfferingAccepted (09 §1.4): the bowl took the offering — feed toast
   *  + a warm ember cue + a small spark burst at the listener. */
  _onOfferingAccepted(ev) {
    const lines = [
      "🪵 The bowl accepts your wood — the ember brightens, the town's echo deepens.",
      "⚡ The bowl drinks your energy — the water shivers, the town's echo deepens.",
      "✦ The bowl accepts your offering — the town's echo deepens.",
    ];
    this.hud.toast?.(lines[ev.reward_kind] ?? lines[2]);
    this.audio.playCue("upgrade");
    this.particles.addBurst(this.camera.x, this.camera.y, "spark", 8, "#ffdf78", 180);
  }

  /** ThreadResonanceRaised (09 Part II, Loop 4): a thread's match-wide
   *  resonance crossed a tier — atmospheric toast (no coordinates, no
   *  quest-name spoon-feeding) at level 3 (deepening) and 6 (capstone
   *  armed). "The world is the quest log": only the world's reply shows. */
  _onThreadResonanceRaised(ev) {
    const meta = THREAD_TOASTS[ev.thread];
    if (!meta) return;
    const level = ev.new_level ?? 0;
    if (level !== 3 && level !== 6) return;
    const quip = level === 6 ? meta.cap : meta.deep3;
    this.toast.push({ glyph: meta.glyph, name: meta.name, quip });
    this.particles.addBurst(this.camera.x, this.camera.y, "spark", level === 6 ? 10 : 5, "#ffd700", 180);
  }

  /** Boss bark (04 §3.2 B-series): feed line, 1.5 s rate cap, boss_bark cue. */
  _bossBark(id) {
    const now = performance.now();
    if (now - this._bossBarkAt < 1500) return;
    this._bossBarkAt = now;
    this.hud.pushEvent({ type: "notice", message: BOSS_BARKS[id] ?? "⚠ The forest stirs..." });
    this.audio.playCue("boss_bark");
  }

  /** Cryptid lifecycle event (03 §3.2): phase 0 spawn / 1 active / 2 fading /
   *  contact/flee/despawn; cue + toast on first sighting. */
  _cryptidEvent(ev) {
    if (ev.phase === 0) {
      this.audio.playCue("cryptid", ev.x, ev.y);
      const idx = CRYPTID_INDEX[ev.kind];
      if (idx != null) { const t = this.almanac.discoveryToastText(`cryptid_${String(idx + 1).padStart(2, "0")}`); if (t) this.toast.push(t); }
      this.particles.addBurst(ev.x, ev.y, "spore", 6, "#40e0d0", 100);
    } else if (ev.phase === 2) {
      this.particles.addBurst(ev.x, ev.y, "spore", 4, "#40e0d0", 80);
    }
  }

  /** JuiceDirector hit-stop (04 §4.5): freeze VISUAL time only — the
   *  snapshot buffer keeps filling; hard cap 4 frames / 300 ms window.
   *  A new event during a freeze adds at most +1 frame. */
  hitStop(frames) {
    const now = performance.now();
    this._freezeWindow = this._freezeWindow.filter((e) => now - e.t < HITSTOP_CAP_MS);
    const budget = HITSTOP_MAX_FRAMES - this._freezeWindow.reduce((a, t) => a + t.frames, 0);
    if (budget <= 0) return;
    const grant = Math.min(frames, this.freezeFrames > 0 ? 1 : budget, HITSTOP_MAX_FRAMES);
    if (grant <= 0) return;
    this.freezeFrames = Math.max(this.freezeFrames, grant);
    this._freezeWindow.push({ t: now, frames: grant });
  }

  /** Directional camera punch (04 §4.5.3): fixed offset decaying over 180 ms
   *  toward the event — additive to the symmetric shake, render-space only. */
  punchTo(x, y, px = 6) {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return; // NaN-safe camera punch
    const dx = x - this.camera.x, dy = y - this.camera.y;
    const mag = Math.hypot(dx, dy) || 1;
    this.punch = { dx: (dx / mag) * px, dy: (dy / mag) * px, life: 0.18 };
  }

  /** Applied camera punch offset (easeOutCubic decay), additive to shake. */
  _punchOffset(dt) {
    if (!this.punch) return { x: 0, y: 0 };
    this.punch.life -= dt;
    if (this.punch.life <= 0) { this.punch = null; return { x: 0, y: 0 }; }
    const k = this.punch.life / 0.18, ease = k * k * k;
    return { x: this.punch.dx * ease, y: this.punch.dy * ease };
  }

  onProfileUpdated() { this.net.getProfile().catch(() => {}); } // cosmetics changed: refresh REST profile
  _bindInput() {
    addEventListener("keydown", (e) => this._keyDown(e));
    addEventListener("keyup", (e) => { this.keys.delete(e.code); this._keyUp(e); });
    // Window blur: drop held keys AND the mouse hold so an alt-tab during a
    // drag/chop can never leave mouseDown stuck true afterwards.
    addEventListener("blur", () => { this.keys.clear(); this.mouseDown = false; });
    addEventListener("mousemove", (e) => this._mouseMove(e));
    // Window-level mousedown (canvas-target only) so no overlay can block clicks.
    addEventListener("mousedown", (e) => { if (e.target === this.renderer.canvas) this._mouseDown(e); });
    addEventListener("mouseup", (e) => this._mouseUp(e));
    this.renderer.canvas.addEventListener("contextmenu", (e) => {
      e.preventDefault(); this.selectSlot(null); // right-click cancels placement
    });
    addEventListener("resize", () => this.net.sendViewport(innerWidth, innerHeight));
  }

  _keyDown(e) {
    // Ignore gameplay hotkeys while typing in modal inputs.
    if (["INPUT", "TEXTAREA", "SELECT"].includes(e.target?.tagName)) return;
    this.keys.add(e.code);
    // Evolution modal owns Digit1-3 while visible: pick a class, not a hotbar slot.
    if (this.hud.isEvolutionModalOpen?.()) {
      const evoIdx = { Digit1: 0, Digit2: 1, Digit3: 2 }[e.code];
      if (evoIdx !== undefined) { e.preventDefault(); this.hud.selectEvolutionIndex(evoIdx); return; } }
    // Pending hybrid offer owns Space/E while the whisper banner is up.
    if (this.hybridOffer?.isActive()) {
      if (e.code === "Space") { e.preventDefault(); this.hybridOffer.answer(true); return; }
      if (e.code === "KeyE" && !e.repeat) { this.hybridOffer.answer(false); return; } }
    if (e.code === "Space") { e.preventDefault(); this.useAbility(); return; }
    if (e.code === "Escape") { // cancel build mode first, else toggle menu
      if (this.selectedSlot != null && this.modals.modal?.classList.contains("hidden")) this.selectSlot(null);
      else this.modals.toggle();
      return;
    }
    if (e.code === "KeyB") { this.modals.toggle(); return; }
    if (e.code === "KeyH") { // open the 📖 How to Play guide tab in the Hub Menu
      if (this.hud.isEvolutionModalOpen?.()) return; // evolution choice owns the screen
      const guideActive = !this.modals.modal?.classList.contains("hidden")
        && this.modals.modal?.querySelector('.tab-btn[data-tab="guide"]')?.classList.contains("active");
      if (guideActive) this.modals.close(); else this.modals.openTab("guide");
      return; }
    if (e.code === "KeyE") { // primary action toward cursor; hold auto-fires in frame(). E always chops/attacks.
      if (this.selectedSlot != null) this.selectSlot(null);
      if (!e.repeat) { this.lastActionFire = performance.now(); this._primaryAction(this.mouse.worldX, this.mouse.worldY); }
      return; }
    // [F] commune: the nearest interactable in range — quest shrine (06 §1),
    // Mossbound Pilgrim, or the Hollowed Watchman (07 §1.1 item 7). No
    // repeat — the server rate-limits to 1/s anyway; local guard keeps
    // double-sends out.
    if (e.code === "KeyF" && !e.repeat) {
      if (this.modals.modal != null && !this.modals.modal.classList.contains("hidden")) return;
      this._commune();
      return; }
    // Secondary power (05): fire at the cursor via the mouse's last known
    // world coordinates; the typing guard above + this open-modal guard keep
    // the key inert while any UI overlay owns the screen.
    if (e.code === "KeyR" && !e.repeat) {
      if (this.modals.modal != null && !this.modals.modal.classList.contains("hidden")) return;
      this.useSecondaryPower();
      return; }
    // Relic verb (03 §1.0 / 05 §4.2): Q and G are BOTH bound — tap = drop,
    // hold 2.0 s = Break the Bargain. Q is the canonical spec binding; G is
    // the legacy badge binding, so either key drives the same channel.
    if (e.code === "KeyQ" || e.code === "KeyG") {
      if (!e.repeat) { this._relicDownAt = performance.now(); this._relicDownKey = e.code; this.net.sendDropRelic(); } }
    if (e.code === "KeyC") { // random emote; show own bubble immediately
      const emote = EMOTES[(Math.random() * EMOTES.length) | 0];
      T.recordAction("emoteSent", { emote });
      this.net.sendEmote(emote);
      if (this.selfState) this.renderer.showEmote?.(this.selfState.player_id, emote); }
    const slot = KEY_TO_SLOT[e.code];
    if (slot != null) this.selectSlot(this.selectedSlot === slot ? null : slot); } // toggle build mode

  _mouseMove(e) {
    this.mouse.x = e.clientX; this.mouse.y = e.clientY;
    if (!this.isDead() && e.target === this.renderer.canvas && (e.buttons & 1) === 0) this.mouseDown = false;
    else if (!this.isDead() && e.target === this.renderer.canvas && (e.buttons & 1) !== 0) this.mouseDown = true;
    const w = this.renderer.screenToWorld(e.clientX, e.clientY); this.mouse.worldX = w.x; this.mouse.worldY = w.y; }
  _mouseDown(e) {
    if (e.button !== 0) return;
    this.mouseDown = true;
    const w = this.renderer.screenToWorld(e.clientX, e.clientY);
    if (this.selectedSlot != null) this._placeAt(w.x, w.y, performance.now());
    else this._primaryAction(w.x, w.y);
  }

  _mouseUp(e) { if (e.button === 0) this.mouseDown = false; }

  /** Q/G keyup: a hold >= 2.0 s on a cursed relic arms Break-Bargain (the
   *  RelicSlot click path mirrors this). Only the key that started the
   *  channel resolves it, so overlapping Q+G presses cannot double-fire. */
  _keyUp(e) {
    if ((e.code === "KeyQ" || e.code === "KeyG") &&
        this._relicDownAt != null && this._relicDownKey === e.code) {
      const held = performance.now() - this._relicDownAt;
      this._relicDownAt = null;
      this._relicDownKey = null;
      const relic = this.selfState?.relic;
      if (held >= 2000 && relic && RELIC_CURSED.has(relic)) this.net.sendBreakBargain();
    }
  }

  /** Aim angle from the camera to a world point (mouse cursor). */
  _aimAt(p) { return Math.atan2(p.worldY - this.camera.y, p.worldX - this.camera.x); }

  /** Place the selected structure at world (x, y) with instant local feedback. */
  _placeAt(x, y, now) {
    if (this.isDead()) return;
    const placedSlot = this.selectedSlot;
    const tx = Math.floor(x / 64), ty = Math.floor(y / 64);
    T.recordAction("placeStructureSent", { slot: slotName(placedSlot), tx, ty });
    this.net.sendPlaceStructure(slotName(placedSlot), tx, ty);
    this.audio.playCue(placedSlot === 0 ? "plant" : "upgrade");
    this.particles.addBurst(tx * 64 + 32, ty * 64 + 32, "leaves", 6, "#2ecc71");
    this.lastPlacedTile = { tx, ty, time: now };
    // Auto-exit build mode after major structures unless Shift is held (Sapling/Vine Wall stay for drag-planting).
    if ((placedSlot === 1 || placedSlot === 2 || placedSlot === 4) &&
        !this.keys.has("ShiftLeft") && !this.keys.has("ShiftRight")) { this.selectSlot(null); this.mouseDown = false; }
  }

  /** Fire the class ability at the cursor (Space key or side-panel click). */
  useAbility() {
    if (this.isDead()) return;
    const s = this.selfState;
    if (s && (s.ability_cooldown_remaining ?? 0) > 0) {
      this.particles.addFloatingText(this.camera.x, this.camera.y - 36, `⏳ ${s.ability_cooldown_remaining.toFixed(1)}s`, "#ffd700");
      return;
    }
    if (s && (s.energy ?? 0) < 25) {
      this.particles.addFloatingText(this.camera.x, this.camera.y - 36, "🔋 Need 25 Energy", "#ff7675");
      return;
    }
    // Dash classes lunge toward the cursor locally before the server confirms.
    // Impulse magnitude mirrors server `begin_dash`: WALK_SPEED * DASH_SPEED_MULTIPLIER
    // adjusted for the same additive sprint/firebird bonuses (capped).
    if (s && ["Sproutling", "Raider", "Stalker", "ApexStalker"].includes(s.sprout_class)) {
      const aim = this._aimAt(this.mouse);
      const dashSpeed = this._effectiveSpeed(true) * DASH_SPEED_MULTIPLIER;
      this.snapshots.applyDashImpulse?.(Math.cos(aim) * dashSpeed, Math.sin(aim) * dashSpeed, 0.24); }
    T.recordAction("abilitySent", { x: Math.round(this.mouse.worldX), y: Math.round(this.mouse.worldY) });
    this.net.sendUseAbility(this.mouse.worldX, this.mouse.worldY); this.audio.playCue("ability");
    this.particles.triggerShake(3, 0.14);
    for (let i = 0; i < 12; i++) this.particles.addBurst(
      this.camera.x + Math.cos((i / 12) * Math.PI * 2) * 80,
      this.camera.y + Math.sin((i / 12) * Math.PI * 2) * 80, "pollen", 1, "#7cf7a5", 90);
  }
  /** Fire the secondary power at the cursor (KeyR) using the current mouse
   *  world coordinates, freshly computed via screenToWorld. */
  useSecondaryPower() {
    if (this.isDead()) return;
    const w = this.renderer.screenToWorld(this.mouse.x, this.mouse.y);
    T.recordAction("secondaryPowerSent", { x: Math.round(w.x), y: Math.round(w.y) });
    this.net.sendUseSecondaryPower(w.x, w.y);
  }

  /** Evolve juice: petal burst, rising chime, kill-feed announcement. */
  _onEvolve(choice) {
    T.counters.evolutionsChosen++;
    T.recordAction("evolutionSent", { choice });
    T.recordLog("evolution_chosen", { choice });
    this.net.sendSelectEvolution(choice);
    this.particles.addBurst(this.camera.x, this.camera.y, "petal", 24, "#ffb7c5", 220);
    this.audio.playCue("evolve");
    const name = typeof choice === "string" ? choice : (choice?.name ?? String(choice));
    this.hud.pushEvent({ type: "kill_feed", killer: "You", victim: `evolved into ${name}`, cause: "evolution" });
  }

  /** Primary action at world (x, y): chop/aim effects. */
  _primaryAction(x, y) {
    if (this.isDead()) return;
    T.recordAction("primaryActionSent", { x: Math.round(x), y: Math.round(y) });
    this.net.sendPrimaryAction(x, y);
    this.renderer.triggerSwing?.(this._aimAt({ worldX: x, worldY: y }));
    this.audio.playCue("chop");
  }

  selectSlot(slot) { this.selectedSlot = slot; this.hud.setSelectedSlot(slot); }

  /**
   * Predicted local movement speed mirroring crates/sim/src/step.rs: base
   * walk/sprint, additive Raider-lineage (sprint) + Firebird bonuses capped
   * at +50%, then the slowed debuff multiplier. Rooted/stunned = zero movement.
   * Only local-state effects (selfState) are predicted from here.
   */
  _effectiveSpeed(sprint) {
    if (this.selfState?.rooted || this.selfState?.stunned) return 0;
    let speed = sprint ? SPRINT_SPEED : WALK_SPEED;
    let bonus = 0;
    if (sprint && ["Raider", "Stalker", "ApexStalker"].includes(this.selfState?.sprout_class)) {
      bonus += RAIDER_SPEED_BONUS;
    }
    if ((this.selfState?.firebird_secs_remaining ?? 0) > 0) bonus += FIREBIRD_SPEED_BONUS;
    speed *= 1.0 + Math.min(bonus, SPEED_BONUS_CAP);
    if (this.selfState?.slowed) speed *= SLOWED_SPEED_FACTOR;
    return speed;
  }

  _moveVec() {
    let mx = 0, my = 0;
    if (this.keys.has("KeyW") || this.keys.has("ArrowUp")) my -= 1;
    if (this.keys.has("KeyS") || this.keys.has("ArrowDown")) my += 1;
    if (this.keys.has("KeyA") || this.keys.has("ArrowLeft")) mx -= 1;
    if (this.keys.has("KeyD") || this.keys.has("ArrowRight")) mx += 1;
    const mag = Math.hypot(mx, my) || 1;
    return { mx: mx / mag, my: my / mag };
  }

  frame(now) {
    const dt = Math.min(0.1, (now - this.lastFrame) / 1000);
    this.lastFrame = now;
    T.recordFrame(dt * 1000);
    // Keep the spatial audio listener pinned to the camera every frame.
    this.audio?.setListener?.(this.camera.x, this.camera.y);
    // Thread V (09 Part II, resonance ≥ 3): boss war-horns fall silent
    // while the listener stands inside MarshHollows — peaceful quiet.
    this.audio?.setMarshQuiet?.((this.climate?.thread_resonance?.[4] ?? 0) >= 3);
    // Hit-stop (04 §4.5): freeze VISUAL time only. Snapshots keep buffering;
    // prediction and input sending continue on real dt (rubber-band gate safe).
    let juiceDt = dt;
    if (this.freezeFrames > 0) { juiceDt = 0; this.freezeFrames -= dt / (1 / 60); if (this.freezeFrames <= 0) this.freezeFrames = 0; }

    const { mx, my } = this._moveVec();
    const sprint = this.keys.has("ShiftLeft") || this.keys.has("ShiftRight");
    const speed = this._effectiveSpeed(sprint);

    // Movement dismisses an open quest riddle card (06 §7.2).
    if ((mx !== 0 || my !== 0) && this._questDialogueTimer != null) this._dismissQuestDialogue();

    // While dead: no input effects, no build mode, no prediction.
    if (this.joined && this.isDead()) { this.mouseDown = false; if (this.selectedSlot != null) this.selectSlot(null); }

    // Continuous local prediction every 60 FPS frame.
    if (this.joined && !this.isDead()) this.snapshots.stepLocalPrediction(mx, my, speed, dt);

    if (this.joined && now - this.lastInputSent >= 1000 / TICK_SEND_HZ) {
      const aim = this._aimAt(this.mouse);
      this.inputSeq++;
      T.markInputSent(this.inputSeq);
      this.net.sendInput(this.inputSeq, mx, my, sprint, aim);
      this.lastInputSent = now;
    }

    // Hold-to-chop: auto-fire the primary action while a mouse button or E
    // is held and no hotbar slot is selected for placement.
    if (this.joined && !this.isDead() && this.selectedSlot == null &&
        (this.mouseDown || this.keys.has("KeyE")) &&
        now - this.lastActionFire >= CHOP_FIRE_INTERVAL_MS) {
      this.lastActionFire = now; this._primaryAction(this.mouse.worldX, this.mouse.worldY);
    }

    // Drag-to-build: keep placing on new tiles while a slot is selected & held.
    if (this.joined && !this.isDead() && this.selectedSlot != null && this.mouseDown) {
      const tx = Math.floor(this.mouse.worldX / 64), ty = Math.floor(this.mouse.worldY / 64);
      const last = this.lastPlacedTile;
      if (last && (tx !== last.tx || ty !== last.ty) && now - last.time >= 150) {
        this._placeAt(this.mouse.worldX, this.mouse.worldY, now);
      }
    }

    if (this.joined && now - this.lastPing >= PING_MS) { this.lastPing = now; this.net.sendPing(); }

    const state = this.snapshots.getRenderState(now);
    if (state) {
      // Camera locked to the predicted local position: no relative jitter.
      // While dead, latestSelfPos() falls back to world-center, so keep the
      // camera parked at the last known death position instead of jumping.
      if (!this.isDead()) { const localPos = this.snapshots.latestSelfPos(); this.camera.x = localPos.x; this.camera.y = localPos.y; }
      this.renderer.setCamera(this.camera.x, this.camera.y);
      const w = this.renderer.screenToWorld(this.mouse.x, this.mouse.y);
      this.mouse.worldX = w.x; this.mouse.worldY = w.y;
      this.renderer.setAim?.(this._aimAt(this.mouse));
      this.hud.update(this.selfState, this.climate, this.selectedSlot, state.entities || []);
      this._climateAmbient();
      // Flow-State wind ribbon sampling (02 §1.9): 50 ms cadence ring buffer.
      this.renderer.sampleFlow(this.camera.x, this.camera.y, !!(state.self_state?.combo_rank && state.self_state.momentum?.flow), now);
    }

    this.audio.updateFootsteps(MOVE_KEYS.some((k) => this.keys.has(k)), this.keys.has("ShiftLeft"), juiceDt);
    this.particles.update(juiceDt);
    const shake = this.particles.shakeOffset();
    const punch = this._punchOffset(dt);
    const shakeOut = { x: shake.x + punch.x, y: shake.y + punch.y };
    const ghost = this.selectedSlot != null
      ? {
          screenX: this.mouse.x, screenY: this.mouse.y, slot: this.selectedSlot,
          affordable: !document.querySelector(`.inventory-box[data-slot="${this.selectedSlot}"]`)?.classList.contains("unaffordable"),
          techPips: this.selfState?.unlocked_pips?.tech ?? 0,
        } : null;
    this.renderer.draw(state, this.particles, shakeOut, { ghost, combatHot: this._combatHot() });
    requestAnimationFrame((t) => this.frame(t));
  }

  /** Combat proximity (Erratum #5): any Lumberjack/boss within THREAT range
   *  of the local player mutes ally Ley-Line/Flow trails. */
  _combatHot() {
    const state = this.snapshots.latestSnapshot();
    if (!state?.entities || this.selfState?.entity_id == null) return false;
    const self = state.entities.find((e) => e.id === this.selfState.entity_id);
    if (!self) return false;
    for (const e of state.entities) {
      if (!String(e.kind).includes("Lumberjack")) continue;
      if (Math.hypot(e.x - self.x, e.y - self.y) < 640) return true;
    }
    return false;
  }

  _climateAmbient() {
    const ev = this.climate?.active_event;
    if (!ev) return;
    const at = (fx, fy) => this.renderer.screenToWorld(fx * innerWidth, fy * innerHeight);
    if (ev === "AcidRain") {
      // Diagonal rain streaks (top-left -> bottom-right) + ground splashes.
      if (Math.random() < 0.7) { const p = at(-0.1 + Math.random() * 0.8, 0); this.particles.addRain(p.x, p.y, 1); }
      if (Math.random() < 0.25) { const p = at(Math.random(), 1.02); this.particles.addBurst(p.x, p.y, "acid", 2, null, 40); }
    }
    else if (ev === "GaiaBloom") {
      // Floating pink petals + drifting gold pollen.
      if (Math.random() < 0.12) { const p = at(Math.random(), 0.05); this.particles.addBurst(p.x, p.y, "petal", 1, null, 30); }
      if (Math.random() < 0.08) { const p = at(Math.random(), Math.random()); this.particles.addBurst(p.x, p.y, "pollen", 1, null, 20); }
    }
    else if (ev === "SmogHaze" && Math.random() < 0.05) { const p = at(Math.random(), Math.random()); this.particles.addBurst(p.x, p.y, "smoke", 1, null, 10); }
    else if (ev === "MegaLumberjackBoss") {
      // Rising embers + smoke around the Iron Giant alert.
      if (Math.random() < 0.3) { const p = at(Math.random(), 1.02); this.particles.addBurst(p.x, p.y, "ember", 1, null, 30); }
      if (Math.random() < 0.08) { const p = at(Math.random(), 1.05); this.particles.addBurst(p.x, p.y, "smoke", 1, null, 15); }
    }
    else if (ev === "ClimateCatastrophe") {
      // Heavy ember storm + smoke: the whole screen burns.
      if (Math.random() < 0.85) { const p = at(Math.random(), 1.02); this.particles.addBurst(p.x, p.y, "ember", 2, null, 60); }
      if (Math.random() < 0.3) { const p = at(Math.random(), 1.05); this.particles.addBurst(p.x, p.y, "smoke", 1, null, 20); }
    }
  }

}
// Entrypoint: boot when the DOM is ready (index.html loads this as a module).
export { Game };
const game = new Game(); game.start().catch((err) => console.error("GT2 boot failed:", err));
