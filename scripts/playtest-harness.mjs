#!/usr/bin/env node
/**
 * Autonomous Ephemeral Server + Headless Chromium Playtest, Game-Feel &
 * Experience Observability Engine (RSI v3).
 *
 * Responsibilities:
 * 1. Compiles `green-tech-server` (unless --skip-build is passed).
 * 2. Allocates an ephemeral free TCP port and isolated temp SQLite DB in /tmp.
 * 3. Spawns its own `green-tech-server` child process (never relies on an external port 3000 process).
 * 4. Launches headless Chromium via Playwright at 1280x720, connects a real player session,
 *    and executes an ordered multi-stage gameplay experience audit:
 *
 *    Stage (a) Spawn & Pacing       (~25s): climate slopes (carbon/temperature),
 *                                       bot eco-score/level progression from live
 *                                       leaderboard, kill-feed liveliness.        [AI_DEAD]
 *    Stage (b) Movement & Frames    (~6s):  60 FPS walk/sprint rubber-band telemetry,
 *                                       frame pacing (avgFps/p95/jank), input→ack
 *                                       latency, snapshot cadence, sprint parity. [JANK]/[FEEL_FAIL]/[NETCODE_BUG]
 *    Stage (c) Building & Resources (~8s):  hotbar ergonomics, Sapling + Police
 *                                       Station placement, Tree chopping (Wood+XP),
 *                                       ability, tech pip, resource feedback.    [GAMEPLAY_FAIL]/[EXPERIENCE_GAP]
 *    Stage (d) Combat & AI Juice    (deep, ~40s): engage a live Lumberjack (active
 *                                       WASD pursuit keeps melee range), verify
 *                                       damage + entity removal + wave refill,
 *                                       Turret/Police AI activity, particles,
 *                                       floating texts, audio cues, shakes.      [GAMEPLAY_FAIL]/[EXPERIENCE_GAP]/[AUDIO_SILENT]
 *    Stage (e) Economy & Store      (deep):  sandbox checkout + idempotent replay,
 *                                       bounty placement → radar propagation,
 *                                       evolution prompt. Best-effort gated.     [AUTH_FAIL]/[STORE_FAIL]
 *    Stage (f) HUD Audit            (dual):  9-selector bounding-box collision +
 *                                       text clipping audit at 1280x720 AND
 *                                       1024x768, plus a 6-frame combat
 *                                       filmstrip in deep mode.                  [HUD_OVERLAP]/[HUD_CLIP]
 *
 * 5. Computes a 0-100 quantitative Experience Scorecard from `window.__GT2.telemetry`
 *    (`client/js/telemetry.js`) — the single source of truth for all experience metrics.
 * 6. Captures keyframe PNG screenshots in /tmp/gt2-playtest-latest/ for multimodal LLM inspection.
 * 7. Tears down the ephemeral server and temp SQLite DB cleanly in `finally`.
 *
 * Modes: `--mode standard` (default; stages a,b,c,f-lite) and `--mode deep`
 * (all stages incl. combat, economy, filmstrip). `--skip-build` skips cargo build.
 * Exit codes: 0 pass, 1 fail, 2 infra — unchanged from v2.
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
const OUT_DIR = "/tmp/gt2-playtest-latest";
const REPORT_PATH = path.join(REPO_ROOT, ".pi", "playtest-last-report.json");

// ---------------------------------------------------------------------------
// CLI (v2 flags preserved; --mode / --mode=<v> added)
// ---------------------------------------------------------------------------

function parseArgs(argv) {
  const opts = { skipBuild: false, mode: "standard" };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--skip-build") opts.skipBuild = true;
    else if (a === "--mode" && argv[i + 1]) opts.mode = argv[i + 1];
    else if (a.startsWith("--mode=")) opts.mode = a.slice("--mode=".length);
    else if (a === "--deep" || a === "deep") opts.mode = "deep";
    else if (a === "--standard" || a === "standard") opts.mode = "standard";
  }
  if (opts.mode !== "deep" && opts.mode !== "standard") opts.mode = "standard";
  return opts;
}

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

function inspectSourceInvariants() {
  const issues = [];
  const checks = {};

  const stepRs = fs.readFileSync(path.join(REPO_ROOT, "crates/sim/src/step.rs"), "utf8");
  const libRs = fs.readFileSync(path.join(REPO_ROOT, "crates/sim/src/lib.rs"), "utf8");
  const wsRs = fs.readFileSync(path.join(REPO_ROOT, "crates/server/src/ws.rs"), "utf8");
  const configRs = fs.readFileSync(path.join(REPO_ROOT, "crates/sim/src/config.rs"), "utf8");
  const mainJs = fs.readFileSync(path.join(REPO_ROOT, "client/js/main.js"), "utf8");
  const hudJs = fs.readFileSync(path.join(REPO_ROOT, "client/js/hud.js"), "utf8");
  const rendererJs = fs.readFileSync(path.join(REPO_ROOT, "client/js/renderer.js"), "utf8");

  // 1. Check WaveDirector decrement on lumberjack death
  const allSim = stepRs + "\n" + libRs;
  const hasDecrement = /observe_count\s*\([^,]+,\s*-\s*1\s*\)/.test(allSim);
  checks.waveDirectorDecrementsOnDeath = hasDecrement;
  if (!hasDecrement) {
    issues.push(
      "[SIM_BUG] `WaveDirector::observe_count(kind, -1)` is never called when Lumberjacks die (`crates/sim/src/step.rs` `kill_lumberjack` / `step_climate`), causing wave & boss spawns to permanently starve after initial spawns."
    );
  }

  // 2. Check A* path retention in step.rs
  const clearsPathEveryTick = /lpath\.clear\(\)\s*;\s*\*path_index\s*=\s*0\s*;/.test(stepRs);
  checks.aStarPathCachedAcrossTicks = !clearsPathEveryTick;
  if (clearsPathEveryTick) {
    issues.push(
      "[SIM_BUG] `crates/sim/src/step.rs` clears `lpath.clear(); *path_index = 0;` on every tick immediately after computing A*, discarding cached paths so bots/lumberjacks oscillate against obstacles."
    );
  }

  // 3. Check 30Hz EvolutionAvailable spam
  const evoUnthrottledInWs =
    wsRs.includes("world.check_evolution_prompt(player_id)") &&
    !wsRs.includes("last_evo") &&
    !wsRs.includes("last_sent_evo") &&
    !wsRs.includes("sent_evolution") &&
    !stepRs.includes("evolution_prompt_sent") &&
    !hudJs.includes("_shownEvoLevel");
  checks.evolutionPromptEdgeTriggered = !evoUnthrottledInWs;
  if (evoUnthrottledInWs) {
    issues.push(
      "[UI_BUG] `EvolutionAvailable` is sent at 30 Hz every tick in `crates/server/src/ws.rs` and `client/js/hud.js` rebuilds `cards.innerHTML = \"\"` 30 times/sec, destroying click events."
    );
  }

  // 4. Check unsolicited GoldenEcoShrine spawned on human join
  const spawnsFreeShrineOnJoin =
    /add_human_player[\s\S]{0,2500}TreeStage::GoldenEcoShrine/.test(libRs);
  checks.noUnsolicitedEndgameShrineOnSpawn = !spawnsFreeShrineOnJoin;
  if (spawnsFreeShrineOnJoin) {
    issues.push(
      "[BALANCE_BUG] `add_human_player` in `crates/sim/src/lib.rs` spawns a free endgame `TreeStage::GoldenEcoShrine` ('SANCTUARY CORE') at t=0, violating DESIGN.md progression."
    );
  }

  // 5. Check MIN_REGULAR_LUMBERJACKS <= 16
  const minLjMatch = configRs.match(/MIN_REGULAR_LUMBERJACKS\s*:\s*\w+\s*=\s*(\d+)/);
  const minLj = minLjMatch ? Number(minLjMatch[1]) : 0;
  checks.minRegularLumberjacks = minLj;
  if (minLj > 16) {
    issues.push(
      `[BALANCE_BUG] \`MIN_REGULAR_LUMBERJACKS\` in \`crates/sim/src/config.rs\` is inflated to ${minLj} (DESIGN.md specifies <= 16).`
    );
  }

  // 6. Check WALK_SPEED parity
  const simWalkMatch = configRs.match(/WALK_SPEED\s*:\s*f32\s*=\s*([\d.]+)/);
  const clientWalkMatch = mainJs.match(/WALK_SPEED\s*=\s*([\d.]+)/);
  const simWalk = simWalkMatch ? Number(simWalkMatch[1]) : 180;
  const clientWalk = clientWalkMatch ? Number(clientWalkMatch[1]) : simWalk;
  checks.simWalkSpeed = simWalk;
  checks.clientWalkSpeed = clientWalk;
  checks.walkSpeedMatchesServer = Math.abs(simWalk - clientWalk) < 0.5;
  if (!checks.walkSpeedMatchesServer) {
    issues.push(
      `[NETCODE_BUG] Client \`WALK_SPEED\` (${clientWalk} in \`client/js/main.js\`) does not match server \`WALK_SPEED\` (${simWalk} in \`crates/sim/src/config.rs\`).`
    );
  }

  // 6b. SPRINT_SPEED parity (AGENTS.md §5.2 invariant; sim 320.0 / client 320)
  const simSprintMatch = configRs.match(/SPRINT_SPEED\s*:\s*f32\s*=\s*([\d.]+)/);
  const clientSprintMatch = mainJs.match(/SPRINT_SPEED\s*=\s*([\d.]+)/);
  const simSprint = simSprintMatch ? Number(simSprintMatch[1]) : 320;
  const clientSprint = clientSprintMatch ? Number(clientSprintMatch[1]) : simSprint;
  checks.simSprintSpeed = simSprint;
  checks.clientSprintSpeed = clientSprint;
  checks.sprintSpeedMatchesServer = Math.abs(simSprint - clientSprint) < 0.5;
  if (!checks.sprintSpeedMatchesServer) {
    issues.push(
      `[NETCODE_BUG] Client \`SPRINT_SPEED\` (${clientSprint} in \`client/js/main.js\`) does not match server \`SPRINT_SPEED\` (${simSprint} in \`crates/sim/src/config.rs\`).`
    );
  }

  // 7. Check dedicated OvergrowthPatch rendering in client/js/renderer.js (no generic square fallback)
  const hasOvergrowthRenderer = /case\s+["']OvergrowthPatch["']\s*:/.test(rendererJs);
  checks.hasDedicatedOvergrowthRenderer = hasOvergrowthRenderer;
  if (!hasOvergrowthRenderer) {
    issues.push(
      `[VISUAL_BUG] \`OvergrowthPatch\` in \`client/js/renderer.js\` falls through to \`default: this._structure(...)\`, rendering wild biomass patches as ugly unlabeled green boxes on the map!`
    );
  }

  // 8. Experience telemetry must be wired (Stage 1 of the observability rollout).
  const telemetryJs = fs.existsSync(path.join(REPO_ROOT, "client/js/telemetry.js"))
    ? fs.readFileSync(path.join(REPO_ROOT, "client/js/telemetry.js"), "utf8")
    : "";
  checks.telemetryWired =
    Boolean(telemetryJs) && mainJs.includes("telemetry.js") && mainJs.includes("window.__GT2");
  if (!checks.telemetryWired) {
    issues.push(
      "[OBSERVABILITY] `client/js/telemetry.js` is missing or not imported/wired into `client/js/main.js` (`window.__GT2.telemetry`), so experience metrics cannot be collected."
    );
  }

  return { checks, issues };
}

// ---------------------------------------------------------------------------
// Experience Scorecard (pure function over telemetry stats — shared by report)
// ---------------------------------------------------------------------------

export function buildExperienceScorecard(exp, combat, sessionSecs, deep) {
  // 0-100 weighted score; frame pacing 25, netcode 25, juice 25, audio 12.5, AI 12.5.
  const fps = exp?.avgFps ?? 0;
  const p95 = exp?.p95FrameMs ?? Infinity;
  const snapHz = exp?.snapshotHz ?? 0;
  const ackP95 = exp?.ackLatencyP95Ms ?? 0;
  const particles = exp?.particlesSpawned ?? 0;
  const texts = exp?.floatingTextsSpawned ?? 0;
  const shakes = exp?.shakes ?? 0;
  const audioCues = Object.values(exp?.audioEvents ?? {}).reduce((a, b) => a + b, 0);
  const dropped = exp?.audioDropped ?? 0;

  let frameScore = 0;
  if (fps >= 50) frameScore = 1;
  else if (fps >= 45) frameScore = 0.75;
  else if (fps >= 30) frameScore = 0.4;
  if (p95 > 50) frameScore = Math.max(0, frameScore - 0.5);
  else if (p95 > 34) frameScore = Math.max(0, frameScore - 0.2);

  let netScore = 0;
  if (snapHz >= 27 && snapHz <= 33) netScore += 0.6;
  else if (snapHz >= 20) netScore += 0.3;
  if (ackP95 > 0 && ackP95 <= 200) netScore += 0.4;
  else if (ackP95 === 0) netScore += 0.2; // no samples collected — partial
  netScore = Math.min(1, netScore);

  // Juice: in deep mode combat is exercised, so require real feedback.
  const juiceRefs = deep ? 3 : 2;
  const juiceHits =
    (particles > 50 ? 1 : particles > 0 ? 0.5 : 0) +
    (texts > 0 ? 1 : 0) +
    (shakes > 0 ? 1 : 0);
  const juiceScore = Math.min(1, juiceHits / juiceRefs);

  // Audio: cues fired OR expected-dropped (headless autoplay lock) both count
  // as "the game tried to make sound". Zero of both = silent game.
  const audioScore = audioCues > 0 ? 1 : dropped > 0 ? 0.6 : 0;

  const botDelta = combat?.botEcoScoreDelta ?? 0;
  const killFeed = combat?.killFeedEvents ?? 0;
  const aiScore = (botDelta > 0 ? 0.6 : 0) + (killFeed > 0 ? 0.4 : 0);

  const score = Math.round(
    100 * (0.25 * frameScore + 0.25 * netScore + 0.25 * juiceScore + 0.125 * audioScore + 0.125 * aiScore)
  );

  return {
    score,
    grade: score >= 85 ? "excellent" : score >= 65 ? "good" : score >= 40 ? "rough" : "broken",
    weights: { framePacing: "25%", netcode: "25%", juice: "25%", audio: "12.5%", ai: "12.5%" },
    breakdown: {
      framePacing: { avgFps: fps, p95FrameMs: p95, maxFrameMs: exp?.maxFrameMs ?? 0, jankFramesOver33ms: exp?.jankFramesOver33ms ?? 0 },
      netcode: { snapshotHz: snapHz, ackLatencyP95Ms: ackP95, sessionSecs: sessionSecs ?? exp?.sessionSecs ?? 0 },
      juice: { particlesSpawned: particles, floatingTextsSpawned: texts, shakes },
      audio: { cuesFired: audioCues, cuesDropped: dropped, unlocked: exp?.audioUnlocked ?? false },
      ai: { botEcoScoreDelta: botDelta, killFeedEvents: killFeed },
    },
  };
}

// ---------------------------------------------------------------------------
// Main entry
// ---------------------------------------------------------------------------

export async function runPlaytest(options = {}) {
  const skipBuild = Boolean(options.skipBuild);
  const deep = options.mode === "deep";
  const mode = deep ? "deep" : "standard";
  const stages = [];

  fs.mkdirSync(OUT_DIR, { recursive: true });
  fs.mkdirSync(path.dirname(REPORT_PATH), { recursive: true });
  try {
    if (fs.existsSync(REPORT_PATH)) fs.unlinkSync(REPORT_PATH);
  } catch {
    // ignore
  }

  const binDebug = path.join(REPO_ROOT, "target/debug/green-tech-server");
  const binRelease = path.join(REPO_ROOT, "target/release/green-tech-server");
  if (!skipBuild || (!fs.existsSync(binDebug) && !fs.existsSync(binRelease))) {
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
  const dbPath = `/tmp/gt2-playtest-${process.pid}-${Date.now()}.db`;
  const baseUrl = `http://127.0.0.1:${port}`;

  const serverLogs = [];
  const serverProc = spawn(serverBin, [], {
    cwd: REPO_ROOT,
    env: {
      ...process.env,
      PORT: String(port),
      SQLITE_PATH: dbPath,
      PUBLIC_BASE_URL: baseUrl,
      CLIENT_DIR: path.join(REPO_ROOT, "client"),
      RUST_LOG: "warn",
    },
    stdio: ["ignore", "pipe", "pipe"],
  });

  serverProc.stdout.on("data", (d) => serverLogs.push(d.toString()));
  serverProc.stderr.on("data", (d) => serverLogs.push(d.toString()));

  let browser = null;
  try {
    await waitForServerReady(baseUrl, 15000, serverProc);

    const pw = resolvePlaywright();
    const executablePath = resolveChromiumExecutable();
    browser = await pw.chromium.launch({ executablePath, headless: true });
    const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const page = await context.newPage();

    const consoleErrors = [];
    const failedAssets = [];
    page.on("console", (msg) => {
      if (msg.type() === "error") {
        const text = msg.text();
        if (text.includes("favicon.ico") || text.startsWith("Failed to load resource:")) return;
        consoleErrors.push(text);
      }
    });
    page.on("pageerror", (err) => {
      consoleErrors.push(String(err));
    });
    page.on("response", (res) => {
      if (res.status() >= 400 && !res.url().includes("/api/shop/") && !res.url().endsWith("/favicon.ico")) {
        failedAssets.push(`${res.status()} ${res.url()}`);
      }
    });

    await page.goto(baseUrl, { waitUntil: "networkidle", timeout: 15000 });

    await page.waitForFunction(
      () => Boolean(window.__GT2?.game?.joined && window.__GT2?.snapshots?.localPos && window.__GT2?.game?.selfState),
      null,
      { timeout: 10000 }
    );
    await page.waitForTimeout(400);

    // -----------------------------------------------------------------
    // Pacing telemetry at spawn: first-gain timing + nearest entities.
    // -----------------------------------------------------------------
    const pacingTelemetry = await page.evaluate(() => {
      const g = window.__GT2.game;
      const snaps = window.__GT2.snapshots;
      const selfId = snaps.selfEntityId;
      const me = snaps.latestSelfPos();
      window.__gt2SpawnOrigin = { x: me.x, y: me.y };
      const ents = snaps.latestSnapshot()?.entities || [];
      const LJ = ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"];
      const dist = (e) => Math.hypot(e.x - me.x, e.y - me.y);
      const nearestTree = ents.filter((e) => e.kind === "Tree").map(dist);
      const nearestEnemy = ents.filter((e) => e.id !== selfId && (LJ.includes(e.kind) || (e.kind === "Sprout" && e.owner_id !== g.selfState?.player_id))).map(dist);
      return {
        timeToFirstResourceGainMs: null, // filled by stage (c)
        nearestTreeDistAtSpawn: nearestTree.length ? Math.round(Math.min(...nearestTree)) : null,
        nearestEnemyDistAtSpawn: nearestEnemy.length ? Math.round(Math.min(...nearestEnemy)) : null,
        entitiesInViewportAtSpawn: ents.length,
        initialWood: g.selfState?.wood ?? 0,
        initialBiomass: g.selfState?.biomass ?? 0,
        initialCredits: g.selfState?.carbon_credits ?? 0,
      };
    });

    const spawnT0 = Date.now();
    const shot1 = path.join(OUT_DIR, "01-spawn-hud.png");
    await page.screenshot({ path: shot1 });

    // =================================================================
    // STAGE (a): Spawn & Pacing — climate slopes, bot progression, kill feed
    // =================================================================
    const climateAndAiTelemetry = await page.evaluate(async () => {
      const g = window.__GT2.game;
      const T = window.__GT2.telemetry;
      const climate = [];
      const t0 = performance.now();
      const SAMPLES = 13; // ~25s at 2s intervals
      for (let i = 0; i < SAMPLES; i++) {
        const c = g.climate;
        if (c) {
          climate.push({
            t: Math.round(performance.now() - t0),
            carbon: Number((c.carbon ?? 0).toFixed(1)),
            temperature: Number((c.temperature ?? 0).toFixed(2)),
            active_event: c.active_event ?? null,
            net_carbon_rate: Number((c.net_carbon_rate ?? 0).toFixed(3)),
          });
        }
        await new Promise((r) => setTimeout(r, 2000));
      }
      // Leaderboard samples come from the hud DOM (updated from live radar msgs).
      // Row DOM: <span>rank</span><span>name</span><span>eco_score</span>(<button>+💰</button>)
      // Parse the structured spans — raw textContent tails do NOT work: the
      // bounty "+💰" button is appended after the eco_score span, so a
      // trailing-digits regex reads 0 for every bot row. Rows are matched by
      // display name (not index: the board reorders between samples) and the
      // local player's ".self" row is excluded (human progression is not AI).
      const lbRows = () => Array.from(document.querySelectorAll("#leaderboard-list li"))
        .filter((li) => !li.classList.contains("self"))
        .map((li) => {
          const spans = li.querySelectorAll("span");
          return {
            name: (spans[1]?.textContent || "").trim(),
            score: Number((spans[spans.length - 1]?.textContent || "").trim()) || 0,
          };
        })
        .filter((r) => r.name);
      const byName = (rows) => {
        const m = new Map();
        for (const r of rows) if (!m.has(r.name)) m.set(r.name, r.score);
        return m;
      };
      const killFeedStart = T.eventsByType["kill_feed"] || 0;
      // Lumberjack presence: max viewport count seen while sampling.
      let maxLumberjacksSeen = 0;
      const LJ = ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"];
      const ljWatch = setInterval(() => {
        const n = (window.__GT2.snapshots.latestSnapshot()?.entities || []).filter((e) => LJ.includes(e.kind)).length;
        if (n > maxLumberjacksSeen) maxLumberjacksSeen = n;
      }, 1000);
      // Baseline rows are stashed for the end-of-session re-sample (the
      // session-wide delta is a far stronger AI-progression signal than two
      // 8s-apart samples early in the run).
      const rowsA = lbRows();
      window.__GT2.__harnessLbBaseline = rowsA;
      const boardA = rowsA.map((r) => `${r.name} ${r.score}`).join("|");
      // Two leaderboard snapshots 8s apart to measure bot progression.
      await new Promise((r) => setTimeout(r, 8000));
      const rowsB = lbRows();
      const boardB = rowsB.map((r) => `${r.name} ${r.score}`).join("|");
      clearInterval(ljWatch);
      const ma = byName(rowsA), mb = byName(rowsB);
      let earlyWindowBotEcoScoreDelta = 0;
      for (const [name, s] of ma) if (mb.has(name)) earlyWindowBotEcoScoreDelta += Math.max(0, mb.get(name) - s);
      return {
        climateSamples: climate,
        carbonStart: climate[0]?.carbon ?? null,
        carbonEnd: climate[climate.length - 1]?.carbon ?? null,
        tempStart: climate[0]?.temperature ?? null,
        tempEnd: climate[climate.length - 1]?.temperature ?? null,
        botEcoScoreDelta: earlyWindowBotEcoScoreDelta,
        earlyWindowBotEcoScoreDelta,
        leaderboardRows: rowsB.length,
        leaderboardChanged: boardA !== boardB,
        killFeedEvents: (T.eventsByType["kill_feed"] || 0) - killFeedStart,
        lumberjacksSeen: maxLumberjacksSeen,
        boardSampleA: boardA,
        boardSampleB: boardB,
      };
    });

    // =================================================================
    // STAGE (b): Movement & Frame-Pacing (existing walk/slideback + telemetry)
    // =================================================================
    const movementTelemetry = await page.evaluate(async () => {
      const g = window.__GT2.game;
      const snaps = window.__GT2.snapshots;

      let domMutations = 0;
      const obs = new MutationObserver((list) => {
        domMutations += list.length;
      });
      obs.observe(document.body, { childList: true, subtree: true });

      const startLocal = { ...snaps.localPos };
      const startServer = { ...(snaps.serverSelfPos || snaps.localPos) };

      const snap0 = snaps.latestSnapshot();
      const entities0 = snap0?.entities || [];
      const selfId = snaps.selfEntityId;
      const hostileNearSpawn = entities0.filter(
        (e) =>
          e.id !== selfId &&
          ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"].includes(e.kind) &&
          Math.hypot(e.x - startLocal.x, e.y - startLocal.y) < 750
      ).length;

      let latestRawServerSelf = { ...startServer };
      const origPush = snaps.pushSnapshot.bind(snaps);
      const serverSnapSamples = [];
      snaps.pushSnapshot = function (snap) {
        const selfEnt = (snap.entities || []).find((e) => e.id === this.selfEntityId);
        if (selfEnt && this.localPos) {
          latestRawServerSelf = { x: selfEnt.x, y: selfEnt.y };
          serverSnapSamples.push({
            t: performance.now(),
            localX: this.localPos.x,
            localY: this.localPos.y,
            serverX: selfEnt.x,
            serverY: selfEnt.y,
            gapPx: Math.hypot(this.localPos.x - selfEnt.x, this.localPos.y - selfEnt.y),
          });
        }
        return origPush(snap);
      };

      // --- Walk phase (1.2s @ ~180 px/s) ---
      const walkStartMs = performance.now();
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyD", bubbles: true }));
      const frameDeltas = [];
      let prevX = snaps.localPos.x;
      await new Promise((resolve) => {
        function step() {
          const curX = snaps.localPos.x;
          frameDeltas.push(curX - prevX);
          prevX = curX;
          if (performance.now() - walkStartMs < 1200) {
            requestAnimationFrame(step);
          } else {
            resolve();
          }
        }
        requestAnimationFrame(step);
      });

      const posAtStop = { ...snaps.localPos };
      const rawServerAtStop = { ...latestRawServerSelf };
      window.dispatchEvent(new KeyboardEvent("keyup", { code: "KeyD", bubbles: true }));

      await new Promise((r) => setTimeout(r, 650));
      const posAfterStop = { ...snaps.localPos };

      // --- Sprint phase (1.2s @ ~320 px/s) for client/server speed parity ---
      // Pick the cardinal direction with the longest clear line-of-sight so
      // a Rock or starter tree in +X doesn't wall-block the speed probe.
      const BLOCKERS = new Set(["Rock", "Tree", "PoliceStation", "SwatBarracks", "EcoRangerOutpost", "SolarPanel", "VineWall", "PoisonThornWall", "EcoTurret", "SeedMortar"]);
      const entsNow = (snaps.latestSnapshot()?.entities || []).filter((e) => e.id !== selfId && BLOCKERS.has(e.kind));
      const dirs = [
        { code: "KeyD", dx: 1, dy: 0 },
        { code: "KeyA", dx: -1, dy: 0 },
        { code: "KeyS", dx: 0, dy: 1 },
        { code: "KeyW", dx: 0, dy: -1 },
      ];
      let bestDir = dirs[0];
      let bestClear = -1;
      for (const d of dirs) {
        let minBlock = 9999;
        for (const e of entsNow) {
          const rx = e.x - snaps.localPos.x;
          const ry = e.y - snaps.localPos.y;
          const along = rx * d.dx + ry * d.dy;
          const perp = Math.abs(rx * -d.dy + ry * d.dx);
          if (along > 0 && perp < 64) minBlock = Math.min(minBlock, along);
        }
        if (minBlock > bestClear) { bestClear = minBlock; bestDir = d; }
      }
      const sprintStartLocal = { ...snaps.localPos };
      const sprintStartServer = { ...latestRawServerSelf };
      window.dispatchEvent(new KeyboardEvent("keydown", { code: bestDir.code, bubbles: true }));
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "ShiftLeft", bubbles: true }));
      const sprintStartMs = performance.now();
      await new Promise((resolve) => {
        (function step() {
          if (performance.now() - sprintStartMs < 1200) requestAnimationFrame(step);
          else resolve();
        })();
      });
      const sprintEndServer = { ...latestRawServerSelf };
      const sprintEndLocal = { ...snaps.localPos };
      const sprintElapsedSec = (performance.now() - sprintStartMs) / 1000;
      window.dispatchEvent(new KeyboardEvent("keyup", { code: bestDir.code, bubbles: true }));
      window.dispatchEvent(new KeyboardEvent("keyup", { code: "ShiftLeft", bubbles: true }));

      snaps.pushSnapshot = origPush;
      obs.disconnect();

      const clientMovedPx = posAtStop.x - startLocal.x;
      const serverMovedPx = rawServerAtStop.x - startServer.x;
      const postStopSlidebackPx = Math.max(0, posAtStop.x - posAfterStop.x);
      const maxServerClientGapPx = serverSnapSamples.reduce((m, s) => Math.max(m, s.gapPx), 0);
      const reverseFramesWhileWalking = frameDeltas.filter((dx) => dx < -0.05).length;

      const walkElapsedSec = 1.2;
      const sprintClientDist = Math.hypot(sprintEndLocal.x - sprintStartLocal.x, sprintEndLocal.y - sprintStartLocal.y);
      const sprintServerDist = Math.hypot(sprintEndServer.x - sprintStartServer.x, sprintEndServer.y - sprintStartServer.y);
      return {
        clientMovedPx: Number(clientMovedPx.toFixed(2)),
        serverMovedPx: Number(serverMovedPx.toFixed(2)),
        clientWalkPxPerSec: Number((clientMovedPx / walkElapsedSec).toFixed(1)),
        serverWalkPxPerSec: Number((serverMovedPx / walkElapsedSec).toFixed(1)),
        postStopSlidebackPx: Number(postStopSlidebackPx.toFixed(2)),
        maxServerClientGapPx: Number(maxServerClientGapPx.toFixed(2)),
        reverseFramesWhileWalking,
        domMutationsPerSec: Number((domMutations / 1.85).toFixed(1)),
        hostileNearSpawn,
        sprintClientPxPerSec: Number((sprintClientDist / sprintElapsedSec).toFixed(1)),
        sprintServerPxPerSec: Number((sprintServerDist / sprintElapsedSec).toFixed(1)),
      };
    });

    // Frame pacing / netcode telemetry snapshot after movement windows.
    const framePacing = await page.evaluate(() => window.__GT2.telemetry.stats());

    // =================================================================
    // STAGE (c): Building & Resource Loop (hotbar, build, chop, pip)
    // =================================================================
    const interactionTelemetry = await page.evaluate(async () => {
      const g = window.__GT2.game;
      const snaps = window.__GT2.snapshots;
      const T = window.__GT2.telemetry;
      const sessionStartWood = g.selfState?.wood ?? 0;

      // 1. Click Hotbar Slot 1 (Sapling)
      const slot0Box = document.querySelector('.inventory-container .inventory-box[data-slot="0"]');
      slot0Box?.click();
      const selectedImmediately = g.selectedSlot === 0 && slot0Box?.classList.contains("selected");
      await new Promise((r) => setTimeout(r, 250));
      const selectedAfter250ms = g.selectedSlot === 0 && slot0Box?.classList.contains("selected");

      // 1b. Escape while Slot 0 is selected must cancel build mode WITHOUT opening Store modal
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "Escape", bubbles: true }));
      const storeModalEl = document.getElementById("store-modal");
      const escapeCanceledBuildWithoutOpeningModal =
        g.selectedSlot === null && Boolean(storeModalEl && storeModalEl.classList.contains("hidden"));
      if (storeModalEl && !storeModalEl.classList.contains("hidden")) {
        g.modals.close();
      }

      // Re-select Slot 0 and place a Sapling
      g.selectSlot(0);
      const woodBeforePlace = g.selfState?.wood ?? 0;
      const p = snaps.latestSelfPos();
      const placeT0 = performance.now();
      g._placeAt(p.x + 128, p.y, performance.now());
      await new Promise((r) => setTimeout(r, 300));
      const woodAfterPlace = g.selfState?.wood ?? 0;
      const saplingPlaced = woodAfterPlace < woodBeforePlace;

      // 2. Select Slot 2 (Police Station) via canvas click; verify spawn + auto-exit
      g.selectSlot(1);
      const screenPt = g.renderer.worldToScreen(p.x - 128, p.y - 128);
      g.renderer.canvas.dispatchEvent(
        new MouseEvent("mousedown", { button: 0, clientX: screenPt.x, clientY: screenPt.y, bubbles: true })
      );
      window.dispatchEvent(new MouseEvent("mouseup", { button: 0, bubbles: true }));
      const autoDeselectedAfterMajorBuild = g.selectedSlot === null;
      await new Promise((r) => setTimeout(r, 350));
      const snapAfterBuild = snaps.latestSnapshot();
      const policeStationBuilt = (snapAfterBuild?.entities || []).some(
        (e) => e.kind === "PoliceStation" || e.kind === "SwatBarracks" || e.kind === "EcoRangerOutpost"
      );

      // 3. Chop nearest Tree and verify Wood + XP increase on hit
      g.selectSlot(null);
      const pNow = snaps.latestSelfPos();
      const homeOrigin = window.__gt2SpawnOrigin || { x: pNow.x - 216, y: pNow.y };
      let trees = (snaps.latestSnapshot()?.entities || []).filter((e) => e.kind === "Tree" && e.tree_stage !== "Sapling");
      let chopTested = false;
      let xpDeltaOnChop = 0;
      let woodDeltaOnChop = 0;
      let chopDebug = "";
      let timeToFirstResourceGainMs = null;
      if (trees.length > 0) {
        trees.sort((a, b) => Math.hypot(a.x - pNow.x, a.y - pNow.y) - Math.hypot(b.x - pNow.x, b.y - pNow.y));
        let nearest = trees[0];
        const distToTree = Math.hypot(nearest.x - pNow.x, nearest.y - pNow.y);
        if (distToTree > 74) {
          let lastRem = distToTree;
          let stuckTicks = 0;
          for (let i = 0; i < 220; i++) {
            const liveTrees = (snaps.latestSnapshot()?.entities || []).filter((e) => e.kind === "Tree" && e.tree_stage !== "Sapling");
            const cur = snaps.latestSelfPos();
            if (liveTrees.length === 0) {
              // No tree in viewport; head toward the nearest Tree on the live minimap radar!
              const radarTrees = (window.__GT2.lastRadar?.minimap_points || []).filter((pt) => pt.kind === "Tree");
              let target = homeOrigin;
              if (radarTrees.length > 0) {
                radarTrees.sort((a, b) => Math.hypot(a.tile_x * 64 + 32 - cur.x, a.tile_y * 64 + 32 - cur.y) - Math.hypot(b.tile_x * 64 + 32 - cur.x, b.tile_y * 64 + 32 - cur.y));
                target = { x: radarTrees[0].tile_x * 64 + 32, y: radarTrees[0].tile_y * 64 + 32 };
              }
              const cx = target.x - cur.x, cy = target.y - cur.y;
              g.keys.delete("KeyW"); g.keys.delete("KeyS"); g.keys.delete("KeyA"); g.keys.delete("KeyD");
              if (cx > 16) g.keys.add("KeyD"); else if (cx < -16) g.keys.add("KeyA");
              if (cy > 16) g.keys.add("KeyS"); else if (cy < -16) g.keys.add("KeyW");
              g.keys.add("ShiftLeft");
              await new Promise((r) => setTimeout(r, 33));
              continue;
            }
            liveTrees.sort((a, b) => Math.hypot(a.x - cur.x, a.y - cur.y) - Math.hypot(b.x - cur.x, b.y - cur.y));
            nearest = liveTrees[0];
            const dx = nearest.x - cur.x;
            const dy = nearest.y - cur.y;
            const rem = Math.hypot(dx, dy);
            g.keys.delete("KeyW"); g.keys.delete("KeyS"); g.keys.delete("KeyA"); g.keys.delete("KeyD");
            if (rem <= 70) break;
            if (rem >= lastRem - 2) stuckTicks++; else { stuckTicks = 0; lastRem = rem; }
            if (stuckTicks > 15 && stuckTicks <= 30) {
              // Strafe perpendicular to slide around a Rock or PoliceStation
              if (Math.abs(dx) >= Math.abs(dy)) g.keys.add(dy >= 0 ? "KeyS" : "KeyW");
              else g.keys.add(dx >= 0 ? "KeyD" : "KeyA");
            } else {
              if (stuckTicks > 30) { stuckTicks = 0; lastRem = rem; }
              if (dx > 16) g.keys.add("KeyD"); else if (dx < -16) g.keys.add("KeyA");
              if (dy > 16) g.keys.add("KeyS"); else if (dy < -16) g.keys.add("KeyW");
            }
            g.keys.add("ShiftLeft");
            await new Promise((r) => setTimeout(r, 33));
          }
          g.keys.delete("KeyW"); g.keys.delete("KeyS"); g.keys.delete("KeyA"); g.keys.delete("KeyD"); g.keys.delete("ShiftLeft");
          const sPt = g.renderer.worldToScreen(nearest.x, nearest.y);
          g.mouse.x = sPt.x;
          g.mouse.y = sPt.y;
          await new Promise((r) => setTimeout(r, 120));
        }
        const curAfterWalk = snaps.latestSelfPos();
        const remAfterWalk = Math.round(Math.hypot(nearest.x - curAfterWalk.x, nearest.y - curAfterWalk.y));
        chopDebug = `trees=${trees.length} dist0=${Math.round(distToTree)} rem=${remAfterWalk} stage=${nearest.tree_stage}`;
        const xpBefore = g.selfState?.xp ?? 0;
        const woodBeforeChop = g.selfState?.wood ?? 0;
        g._primaryAction(nearest.x, nearest.y);
        window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyE", bubbles: true }));
        await new Promise((r) => setTimeout(r, 1200));
        window.dispatchEvent(new KeyboardEvent("keyup", { code: "KeyE", bubbles: true }));
        xpDeltaOnChop = (g.selfState?.xp ?? 0) - xpBefore;
        woodDeltaOnChop = (g.selfState?.wood ?? 0) - woodBeforeChop;
        if (woodDeltaOnChop > 0) timeToFirstResourceGainMs = Math.round(performance.now() - placeT0);
        chopTested = true;
      }

      // 4. Class Ability (Space) + Emote (KeyC)
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "Space", bubbles: true }));
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyC", bubbles: true }));
      await new Promise((r) => setTimeout(r, 200));
      const abilityTriggered = (g.selfState?.ability_cooldown_remaining ?? 0) > 0;
      const emoteActive = Boolean(g.renderer.emotes && g.renderer.emotes.size > 0);

      // 5. Buy a Tech Pip (Grove pip 1)
      const creditsBeforePip = g.selfState?.carbon_credits ?? 0;
      const grovePipsBefore = g.selfState?.unlocked_pips?.grove ?? 0;
      const groveRow = document.querySelector('#side-box-container .small-image-container[data-branch="Grove"] .box');
      groveRow?.click();
      await new Promise((r) => setTimeout(r, 300));
      const grovePipsAfter = g.selfState?.unlocked_pips?.grove ?? 0;
      const creditsAfterPip = g.selfState?.carbon_credits ?? 0;

      // 6. Resource feedback: floating "+wood" text on a hold-to-chop window
      // (Step 4 dashed away via Space, so walk back within chop range of a tree first.)
      for (let i = 0; i < 150; i++) {
        const liveTrees = (snaps.latestSnapshot()?.entities || []).filter((e) => e.kind === "Tree" && e.tree_stage !== "Sapling");
        const cur = snaps.latestSelfPos();
        if (liveTrees.length === 0) {
          const radarTrees = (window.__GT2.lastRadar?.minimap_points || []).filter((pt) => pt.kind === "Tree");
          let target = homeOrigin;
          if (radarTrees.length > 0) {
            radarTrees.sort((a, b) => Math.hypot(a.tile_x * 64 + 32 - cur.x, a.tile_y * 64 + 32 - cur.y) - Math.hypot(b.tile_x * 64 + 32 - cur.x, b.tile_y * 64 + 32 - cur.y));
            target = { x: radarTrees[0].tile_x * 64 + 32, y: radarTrees[0].tile_y * 64 + 32 };
          }
          const cx = target.x - cur.x, cy = target.y - cur.y;
          g.keys.delete("KeyW"); g.keys.delete("KeyS"); g.keys.delete("KeyA"); g.keys.delete("KeyD");
          if (cx > 16) g.keys.add("KeyD"); else if (cx < -16) g.keys.add("KeyA");
          if (cy > 16) g.keys.add("KeyS"); else if (cy < -16) g.keys.add("KeyW");
          g.keys.add("ShiftLeft");
          await new Promise((r) => setTimeout(r, 33));
          continue;
        }
        liveTrees.sort((a, b) => Math.hypot(a.x - cur.x, a.y - cur.y) - Math.hypot(b.x - cur.x, b.y - cur.y));
        const ht = liveTrees[0];
        const dx = ht.x - cur.x;
        const dy = ht.y - cur.y;
        const rem = Math.hypot(dx, dy);
        g.keys.delete("KeyW"); g.keys.delete("KeyS"); g.keys.delete("KeyA"); g.keys.delete("KeyD");
        if (rem <= 68) {
          const sPt = g.renderer.worldToScreen(ht.x, ht.y);
          g.mouse.x = sPt.x;
          g.mouse.y = sPt.y;
          break;
        }
        if (dx > 16) g.keys.add("KeyD"); else if (dx < -16) g.keys.add("KeyA");
        if (dy > 16) g.keys.add("KeyS"); else if (dy < -16) g.keys.add("KeyW");
        g.keys.add("ShiftLeft");
        await new Promise((r) => setTimeout(r, 33));
      }
      g.keys.delete("KeyW"); g.keys.delete("KeyS"); g.keys.delete("KeyA"); g.keys.delete("KeyD"); g.keys.delete("ShiftLeft");
      await new Promise((r) => setTimeout(r, 120));
      const textsBeforeHold = T.floatingTextsSpawned;
      const woodBeforeHold = g.selfState?.wood ?? 0;
      const holdStart = performance.now();
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyE", bubbles: true }));
      while (performance.now() - holdStart < 2500) await new Promise((r) => setTimeout(r, 100));
      window.dispatchEvent(new KeyboardEvent("keyup", { code: "KeyE", bubbles: true }));
      const woodGainedDuringHold = (g.selfState?.wood ?? 0) - woodBeforeHold;
      const woodFeedbackTexts = T.floatingTextsSpawned - textsBeforeHold;

      return {
        hotbarSelectedImmediately: Boolean(selectedImmediately),
        hotbarStayedSelectedAfter250ms: Boolean(selectedAfter250ms),
        escapeCanceledBuildWithoutOpeningModal: Boolean(escapeCanceledBuildWithoutOpeningModal),
        saplingPlaced,
        policeStationBuilt,
        autoDeselectedAfterMajorBuild,
        woodBeforePlace,
        woodAfterPlace,
        chopTested,
        xpDeltaOnChop,
        woodDeltaOnChop,
        chopDebug,
        timeToFirstResourceGainMs,
        abilityTriggered,
        emoteActive,
        pipBought: grovePipsAfter > grovePipsBefore && creditsAfterPip < creditsBeforePip,
        grovePipsBefore,
        grovePipsAfter,
        woodGainedDuringHold,
        woodFeedbackTexts,
        sessionStartWood,
      };
    });

    const shot2 = path.join(OUT_DIR, "02-gameplay-action.png");
    await page.screenshot({ path: shot2 });

    // =================================================================
    // STAGE (d): Live Combat, Turret/Police AI & Juice (deep only)
    // =================================================================
    let combatAndAiTelemetry = {
      engageAttempted: false,
      engaged: false,
      playerDamageDealt: false,
      lumberjackRemovedAfterDamage: null,
      waveRefilled: null,
      policeActivity: false,
      officerOrProjectileSeen: false,
      audioLaserOrDropped: false,
      skipped: true,
    };
    const filmstrip = [];
    if (deep) {
      combatAndAiTelemetry = await page.evaluate(async () => {
        const g = window.__GT2.game;
        const snaps = window.__GT2.snapshots;
        const T = window.__GT2.telemetry;
        const LJ = ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"];
        const out = {
          engageAttempted: true, engaged: false, playerDamageDealt: false,
          lumberjackHpDecreased: false, lumberjackRemovedAfterDamage: null,
          waveRefilled: null, turretBuilt: false, policeActivity: null,
          officerOrProjectileSeen: null, audioLaserOrDropped: false,
        };

        const findNearestLj = () => {
          const me = snaps.latestSelfPos();
          const ljs = (snaps.latestSnapshot()?.entities || []).filter((e) => LJ.includes(e.kind));
          if (!ljs.length) return null;
          ljs.sort((a, b) => Math.hypot(a.x - me.x, a.y - me.y) - Math.hypot(b.x - me.x, b.y - me.y));
          return { ent: ljs[0], count: ljs.length };
        };

        // World-wide Lumberjack count from the 1 Hz radar message
        // (`MinimapPointDto`s are NOT viewport-culled, so WaveDirector
        // refill can be observed even when new spawns land off-screen).
        const countWorldLj = () =>
          (window.__GT2.lastRadar?.minimap_points || []).filter((p) => LJ.includes(p.kind)).length;

        // Build an Eco-Turret near the player (Slot 5) to exercise turret AI.
        try {
          g.selectSlot(4);
          const p = snaps.latestSelfPos();
          g._placeAt(p.x + 64, p.y + 64, performance.now());
          await new Promise((r) => setTimeout(r, 400));
          g.selectSlot(null);
          out.turretBuilt = (snaps.latestSnapshot()?.entities || []).some(
            (e) => e.kind === "EcoTurret" || e.kind === "SeedMortar"
          );
        } catch (_) { /* turret stage best-effort */ }



        // Engage nearest Lumberjack: walk into range, then hold primary fire.
        let target = findNearestLj();
        if (!target) {
          // Wait up to 10s for a wave to bring a lumberjack into the viewport.
          for (let i = 0; i < 20 && !target; i++) {
            await new Promise((r) => setTimeout(r, 500));
            target = findNearestLj();
          }
        }
        if (target) {
          out.engaged = true;
          let targetId = target.ent.id;
          const trackHp = () => {
            const snap = snaps.latestSnapshot();
            const e = (snap?.entities || []).find((x) => x.id === targetId);
            return e ? e.hp : (e === undefined ? null : 0);
          };
          // Walk to within melee range of the target (hold-to-chop auto-fires toward mouse).
          // NOTE: the melee step loop below keeps the player near the target
          // because the harness steps local prediction in lockstep with the
          // 30Hz input cadence the real client uses.
          const me0 = snaps.latestSelfPos();
          const dist0 = Math.hypot(target.ent.x - me0.x, target.ent.y - me0.y);
          if (dist0 > 120) {
            const dx = (target.ent.x - me0.x) / dist0;
            const dy = (target.ent.y - me0.y) / dist0;
            const steps = Math.min(40, Math.ceil((dist0 - 90) / (320 / 30)));
            for (let i = 0; i < steps; i++) {
              g.net.sendInput(++g.inputSeq, dx, dy, true, 0);
              snaps.stepLocalPrediction(dx, dy, 320, 1 / 30);
              await new Promise((r) => setTimeout(r, 33));
            }
            g.net.sendInput(++g.inputSeq, 0, 0, false, 0);
          }
          // Re-acquire if the initial target died or left viewport during walk-in.
          if (trackHp() === null) {
            const fresh = findNearestLj();
            if (fresh) targetId = fresh.ent.id;
          }
          const hpStart = trackHp();
          const textsBefore = T.floatingTextsSpawned;
          const combatStart = performance.now();
          // Hold E (primary) while re-aiming at the target's live position.
          // Active WASD pursuit: if the target walks away or gets knocked
          // back out of melee range (~160px), standing still only swings at
          // air ("Walk closer to hit!"). Chase via real key events so the
          // client's own prediction/input loop drives the movement.
          const WASD = ["KeyW", "KeyA", "KeyS", "KeyD"];
          const releaseWasd = () => {
            for (const code of WASD) {
              if (g.keys.has(code)) {
                window.dispatchEvent(new KeyboardEvent("keyup", { code, bubbles: true }));
              }
            }
          };
          window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyE", bubbles: true }));
          try {
            while (performance.now() - combatStart < 20000) {
              const me = snaps.latestSelfPos();
              const t = findNearestLj();
              const aim = t ? t.ent : { x: me.x + 40, y: me.y };
              g.mouse.worldX = aim.x; g.mouse.worldY = aim.y;
              const dist = Math.hypot(aim.x - me.x, aim.y - me.y);
              // Pursue while out of melee reach (dist > 105); release all
              // WASD keys once the target is in range (dist <= 90).
              const want = {};
              if (dist > 105) {
                if (Math.abs(aim.x - me.x) > 8) want[aim.x > me.x ? "KeyD" : "KeyA"] = true;
                if (Math.abs(aim.y - me.y) > 8) want[aim.y > me.y ? "KeyS" : "KeyW"] = true;
              }
              for (const code of WASD) {
                const held = g.keys.has(code);
                if (want[code] && !held) {
                  window.dispatchEvent(new KeyboardEvent("keydown", { code, bubbles: true }));
                } else if (!want[code] && held) {
                  window.dispatchEvent(new KeyboardEvent("keyup", { code, bubbles: true }));
                }
              }
              await new Promise((r) => setTimeout(r, 200));
              const curHp = trackHp();
              if (curHp === 0 || (typeof hpStart === "number" && curHp === null)) break;
            }
          } finally {
            releaseWasd();
          }
          window.dispatchEvent(new KeyboardEvent("keyup", { code: "KeyE", bubbles: true }));
          const hpEnd = trackHp();
          // "HP decreased" must cover the kill path too: a Lumberjack that is
          // killed is removed from the snapshot (trackHp() -> 0 or null), so
          // treating only numeric partial drops as damage misses full kills.
          if (
            typeof hpStart === "number" &&
            (hpEnd === null || (typeof hpEnd === "number" && hpEnd < hpStart))
          ) {
            out.lumberjackHpDecreased = true;
          }
          if (typeof hpStart === "number" && (hpEnd === 0 || hpEnd === null)) {
            out.lumberjackRemovedAfterDamage = true;
            // Wave refill: Lumberjack count recovers within 10s (WaveDirector).
            const worldBase = countWorldLj();
            out.waveRefilled = false;
            for (let i = 0; i < 20; i++) {
              await new Promise((r) => setTimeout(r, 500));
              // Refill evidence: the world-wide Lumberjack population (radar,
              // 1 Hz) recovers to at least the pre-kill level. Viewport-only
              // counts can miss off-screen WaveDirector spawns entirely.
              if (countWorldLj() >= Math.max(1, worldBase)) { out.waveRefilled = true; break; }
            }
          } else {
            out.lumberjackRemovedAfterDamage = false;
          }
          out.damageFeedbackTexts = T.floatingTextsSpawned - textsBefore;
          // `playerDamageDealt` must reflect authoritative sim evidence
          // (HP drop or entity removal after damage) — NOT arbitrary ambient
          // floating texts anywhere in the viewport (bots fight too).
          out.playerDamageDealt =
            out.lumberjackHpDecreased === true || out.lumberjackRemovedAfterDamage === true;

          // Police/turret AI: station built in stage (c), turret above; check
          // for officers or live projectiles only when hostiles are engaged.
          const snap = snaps.latestSnapshot();
          out.policeActivity = (snap?.entities || []).some((e) => e.kind === "PoliceOfficer");
          out.officerOrProjectileSeen =
            out.policeActivity || (snap?.projectiles || []).length > 0;
          const laserCues = (T.audioEvents["laser"] || 0) + (T.audioEvents["seed_shot"] || 0);
          out.audioLaserOrDropped = laserCues > 0 || T.audioDropped > 0;
        }
        out.skipped = false;
        return out;
      });

      // Filmstrip: 6 frames at 500ms while the arena is hot post-combat.
      for (let i = 1; i <= 6; i++) {
        const p = path.join(OUT_DIR, `04-filmstrip-${i}.png`);
        await page.screenshot({ path: p });
        filmstrip.push(p);
        await page.waitForTimeout(500);
      }
      const climateShot = path.join(OUT_DIR, "05-climate.png");
      await page.screenshot({ path: climateShot });
      filmstrip.push(climateShot);
    }

    // =================================================================
    // STAGE (e): Economy, Bounty & Store (deep only; REST from page context)
    // =================================================================
    let economyTelemetry = { skipped: true };
    if (deep) {
      economyTelemetry = await page.evaluate(async () => {
        const g = window.__GT2.game;
        const net = window.__GT2.net;
        const T = window.__GT2.telemetry;
        const out = {};

        // 1. Sandbox checkout with card 4242...: wallet credit increases.
        const profileBefore = await net.getProfile().catch(() => null);
        const creditsBefore = profileBefore?.data?.profile?.carbon_credits ?? g.selfState?.carbon_credits ?? 0;
        const idemKey = `harness-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
        const buyRes = await net.checkout({
          sku: "credits_pack_1000", idem_key: idemKey,
          payment_method: "sandbox_card", card_number: "4242424242424242",
        }).catch((e) => ({ ok: false, error: String(e) }));
        out.checkoutOk = Boolean(buyRes?.ok);
        out.creditsGranted = buyRes?.data?.credits_granted ?? 0;

        // 2. Idempotency replay: same idem_key → balance unchanged.
        const profileAfter = await net.getProfile().catch(() => null);
        const creditsAfter = profileAfter?.data?.profile?.carbon_credits ?? creditsBefore;
        const replayRes = await net.checkout({
          sku: "credits_pack_1000", idem_key: idemKey,
          payment_method: "sandbox_card", card_number: "4242424242424242",
        }).catch(() => null);
        const profileAfterReplay = await net.getProfile().catch(() => null);
        const creditsAfterReplay = profileAfterReplay?.data?.profile?.carbon_credits ?? creditsAfter;
        out.idempotentReplay = creditsAfterReplay === creditsAfter;
        out.walletBefore = creditsBefore;
        out.walletAfter = creditsAfter;
        out.walletAfterReplay = creditsAfterReplay;

        // 3. Declined card 4000...0002 → rejected, wallet unchanged.
        const declineRes = await net.checkout({
          sku: "credits_pack_1000", idem_key: `${idemKey}-decline`,
          payment_method: "sandbox_card", card_number: "4000000000000002",
        }).catch(() => null);
        out.declinedCardRejected = Boolean(declineRes && declineRes.ok === false);

        // 4. Place a bounty on a rival bot from the leaderboard DOM flow.
        // Success is visible as: selfState.active_bounty set, a bounty
        // sound_cue, or an entry in the #bounty-list (fed by radar msgs).
        const bountyBtn = document.querySelector("#leaderboard-list .btn-bounty");
        let bountyPlaced = false;
        if (bountyBtn) {
          const soundCuesBefore = T.eventsByType["sound_cue"] || 0;
          bountyBtn.click();
          await new Promise((r) => setTimeout(r, 700));
          const bountyListEntries = document.querySelectorAll("#bounty-list li, #bounty-list > *").length;
          bountyPlaced = Boolean(
            g.selfState?.active_bounty ||
            (T.audioEvents["bounty"] || 0) > 0 ||
            bountyListEntries > 0
          );
        }
        out.bountyPlaced = bountyPlaced;
        out.bountyButtonMissing = !bountyBtn;
        out.skipped = false;
        return out;
      });
    }

    // =================================================================
    // STAGE (f): HUD Audit at 1280x720 + 1024x768 (+ evolution shot in deep)
    // =================================================================
    const auditHud = () =>
      page.evaluate(() => {
        const selectors = [
          ".bars",
          "#controls-guide",
          ".health-bars",
          "#inventory-container",
          "#side-box-container",
          "#leaderboard-panel",
          "#minimap-container",
          "#menu-button",
          "#account-badge",
          // Living-world HUD trio — 05 §0 C9 (12-element mandate): zero
          // overlap must hold at 1280x720 AND 1024x768.
          "#combo-badge",
          "#relic-slot",
          "#discovery-toast",
        ];
        // The trio idles hidden (display:none / visibility:hidden / opacity 0)
        // so a naive visibility guard would skip them and the C9 audit would
        // be vacuous. They keep a fixed reserved geometry, so each is measured
        // by briefly lifting the `hidden`/`veiled` classes inside this
        // synchronous task and restoring them before the loop moves on — no
        // repaint ever happens, so the intentionally-hidden state can never
        // produce a false positive (the reserved box equals the visible box).
        const transientSelectors = new Set(["#combo-badge", "#relic-slot", "#discovery-toast"]);
        const boxes = [];
        for (const sel of selectors) {
          const el = document.querySelector(sel);
          if (!el) continue;
          const transient = transientSelectors.has(sel);
          const savedClassName = transient ? el.className : null;
          if (transient) el.classList.remove("hidden", "veiled");
          const style = getComputedStyle(el);
          const display = style.display;
          const visuallyHidden =
            display === "none" || style.visibility === "hidden" || Number(style.opacity) === 0;
          const r = el.getBoundingClientRect();
          if (transient && savedClassName !== null) el.className = savedClassName;
          // Non-transient panels: audit only while actually visible.
          if (!transient && visuallyHidden) continue;
          // Transient trio: a still-display:none box means the lift failed —
          // nothing measurable, skip rather than report a zero box.
          if (transient && display === "none") continue;
          if (r.width > 0 && r.height > 0) {
            boxes.push({ sel, left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height });
          }
        }
        const overlaps = [];
        for (let i = 0; i < boxes.length; i++) {
          for (let j = i + 1; j < boxes.length; j++) {
            const a = boxes[i];
            const b = boxes[j];
            const ix = Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left));
            const iy = Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
            if (ix * iy > 16) {
              overlaps.push({
                panelA: a.sel,
                panelB: b.sel,
                overlapPx2: Math.round(ix * iy),
                overlapRect: `${Math.round(ix)}x${Math.round(iy)}`,
              });
            }
          }
        }

        const guideControls = document.querySelector("#controls-guide .guide-controls");
        const guideControlsClipped = guideControls
          ? guideControls.scrollWidth > guideControls.clientWidth + 2
          : false;
        const lbPanel = document.getElementById("leaderboard-panel");
        const leaderboardClipped = lbPanel
          ? lbPanel.scrollHeight > lbPanel.clientHeight + 4
          : false;

        return { overlaps, boxes, guideControlsClipped, leaderboardClipped };
      });

    const hudLayoutAudit = await auditHud(); // 1280x720
    await page.setViewportSize({ width: 1024, height: 768 });
    await page.waitForTimeout(400);
    const hudLayoutAuditSecondary = await auditHud(); // 1024x768
    // Restore primary viewport for the modal stage.
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.waitForTimeout(300);

    const screenshots = [shot1, shot2];
    if (deep) screenshots.push(...filmstrip);

    // Stage 4: Store Modal + One-Click Google Sign-In (Sandbox) + sandbox card checkout
    const modalTelemetry = await page.evaluate(async () => {
      const g = window.__GT2.game;
      const m = document.getElementById("store-modal");
      if (m && m.classList.contains("hidden")) {
        document.getElementById("menu-button")?.click();
      }
      await new Promise((r) => setTimeout(r, 150));
      const modalOpen = Boolean(m && !m.classList.contains("hidden"));
      const googleBtn = document.getElementById("btn-google-signin");
      googleBtn?.click();
      await new Promise((r) => setTimeout(r, 300));
      const badgeText = document.getElementById("account-badge")?.textContent || "";
      const googleSignedIn = badgeText.includes("[GOOGLE]") || badgeText.includes("[👑 FOUNDER]");
      return { modalOpen, googleSignedIn, badgeText, selectedSlotBeforeModal: g.selectedSlot };
    });
    const shot3 = path.join(OUT_DIR, "03-modal-store.png");
    await page.screenshot({ path: shot3 });
    screenshots.push(shot3);

    // Deep-only: evolution prompt informational check (level 5 gate is a long grind;
    // no server cheat exists, so this is best-effort informational, never blocking).
    let evolutionTelemetry = { skipped: true };
    if (deep) {
      evolutionTelemetry = await page.evaluate(() => {
        const evo = document.getElementById("evolution-modal");
        return {
          promptShown: Boolean(evo && !evo.classList.contains("hidden")),
          level: window.__GT2.game.selfState?.level ?? 1,
          informationalOnly: true,
        };
      });
      const evoShot = path.join(OUT_DIR, "06-evolution.png");
      await page.screenshot({ path: evoShot });
      screenshots.push(evoShot);
    }

    // Final experience stats after all stages.
    const experience = await page.evaluate(() => window.__GT2.telemetry.stats());

    // Session-wide bot progression: compare the current live leaderboard
    // (HUD DOM) against the baseline stashed in stage (a) at session start.
    // This is the same player-name match and self-row exclusion as stage (a),
    // but spans the entire session — a much stronger AI-progression signal
    // than the early 8s window alone.
    const endOfSessionBotTelemetry = await page.evaluate(() => {
      const rows = Array.from(document.querySelectorAll("#leaderboard-list li"))
        .filter((li) => !li.classList.contains("self"))
        .map((li) => {
          const spans = li.querySelectorAll("span");
          return {
            name: (spans[1]?.textContent || "").trim(),
            score: Number((spans[spans.length - 1]?.textContent || "").trim()) || 0,
          };
        })
        .filter((r) => r.name);
      const baseline = window.__GT2.__harnessLbBaseline || [];
      const ma = new Map();
      for (const r of baseline) if (!ma.has(r.name)) ma.set(r.name, r.score);
      let sessionBotEcoScoreDelta = 0;
      for (const r of rows) if (ma.has(r.name)) sessionBotEcoScoreDelta += Math.max(0, r.score - ma.get(r.name));
      return {
        rows,
        baselineRows: baseline,
        sessionBotEcoScoreDelta,
      };
    });
    // `botEcoScoreDelta` fed into the scorecard/telemetry is the session-wide
    // value when available (falling back to the early window).
    const a = climateAndAiTelemetry;
    const botEcoScoreSession =
      typeof endOfSessionBotTelemetry.sessionBotEcoScoreDelta === "number" &&
      (endOfSessionBotTelemetry.baselineRows?.length ?? 0) > 0
        ? endOfSessionBotTelemetry.sessionBotEcoScoreDelta
        : a.botEcoScoreDelta;
    // Early-window delta stays available under its own name in the report.
    const climateAndAiTelemetryOut = {
      ...a,
      botEcoScoreSessionDelta: botEcoScoreSession,
    };

    // -----------------------------------------------------------------
    // Issue assembly (flat issues[] — commit gate reads it unchanged)
    // -----------------------------------------------------------------
    const sourceAudit = inspectSourceInvariants();
    const runtimeIssues = [...sourceAudit.issues];

    // Stage (a) — climate & AI pacing
    const carbonInBounds =
      a.carbonStart != null && a.carbonStart >= 0 && a.carbonStart <= 1000 &&
      a.carbonEnd != null && a.carbonEnd >= 0 && a.carbonEnd <= 1000;
    const tempMoved = a.tempStart != null && a.tempEnd != null && Math.abs(a.tempEnd - a.tempStart) > 0;
    if (!carbonInBounds) {
      runtimeIssues.push(
        `[AI_DEAD] Global carbon meter out of bounds or static: start=${a.carbonStart} end=${a.carbonEnd} (expected 0..=1000 with live simulation).`
      );
    }
    if (!tempMoved) {
      runtimeIssues.push(
        `[AI_DEAD] Global temperature is static at ${a.tempEnd}°C over a ~25s window — the climate/ecosystem simulation loop appears stalled.`
      );
    }
    if (
      botEcoScoreSession <= 0 &&
      a.earlyWindowBotEcoScoreDelta <= 0 &&
      a.leaderboardChanged === false
    ) {
      runtimeIssues.push(
        `[AI_DEAD] Zero bot eco-score/leaderboard progression across the session (session delta=${botEcoScoreSession}, early 8s window delta=${a.earlyWindowBotEcoScoreDelta}) while ≥20 AI bots should be playing (${a.leaderboardRows} leaderboard rows observed) — rival Sprout AI is dead or idle.`
      );
    }
    if (a.killFeedEvents === 0 && (a.lumberjacksSeen ?? 0) > 0) {
      runtimeIssues.push(
        `[AI_DEAD] Zero kill_feed events in ~33s of live play while ${a.lumberjacksSeen} lumberjack(s) were active — the AI ecosystem (Lumberjacks vs Sprouts) is not fighting.`
      );
    }

    // Stage (b) — movement & frame pacing
    if (movementTelemetry.postStopSlidebackPx > 6.0) {
      runtimeIssues.push(
        `[FEEL_FAIL] Post-stop rubber-band slideback is ${movementTelemetry.postStopSlidebackPx}px (threshold <= 6.0px).`
      );
    }
    if (movementTelemetry.maxServerClientGapPx > 45.0) {
      runtimeIssues.push(
        `[FEEL_FAIL] Max client/server position divergence during 1.2s walk is ${movementTelemetry.maxServerClientGapPx}px (threshold <= 45.0px).`
      );
    }
    const walkLow = 180 * 0.6, walkHigh = 180 * 1.6;
    if (
      movementTelemetry.serverWalkPxPerSec < walkLow ||
      movementTelemetry.serverWalkPxPerSec > walkHigh
    ) {
      runtimeIssues.push(
        `[NETCODE_BUG] Server walk speed is ${movementTelemetry.serverWalkPxPerSec}px/s (expected ~180px/s from WALK_SPEED).`
      );
    }
    const sprintLow = 320 * 0.6, sprintHigh = 320 * 1.6;
    if (
      movementTelemetry.sprintServerPxPerSec < sprintLow ||
      movementTelemetry.sprintServerPxPerSec > sprintHigh
    ) {
      runtimeIssues.push(
        `[NETCODE_BUG] Server sprint speed is ${movementTelemetry.sprintServerPxPerSec}px/s (expected ~320px/s from SPRINT_SPEED).`
      );
    }
    if (framePacing.avgFps < 45) {
      runtimeIssues.push(
        `[JANK] Average frame rate is ${framePacing.avgFps} fps (threshold >= 45 fps; target 60).`
      );
    }
    if (framePacing.p95FrameMs > 50) {
      runtimeIssues.push(
        `[JANK] p95 frame time is ${framePacing.p95FrameMs}ms (threshold <= 50ms).`
      );
    }
    if (framePacing.jankFramesOver33ms > 5 && framePacing.avgFps < 50) {
      runtimeIssues.push(
        `[JANK] ${framePacing.jankFramesOver33ms} frames exceeded 33ms during the movement window (visible stutter).`
      );
    }
    const snapHz = framePacing.snapshotHz;
    if (snapHz > 0 && (snapHz < 27 || snapHz > 33)) {
      runtimeIssues.push(
        `[NETCODE_BUG] Snapshot cadence is ${snapHz}/s (expected 30 ±3) — server or network loop drift.`
      );
    }
    const ackP95 = framePacing.ackLatencyP95Ms;
    if (ackP95 > 0 && ackP95 > 250) {
      runtimeIssues.push(
        `[FEEL_FAIL] Input→ack p95 latency is ${ackP95}ms (threshold <= 250ms) — controls feel laggy.`
      );
    }

    // Stage (c) — building & resources
    if (!interactionTelemetry.hotbarSelectedImmediately || !interactionTelemetry.hotbarStayedSelectedAfter250ms) {
      runtimeIssues.push(`[UI_FAIL] Hotbar slot click selection failed or flickered off within 250ms.`);
    }
    if (!interactionTelemetry.escapeCanceledBuildWithoutOpeningModal) {
      runtimeIssues.push(
        `[UX_BUG] Pressing Escape while a hotbar build slot is selected opened #store-modal instead of canceling Build Mode!`
      );
    }
    if (!interactionTelemetry.saplingPlaced) {
      runtimeIssues.push(`[GAMEPLAY_FAIL] Placing a sapling from Slot 1 did not deduct wood or spawn a sapling.`);
    }
    if (!interactionTelemetry.policeStationBuilt) {
      runtimeIssues.push(`[GAMEPLAY_FAIL] Placing a Police Station from Slot 2 via canvas click did not spawn a PoliceStation entity.`);
    }
    if (!interactionTelemetry.autoDeselectedAfterMajorBuild) {
      runtimeIssues.push(
        `[UX_BUG] Placing a major building (Slot 2 Police Station / Slot 3 Solar Panel / Slot 5 Turret) left the player stuck in Build Mode instead of auto-returning to Chop/Combat mode!`
      );
    }
    if (!interactionTelemetry.chopTested || interactionTelemetry.xpDeltaOnChop <= 0 || interactionTelemetry.woodDeltaOnChop <= 0) {
      runtimeIssues.push(
        `[GAMEPLAY_FAIL] Chopping a nearby Tree did not grant immediate Wood (delta=${interactionTelemetry.woodDeltaOnChop}) and XP (delta=${interactionTelemetry.xpDeltaOnChop})! (${interactionTelemetry.chopDebug})`
      );
    }
    if (!interactionTelemetry.abilityTriggered) {
      runtimeIssues.push(`[GAMEPLAY_FAIL] Pressing Space did not trigger the class ability or start ability cooldown.`);
    }
    if (!interactionTelemetry.pipBought) {
      runtimeIssues.push(`[UI_FAIL] Clicking a Grove tech pip in #side-box-container did not purchase the upgrade.`);
    }
    if (interactionTelemetry.chopTested && interactionTelemetry.woodFeedbackTexts === 0) {
      runtimeIssues.push(
        `[EXPERIENCE_GAP] Resource gain is silent: no "+wood" floating text fired while chopping granted wood — feedback loop missing.`
      );
    }
    if (interactionTelemetry.timeToFirstResourceGainMs != null && interactionTelemetry.timeToFirstResourceGainMs > 30000) {
      runtimeIssues.push(
        `[EXPERIENCE_GAP] First resource gain took ${interactionTelemetry.timeToFirstResourceGainMs}ms from spawn (>30s) — spawn placement starves early progression.`
      );
    }

    // Stage (d) — combat & AI juice (deep only)
    const d = combatAndAiTelemetry;
    if (deep && !d.skipped) {
      if (d.engageAttempted && !d.engaged) {
        runtimeIssues.push(
          `[AI_DEAD] No Lumberjack entered the viewport within 20s in deep mode — wave director is not spawning hostiles near players.`
        );
      }
      // Damage evidence: any ONE of these proves the player's attacks landed —
      // HP decreased on a live entity, or the entity was killed/despawned after
      // the fight. A killed Lumberjack is removed from the snapshot
      // (trackHp() -> 0/null), so a full kill can leave
      // `lumberjackHpDecreased` false while damage was clearly dealt.
      const damageConfirmed =
        d.playerDamageDealt === true ||
        d.lumberjackHpDecreased === true ||
        d.lumberjackRemovedAfterDamage === true;
      if (d.engaged && !damageConfirmed) {
        runtimeIssues.push(
          `[GAMEPLAY_FAIL] Player attack on a live Lumberjack dealt no damage over a 20s hold-to-attack window (hpDecreased=${d.lumberjackHpDecreased}, removedAfterDamage=${d.lumberjackRemovedAfterDamage}, damageFeedbackTexts=${d.damageFeedbackTexts ?? 0}).`
        );
      }
      // Damage feedback telemetry (own experience-gap check, independent of
      // the authoritative damage confirmation above).
      if (d.engaged && damageConfirmed && (d.damageFeedbackTexts ?? 0) === 0) {
        runtimeIssues.push(
          `[EXPERIENCE_GAP] Combat damage was dealt but zero floating damage texts fired — hit feedback is silent.`
        );
      }
      // Sponge pacing only when damage was confirmed but the entity survived.
      if (d.lumberjackRemovedAfterDamage === false && damageConfirmed) {
        runtimeIssues.push(
          `[AI_DEAD] Damaged Lumberjack HP went down but the entity was never removed/killed within 20s (sponge combat pacing).`
        );
      }
      if (d.lumberjackRemovedAfterDamage === true && d.waveRefilled === false) {
        runtimeIssues.push(
          `[SIM_BUG] Lumberjack was killed but the wave never refilled within 10s — WaveDirector observe_count(-1) starvation.`
        );
      }
      if (d.engaged && d.officerOrProjectileSeen === false) {
        runtimeIssues.push(
          `[AI_DEAD] No PoliceOfficer or projectile entities appeared despite PoliceStation + Turret being built and hostiles engaged — LAW-branch AI is inert.`
        );
      }
      const cues = Object.values(experience.audioEvents || {}).reduce((x, y) => x + y, 0);
      if (cues === 0 && (experience.audioDropped ?? 0) === 0) {
        runtimeIssues.push(
          `[AUDIO_SILENT] Zero audio cues fired and zero drops recorded during live combat — the audio engine never received or attempted a cue.`
        );
      }
      if ((experience.particlesSpawned ?? 0) === 0 || (experience.floatingTextsSpawned ?? 0) === 0) {
        runtimeIssues.push(
          `[EXPERIENCE_GAP] Juice is silent during verified combat/building: particles=${experience.particlesSpawned}, floating texts=${experience.floatingTextsSpawned}, shakes=${experience.shakes}.`
        );
      }
    }

    // Stage (e) — economy & store (deep only)
    const e = economyTelemetry;
    if (deep && !e.skipped) {
      if (!e.checkoutOk) {
        runtimeIssues.push(`[STORE_FAIL] Sandbox checkout (card 4242...) failed: ${JSON.stringify(e.checkoutError ?? "no error detail")}`);
      }
      if (e.checkoutOk && !e.idempotentReplay) {
        runtimeIssues.push(
          `[STORE_FAIL] Idempotency replay failed: replaying the same idem_key changed the wallet (${e.walletAfter} -> ${e.walletAfterReplay}) — double-credit bug.`
        );
      }
      if (e.declinedCardRejected === false) {
        runtimeIssues.push(`[STORE_FAIL] Declined test card 4000...0002 was not rejected by sandbox checkout.`);
      }
    }

    // Stage (f) — HUD audits (both viewports)
    const pushHudIssues = (audit, vpLabel) => {
      if (audit.guideControlsClipped) {
        runtimeIssues.push(
          `[HUD_CLIP] \`#controls-guide .guide-controls\` text is horizontally clipped/truncated with ellipsis at ${vpLabel}!`
        );
      }
      if (audit.leaderboardClipped) {
        runtimeIssues.push(
          `[HUD_CLIP] \`#leaderboard-panel\` content overflows vertically (cutting off leaderboard rows and hiding #bounty-list) at ${vpLabel}!`
        );
      }
      for (const ov of audit.overlaps) {
        runtimeIssues.push(
          `[HUD_OVERLAP] HUD panel \`${ov.panelA}\` collides with \`${ov.panelB}\` by ${ov.overlapRect} (${ov.overlapPx2} px²) at ${vpLabel}!`
        );
      }
    };
    pushHudIssues(hudLayoutAudit, "1280x720");
    pushHudIssues(hudLayoutAuditSecondary, "1024x768");

    if (consoleErrors.length > 0) {
      runtimeIssues.push(`[BROWSER_ERROR] Console/Page errors: ${consoleErrors.join(" | ")}`);
    }
    if (failedAssets.length > 0) {
      runtimeIssues.push(`[ASSET_404] Failed HTTP requests: ${failedAssets.join(", ")}`);
    }
    if (!modalTelemetry.modalOpen || !modalTelemetry.googleSignedIn) {
      runtimeIssues.push(
        `[AUTH_FAIL] Store modal open (${modalTelemetry.modalOpen}) or One-Click Google Sign-In (${modalTelemetry.googleSignedIn}) failed.`
      );
    }

    // -----------------------------------------------------------------
    // Stage records + experience scorecard
    // -----------------------------------------------------------------
    const stagePass = (name, failed, modeTag) =>
      stages.push({ stage: name, pass: !failed, mode: modeTag, metrics: {} });
    const aiFailed = runtimeIssues.some((i) => i.startsWith("[AI_DEAD]"));
    const movementFailed = runtimeIssues.some(
      (i) => i.startsWith("[JANK]") || i.startsWith("[FEEL_FAIL]") || i.startsWith("[NETCODE_BUG]")
    );
    const buildFailed = runtimeIssues.some(
      (i) => i.startsWith("[GAMEPLAY_FAIL]") || i.startsWith("[UI_FAIL]") || i.startsWith("[UX_BUG]")
    );
    const combatFailed = runtimeIssues.some(
      (i) =>
        i.startsWith("[GAMEPLAY_FAIL]") ||
        i.startsWith("[EXPERIENCE_GAP]") ||
        i.startsWith("[AUDIO_SILENT]") ||
        i.startsWith("[STORE_FAIL]")
    );
    const hudFailed = runtimeIssues.some(
      (i) => i.startsWith("[HUD_OVERLAP]") || i.startsWith("[HUD_CLIP]")
    );
    stagePass("a-spawn-pacing", aiFailed, "always");
    stagePass("b-movement-frame-pacing", movementFailed, "always");
    stagePass("c-building-resources", buildFailed, "always");
    stagePass("d-combat-ai-juice", deep ? combatFailed : false, deep ? "deep" : "skipped");
    stagePass("e-economy-store", deep ? runtimeIssues.some((i) => i.startsWith("[STORE_FAIL]")) : false, deep ? "deep" : "skipped");
    stagePass("f-hud-audit", hudFailed, "dual-viewport");

    const sessionSecs = Math.round((Date.now() - spawnT0) / 1000);
    const experienceScorecard = buildExperienceScorecard(
      experience,
      {
        botEcoScoreDelta: botEcoScoreSession,
        killFeedEvents: a.killFeedEvents,
      },
      sessionSecs,
      deep
    );

    // Frame pacing block for the report (requirement 1 shape).
    const framePacingBlock = {
      avgFps: experience.avgFps,
      p95FrameMs: experience.p95FrameMs,
      maxFrameMs: experience.maxFrameMs,
      jankFramesOver33ms: experience.jankFramesOver33ms,
      snapshotHz: experience.snapshotHz,
      ackLatencyP95Ms: experience.ackLatencyP95Ms,
      sessionSecs: experience.sessionSecs,
    };

    const pacingTelemetryOut = {
      ...pacingTelemetry,
      timeToFirstResourceGainMs: interactionTelemetry.timeToFirstResourceGainMs,
    };

    const combatAndAiTelemetryOut = {
      ...combatAndAiTelemetry,
      aiEcosystem: {
        botEcoScoreDelta: botEcoScoreSession,
        earlyWindowBotEcoScoreDelta: a.earlyWindowBotEcoScoreDelta,
        killFeedEvents: a.killFeedEvents,
        leaderboardRows: a.leaderboardRows,
        leaderboardChanged: a.leaderboardChanged,
        baselineRows: endOfSessionBotTelemetry.baselineRows,
        endRows: endOfSessionBotTelemetry.rows,
      },
      climate: {
        carbonStart: a.carbonStart,
        carbonEnd: a.carbonEnd,
        tempStart: a.tempStart,
        tempEnd: a.tempEnd,
        activeEvents: [...new Set(a.climateSamples.map((s) => s.active_event).filter(Boolean))],
      },
      juice: {
        particlesSpawned: experience.particlesSpawned,
        floatingTextsSpawned: experience.floatingTextsSpawned,
        shakes: experience.shakes,
      },
    };

    const report = {
      ok: runtimeIssues.length === 0,
      mode,
      timestamp: new Date().toISOString(),
      sessionSecs,
      ephemeralServer: {
        url: baseUrl,
        sqlitePath: dbPath,
      },
      screenshots,
      filmstrip,
      viewport: [
        { w: 1280, h: 720, overlaps: hudLayoutAudit.overlaps, guideControlsClipped: hudLayoutAudit.guideControlsClipped, leaderboardClipped: hudLayoutAudit.leaderboardClipped },
        { w: 1024, h: 768, overlaps: hudLayoutAuditSecondary.overlaps, guideControlsClipped: hudLayoutAuditSecondary.guideControlsClipped, leaderboardClipped: hudLayoutAuditSecondary.leaderboardClipped },
      ],
      stages,
      experience,
      framePacing: framePacingBlock,
      pacingTelemetry: pacingTelemetryOut,
      climateAndAiTelemetry: climateAndAiTelemetryOut,
      movementTelemetry,
      interactionTelemetry: {
        ...interactionTelemetry,
        ...modalTelemetry,
      },
      combatAndAiTelemetry: combatAndAiTelemetryOut,
      economyTelemetry,
      evolutionTelemetry,
      experienceScorecard,
      hudOverlaps: hudLayoutAudit.overlaps,
      guideControlsClipped: hudLayoutAudit.guideControlsClipped,
      sourceChecks: sourceAudit.checks,
      consoleErrors,
      failedAssets,
      issues: runtimeIssues,
    };

    fs.writeFileSync(REPORT_PATH, JSON.stringify(report, null, 2));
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
// CLI entrypoint: `node scripts/playtest-harness.mjs [--skip-build] [--mode=standard|deep]`
// Prints the JSON report to stdout and exits 0 (pass) / 1 (fail) / 2 (infra).
// ---------------------------------------------------------------------------

// Exit only after stdout has fully flushed so large JSON reports piped to
// another process are never truncated (a bare process.exit can drop buffered
// writes). Also handles EPIPE so piped-stdout teardown cannot crash the CLI.
let exitCode = 0;
let exited = false;
const exitAfterDrain = (code) => {
  if (exited) return;
  exited = true;
  process.exitCode = code;
  process.stdout.write("", () => process.exit(code));
  setTimeout(() => process.exit(code), 2000).unref(); // flush-stall safety net
};
process.stdout.on("error", (err) => {
  if (err && err.code === "EPIPE") exitAfterDrain(exitCode);
});

const isDirectRun =
  process.argv[1] && path.resolve(process.argv[1]) === __filename;

if (isDirectRun) {
  const opts = parseArgs(process.argv.slice(2));
  let report;
  try {
    report = await runPlaytest(opts);
  } catch (err) {
    // Infra failure (port, build, playwright, chromium, server exit...).
    const errReport = {
      ok: false,
      mode: opts.mode,
      stage: "harness_infra",
      error: String(err && err.stack ? err.stack : err),
    };
    try {
      fs.mkdirSync(path.dirname(REPORT_PATH), { recursive: true });
      fs.writeFileSync(REPORT_PATH, JSON.stringify(errReport, null, 2));
    } catch {
      // best-effort persistence
    }
    console.error(`[playtest-harness] infra failure: ${errReport.error}`);
    process.stdout.write(JSON.stringify(errReport, null, 2) + "\n", () => exitAfterDrain(2));
    report = null; // drain callback owns the exit; skip the report path
  }
  if (report) {
    const code = report.ok !== true ? 1 : 0;
    exitCode = code;
    process.stdout.write(JSON.stringify(report, null, 2) + "\n", () => {
      if (!report || report.ok !== true) {
        console.error(`[playtest-harness] FAILED (${report?.mode ?? opts.mode}): ${report?.issues?.length ?? 1} issue(s)`);
        if (Array.isArray(report?.issues) && report.issues.length > 0) {
          for (const issue of report.issues) console.error(`  - ${issue}`);
        }
      } else {
        console.error(`[playtest-harness] PASSED (${report.mode}) in ${report.sessionSecs ?? "?"}s`);
      }
      exitAfterDrain(code);
    });
  }
}
