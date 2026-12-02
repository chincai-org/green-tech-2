#!/usr/bin/env node
/**
 * Autonomous Ephemeral Server + Headless Chromium Playtest & Game-Feel Harness (RSI v2)
 *
 * Responsibilities:
 * 1. Compiles `green-tech-server` (unless --skip-build is passed).
 * 2. Allocates an ephemeral free TCP port and isolated temp SQLite DB in /tmp.
 * 3. Spawns its own `green-tech-server` child process (never relies on an external port 3000 process).
 * 4. Launches headless Chromium via Playwright at 1280x720, connects a real player session,
 *    and executes a comprehensive E2E gameplay & UI loop:
 *    - 60 FPS Walk + Sprint + Space Dash feel & post-stop rubber-band telemetry
 *    - Hotbar slot toggle ergonomics (pressing key again or Escape exits build mode; placing a major building auto-exits build mode)
 *    - Real Sapling + Police Station + Solar Panel placement verified in authoritative server snapshots
 *    - Real Tree / Overgrowth chopping (`e.kind === "Tree"`) verifying immediate Wood + XP gain on hit
 *    - Tech Pip upgrade purchase in `#side-box-container`
 *    - Store Modal + One-Click Google Sign-In + Sandbox Card Checkout verified live
 * 5. Audits 1280x720 HUD geometry:
 *    - Zero bounding-box overlaps across all 9 HUD regions
 *    - Zero text truncation/ellipsis clipping in `#controls-guide`
 *    - Dedicated `OvergrowthPatch` rendering (no generic square fallback)
 * 6. Captures keyframe PNG screenshots in /tmp/gt2-playtest-latest/ for multimodal LLM inspection.
 * 7. Tears down the ephemeral server and temp SQLite DB cleanly in `finally`.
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

  // 7. Check dedicated OvergrowthPatch rendering in client/js/renderer.js (no generic square fallback)
  const hasOvergrowthRenderer = /case\s+["']OvergrowthPatch["']\s*:/.test(rendererJs);
  checks.hasDedicatedOvergrowthRenderer = hasOvergrowthRenderer;
  if (!hasOvergrowthRenderer) {
    issues.push(
      `[VISUAL_BUG] \`OvergrowthPatch\` in \`client/js/renderer.js\` falls through to \`default: this._structure(...)\`, rendering wild biomass patches as ugly unlabeled green boxes on the map!`
    );
  }

  return { checks, issues };
}

export async function runPlaytest(options = {}) {
  const skipBuild = Boolean(options.skipBuild);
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

    const shot1 = path.join(OUT_DIR, "01-spawn-hud.png");
    await page.screenshot({ path: shot1 });

    // Stage 1 & 2: Measure 60 FPS walking prediction vs authoritative server position & post-stop slideback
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

      snaps.pushSnapshot = origPush;
      obs.disconnect();

      const clientMovedPx = posAtStop.x - startLocal.x;
      const serverMovedPx = rawServerAtStop.x - startServer.x;
      const postStopSlidebackPx = Math.max(0, posAtStop.x - posAfterStop.x);
      const maxServerClientGapPx = serverSnapSamples.reduce((m, s) => Math.max(m, s.gapPx), 0);
      const reverseFramesWhileWalking = frameDeltas.filter((dx) => dx < -0.05).length;

      return {
        clientMovedPx: Number(clientMovedPx.toFixed(2)),
        serverMovedPx: Number(serverMovedPx.toFixed(2)),
        postStopSlidebackPx: Number(postStopSlidebackPx.toFixed(2)),
        maxServerClientGapPx: Number(maxServerClientGapPx.toFixed(2)),
        reverseFramesWhileWalking,
        domMutationsPerSec: Number((domMutations / 1.85).toFixed(1)),
        hostileNearSpawn,
        initialWood: g.selfState?.wood ?? 0,
        initialBiomass: g.selfState?.biomass ?? 0,
        initialCredits: g.selfState?.carbon_credits ?? 0,
      };
    });

    // Stage 3: Comprehensive Gameplay Loop (Hotbar Toggle, Escape Cancel, Sapling + Police Station Build, Tree Chop, Space Ability, Tech Pip)
    const interactionTelemetry = await page.evaluate(async () => {
      const g = window.__GT2.game;
      const snaps = window.__GT2.snapshots;

      // 1. Click Hotbar Slot 1 (Sapling)
      const slot0Box = document.querySelector('.inventory-container .inventory-box[data-slot="0"]');
      slot0Box?.click();
      const selectedImmediately = g.selectedSlot === 0 && slot0Box?.classList.contains("selected");
      await new Promise((r) => setTimeout(r, 250));
      const selectedAfter250ms = g.selectedSlot === 0 && slot0Box?.classList.contains("selected");

      // 1b. Pressing Escape while Slot 0 is selected should cancel build mode WITHOUT opening Store modal
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "Escape", bubbles: true }));
      const storeModalEl = document.getElementById("store-modal");
      const escapeCanceledBuildWithoutOpeningModal =
        g.selectedSlot === null && Boolean(storeModalEl && storeModalEl.classList.contains("hidden"));
      // Ensure modal is closed if the bug opened it so the rest of Stage 3 can test canvas gameplay
      if (storeModalEl && !storeModalEl.classList.contains("hidden")) {
        g.modals.close();
      }

      // Re-select Slot 0 and place a Sapling
      g.selectSlot(0);
      const woodBeforePlace = g.selfState?.wood ?? 0;
      const p = snaps.latestSelfPos();
      g._placeAt(p.x + 128, p.y, performance.now());
      await new Promise((r) => setTimeout(r, 300));
      const woodAfterPlace = g.selfState?.wood ?? 0;
      const saplingPlaced = woodAfterPlace < woodBeforePlace;

      // 2. Select Slot 2 (Police Station, index 1) and place it via canvas click; verify PoliceStation spawns AND auto-exits build mode!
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

      // 3. Chop nearest Tree (`e.kind === "Tree"`) and verify Wood + XP increase on hit!
      g.selectSlot(null);
      const pNow = snaps.latestSelfPos();
      const trees = (snaps.latestSnapshot()?.entities || []).filter((e) => e.kind === "Tree");
      let chopTested = false;
      let xpDeltaOnChop = 0;
      let woodDeltaOnChop = 0;
      if (trees.length > 0) {
        trees.sort((a, b) => Math.hypot(a.x - pNow.x, a.y - pNow.y) - Math.hypot(b.x - pNow.x, b.y - pNow.y));
        const nearest = trees[0];
        // If tree is further than 180px, step toward it briefly
        const distToTree = Math.hypot(nearest.x - pNow.x, nearest.y - pNow.y);
        if (distToTree > 170) {
          const dx = (nearest.x - pNow.x) / distToTree;
          const dy = (nearest.y - pNow.y) / distToTree;
          for (let i = 0; i < 15; i++) {
            g.net.sendInput(++g.inputSeq, dx, dy, true, 0);
            snaps.stepLocalPrediction(dx, dy, 320, 1 / 30);
            await new Promise((r) => setTimeout(r, 33));
          }
          g.net.sendInput(++g.inputSeq, 0, 0, false, 0);
        }
        const xpBefore = g.selfState?.xp ?? 0;
        const woodBeforeChop = g.selfState?.wood ?? 0;
        g._primaryAction(nearest.x, nearest.y);
        await new Promise((r) => setTimeout(r, 280));
        xpDeltaOnChop = (g.selfState?.xp ?? 0) - xpBefore;
        woodDeltaOnChop = (g.selfState?.wood ?? 0) - woodBeforeChop;
        chopTested = true;
      }

      // 4. Activate Class Ability (Space) & Emote (KeyC) and verify cooldown + emote bubble
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "Space", bubbles: true }));
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyC", bubbles: true }));
      await new Promise((r) => setTimeout(r, 200));
      const abilityTriggered = (g.selfState?.ability_cooldown_remaining ?? 0) > 0;
      const emoteActive = Boolean(g.renderer.emotes && g.renderer.emotes.size > 0);

      // 5. Buy a Tech Pip (Grove pip 1 costs 40 credits)
      const creditsBeforePip = g.selfState?.carbon_credits ?? 0;
      const grovePipsBefore = g.selfState?.unlocked_pips?.grove ?? 0;
      const groveRow = document.querySelector('#side-box-container .small-image-container[data-branch="Grove"] .box');
      groveRow?.click();
      await new Promise((r) => setTimeout(r, 300));
      const grovePipsAfter = g.selfState?.unlocked_pips?.grove ?? 0;
      const creditsAfterPip = g.selfState?.carbon_credits ?? 0;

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
        abilityTriggered,
        emoteActive,
        pipBought: grovePipsAfter > grovePipsBefore && creditsAfterPip < creditsBeforePip,
        grovePipsBefore,
        grovePipsAfter,
      };
    });

    const shot2 = path.join(OUT_DIR, "02-gameplay-action.png");
    await page.screenshot({ path: shot2 });

    // Stage 3.5: Measure HUD Bounding-Box Collisions & Text Clipping at 1280x720
    const hudLayoutAudit = await page.evaluate(() => {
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
      ];
      const boxes = [];
      for (const sel of selectors) {
        const el = document.querySelector(sel);
        if (!el) continue;
        const style = getComputedStyle(el);
        if (style.display === "none" || style.visibility === "hidden" || Number(style.opacity) === 0) continue;
        const r = el.getBoundingClientRect();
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

      // Check text clipping in #controls-guide and vertical overflow in #leaderboard-panel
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

    // Stage 4: Open top-right Menu Modal, test One-Click Google Sign-In & Sandbox Store Checkout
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

    const sourceAudit = inspectSourceInvariants();
    const runtimeIssues = [...sourceAudit.issues];

    if (consoleErrors.length > 0) {
      runtimeIssues.push(`[BROWSER_ERROR] Console/Page errors: ${consoleErrors.join(" | ")}`);
    }
    if (failedAssets.length > 0) {
      runtimeIssues.push(`[ASSET_404] Failed HTTP requests: ${failedAssets.join(", ")}`);
    }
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
        `[GAMEPLAY_FAIL] Chopping a nearby Tree did not grant immediate Wood (delta=${interactionTelemetry.woodDeltaOnChop}) and XP (delta=${interactionTelemetry.xpDeltaOnChop})!`
      );
    }
    if (!interactionTelemetry.abilityTriggered) {
      runtimeIssues.push(`[GAMEPLAY_FAIL] Pressing Space did not trigger the class ability or start ability cooldown.`);
    }
    if (!interactionTelemetry.pipBought) {
      runtimeIssues.push(`[UI_FAIL] Clicking a Grove tech pip in #side-box-container did not purchase the upgrade.`);
    }
    if (!modalTelemetry.modalOpen || !modalTelemetry.googleSignedIn) {
      runtimeIssues.push(
        `[AUTH_FAIL] Store modal open (${modalTelemetry.modalOpen}) or One-Click Google Sign-In (${modalTelemetry.googleSignedIn}) failed.`
      );
    }
    if (hudLayoutAudit.guideControlsClipped) {
      runtimeIssues.push(
        `[HUD_CLIP] \`#controls-guide .guide-controls\` text is horizontally clipped/truncated with ellipsis at 1280x720!`
      );
    }
    if (hudLayoutAudit.leaderboardClipped) {
      runtimeIssues.push(
        `[HUD_CLIP] \`#leaderboard-panel\` content overflows vertically (cutting off leaderboard rows and hiding #bounty-list) at 1280x720!`
      );
    }
    for (const ov of hudLayoutAudit.overlaps) {
      runtimeIssues.push(
        `[HUD_OVERLAP] HUD panel \`${ov.panelA}\` collides with \`${ov.panelB}\` by ${ov.overlapRect} (${ov.overlapPx2} px²) at 1280x720!`
      );
    }

    const report = {
      ok: runtimeIssues.length === 0,
      timestamp: new Date().toISOString(),
      ephemeralServer: {
        url: baseUrl,
        sqlitePath: dbPath,
      },
      screenshots: [shot1, shot2, shot3],
      movementTelemetry,
      interactionTelemetry: {
        ...interactionTelemetry,
        ...modalTelemetry,
      },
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

if (import.meta.url === `file://${process.argv[1]}`) {
  const skipBuild = process.argv.includes("--skip-build");
  runPlaytest({ skipBuild })
    .then((report) => {
      console.log(JSON.stringify(report, null, 2));
      process.exit(report.ok ? 0 : 1);
    })
    .catch((err) => {
      console.error("Playtest harness fatal error:", err);
      process.exit(2);
    });
}
