#!/usr/bin/env node
/**
 * Autonomous Full-Round Playtest Harness for Green Tech 2.
 *
 * Unlike `scripts/playtest-harness.mjs` (staged audits), this script actually
 * PLAYS a real multi-minute round: an autonomous AI player brain is injected
 * into the live browser session (10 Hz decisions + 30 Hz steering) that
 * evolves, buys tech pips, builds a base, chops trees, fights Lumberjacks,
 * flees at low HP, places bounties and emotes — for the full `--duration`.
 *
 * Responsibilities:
 * 1. Compiles `green-tech-server` (unless --skip-build).
 * 2. Allocates an ephemeral free TCP port + isolated temp SQLite DB in /tmp.
 * 3. Spawns its own `green-tech-server`, capturing ALL stdout/stderr with
 *    timestamps to <out-dir>/server.log.
 * 4. Launches headless Chromium (Playwright), capturing ALL console output,
 *    pageerrors and failed HTTP responses (>=400) with timestamps to
 *    <out-dir>/browser-console.log.
 * 5. Drives the round with the in-browser AI brain, sampling every 10s
 *    (leaderboard, climate, self progression) and capturing keyframe
 *    screenshots (01-spawn .. 05-late-round, plus evolution.png).
 * 6. Reads `window.__GT2.telemetry.roundSummary()` (falling back to
 *    `stats()` when the client build predates roundSummary), computes a
 *    round verdict, and writes:
 *      - .pi/playtest-round-report.json  AND <out-dir>/round-report.json
 *      - .pi/playtest-round-log.md       AND <out-dir>/round-log.md
 * 7. Always tears down the ephemeral server + temp DB in `finally`.
 *
 * CLI:
 *   node scripts/playtest-round.mjs
 *     [--duration=<secs>]        (default 120)
 *     [--strategy=balanced|warden|raider|eco]   (default balanced)
 *     [--skip-build]
 *     [--out-dir=<path>]         (default /tmp/gt2-playtest-round)
 *
 * Exit codes: 0 round ok, 1 round failed (see issues[]), 2 infra failure.
 */

import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, "..");
const REPORT_PATH = path.join(REPO_ROOT, ".pi", "playtest-round-report.json");
const REPORT_MD_PATH = path.join(REPO_ROOT, ".pi", "playtest-round-log.md");

const DEFAULT_OUT_DIR = "/tmp/gt2-playtest-round";
const DEFAULT_DURATION_SECS = 120;
const STRATEGIES = ["balanced", "warden", "raider", "eco"];

// Hotbar slot placement costs (mirrors client/js/renderer.js GHOST_LABELS).
const SLOT_COSTS = [
  { slot: 0, wood: 2, biomass: 0 },   // Slot1Sapling
  { slot: 1, wood: 50, biomass: 0 },  // Slot2PoliceStation
  { slot: 2, wood: 25, biomass: 10 }, // Slot3SolarPanel
  { slot: 3, wood: 12, biomass: 4 },  // Slot4Wall
  { slot: 4, wood: 70, biomass: 30 }, // Slot5Turret
];

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

function parseArgs(argv) {
  const opts = {
    durationSecs: DEFAULT_DURATION_SECS,
    strategy: "balanced",
    skipBuild: false,
    outDir: DEFAULT_OUT_DIR,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith("--duration=")) {
      const v = Number(a.slice("--duration=".length));
      if (Number.isFinite(v) && v >= 10) opts.durationSecs = Math.floor(v);
    } else if (a === "--duration" && argv[i + 1]) {
      const v = Number(argv[i + 1]);
      if (Number.isFinite(v) && v >= 10) opts.durationSecs = Math.floor(v);
    } else if (a.startsWith("--strategy=")) {
      const v = a.slice("--strategy=".length);
      if (STRATEGIES.includes(v)) opts.strategy = v;
    } else if (a === "--strategy" && argv[i + 1]) {
      const v = argv[i + 1];
      if (STRATEGIES.includes(v)) opts.strategy = v;
    } else if (a === "--skip-build") {
      opts.skipBuild = true;
    } else if (a.startsWith("--out-dir=")) {
      const v = a.slice("--out-dir=".length);
      if (v) opts.outDir = v;
    } else if (a === "--out-dir" && argv[i + 1]) {
      if (argv[i + 1]) opts.outDir = argv[i + 1];
    }
  }
  return opts;
}

// ---------------------------------------------------------------------------
// Infra helpers (identical resolution logic to scripts/playtest-harness.mjs)
// ---------------------------------------------------------------------------

function resolvePlaywright() {
  const require = createRequire(import.meta.url);
  const candidates = ["playwright-core", "playwright"];
  const npxRoot = path.join(process.env.HOME || "/home/lhl", ".npm", "_npx");
  if (fs.existsSync(npxRoot)) {
    for (const dir of fs.readdirSync(npxRoot)) {
      candidates.push(path.join(npxRoot, dir, "node_modules", "playwright-core"));
      candidates.push(path.join(npxRoot, dir, "node_modules", "playwright"));
    }
  }
  for (const modPath of candidates) {
    try {
      return require(modPath);
    } catch {
      // continue
    }
  }
  throw new Error("Could not resolve playwright-core. Run `npx playwright --version` once to populate cache.");
}

function resolveChromiumExecutable() {
  const msPlaywright = path.join(process.env.HOME || "/home/lhl", ".cache", "ms-playwright");
  if (fs.existsSync(msPlaywright)) {
    const dirs = fs.readdirSync(msPlaywright).filter((d) => d.startsWith("chromium-")).sort().reverse();
    for (const d of dirs) {
      const bin = path.join(msPlaywright, d, "chrome-linux", "chrome");
      if (fs.existsSync(bin)) return bin;
    }
  }
  throw new Error("Chromium binary not found under ~/.cache/ms-playwright");
}

function getFreePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.listen(0, "127.0.0.1", () => {
      const addr = srv.address();
      const port = typeof addr === "object" && addr ? addr.port : 0;
      srv.close((err) => (err ? reject(err) : resolve(port)));
    });
    srv.on("error", reject);
  });
}

async function waitForServerReady(url, timeoutMs = 15000, serverProc) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    if (serverProc.exitCode !== null) {
      throw new Error(`Ephemeral green-tech-server exited prematurely with code ${serverProc.exitCode}`);
    }
    try {
      const res = await fetch(`${url}/api/auth/config`);
      if (res.ok) return true;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 120));
  }
  throw new Error(`Timed out waiting for ephemeral server at ${url}`);
}

/** Timestamped line logger writing to a file + keeping the full text. */
class TimestampedLog {
  constructor(filePath) {
    this.filePath = filePath;
    this.chunks = [];
    fs.writeFileSync(filePath, "");
  }
  line(tag, text) {
    const ts = new Date().toISOString();
    const out = `[${ts}] [${tag}] ${text}`;
    this.chunks.push(out);
    try {
      fs.appendFileSync(this.filePath, out + "\n");
    } catch {
      // best-effort disk write
    }
  }
  text() {
    return this.chunks.join("\n");
  }
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---------------------------------------------------------------------------
// In-browser autonomous AI player brain (installed via page.evaluate).
// 10 Hz decision tick + 30 Hz steering tick; drives the REAL client input
// pipeline (WASD/Shift/KeyE/Space KeyboardEvents, g.mouse.worldX/Y aim),
// so client-side prediction + 30 Hz netcode input are exercised end-to-end.
// ---------------------------------------------------------------------------

const INSTALL_BRAIN = (cfg) => {
  const g = window.__GT2.game;
  const net = window.__GT2.net;
  const snaps = window.__GT2.snapshots;
  const hud = window.__GT2.hud;

  const LJ_KINDS = ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"];
  const PIP_COSTS = [40, 80, 140];
  const BRANCHES = ["Grove", "Law", "Tech"];
  const BRANCH_KEYS = { Grove: "grove", Law: "law", Tech: "tech" };
  const SLOT_COSTS = [
    { slot: 0, wood: 2, biomass: 0 },
    { slot: 1, wood: 50, biomass: 0 },
    { slot: 2, wood: 25, biomass: 10 },
    { slot: 3, wood: 12, biomass: 4 },
    { slot: 4, wood: 70, biomass: 30 },
  ];
  // Strategy-flavored build orders (slot indices).
  const BUILD_ORDERS = {
    warden: [1, 2, 4, 3, 0],
    raider: [4, 3, 1, 2, 0],
    eco: [0, 0, 2, 4, 1, 3],
    balanced: [0, 1, 2, 4, 3],
  };

  const brain = {
    strategy: cfg.strategy,
    startedMs: performance.now(),
    durationMs: cfg.durationSecs * 1000,
    mode: "harvest", // harvest | combat | flee | dead | evolve
    target: null,
    sprintNow: false,
    wasDead: false,
    deaths: 0,
    respawns: 0,
    evolved: false,
    evolutions: [],
    bountyDone: false,
    buildIdx: 0,
    lastBuildMs: 0,
    lastPipMs: 0,
    lastEmoteMs: 0,
    lastAbilityMs: 0,
    lastDirectFireMs: 0,
    fleeing: false,
    placedTiles: new Set(),
    counters: {
      primaryActions: 0,
      abilities: 0,
      placements: 0,
      saplings: 0,
      pips: 0,
      emotes: 0,
      bounties: 0,
      fleeEpisodes: 0,
      buildAttempts: 0,
    },
    timeline: [],
    curve: [],
    climateSeen: new Set(),
    climateTransitions: 0,
    lastClimateEvent: null,
    startSnapshot: null,
  };
  window.__gt2RoundBrain = brain;

  const relT = () => Math.round((performance.now() - brain.startedMs) / 100) / 10;
  const log = (msg) => {
    if (brain.timeline.length < 600) brain.timeline.push({ t: relT(), msg });
  };

  const key = (code, down) =>
    window.dispatchEvent(new KeyboardEvent(down ? "keydown" : "keyup", { code, bubbles: true }));
  const WASD = ["KeyW", "KeyA", "KeyS", "KeyD"];

  /** Steer the real client via WASD/Shift key events toward (dx, dy). */
  function setSteering(dx, dy, sprint) {
    brain.sprintNow = Boolean(sprint);
    const want = {};
    if (dx) want[dx > 0 ? "KeyD" : "KeyA"] = true;
    if (dy) want[dy > 0 ? "KeyS" : "KeyW"] = true;
    for (const code of WASD) {
      const held = g.keys.has(code);
      if (want[code] && !held) key(code, true);
      else if (!want[code] && held) key(code, false);
    }
    const shiftHeld = g.keys.has("ShiftLeft") || g.keys.has("ShiftRight");
    if (sprint && !shiftHeld) key("ShiftLeft", true);
    else if (!sprint && shiftHeld) {
      if (g.keys.has("ShiftLeft")) key("ShiftLeft", false);
      if (g.keys.has("ShiftRight")) key("ShiftRight", false);
    }
  }

  const releaseAll = () => {
    setSteering(0, 0, false);
    if (g.keys.has("KeyE")) key("KeyE", false);
  };

  const dist = (e, me) => Math.hypot(e.x - me.x, e.y - me.y);

  /** Nearest hostile Lumberjack in the viewport snapshot (or null). */
  function nearestLumberjack(me, ents) {
    let best = null;
    let bestD = Infinity;
    for (const e of ents) {
      if (!LJ_KINDS.includes(e.kind)) continue;
      const d = dist(e, me);
      if (d < bestD) {
        bestD = d;
        best = e;
      }
    }
    return best ? { ent: best, d: bestD } : null;
  }

  /** Nearest chop-able Tree (any growth stage). */
  function nearestTree(me, ents) {
    let best = null;
    let bestD = Infinity;
    for (const e of ents) {
      if (e.kind !== "Tree") continue;
      const d = dist(e, me);
      if (d < bestD) {
        bestD = d;
        best = e;
      }
    }
    return best ? { ent: best, d: bestD } : null;
  }

  // ------------------------------------------------------------------
  // 10 Hz decision tick
  // ------------------------------------------------------------------
  function decide() {
    const now = performance.now();
    if (now - brain.startedMs > brain.durationMs) return;

    const s = g.selfState;
    const dead = g.isDead();

    // --- Dead state: wait for respawn, record transitions ---
    if (dead && !brain.wasDead) {
      brain.deaths++;
      brain.mode = "dead";
      brain.target = null;
      log(`player died (level ${s?.level ?? "?"}, hp=${s?.hp ?? 0}); waiting for respawn`);
      releaseAll();
    }
    if (!dead && brain.wasDead) {
      brain.respawns++;
      log("player respawned");
    }
    brain.wasDead = dead;
    if (dead) return;

    // --- Evolution modal: pick class per strategy ---
    if (hud.isEvolutionModalOpen?.()) {
      brain.mode = "evolve";
      const prefer =
        brain.strategy === "warden" ? 0
        : brain.strategy === "raider" ? 1
        : brain.strategy === "eco" ? 2
        : brain.evolutions.length % 2 === 0 ? 0 : 1; // balanced alternates 0/1
      let chosen = -1;
      // Prefer the strategy index; fall back to valid neighbors.
      for (const idx of [prefer, Math.max(0, prefer - 1), 0]) {
        if (hud.selectEvolutionIndex(idx)) {
          chosen = idx;
          break;
        }
      }
      if (chosen >= 0) {
        brain.evolutions.push({ atSecs: relT(), index: chosen, strategy: brain.strategy });
        brain.evolved = true;
        log(`evolution chosen: card index ${chosen} (strategy=${brain.strategy})`);
      }
      return;
    }

    const me = snaps.latestSelfPos();
    const ents = snaps.latestSnapshot()?.entities || [];

    // --- Tech tree: buy pips when affordable ---
    if (now - brain.lastPipMs > 2500) {
      const pips = s?.unlocked_pips ?? { grove: 0, law: 0, tech: 0 };
      for (const b of BRANCHES) {
        const have = pips[BRANCH_KEYS[b]] ?? 0;
        if (have >= 3) continue;
        const cost = PIP_COSTS[have];
        if ((s?.carbon_credits ?? 0) >= cost) {
          net.sendBuyTechPip(b);
          brain.counters.pips++;
          brain.lastPipMs = now;
          log(`buy tech pip: ${b} #${have + 1} (cost ${cost} credits)`);
          break;
        }
      }
    }

    // --- Bounty: once per round when credits >= 50 ---
    if (!brain.bountyDone && (s?.carbon_credits ?? 0) >= 50) {
      const btn = document.querySelector("#leaderboard-list li:not(.self) .btn-bounty");
      if (btn) {
        btn.click();
        brain.bountyDone = true;
        brain.counters.bounties++;
        log("bounty placed via #leaderboard-list .btn-bounty");
      } else {
        const pid = (window.__GT2.lastRadar?.minimap_points || []).find(
          (p) => p.kind === "Sprout" && p.id !== snaps.selfEntityId
        )?.id;
        if (pid != null) {
          net.sendPlaceBounty(pid);
          brain.bountyDone = true;
          brain.counters.bounties++;
          log(`bounty placed via net.sendPlaceBounty(${pid})`);
        }
      }
    }

    // --- Emote: occasional social ping ---
    if (now - brain.lastEmoteMs > 15000) {
      key("KeyC", true);
      key("KeyC", false);
      brain.counters.emotes++;
      brain.lastEmoteMs = now;
      log("emote sent (KeyC)");
    }

    // --- Base building: periodically place structures on free tiles ---
    if (now - brain.lastBuildMs > 9000) {
      brain.lastBuildMs = now;
      brain.counters.buildAttempts++;
      const order = BUILD_ORDERS[brain.strategy] || BUILD_ORDERS.balanced;
      const slotIdx = order[brain.buildIdx % order.length];
      brain.buildIdx++;
      const cost = SLOT_COSTS[slotIdx];
      const wood = s?.wood ?? 0;
      const biomass = s?.biomass ?? 0;
      if (wood >= cost.wood + 4 && biomass >= cost.biomass) {
        // Pick a nearby tile (spiral of offsets) with no entity on it.
        const offsets = [128, -128, 192, -192, 256];
        let placed = false;
        for (const ox of offsets) {
          for (const oy of offsets) {
            const px = Math.floor((me.x + ox) / 64) * 64 + 32;
            const py = Math.floor((me.y + oy) / 64) * 64 + 32;
            const tk = `${Math.floor(px / 64)},${Math.floor(py / 64)}`;
            if (brain.placedTiles.has(tk)) continue;
            const occupied = ents.some((e) => Math.hypot(e.x - px, e.y - py) < 48);
            if (occupied) continue;
            g.selectSlot(slotIdx);
            g._placeAt(px, py, now);
            g.selectSlot(null);
            brain.placedTiles.add(tk);
            brain.counters.placements++;
            if (slotIdx === 0) brain.counters.saplings++;
            log(
              `placed ${["Sapling", "PoliceStation", "SolarPanel", "Wall", "Turret"][slotIdx]} at tile ${tk} (wood ${wood})`
            );
            placed = true;
            break;
          }
          if (placed) break;
        }
      }
    }

    // --- Combat & survival ---
    const lj = nearestLumberjack(me, ents);
    const hpFrac = (s?.hp ?? 100) / Math.max(1, s?.max_hp ?? 100);
    if (hpFrac < 0.3 && lj) {
      if (!brain.fleeing) {
        brain.fleeing = true;
        brain.counters.fleeEpisodes++;
        log(`low HP (${s?.hp}/${s?.max_hp}) — sprinting away from ${lj.ent.kind} @ ${Math.round(lj.d)}px`);
      }
      brain.mode = "flee";
      brain.target = { x: lj.ent.x, y: lj.ent.y, kind: lj.ent.kind, id: lj.ent.id };
      if (g.keys.has("KeyE")) key("KeyE", false);
      return;
    }
    brain.fleeing = false;

    if (lj && (lj.d < 700 || (s?.wood ?? 0) >= 60)) {
      if (brain.mode !== "combat") {
        log(`engaging ${lj.ent.kind} @ ${Math.round(lj.d)}px (hp ${Math.round(hpFrac * 100)}%)`);
      }
      brain.mode = "combat";
      brain.target = { x: lj.ent.x, y: lj.ent.y, kind: lj.ent.kind, id: lj.ent.id };
      g.mouse.worldX = lj.ent.x;
      g.mouse.worldY = lj.ent.y;
      // Hold-to-chop/attack (frame() auto-fires toward mouse at 260ms cadence).
      if (!g.keys.has("KeyE")) key("KeyE", true);
      // Direct authoritative fire, throttled, precisely aimed.
      if (now - brain.lastDirectFireMs > 600) {
        brain.lastDirectFireMs = now;
        net.sendPrimaryAction(lj.ent.x, lj.ent.y);
        brain.counters.primaryActions++;
      }
      // Class ability when energy allows and target is close.
      if (
        now - brain.lastAbilityMs > 3000 &&
        (s?.energy ?? 0) >= 25 &&
        (s?.ability_cooldown_remaining ?? 0) <= 0 &&
        lj.d < 260
      ) {
        brain.lastAbilityMs = now;
        key("Space", true);
        key("Space", false);
        brain.counters.abilities++;
        log(`class ability used on ${lj.ent.kind} @ ${Math.round(lj.d)}px`);
      }
      return;
    }
    if (g.keys.has("KeyE") && brain.mode === "combat") key("KeyE", false);

    // --- Harvesting: steer toward nearest Tree and chop ---
    const tree = nearestTree(me, ents);
    if (tree) {
      if (brain.mode !== "harvest") {
        log(`harvesting nearest Tree @ ${Math.round(tree.d)}px`);
      }
      brain.mode = "harvest";
      brain.target = { x: tree.ent.x, y: tree.ent.y, kind: "Tree", id: tree.ent.id };
      g.mouse.worldX = tree.ent.x;
      g.mouse.worldY = tree.ent.y;
      if (!g.keys.has("KeyE")) key("KeyE", true);
      if (now - brain.lastDirectFireMs > 800) {
        brain.lastDirectFireMs = now;
        net.sendPrimaryAction(tree.ent.x, tree.ent.y);
        brain.counters.primaryActions++;
      }
      return;
    }
    // Nothing nearby: wander to explore.
    brain.mode = "harvest";
    brain.target = null;
    if (!g.keys.has("KeyE")) key("KeyE", true);
  }

  // ------------------------------------------------------------------
  // 30 Hz steering tick: pursue the current target / flee vector.
  // ------------------------------------------------------------------
  function steer() {
    if (g.isDead()) return;
    const t = brain.target;
    const me = snaps.latestSelfPos();
    if (brain.mode === "flee" && t) {
      const d = Math.max(1, Math.hypot(t.x - me.x, t.y - me.y));
      setSteering((me.x - t.x) / d, (me.y - t.y) / d, true);
      return;
    }
    if (!t) return;
    const d = Math.max(1, Math.hypot(t.x - me.x, t.y - me.y));
    if (brain.mode === "combat") {
      g.mouse.worldX = t.x;
      g.mouse.worldY = t.y;
      if (d > 55) setSteering((t.x - me.x) / d, (t.y - me.y) / d, false);
      else setSteering(0, 0, false);
    } else if (brain.mode === "harvest") {
      g.mouse.worldX = t.x;
      g.mouse.worldY = t.y;
      if (d > 90) setSteering((t.x - me.x) / d, (t.y - me.y) / d, false);
      else setSteering(0, 0, false);
    }
  }

  // ------------------------------------------------------------------
  // 1 Hz climate + progression curve sampler.
  // ------------------------------------------------------------------
  brain.startSnapshot = {
    level: g.selfState?.level ?? 1,
    xp: g.selfState?.xp ?? 0,
    wood: g.selfState?.wood ?? 0,
    biomass: g.selfState?.biomass ?? 0,
    credits: g.selfState?.carbon_credits ?? 0,
    sproutClass: g.selfState?.sprout_class ?? "Sproutling",
    carbon: g.climate?.carbon ?? null,
    temperature: g.climate?.temperature ?? null,
  };

  const climateTimer = setInterval(() => {
    const c = g.climate;
    if (!c) return;
    const ev = c.active_event ?? null;
    if (ev !== brain.lastClimateEvent) {
      if (brain.lastClimateEvent !== null) brain.climateTransitions++;
      brain.lastClimateEvent = ev;
      if (ev) {
        brain.climateSeen.add(ev);
        log(`climate event: ${ev} (carbon ${Math.round(c.carbon ?? 0)}, temp ${(c.temperature ?? 0).toFixed(1)}°C)`);
      }
    }
  }, 1000);

  const curveTimer = setInterval(() => {
    if (g.isDead()) return;
    const s = g.selfState;
    brain.curve.push({
      t: relT(),
      level: s?.level ?? null,
      xp: s?.xp ?? null,
      wood: s?.wood ?? null,
      biomass: s?.biomass ?? null,
      credits: s?.carbon_credits ?? null,
      hp: s?.hp ?? null,
    });
  }, 5000);

  const decideTimer = setInterval(decide, 100); // 10 Hz decisions
  const steerTimer = setInterval(steer, 33); // 30 Hz steering

  log(`round brain installed: strategy=${brain.strategy}, duration=${cfg.durationSecs}s`);

  // Functions are not serializable across page.evaluate, so the stop handle
  // is stashed on the window object for the Node-side driver.
  window.__gt2RoundBrainStop = () => {
    clearInterval(decideTimer);
    clearInterval(steerTimer);
    clearInterval(climateTimer);
    clearInterval(curveTimer);
    releaseAll();
  };
  return true;
};

// Browser-side end-of-round collector (telemetry + brain + leaderboard).
const COLLECT_ROUND = () => {
  const g = window.__GT2.game;
  const snaps = window.__GT2.snapshots;
  const T = window.__GT2.telemetry;
  const brain = window.__gt2RoundBrain;
  const s = g.selfState;
  const ents = snaps.latestSnapshot()?.entities || [];
  const LJ = ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"];
  const TREES = ["Sapling", "Young", "Mature", "AncientWorldTree", "GoldenEcoShrine"];
  const STRUCTURES = [
    "PoliceStation", "SwatBarracks", "EcoRangerOutpost",
    "SolarPanel", "WindCapacitor", "VineWall", "PoisonThornWall",
    "EcoTurret", "SeedMortar",
  ];
  const pid = s?.player_id ?? null;
  const owned = ents.filter((e) => e.owner_id != null && e.owner_id === pid);
  const lbRows = Array.from(document.querySelectorAll("#leaderboard-list li")).map((li) => {
    const spans = li.querySelectorAll("span");
    return {
      self: li.classList.contains("self"),
      name: (spans[1]?.textContent || "").trim(),
      rank: Number((spans[0]?.textContent || "").replace(/\D/g, "")) || null,
      ecoScore: Number((spans[spans.length - 1]?.textContent || "").trim()) || 0,
    };
  }).filter((r) => r.name);

  const kindCounts = {};
  for (const e of ents) kindCounts[e.kind] = (kindCounts[e.kind] || 0) + 1;

  return {
    roundSummary: typeof T.roundSummary === "function" ? T.roundSummary() : null,
    stats: T.stats(),
    self: {
      level: s?.level ?? null,
      xp: s?.xp ?? null,
      nextLevelXp: s?.next_level_xp ?? null,
      wood: s?.wood ?? null,
      biomass: s?.biomass ?? null,
      credits: s?.carbon_credits ?? null,
      hp: s?.hp ?? null,
      maxHp: s?.max_hp ?? null,
      energy: s?.energy ?? null,
      sproutClass: s?.sprout_class ?? null,
      pips: s?.unlocked_pips ?? null,
      entityId: s?.entity_id ?? null,
      playerId: pid,
    },
    brain: brain
      ? {
          strategy: brain.strategy,
          mode: brain.mode,
          counters: brain.counters,
          evolutions: brain.evolutions,
          deaths: brain.deaths,
          respawns: brain.respawns,
          evolved: brain.evolved,
          timeline: brain.timeline,
          curve: brain.curve,
          climateSeen: [...brain.climateSeen],
          climateTransitions: brain.climateTransitions,
          startSnapshot: brain.startSnapshot,
        }
      : null,
    leaderboard: {
      top5: lbRows.slice(0, 5),
      selfRank: (lbRows.find((r) => r.self) || {}).rank ?? null,
      selfEcoScore: (lbRows.find((r) => r.self) || {}).ecoScore ?? null,
    },
    entities: {
      total: ents.length,
      lumberjacks: ents.filter((e) => LJ.includes(e.kind)).length,
      trees: ents.filter((e) => e.kind === "Tree").length,
      treeStages: Object.fromEntries(
        TREES.map((st) => [st, ents.filter((e) => e.kind === "Tree" && (e.tree_stage ?? "Sapling") === st).length])
      ),
      structures: ents.filter((e) => STRUCTURES.includes(e.kind)).length,
      sprouts: ents.filter((e) => e.kind === "Sprout").length,
      kindCounts,
    },
    ownedEntities: {
      trees: owned.filter((e) => e.kind === "Tree").length,
      structures: owned.filter((e) => STRUCTURES.includes(e.kind)).length,
    },
    climate: {
      carbon: g.climate?.carbon ?? null,
      temperature: g.climate?.temperature ?? null,
      activeEvent: g.climate?.active_event ?? null,
      netCarbonRate: g.climate?.net_carbon_rate ?? null,
    },
  };
};

// Browser-side periodic sampler (called from Node every 10s).
const SAMPLE_ROUND = () => {
  const g = window.__GT2.game;
  const snaps = window.__GT2.snapshots;
  const brain = window.__gt2RoundBrain;
  const s = g.selfState;
  const ents = snaps.latestSnapshot()?.entities || [];
  const LJ = ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"];
  const lbRows = Array.from(document.querySelectorAll("#leaderboard-list li")).map((li) => {
    const spans = li.querySelectorAll("span");
    return {
      self: li.classList.contains("self"),
      name: (spans[1]?.textContent || "").trim(),
      rank: Number((spans[0]?.textContent || "").replace(/\D/g, "")) || null,
      ecoScore: Number((spans[spans.length - 1]?.textContent || "").trim()) || 0,
    };
  }).filter((r) => r.name);
  return {
    t: brain ? Math.round((performance.now() - brain.startedMs) / 100) / 10 : 0,
    climate: {
      carbon: g.climate ? Math.round((g.climate.carbon ?? 0) * 10) / 10 : null,
      temperature: g.climate ? Math.round((g.climate.temperature ?? 0) * 100) / 100 : null,
      activeEvent: g.climate?.active_event ?? null,
    },
    self: {
      level: s?.level ?? null,
      xp: s?.xp ?? null,
      wood: s?.wood ?? null,
      biomass: s?.biomass ?? null,
      credits: s?.carbon_credits ?? null,
      hp: s?.hp ?? null,
      maxHp: s?.max_hp ?? null,
      sproutClass: s?.sprout_class ?? null,
      dead: g.isDead(),
    },
    entities: {
      total: ents.length,
      lumberjacks: ents.filter((e) => LJ.includes(e.kind)).length,
      trees: ents.filter((e) => e.kind === "Tree").length,
      sprouts: ents.filter((e) => e.kind === "Sprout").length,
    },
    leaderboardTop5: lbRows.slice(0, 5).map((r) => ({ name: r.name, rank: r.rank, ecoScore: r.ecoScore, self: r.self })),
    selfRank: (lbRows.find((r) => r.self) || {}).rank ?? null,
    brain: brain
      ? {
          mode: brain.mode,
          counters: { ...brain.counters },
          deaths: brain.deaths,
          respawns: brain.respawns,
          evolved: brain.evolved,
          evolutions: [...brain.evolutions],
          climateTransitions: brain.climateTransitions,
          timelineTail: brain.timeline.slice(-3),
        }
      : null,
  };
};

// ---------------------------------------------------------------------------
// Markdown report builder
// ---------------------------------------------------------------------------

function buildMarkdownReport(report) {
  const L = [];
  const fmt = (v) => (v === null || v === undefined ? "—" : String(v));
  const p = brain0Safe(report.progression);

  L.push(`# Green Tech 2 — Autonomous Full-Round Playtest Log`);
  L.push("");
  L.push(`| Field | Value |`);
  L.push(`| --- | --- |`);
  L.push(`| Verdict | **${report.ok ? "✅ OK" : "❌ FAIL"}** |`);
  L.push(`| Duration | ${report.durationSecs}s (requested) / ${report.roundSecs ?? "—"}s (played) |`);
  L.push(`| Strategy | ${report.strategy} |`);
  L.push(`| Ephemeral server | ${report.ephemeralServer?.url ?? "—"} |`);
  L.push(`| SQLite (removed) | ${report.ephemeralServer?.sqlitePath ?? "—"} |`);
  L.push(`| Server log | ${report.serverLogPath} |`);
  L.push(`| Browser console log | ${report.browserLogPath} |`);
  L.push(`| Report MD | ${report.reportMdPath} |`);
  L.push(`| Screenshots | ${(report.screenshots || []).length} |`);
  L.push(`| Issues | ${report.issues.length} |`);
  L.push("");

  L.push(`## Screenshots`);
  L.push("");
  if ((report.screenshots || []).length === 0) L.push(`_none captured_`);
  else for (const s of report.screenshots) L.push(`- \`${path.basename(s)}\` — ${SCREENSHOT_LABELS[path.basename(s)] ?? "keyframe"}`);
  L.push("");

  L.push(`## Verdict & Issues`);
  L.push("");
  if (report.issues.length === 0) {
    L.push(`**PASS** — all round gates satisfied (no panics, no page errors, progression made, avgFps ≥ 30).`);
  } else {
    for (const i of report.issues) L.push(`- ${i}`);
  }
  L.push("");

  L.push(`## Progression`);
  L.push("");
  L.push(`| Metric | Value |`);
  L.push(`| --- | --- |`);
  L.push(`| Start level | ${fmt(p.startLevel)} |`);
  L.push(`| End level | ${fmt(p.endLevel)} |`);
  L.push(`| Max level | ${fmt(p.maxLevel)} |`);
  L.push(`| XP (end) | ${fmt(p.xp)} |`);
  L.push(`| Final class | ${fmt(p.finalClass)} |`);
  L.push(`| Evolutions | ${p.evolutionsChosen?.length ? p.evolutionsChosen.map((e) => `#${e.index} @ ${e.atSecs}s`).join(", ") : "none"} |`);
  L.push(`| Wood / Biomass / Credits (end) | ${fmt(p.wood)} / ${fmt(p.biomass)} / ${fmt(p.credits)} |`);
  L.push(`| Deaths / Respawns | ${fmt(p.deaths)} / ${fmt(p.respawns)} |`);
  L.push(`| Tech pips (Grove/Law/Tech) | ${fmt(p.pips?.grove)} / ${fmt(p.pips?.law)} / ${fmt(p.pips?.tech)} |`);
  L.push(`| Owned trees / structures (end) | ${fmt(report.ownedEntities?.trees)} / ${fmt(report.ownedEntities?.structures)} |`);
  L.push("");

  L.push(`## Climate`);
  L.push("");
  L.push(`| Metric | Value |`);
  L.push(`| --- | --- |`);
  L.push(`| Carbon start → end | ${fmt(report.climate?.startCarbon)} → ${fmt(report.climate?.endCarbon)} |`);
  L.push(`| Temperature start → end | ${fmt(report.climate?.startTemp)} → ${fmt(report.climate?.endTemp)} °C |`);
  L.push(`| Active event transitions | ${fmt(report.climate?.transitions)} |`);
  L.push(`| Events seen | ${(report.climate?.eventsSeen || []).join(", ") || "none"} |`);
  L.push("");

  L.push(`## Leaderboard (end of round)`);
  L.push("");
  L.push(`| # | Player | Eco Score |`);
  L.push(`| --- | --- | --- |`);
  for (const r of report.leaderboard?.top5 || []) {
    L.push(`| ${fmt(r.rank)} | ${r.name}${r.self ? " **(you)**" : ""} | ${fmt(r.ecoScore)} |`);
  }
  L.push(``);
  L.push(`Self rank: **${fmt(report.leaderboard?.selfRank)}**, self eco score: **${fmt(report.leaderboard?.selfEcoScore)}**.`);
  L.push("");

  L.push(`## Frame Pacing & Netcode`);
  L.push("");
  L.push(`| Metric | Value |`);
  L.push(`| --- | --- |`);
  L.push(`| avg FPS | ${fmt(report.framePacing?.avgFps)} |`);
  L.push(`| p95 frame | ${fmt(report.framePacing?.p95FrameMs)} ms |`);
  L.push(`| max frame | ${fmt(report.framePacing?.maxFrameMs)} ms |`);
  L.push(`| jank frames >33ms | ${fmt(report.framePacing?.jankFramesOver33ms)} |`);
  L.push(`| Snapshot rate | ${fmt(report.framePacing?.snapshotHz)} Hz |`);
  L.push(`| Input→ack p95 | ${fmt(report.framePacing?.ackLatencyP95Ms)} ms |`);
  L.push("");

  const aj = report.audioAndJuice || {};
  L.push(`## Audio & Juice`);
  L.push("");
  L.push(`| Metric | Value |`);
  L.push(`| --- | --- |`);
  L.push(`| Particles spawned | ${fmt(aj.particlesSpawned)} |`);
  L.push(`| Floating texts spawned | ${fmt(aj.floatingTextsSpawned)} |`);
  L.push(`| Screen shakes | ${fmt(aj.shakes)} |`);
  L.push(`| Audio cues fired | ${Object.entries(aj.audioEvents || {}).map(([k, v]) => `${k}:${v}`).join(", ") || "none"} |`);
  L.push("");

  const c = report.counters || {};
  const a = report.actions || {};
  L.push(`## Actions & Counters`);
  L.push("");
  L.push(`| Counter | Value |`);
  L.push(`| --- | --- |`);
  L.push(`| Primary actions sent | ${fmt(a.primaryActions)} |`);
  L.push(`| Abilities used | ${fmt(a.abilities)} |`);
  L.push(`| Structures placed | ${fmt(a.placements)} (saplings: ${fmt(a.saplings)}) |`);
  L.push(`| Tech pips bought | ${fmt(a.pips)} |`);
  L.push(`| Bounties placed | ${fmt(a.bounties)} |`);
  L.push(`| Emotes sent | ${fmt(a.emotes)} |`);
  L.push(`| Flee episodes | ${fmt(c.fleeEpisodes)} |`);
  L.push(`| Build attempts | ${fmt(c.buildAttempts)} |`);
  L.push(`| Kills observed (kill_feed) | ${fmt(c.killsObserved)} |`);
  L.push("");

  L.push(`## Progression Curve`);
  L.push("");
  L.push(`| t (s) | Level | XP | Wood | Biomass | Credits | HP |`);
  L.push(`| --- | --- | --- | --- | --- | --- | --- |`);
  for (const s of (report.progressionCurve || []).slice(-30)) {
    L.push(`| ${fmt(s.t)} | ${fmt(s.level)} | ${fmt(s.xp)} | ${fmt(s.wood)} | ${fmt(s.biomass)} | ${fmt(s.credits)} | ${fmt(s.hp)} |`);
  }
  L.push("");

  L.push(`## Chronological Event Timeline`);
  L.push("");
  if ((report.timeline || []).length === 0) L.push(`_no brain events recorded_`);
  else {
    L.push(`| t (s) | Event |`);
    L.push(`| --- | --- |`);
    for (const ev of report.timeline) L.push(`| ${fmt(ev.t)} | ${ev.msg} |`);
  }
  L.push("");

  if ((report.consoleErrors || []).length > 0) {
    L.push(`## Console Errors`);
    L.push("");
    for (const e of report.consoleErrors) L.push(`- ${e}`);
    L.push("");
  }
  if ((report.failedAssets || []).length > 0) {
    L.push(`## Failed Assets (HTTP ≥ 400)`);
    L.push("");
    for (const e of report.failedAssets) L.push(`- ${e}`);
    L.push("");
  }

  L.push(`## Raw Logs`);
  L.push("");
  L.push(`- Server (all stdout/stderr, timestamped): \`${report.serverLogPath}\``);
  L.push(`- Browser (all console/pageerror/failed responses, timestamped): \`${report.browserLogPath}\``);
  L.push(`- JSON report: \`${path.join(REPO_ROOT, ".pi", "playtest-round-report.json")}\` and \`${path.join(report.outDir, "round-report.json")}\``);
  L.push("");
  return L.join("\n");
}

function brain0Safe(p) {
  return p || {};
}

const SCREENSHOT_LABELS = {
  "01-spawn.png": "Spawn — initial HUD, bars, hotbar",
  "02-early-base.png": "Early base — first placements & harvesting",
  "03-mid-round.png": "Mid round — progression, climate, leaderboard",
  "04-combat-or-boss.png": "Combat / boss window",
  "05-late-round.png": "Late round — final state",
  "evolution.png": "Evolution moment",
};

// ---------------------------------------------------------------------------
// Main entry
// ---------------------------------------------------------------------------

export async function runRoundPlaytest(options = {}) {
  const opts = {
    durationSecs: options.durationSecs ?? DEFAULT_DURATION_SECS,
    strategy: options.strategy ?? "balanced",
    skipBuild: Boolean(options.skipBuild),
    outDir: options.outDir ?? DEFAULT_OUT_DIR,
  };
  const outDir = path.resolve(opts.outDir);
  const serverLogPath = path.join(outDir, "server.log");
  const browserLogPath = path.join(outDir, "browser-console.log");

  fs.mkdirSync(outDir, { recursive: true });
  fs.mkdirSync(path.dirname(REPORT_PATH), { recursive: true });

  const binDebug = path.join(REPO_ROOT, "target/debug/green-tech-server");
  const binRelease = path.join(REPO_ROOT, "target/release/green-tech-server");
  if (!opts.skipBuild || (!fs.existsSync(binDebug) && !fs.existsSync(binRelease))) {
    const buildRes = spawnSync("cargo", ["build", "-p", "green-tech-server"], {
      cwd: REPO_ROOT,
      encoding: "utf8",
      timeout: 180000,
    });
    if (buildRes.status !== 0) {
      const errReport = {
        ok: false,
        stage: "cargo_build",
        error: (buildRes.stderr || buildRes.stdout || "cargo build failed").slice(-4000),
      };
      fs.writeFileSync(REPORT_PATH, JSON.stringify(errReport, null, 2));
      return errReport;
    }
  }

  const serverBin = fs.existsSync(binDebug) ? binDebug : binRelease;
  const port = await getFreePort();
  const dbPath = `/tmp/gt2-round-${process.pid}-${Date.now()}.db`;
  const baseUrl = `http://127.0.0.1:${port}`;

  const serverLog = new TimestampedLog(serverLogPath);
  const browserLog = new TimestampedLog(browserLogPath);

  const serverProc = spawn(serverBin, [], {
    cwd: REPO_ROOT,
    env: {
      ...process.env,
      PORT: String(port),
      SQLITE_PATH: dbPath,
      PUBLIC_BASE_URL: baseUrl,
      CLIENT_DIR: path.join(REPO_ROOT, "client"),
      RUST_LOG: "info",
    },
    stdio: ["ignore", "pipe", "pipe"],
  });
  serverLog.line("server", `spawned ${serverBin} on port ${port} (db ${dbPath})`);
  serverProc.stdout.on("data", (d) => {
    for (const line of d.toString().split("\n")) {
      if (line.trim()) serverLog.line("server-stdout", line.trimEnd());
    }
  });
  serverProc.stderr.on("data", (d) => {
    for (const line of d.toString().split("\n")) {
      if (line.trim()) serverLog.line("server-stderr", line.trimEnd());
    }
  });
  serverProc.on("exit", (code, signal) => {
    serverLog.line("server", `exited code=${code} signal=${signal ?? ""}`);
  });

  let browser = null;
  try {
    await waitForServerReady(baseUrl, 15000, serverProc);

    const pw = resolvePlaywright();
    const executablePath = resolveChromiumExecutable();
    browser = await pw.chromium.launch({ executablePath, headless: true });
    const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const page = await context.newPage();
    browserLog.line("browser", `launched Chromium ${path.basename(executablePath)} at 1280x720`);

    // Full console / error / failed-response capture.
    const consoleErrors = [];
    const failedAssets = [];
    page.on("console", (msg) => {
      const type = msg.type();
      const text = msg.text();
      browserLog.line(`console:${type}`, text);
      if (type === "error") {
        if (text.includes("favicon.ico") || text.startsWith("Failed to load resource:")) return;
        consoleErrors.push(text.slice(0, 300));
      }
    });
    page.on("pageerror", (err) => {
      browserLog.line("pageerror", String(err));
      consoleErrors.push(String(err).slice(0, 300));
    });
    page.on("response", (res) => {
      if (res.status() >= 400 && !res.url().endsWith("/favicon.ico")) {
        const entry = `${res.status()} ${res.url()}`;
        browserLog.line("http-failed", entry);
        failedAssets.push(entry);
      }
    });
    page.on("requestfailed", (req) => {
      browserLog.line("request-failed", `${req.failure()?.errorText ?? ""} ${req.url()}`);
    });

    await page.goto(baseUrl, { waitUntil: "networkidle", timeout: 15000 });
    browserLog.line("browser", `navigated to ${baseUrl}`);

    await page.waitForFunction(
      () => Boolean(window.__GT2?.game?.joined && window.__GT2?.snapshots?.localPos && window.__GT2?.game?.selfState),
      null,
      { timeout: 15000 }
    );
    await page.waitForTimeout(500);

    // --- Install the autonomous AI player brain ---
    await page.evaluate(INSTALL_BRAIN, {
      strategy: opts.strategy,
      durationSecs: opts.durationSecs,
    });

    const screenshots = [];
    const shot = async (name) => {
      const p = path.join(outDir, name);
      await page.screenshot({ path: p });
      screenshots.push(p);
      browserLog.line("harness", `screenshot ${name}`);
    };

    const startLevel = await page.evaluate(() => window.__GT2.game.selfState?.level ?? 1);
    const startClimate = await page.evaluate(() => ({
      carbon: window.__GT2.game.climate?.carbon ?? null,
      temperature: window.__GT2.game.climate?.temperature ?? null,
    }));

    await shot("01-spawn.png");

    // --- Node-side round driver: samples every 10s, keyframe screenshots ---
    const samples = [];
    const roundStart = Date.now();
    const keyframes = [
      { at: 0.2, name: "02-early-base.png" },
      { at: 0.5, name: "03-mid-round.png" },
      { at: 0.75, name: "04-combat-or-boss.png" },
    ];
    let keyIdx = 0;
    let evolutionShotTaken = false;
    let lastSampleSec = -1;
    const durationMs = opts.durationSecs * 1000;

    while (Date.now() - roundStart < durationMs) {
      await sleep(1000);
      const elapsedSec = (Date.now() - roundStart) / 1000;

      // Evolution screenshot the moment the first evolution happens.
      if (!evolutionShotTaken) {
        const evolved = await page.evaluate(() => Boolean(window.__gt2RoundBrain?.evolved));
        if (evolved) {
          await shot("evolution.png");
          evolutionShotTaken = true;
        }
      }

      // Keyframe screenshots at fractional round positions.
      while (keyIdx < keyframes.length && elapsedSec >= keyframes[keyIdx].at * opts.durationSecs) {
        await shot(keyframes[keyIdx].name);
        keyIdx++;
      }

      // 10s periodic sampling.
      if (Math.floor(elapsedSec / 10) > lastSampleSec) {
        lastSampleSec = Math.floor(elapsedSec / 10);
        const s = await page.evaluate(SAMPLE_ROUND);
        samples.push(s);
        browserLog.line(
          "harness",
          `sample t=${s.t}s level=${s.self.level} xp=${s.self.xp} wood=${s.self.wood} lj=${s.entities.lumberjacks} carbon=${s.climate.carbon} temp=${s.climate.temperature} mode=${s.brain?.mode ?? "?"}`
        );
      }
    }

    await shot("05-late-round.png");

    // --- Stop the brain & collect end-of-round state ---
    await page.evaluate(() => window.__gt2RoundBrainStop?.());
    const collected = await page.evaluate(COLLECT_ROUND);

    const roundSecs = Math.round((Date.now() - roundStart) / 1000);
    const stats = collected.stats || {};
    const brain = collected.brain || {};
    const counters = brain.counters || {};
    const bStart = brain.startSnapshot || {};
    const eventsByType = stats.eventsByType || {};

    // Server panic detection from the captured log.
    const serverText = serverLog.text();
    const serverPanics = (serverText.match(/panicked at|panicked\s|RUST_BACKTRACE|stack backtrace/g) || []).length;

    // Round verdict gates.
    const issues = [];
    if (serverProc.exitCode !== null && serverProc.exitCode !== 0) {
      issues.push(`[SERVER_CRASH] green-tech-server exited early with code ${serverProc.exitCode}`);
    }
    if (serverPanics > 0) {
      issues.push(`[SERVER_PANIC] ${serverPanics} panic/backtrace line(s) found in server.log`);
    }
    if ((collected.consoleErrors?.length ?? 0) > 0 || consoleErrors.length > 0) {
      issues.push(`[BROWSER_ERROR] ${consoleErrors.length} console/page error(s): ${consoleErrors.slice(0, 5).join(" | ")}`);
    }
    if (failedAssets.length > 0) {
      issues.push(`[ASSET_404] ${failedAssets.length} failed HTTP request(s): ${failedAssets.slice(0, 5).join(", ")}`);
    }

    const endLevel = collected.self.level ?? startLevel;
    const maxLevel = Math.max(startLevel, ...(brain.curve || []).map((c) => c.level ?? 0), endLevel);
    const xp = collected.self.xp ?? 0;
    const levelUps = Math.max(0, (maxLevel || 0) - (startLevel || 0));
    const treesOrStructures =
      (collected.ownedEntities?.trees ?? 0) + (collected.ownedEntities?.structures ?? 0);
    if (levelUps < 1 && treesOrStructures < 3) {
      issues.push(
        `[PROGRESSION_FAIL] No level-ups (start ${startLevel} -> end ${endLevel}) and only ${treesOrStructures} owned trees/structures at round end (<3).`
      );
    }
    if (!(xp > 0)) {
      issues.push(`[PROGRESSION_FAIL] Final XP is ${xp} — no experience was gained during the round.`);
    }
    if ((stats.avgFps ?? 0) < 30) {
      issues.push(`[JANK] Average frame rate is ${stats.avgFps} fps (threshold >= 30 fps).`);
    }
    if ((stats.snapshotHz ?? 0) > 0 && (stats.snapshotHz < 27 || stats.snapshotHz > 33)) {
      issues.push(`[NETCODE_BUG] Snapshot cadence is ${stats.snapshotHz} Hz (expected 30 ±3).`);
    }

    const report = {
      ok: issues.length === 0,
      durationSecs: opts.durationSecs,
      roundSecs,
      strategy: opts.strategy,
      outDir,
      serverLogPath,
      browserLogPath,
      reportMdPath: REPORT_MD_PATH,
      ephemeralServer: { url: baseUrl, sqlitePath: dbPath },
      screenshots,
      issues,
      progression: {
        startLevel,
        endLevel,
        maxLevel,
        levelUps,
        xp,
        nextLevelXp: collected.self.nextLevelXp ?? null,
        finalClass: collected.self.sproutClass ?? bStart.sproutClass ?? null,
        evolutionsChosen: brain.evolutions || [],
        wood: collected.self.wood ?? null,
        biomass: collected.self.biomass ?? null,
        credits: collected.self.credits ?? null,
        deaths: brain.deaths ?? 0,
        respawns: brain.respawns ?? 0,
        pips: collected.self.pips ?? { grove: 0, law: 0, tech: 0 },
      },
      actions: {
        primaryActions: counters.primaryActions ?? 0,
        abilities: counters.abilities ?? 0,
        placements: counters.placements ?? 0,
        saplings: counters.saplings ?? 0,
        pips: counters.pips ?? 0,
        bounties: counters.bounties ?? 0,
        emotes: counters.emotes ?? 0,
      },
      counters: {
        ...counters,
        killsObserved: eventsByType["kill_feed"] ?? 0,
        floatingTexts: eventsByType["floating_text"] ?? 0,
        particleBursts: eventsByType["particle_burst"] ?? 0,
        soundCues: eventsByType["sound_cue"] ?? 0,
        climateBanners: eventsByType["climate_banner"] ?? 0,
        bossAlerts: eventsByType["boss_alert"] ?? 0,
      },
      climate: {
        startCarbon: startClimate.carbon,
        endCarbon: collected.climate.carbon,
        startTemp: startClimate.temperature,
        endTemp: collected.climate.temperature,
        transitions: brain.climateTransitions ?? 0,
        eventsSeen: brain.climateSeen || [],
        finalActiveEvent: collected.climate.activeEvent ?? null,
      },
      leaderboard: collected.leaderboard,
      framePacing: {
        avgFps: stats.avgFps ?? 0,
        p95FrameMs: stats.p95FrameMs ?? 0,
        maxFrameMs: stats.maxFrameMs ?? 0,
        jankFramesOver33ms: stats.jankFramesOver33ms ?? 0,
        snapshotHz: stats.snapshotHz ?? 0,
        ackLatencyP95Ms: stats.ackLatencyP95Ms ?? 0,
        sessionSecs: stats.sessionSecs ?? 0,
      },
      audioAndJuice: {
        particlesSpawned: stats.particlesSpawned ?? 0,
        floatingTextsSpawned: stats.floatingTextsSpawned ?? 0,
        shakes: stats.shakes ?? 0,
        audioEvents: stats.audioEvents ?? {},
        audioDropped: stats.audioDropped ?? 0,
        audioUnlocked: stats.audioUnlocked ?? false,
      },
      entities: collected.entities,
      ownedEntities: collected.ownedEntities,
      timeline: brain.timeline || [],
      progressionCurve: brain.curve || [],
      samples,
      roundSummary: collected.roundSummary,
      serverExitCode: serverProc.exitCode,
      serverPanics,
      consoleErrors,
      failedAssets,
    };

    fs.writeFileSync(REPORT_PATH, JSON.stringify(report, null, 2));
    fs.writeFileSync(path.join(outDir, "round-report.json"), JSON.stringify(report, null, 2));

    const md = buildMarkdownReport(report);
    fs.writeFileSync(REPORT_MD_PATH, md);
    fs.writeFileSync(path.join(outDir, "round-log.md"), md);

    return report;
  } finally {
    if (browser) {
      await browser.close().catch(() => {});
    }
    if (serverProc && serverProc.exitCode === null) {
      serverProc.kill("SIGTERM");
      await new Promise((r) => setTimeout(r, 150));
      if (serverProc.exitCode === null) serverProc.kill("SIGKILL");
    }
    for (const suffix of ["", "-wal", "-shm"]) {
      try {
        if (fs.existsSync(dbPath + suffix)) fs.unlinkSync(dbPath + suffix);
      } catch {
        // ignore cleanup errors
      }
    }
  }
}

// ---------------------------------------------------------------------------
// CLI entrypoint
// ---------------------------------------------------------------------------

let exitCode = 0;
let exited = false;
const exitAfterDrain = (code) => {
  if (exited) return;
  exited = true;
  process.exitCode = code;
  process.stdout.write("", () => process.exit(code));
  setTimeout(() => process.exit(code), 2000).unref();
};
process.stdout.on("error", (err) => {
  if (err && err.code === "EPIPE") exitAfterDrain(exitCode);
});

const isDirectRun = process.argv[1] && path.resolve(process.argv[1]) === __filename;

if (isDirectRun) {
  const opts = parseArgs(process.argv.slice(2));
  let report;
  try {
    report = await runRoundPlaytest(opts);
  } catch (err) {
    const errReport = {
      ok: false,
      stage: "round_harness_infra",
      error: String(err && err.stack ? err.stack : err),
    };
    try {
      fs.mkdirSync(path.dirname(REPORT_PATH), { recursive: true });
      fs.writeFileSync(REPORT_PATH, JSON.stringify(errReport, null, 2));
    } catch {
      // best-effort persistence
    }
    console.error(`[playtest-round] infra failure: ${errReport.error}`);
    process.stdout.write(JSON.stringify(errReport, null, 2) + "\n", () => exitAfterDrain(2));
    report = null;
  }
  if (report && report.stage === "cargo_build") {
    console.error(`[playtest-round] cargo build failed`);
    process.stdout.write(JSON.stringify(report, null, 2) + "\n", () => exitAfterDrain(2));
  } else if (report) {
    const code = report.ok !== true ? 1 : 0;
    exitCode = code;
    process.stdout.write(JSON.stringify(report, null, 2) + "\n", () => {
      if (report.ok !== true) {
        console.error(`[playtest-round] ROUND FAILED (${report.strategy}, ${report.durationSecs}s): ${report.issues?.length ?? 1} issue(s)`);
        for (const issue of report.issues || []) console.error(`  - ${issue}`);
      } else {
        console.error(
          `[playtest-round] ROUND PASSED (${report.strategy}, ${report.durationSecs}s played): level ${report.progression?.startLevel}->${report.progression?.endLevel}, ${report.progression?.evolutionsChosen?.length ?? 0} evolution(s), ${report.actions?.placements ?? 0} placements, logs in ${report.outDir}`
        );
      }
      exitAfterDrain(code);
    });
  }
}
