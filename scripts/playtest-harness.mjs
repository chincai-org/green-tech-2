#!/usr/bin/env node
/**
 * Autonomous Ephemeral Server + Headless Chromium Playtest & Game-Feel Harness
 *
 * Responsibilities:
 * 1. Compiles `green-tech-server` (unless --skip-build is passed).
 * 2. Allocates an ephemeral free TCP port and isolated temp SQLite DB in /tmp.
 * 3. Spawns its own `green-tech-server` child process (never relies on an external port 3000 process).
 * 4. Launches headless Chromium via Playwright, connects a real player session,
 *    executes movement, chopping, hotbar selection, building, tech-pip upgrades, and modal checks.
 * 5. Measures quantitative 60 FPS game-feel metrics:
 *    - Walking client/server speed synchronization & post-stop rubber-band slideback
 *    - Hotbar click persistence (no mutual-deselect flicker) & tile placement
 *    - DOM mutation rate (catches 30Hz innerHTML rebuild thrashing)
 *    - Spawn crowding & DESIGN.md progression integrity (no free endgame shrine dump / 4x enemy swarm)
 *    - Simulation loop health (WaveDirector death decrement, A* path caching, edge-triggered EvolutionAvailable)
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
  const candidates = [
    "playwright-core",
    "playwright",
  ];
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

  // 1. Check WaveDirector decrement on lumberjack death
  const stepRs = fs.readFileSync(path.join(REPO_ROOT, "crates/sim/src/step.rs"), "utf8");
  const libRs = fs.readFileSync(path.join(REPO_ROOT, "crates/sim/src/lib.rs"), "utf8");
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

  // 3. Check 30Hz EvolutionAvailable spam in crates/server/src/ws.rs
  const wsRs = fs.readFileSync(path.join(REPO_ROOT, "crates/server/src/ws.rs"), "utf8");
  const mainJs = fs.readFileSync(path.join(REPO_ROOT, "client/js/main.js"), "utf8");
  const hudJs = fs.readFileSync(path.join(REPO_ROOT, "client/js/hud.js"), "utf8");
  const evoUnthrottledInWs =
    wsRs.includes("world.check_evolution_prompt(player_id)") &&
    !wsRs.includes("last_evo") &&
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
      "[BALANCE_BUG] `add_human_player` in `crates/sim/src/lib.rs` spawns a free endgame `TreeStage::GoldenEcoShrine` ('SANCTUARY CORE') at t=0, violating DESIGN.md progression (players should unlock GROVE Pip 3 to grow Golden Eco-Shrines, not get one free at spawn)."
    );
  }

  // 5. Check stacked Raid wave hack + inflated MIN_REGULAR_LUMBERJACKS
  const configRs = fs.readFileSync(path.join(REPO_ROOT, "crates/sim/src/config.rs"), "utf8");
  const minLjMatch = configRs.match(/MIN_REGULAR_LUMBERJACKS\s*:\s*\w+\s*=\s*(\d+)/);
  const minLj = minLjMatch ? Number(minLjMatch[1]) : 0;
  checks.minRegularLumberjacks = minLj;
  if (minLj > 16) {
    issues.push(
      `[BALANCE_BUG] \`MIN_REGULAR_LUMBERJACKS\` in \`crates/sim/src/config.rs\` is inflated to ${minLj} (DESIGN.md specifies 2..16 escalating over match time). Combined with interior spawns and 20s raid waves, players are swarmed prematurely.`
    );
  }

  // 6. Check WALK_SPEED parity between crates/sim/src/config.rs and client/js/main.js
  const simWalkMatch = configRs.match(/WALK_SPEED\s*:\s*f32\s*=\s*([\d.]+)/);
  const clientWalkMatch = mainJs.match(/WALK_SPEED\s*=\s*([\d.]+)/);
  const simWalk = simWalkMatch ? Number(simWalkMatch[1]) : 180;
  const clientWalk = clientWalkMatch ? Number(clientWalkMatch[1]) : simWalk;
  checks.simWalkSpeed = simWalk;
  checks.clientWalkSpeed = clientWalk;
  checks.walkSpeedMatchesServer = Math.abs(simWalk - clientWalk) < 0.5;
  if (!checks.walkSpeedMatchesServer) {
    issues.push(
      `[NETCODE_BUG] Client \`WALK_SPEED\` (${clientWalk} in \`client/js/main.js\`) does not match server \`WALK_SPEED\` (${simWalk} in \`crates/sim/src/config.rs\`), causing chronic rubber-banding while walking.`
    );
  }

  return { checks, issues };
}

export async function runPlaytest(options = {}) {
  const skipBuild = Boolean(options.skipBuild);
  fs.mkdirSync(OUT_DIR, { recursive: true });
  fs.mkdirSync(path.dirname(REPORT_PATH), { recursive: true });

  // Step 1: Compile fresh server binary unless skipped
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

    // Wait for WebSocket join & initial snapshots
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

      // Observe DOM mutations over the whole probe
      let domMutations = 0;
      const obs = new MutationObserver((list) => {
        domMutations += list.length;
      });
      obs.observe(document.body, { childList: true, subtree: true });

      const startLocal = { ...snaps.localPos };
      const startServer = { ...(snaps.serverSelfPos || snaps.localPos) };

      // Walk in a clear direction (pick whichever axis has fewer nearby blockers)
      const snap0 = snaps.latestSnapshot();
      const entities0 = snap0?.entities || [];
      const selfId = snaps.selfEntityId;
      const hostileNearSpawn = entities0.filter(
        (e) =>
          e.id !== selfId &&
          ["RegularLumberjack", "ChainsawBrute", "BulldozerMech", "CeoPolluterBoss", "MegaLumberjack"].includes(e.kind) &&
          Math.hypot(e.x - startLocal.x, e.y - startLocal.y) < 750
      ).length;

      // Hold KeyD for 1200ms and record per-frame localPos vs latest snapshot's true server self entity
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

      // Wait 650ms standing still to measure post-stop rubber-band slideback
      await new Promise((r) => setTimeout(r, 650));
      const posAfterStop = { ...snaps.localPos };

      snaps.pushSnapshot = origPush;
      obs.disconnect();

      const clientMovedPx = posAtStop.x - startLocal.x;
      const serverMovedPx = rawServerAtStop.x - startServer.x;
      // Post-stop slideback: how far localPos moved backward (negative X) after releasing KeyD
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

    // Stage 3: Test Hotbar Slot Selection, Structure Placement & Tech Pip Purchase
    const interactionTelemetry = await page.evaluate(async () => {
      const g = window.__GT2.game;
      const snaps = window.__GT2.snapshots;

      // 1. Click Hotbar Slot 1 (Sapling)
      const slot0Box = document.querySelector('.inventory-container .inventory-box[data-slot="0"]');
      slot0Box?.click();
      const selectedImmediately = g.selectedSlot === 0 && slot0Box?.classList.contains("selected");
      await new Promise((r) => setTimeout(r, 250));
      const selectedAfter250ms = g.selectedSlot === 0 && slot0Box?.classList.contains("selected");

      // 2. Place a sapling 2 tiles away from player
      const woodBeforePlace = g.selfState?.wood ?? 0;
      const p = snaps.latestSelfPos();
      const targetWorldX = p.x + 128;
      const targetWorldY = p.y;
      g._placeAt(targetWorldX, targetWorldY, performance.now());
      await new Promise((r) => setTimeout(r, 350));
      const woodAfterPlace = g.selfState?.wood ?? 0;
      const saplingPlaced = woodAfterPlace < woodBeforePlace;

      // Deselect slot
      g.selectSlot(null);

      // 3. Chop nearest tree
      const snapNow = snaps.latestSnapshot();
      const trees = (snapNow?.entities || []).filter((e) =>
        ["Sapling", "YoungTree", "MatureTree", "AncientWorldTree"].includes(e.kind)
      );
      let chopTested = false;
      let xpDeltaOnChop = 0;
      if (trees.length > 0) {
        trees.sort((a, b) => Math.hypot(a.x - p.x, a.y - p.y) - Math.hypot(b.x - p.x, b.y - p.y));
        const nearest = trees[0];
        const xpBefore = g.selfState?.xp ?? 0;
        g._primaryAction(nearest.x, nearest.y);
        await new Promise((r) => setTimeout(r, 250));
        xpDeltaOnChop = (g.selfState?.xp ?? 0) - xpBefore;
        chopTested = true;
      }

      // 4. Buy a Tech Pip (Grove pip 1 costs 40 credits)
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
        saplingPlaced,
        woodBeforePlace,
        woodAfterPlace,
        chopTested,
        xpDeltaOnChop,
        pipBought: grovePipsAfter > grovePipsBefore && creditsAfterPip < creditsBeforePip,
        grovePipsBefore,
        grovePipsAfter,
      };
    });

    const shot2 = path.join(OUT_DIR, "02-gameplay-action.png");
    await page.screenshot({ path: shot2 });

    // Stage 3.5: Measure HUD Bounding-Box Collisions & Text Overflow at 1280x720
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
      return { overlaps, boxes };
    });

    // Stage 4: Open top-right Menu Modal & check Store/Account UI
    await page.click("#menu-button");
    await page.waitForTimeout(250);
    const modalOpen = await page.evaluate(() => {
      const m = document.getElementById("store-modal");
      return Boolean(m && !m.classList.contains("hidden"));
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
        `[FEEL_FAIL] Post-stop rubber-band slideback is ${movementTelemetry.postStopSlidebackPx}px (threshold <= 6.0px). Releasing movement keys visibly drags the player backward because client prediction speed or serverSelfPos reconciliation is desynced.`
      );
    }
    if (movementTelemetry.maxServerClientGapPx > 45.0) {
      runtimeIssues.push(
        `[FEEL_FAIL] Max client/server position divergence during 1.2s walk is ${movementTelemetry.maxServerClientGapPx}px (threshold <= 45.0px).`
      );
    }
    if (!interactionTelemetry.hotbarSelectedImmediately || !interactionTelemetry.hotbarStayedSelectedAfter250ms) {
      runtimeIssues.push(
        `[UI_FAIL] Hotbar slot click selection failed or flickered off within 250ms.`
      );
    }
    if (!interactionTelemetry.saplingPlaced) {
      runtimeIssues.push(
        `[GAMEPLAY_FAIL] Placing a sapling from Slot 1 did not deduct wood or spawn a sapling.`
      );
    }
    if (!interactionTelemetry.pipBought) {
      runtimeIssues.push(
        `[UI_FAIL] Clicking a Grove tech pip in #side-box-container did not purchase the upgrade.`
      );
    }
    if (!modalOpen) {
      runtimeIssues.push(`[UI_FAIL] Clicking #menu-button did not open #store-modal.`);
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
        modalOpen,
      },
      hudOverlaps: hudLayoutAudit.overlaps,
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
