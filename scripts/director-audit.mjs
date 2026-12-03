#!/usr/bin/env node
/**
 * Autonomous Dev-Director Audit Harness (Living-World / Secret-Quests layer).
 *
 * Drives the same self-contained ephemeral-server + headless-Chromium pattern
 * as `scripts/playtest-harness.mjs`, but instead of auditing emergent gameplay
 * it exercises the dev-only cheat endpoint `POST /api/dev/director` (enabled
 * with `GT2_DEV_TEST=1`) to force every branch of the 06 §Leshy-Quests layer:
 *
 *   shrines   — teleport_to_shrine + [F] commune -> quest dialogue -> complete
 *   npcs      — teleport_to_npc + [F] -> pilgrim_dialogue / watchman_challenge,
 *                then a second shrine blessing (DrownedBell) -> grove_resonance
 *   cryptids  — spawn_cryptid_near -> entity + canvas pixels + almanac event
 *   relics    — drop_relic_near -> pickup -> selfState.relic + #relic-slot
 *   hybrids   — set_level 15 + trigger_hybrid_offer -> accept -> transformed
 *   climate   — force_climate_event (AcidRain) -> climate.active_event + #temp
 *   combo     — set_combo Sss -> #combo-badge visible + HUD overlap audit
 *   almanac   — seed_almanac -> openTab("almanac") -> discovered/earned rows
 *
 * Custom scenarios: `--scenario path.json` with
 *   { name, commands, waitMs, assertSelectors, openTab }
 *
 * Report: `.pi/director-last-report.json` ({ ok, scenariosRun, passed,
 * failed, results, screenshots, issues, sessionSecs }); screenshots in
 * `--out-dir` (default /tmp/gt2-director-latest). Exit 0 pass / 1 fail / 2 infra.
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
const DEFAULT_OUT_DIR = "/tmp/gt2-director-latest";
const REPORT_PATH = path.join(REPO_ROOT, ".pi", "director-last-report.json");

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

function parseArgs(argv) {
  const opts = { scenario: "all", skipBuild: false, outDir: DEFAULT_OUT_DIR };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--skip-build") opts.skipBuild = true;
    else if (a === "--scenario" && argv[i + 1] != null) opts.scenario = argv[i + 1];
    else if (a.startsWith("--scenario=")) opts.scenario = a.slice("--scenario=".length);
    else if (a === "--out-dir" && argv[i + 1] != null) opts.outDir = argv[i + 1];
    else if (a.startsWith("--out-dir=")) opts.outDir = a.slice("--out-dir=".length);
  }
  return opts;
}

// ---------------------------------------------------------------------------
// Playwright / Chromium / server plumbing (same resolution as the harness)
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

/** POST JSON to the dev-director endpoint and return the parsed body.
 * Supported command types: teleport_to_shrine, teleport_to_npc,
 * spawn_cryptid_near, drop_relic_near, seed_strain_near, set_level, set_combo,
 * set_god_mode, force_climate_event, trigger_hybrid_offer, complete_quest; plus the
 * top-level seed_almanac book/trophy seeding object. `player_id` may be
 * omitted from any command — the server auto-resolves the latest human. */
async function callDirector(baseUrl, payload) {
  const res = await fetch(`${baseUrl}/api/dev/director`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(payload ?? {}),
  });
  const text = await res.text();
  let body = null;
  try {
    body = text ? JSON.parse(text) : null;
  } catch {
    body = { raw: text.slice(0, 500) };
  }
  return { status: res.status, ok: res.ok, body };
}

// ---------------------------------------------------------------------------
// HUD overlap audit — the same 12-selector bounding-box pattern the
// playtest harness uses at 1280x720 AND 1024x768.
// ---------------------------------------------------------------------------

const AUDIT_HUD_FN = () => {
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
    "#combo-badge",
    "#relic-slot",
    "#discovery-toast",
  ];
  // Living-world trio idles hidden; measure via a transient class lift with
  // no repaint (same trick as the playtest harness HUD audit).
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
    if (!transient && visuallyHidden) continue;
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
  return { overlaps };
};

// ---------------------------------------------------------------------------
// Built-in scenarios. Each: { name, run(ctx) -> { pass, checks, detail } }
// ctx = { page, baseUrl, callDirector, screenshot(name), issues }
// ---------------------------------------------------------------------------

/** Poll a page-side predicate up to `timeoutMs`. */
async function waitPage(page, exprFn, timeoutMs = 5000, pollMs = 100) {
  try {
    await page.waitForFunction(exprFn, null, { timeout: timeoutMs, polling: pollMs });
    return true;
  } catch {
    return false;
  }
}

/** Canvas non-blank check around the center region of the game canvas. */
const CANVAS_NON_BLANK_FN = () => {
  const c = document.getElementById("game-canvas");
  if (!c) return false;
  try {
    const ctx = c.getContext("2d");
    const w = Math.min(64, c.width);
    const h = Math.min(64, c.height);
    if (w < 8 || h < 8) return false;
    const data = ctx.getImageData(0, 0, w, h).data;
    for (let i = 3; i < data.length; i += 4) {
      if (data[i] !== 0) return true; // any non-transparent pixel
    }
    for (let i = 0; i < data.length; i += 4) {
      if (data[i] !== 0 || data[i + 1] !== 0 || data[i + 2] !== 0) return true;
    }
    return false;
  } catch {
    return false;
  }
};

const SCENARIOS = {
  // --- shrines: teleport -> commune -> dialogue -> complete -> blessing ----
  shrines: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "teleport_to_shrine", shrine: "AntlerGate" }],
    });
    checks.teleportOk = r1.ok;
    if (!r1.ok) issues.push(`[SHRINES] teleport_to_shrine rejected: HTTP ${r1.status}`);
    const shrineNear = await waitPage(
      page,
      () => window.__GT2?.game?._nearestQuestShrine?.() != null,
      6000
    );
    checks.nearestShrine = shrineNear;
    if (!shrineNear) issues.push("[SHRINES] `_nearestQuestShrine()` is null after teleport_to_shrine(AntlerGate)");
    // [F] commune (routed through the real key handler) then `_commune()` fallback.
    await page.keyboard.press("KeyF");
    await page.waitForTimeout(300);
    const communedViaKey = await page.evaluate(
      () => { const s = window.__GT2.game._nearestQuestShrine?.(); if (s == null) return false; window.__GT2.game._commune(); return true; }
    );
    checks.communeSent = communedViaKey || shrineNear;
    const dialogueVisible = await waitPage(
      page,
      () => { const b = document.getElementById('quest-dialogue-box'); return Boolean(b && !b.classList.contains('hidden')); },
      6000
    );
    checks.questDialogueVisible = dialogueVisible;
    if (!dialogueVisible) issues.push("[SHRINES] #quest-dialogue-box never became visible after commune");
    // Blessing bit (AntlerGate = 1 << 1 = 2).
    const r2 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "complete_quest", shrine: "AntlerGate" }],
    });
    checks.completeQuestOk = r2.ok;
    if (!r2.ok) issues.push(`[SHRINES] complete_quest rejected: HTTP ${r2.status}`);
    const questDone = await waitPage(
      page,
      () => (window.__GT2?.telemetry?.eventsByType?.['quest_completed'] ?? 0) > 0 || Boolean(document.getElementById('quest-completed-banner')),
      8000
    );
    checks.questCompleted = questDone;
    if (!questDone) issues.push("[SHRINES] no quest_completed event / #quest-completed-banner after complete_quest");
    const blessingBit = await page.evaluate(
      () => (window.__GT2?.game?.selfState?.blessings ?? 0) & 2
    );
    checks.blessingBitAntlerGate = Boolean(blessingBit);
    if (!blessingBit) issues.push("[SHRINES] AntlerGate blessing bit (blessings & 2) is not set in selfState");
    const shot = await screenshot("01-shrines.png");
    return { pass: checks.teleportOk && checks.nearestShrine && checks.questDialogueVisible && checks.questCompleted && checks.blessingBitAntlerGate, checks, screenshot: shot };
  },

  // --- npcs: teleport_to_npc + [F] for the Pilgrim & Watchman, then a -----
  // --- second shrine blessing (DrownedBell) -> grove_resonance (07 §4) ---
  npcs: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};

    // 1. Mossbound Pilgrim: teleport next to it, press [F], expect a
    //    pilgrim_dialogue event (owner-routed to this player, 07 §1.1).
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "teleport_to_npc", kind: "MossboundPilgrim" }],
    });
    checks.pilgrimTeleportOk = r1.ok;
    if (!r1.ok) issues.push(`[NPCS] teleport_to_npc(MossboundPilgrim) rejected: HTTP ${r1.status}`);
    // The entity must be in the live snapshot before [F] can target it.
    const pilgrimNear = await waitPage(
      page,
      () => (window.__GT2?.snapshots?.latestSnapshot()?.entities || []).some((e) => e.kind?.WorldNpc === "MossboundPilgrim"),
      6000
    );
    checks.pilgrimEntityInSnapshot = pilgrimNear;
    if (!pilgrimNear) issues.push("[NPCS] no WorldNpc(MossboundPilgrim) entity in snapshots after teleport_to_npc");
    // [F] commune through the real key handler. The Pilgrim starts
    // paused AT the DrownedBell shrine (07 §1.2), so when it is still
    // paused the shrine can win the "nearest commune target" tie and [F]
    // routes there instead — so, like the shrines scenario, follow the
    // keypress with a deterministic direct send to the Pilgrim's entity
    // (a no-op when the keypress already reached it: the shared 1 s
    // commune cooldown rejects the second send, the dialogue event is
    // already in flight).
    await page.keyboard.press("KeyF");
    await page.evaluate(() => {
      const snap = window.__GT2?.snapshots?.latestSnapshot();
      const pilgrim = (snap?.entities || []).find((e) => e.kind?.WorldNpc === "MossboundPilgrim");
      if (pilgrim) window.__GT2?.game?.net?.sendCommune?.(pilgrim.id);
    });
    const pilgrimDialogue = await waitPage(
      page,
      () => (window.__GT2?.telemetry?.eventsByType?.['pilgrim_dialogue'] ?? 0) > 0,
      6000
    );
    checks.pilgrimDialogueEvent = pilgrimDialogue;
    if (!pilgrimDialogue) issues.push("[NPCS] no pilgrim_dialogue event after [F] commune at the Mossbound Pilgrim");

    // 2. Hollowed Watchman: teleport next to the post, press [F], expect
    //    a watchman_challenge event (Dormant -> rouse, 07 §2.3).
    const r2 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "teleport_to_npc", kind: "HollowedWatchman" }],
    });
    checks.watchmanTeleportOk = r2.ok;
    if (!r2.ok) issues.push(`[NPCS] teleport_to_npc(HollowedWatchman) rejected: HTTP ${r2.status}`);
    const watchmanNear = await waitPage(
      page,
      () => (window.__GT2?.snapshots?.latestSnapshot()?.entities || []).some((e) => e.kind?.WorldNpc === "HollowedWatchman"),
      6000
    );
    checks.watchmanEntityInSnapshot = watchmanNear;
    if (!watchmanNear) issues.push("[NPCS] no WorldNpc(HollowedWatchman) entity in snapshots after teleport_to_npc");
    // The Pilgrim and the Watchman share the 30-tick (1 s) commune
    // cooldown — clear it before the second [F].
    await page.waitForTimeout(1200);
    // [F] through the real key handler (the Watchman post is isolated —
    // no shrine competes for the nearest target), then the same direct
    // send fallback for determinism.
    await page.keyboard.press("KeyF");
    await page.evaluate(() => {
      const snap = window.__GT2?.snapshots?.latestSnapshot();
      const watchman = (snap?.entities || []).find((e) => e.kind?.WorldNpc === "HollowedWatchman");
      if (watchman) window.__GT2?.game?.net?.sendCommune?.(watchman.id);
    });
    const watchmanChallenge = await waitPage(
      page,
      () => (window.__GT2?.telemetry?.eventsByType?.['watchman_challenge'] ?? 0) > 0,
      6000
    );
    checks.watchmanChallengeEvent = watchmanChallenge;
    if (!watchmanChallenge) issues.push("[NPCS] no watchman_challenge event after [F] commune at the Hollowed Watchman");

    // 3. Grove Resonance (07 §4): two full shrine blessings flip
    //    SelfHudState.grove_resonance on (per-snapshot; the 1 Hz scan
    //    announces it; the HUD mirror is #grove-resonance-pill). The
    //    scenario is self-contained: `complete_quest` is idempotent-safe
    //    only when the stage is < 3, so grant the first blessing (AntlerGate)
    //    only if this standalone run hasn't inherited it from `shrines`.
    const blessingsBefore = await page.evaluate(
      () => window.__GT2?.game?.selfState?.blessings ?? 0
    );
    if ((blessingsBefore & 2) === 0) {
      const rFirst = await callDirector(ctx.baseUrl, {
        commands: [{ type: "complete_quest", shrine: "AntlerGate" }],
      });
      if (!rFirst.ok) issues.push(`[NPCS] complete_quest(AntlerGate) rejected: HTTP ${rFirst.status}`);
      await waitPage(
        page,
        () => ((window.__GT2?.game?.selfState?.blessings ?? 0) & 2) !== 0,
        6000
      );
    }
    // The second shrine (DrownedBell) is the resonance edge.
    const r3 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "complete_quest", shrine: "DrownedBell" }],
    });
    checks.completeQuestOk = r3.ok;
    if (!r3.ok) issues.push(`[NPCS] complete_quest(DrownedBell) rejected: HTTP ${r3.status}`);
    const resonanceActive = await waitPage(
      page,
      () => window.__GT2?.game?.selfState?.grove_resonance === true,
      8000
    );
    checks.groveResonanceActive = resonanceActive;
    if (!resonanceActive) issues.push("[NPCS] selfState.grove_resonance never became true after the DrownedBell blessing");
    const blessingBit = await page.evaluate(
      () => (window.__GT2?.game?.selfState?.blessings ?? 0) & 1
    );
    checks.blessingBitDrownedBell = Boolean(blessingBit);
    if (!blessingBit) issues.push("[NPCS] DrownedBell blessing bit (blessings & 1) is not set in selfState");
    const pillVisible = await waitPage(
      page,
      () => { const p = document.getElementById('grove-resonance-pill'); return Boolean(p && !p.classList.contains('hidden') && p.offsetParent !== null); },
      5000
    );
    checks.resonancePillVisible = pillVisible;
    if (!pillVisible) issues.push("[NPCS] #grove-resonance-pill never became visible after grove resonance activated");

    const shot = await screenshot("01b-npcs.png");
    return {
      pass:
        checks.pilgrimTeleportOk && checks.pilgrimEntityInSnapshot && checks.pilgrimDialogueEvent &&
        checks.watchmanTeleportOk && checks.watchmanEntityInSnapshot && checks.watchmanChallengeEvent &&
        checks.completeQuestOk && checks.groveResonanceActive && checks.blessingBitDrownedBell &&
        checks.resonancePillVisible,
      checks,
      screenshot: shot,
    };
  },

  // --- cryptids: spawn near, entity in snapshot + pixels + events ----------
  cryptids: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const eventsBefore = await page.evaluate(
      () => (window.__GT2?.telemetry?.eventsByType?.['cryptid_event'] ?? 0) + (window.__GT2?.telemetry?.eventsByType?.['almanac_discovery'] ?? 0)
    );
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "spawn_cryptid_near", kind: "ZharPtitsa", radius_tiles: 1.0 }],
    });
    checks.spawnOk = r1.ok;
    if (!r1.ok) issues.push(`[CRYPTIDS] spawn_cryptid_near rejected: HTTP ${r1.status}`);
    // Wait up to 3s for a Cryptid entity in the live snapshot.
    const cryptidSeen = await waitPage(
      page,
      () => (window.__GT2?.snapshots?.latestSnapshot()?.entities || []).some((e) => e.kind?.Cryptid),
      3000,
      100
    );
    checks.cryptidEntityInSnapshot = cryptidSeen;
    if (!cryptidSeen) issues.push("[CRYPTIDS] no Cryptid entity in snapshots.latestSnapshot().entities within 3s");
    const canvasNonBlank = await page.evaluate(CANVAS_NON_BLANK_FN);
    checks.canvasNonBlank = canvasNonBlank;
    if (!canvasNonBlank) issues.push("[CRYPTIDS] game canvas pixels are blank while a Cryptid should be in view");
    // The sim's cryptid contact scan runs at 1 Hz, so wait up to 2500ms for a
    // cryptid_event / almanac_discovery telemetry count above eventsBefore.
    const cryptidOrAlmanacEvent = await page
      .waitForFunction(
        (b) =>
          (window.__GT2?.telemetry?.eventsByType?.['cryptid_event'] ?? 0) +
          (window.__GT2?.telemetry?.eventsByType?.['almanac_discovery'] ?? 0) >
          b,
        eventsBefore,
        { timeout: 2500 }
      )
      .then(() => true)
      .catch(() => false);
    checks.cryptidOrAlmanacEvent = cryptidOrAlmanacEvent;
    if (!cryptidOrAlmanacEvent) {
      issues.push("[CRYPTIDS] no cryptid_event / almanac_discovery telemetry after spawn_cryptid_near");
    }
    const shot = await screenshot("02-cryptids.png");
    return { pass: checks.spawnOk && checks.cryptidEntityInSnapshot && checks.cryptidOrAlmanacEvent, checks, screenshot: shot };
  },

  // --- relics: drop at the feet, pickup, HUD slot --------------------------
  relics: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "drop_relic_near", relic: "FirebirdFeather", radius_tiles: 0.2 }],
    });
    checks.dropOk = r1.ok;
    if (!r1.ok) issues.push(`[RELICS] drop_relic_near rejected: HTTP ${r1.status}`);
    const relicEquipped = await waitPage(
      page,
      () => window.__GT2?.game?.selfState?.relic === 'FirebirdFeather',
      8000
    );
    checks.relicEquipped = relicEquipped;
    if (!relicEquipped) issues.push("[RELICS] selfState.relic never became 'FirebirdFeather'");
    // #relic-slot idles at opacity:0 with no `hidden` class; the client's
    // own convention is the `.visible` class (opacity 1).
    const slotVisible = await waitPage(
      page,
      () => { const s = document.getElementById('relic-slot'); return Boolean(s && (s.classList.contains('visible') || Number(getComputedStyle(s).opacity) > 0.05)); },
      5000
    );
    checks.relicSlotVisible = slotVisible;
    if (!slotVisible) issues.push("[RELICS] #relic-slot never became visible");
    const shot = await screenshot("03-relics.png");
    return { pass: checks.dropOk && checks.relicEquipped && checks.relicSlotVisible, checks, screenshot: shot };
  },

  // --- hybrids: level 15 + offer -> accept -> transformed -------------------
  hybrids: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "set_level", level: 15 }],
    });
    checks.setLevelOk = r1.ok;
    if (!r1.ok) issues.push(`[HYBRIDS] set_level rejected: HTTP ${r1.status}`);
    await waitPage(page, () => (window.__GT2?.game?.selfState?.level ?? 0) >= 15, 5000);
    checks.level15 = await page.evaluate(() => (window.__GT2?.game?.selfState?.level ?? 0) >= 15);
    if (!checks.level15) issues.push("[HYBRIDS] selfState.level did not reach 15 after set_level");
    const r2 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "trigger_hybrid_offer", kind: "ZharPtitsaHerald" }],
    });
    checks.offerOk = r2.ok;
    if (!r2.ok) issues.push(`[HYBRIDS] trigger_hybrid_offer rejected: HTTP ${r2.status}`);
    const offerActive = await waitPage(
      page,
      () => Boolean(window.__GT2?.game?.selfState?.hybrid_offer) || window.__GT2?.game?.hybridOffer?.isActive?.() === true,
      6000
    );
    checks.hybridOfferActive = offerActive;
    if (!offerActive) issues.push("[HYBRIDS] hybrid offer never appeared in selfState / banner state");
    await page.evaluate(() => window.__GT2?.game?.net?.sendAcceptHybridEvo?.(true));
    const transformed = await waitPage(
      page,
      () => (window.__GT2?.telemetry?.eventsByType?.['hybrid_transformed'] ?? 0) > 0,
      8000
    );
    checks.hybridTransformedEvent = transformed;
    if (!transformed) issues.push("[HYBRIDS] no hybrid_transformed event after sendAcceptHybridEvo(true)");
    const shot = await screenshot("04-hybrids.png");
    return { pass: checks.offerOk && checks.hybridOfferActive && checks.hybridTransformedEvent, checks, screenshot: shot };
  },

  // --- climate: force AcidRain, verify state + HUD + particles -------------
  climate: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const particlesBefore = await page.evaluate(
      () => window.__GT2?.telemetry?.particlesSpawned ?? 0
    );
    const tempTextBefore = await page.evaluate(
      () => document.getElementById('temp')?.dataset?.label ?? ''
    );
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "force_climate_event", event: "AcidRain" }],
    });
    checks.forceOk = r1.ok;
    if (!r1.ok) issues.push(`[CLIMATE] force_climate_event rejected: HTTP ${r1.status}`);
    const climateActive = await waitPage(
      page,
      () => window.__GT2?.game?.climate?.active_event === 'AcidRain',
      6000
    );
    checks.activeEventAcidRain = climateActive;
    if (!climateActive) issues.push("[CLIMATE] game.climate.active_event never became 'AcidRain'");
    const tempTextAfter = await page.evaluate(
      () => document.getElementById('temp')?.dataset?.label ?? ''
    );
    checks.tempHudUpdated = /acid/i.test(tempTextAfter);
    if (!checks.tempHudUpdated) {
      issues.push(`[CLIMATE] #temp HUD label did not update to AcidRain ('${tempTextBefore}' -> '${tempTextAfter}')`);
    }
    // Particles get spawned by the AcidRain render pass; allow a short window.
    await page.waitForTimeout(1500);
    const particlesAfter = await page.evaluate(
      () => window.__GT2?.telemetry?.particlesSpawned ?? 0
    );
    checks.particlesIncreased = particlesAfter > particlesBefore;
    if (!checks.particlesIncreased) {
      issues.push(`[CLIMATE] particlesSpawned did not increase during AcidRain (${particlesBefore} -> ${particlesAfter})`);
    }
    const shot = await screenshot("05-climate.png");
    return { pass: checks.forceOk && checks.activeEventAcidRain && checks.tempHudUpdated && checks.particlesIncreased, checks, screenshot: shot };
  },

  // --- combo: Sss badge visible + dual-viewport HUD overlap audit ----------
  combo: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const r1 = await callDirector(ctx.baseUrl, {
      commands: [{ type: "set_combo", rank: "Sss" }],
    });
    checks.setComboOk = r1.ok;
    if (!r1.ok) issues.push(`[COMBO] set_combo rejected: HTTP ${r1.status}`);
    // #combo-badge idles at opacity:0; `.visible` shows it but `.expiring`
    // (combo window <= 0.6s) fades it back to opacity 0 — so the check must
    // also confirm the box is actually painted, not just classed.
    const badgeVisible = await waitPage(
      page,
      () => { const b = document.getElementById('combo-badge'); if (!b) return false; const st = getComputedStyle(b); return b.classList.contains('visible') && !b.classList.contains('hidden') && !b.classList.contains('veiled') && !b.classList.contains('expiring') && Number(st.opacity) > 0.05; },
      6000
    );
    checks.comboBadgeVisible = badgeVisible;
    if (!badgeVisible) issues.push("[COMBO] #combo-badge is not visible (missing 'visible' class) after set_combo Sss");
    // 12-selector HUD bounding-box audit at both viewports (harness parity).
    const auditAt = async (w, h) => {
      await page.setViewportSize({ width: w, height: h });
      await page.waitForTimeout(400);
      return page.evaluate(AUDIT_HUD_FN);
    };
    const auditPrimary = await auditAt(1280, 720);
    const auditSecondary = await auditAt(1024, 768);
    checks.hudNoOverlap1280x720 = auditPrimary.overlaps.length === 0;
    checks.hudNoOverlap1024x768 = auditSecondary.overlaps.length === 0;
    for (const o of auditPrimary.overlaps) issues.push(`[HUD_OVERLAP][1280x720] ${o.panelA} × ${o.panelB} ${o.overlapRect}`);
    for (const o of auditSecondary.overlaps) issues.push(`[HUD_OVERLAP][1024x768] ${o.panelA} × ${o.panelB} ${o.overlapRect}`);
    // Restore the primary viewport for subsequent scenarios.
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.waitForTimeout(300);
    const shot = await screenshot("06-combo.png");
    return { pass: checks.setComboOk && checks.comboBadgeVisible && checks.hudNoOverlap1280x720 && checks.hudNoOverlap1024x768, checks, screenshot: shot };
  },

  // --- almanac: seed book + trophies + secret deeds, open tab, verify DOM ---
  almanac: async (ctx) => {
    const { page, callDirector, screenshot, issues } = ctx;
    const checks = {};
    const r1 = await callDirector(ctx.baseUrl, {
      seed_almanac: {
        entries: ["relic_01", "cryptid_01", "combo_01"],
        trophies: ["trophy_first_quill", "trophy_leshy_confidant"],
        secret_trophies: ["trophy_secret_antler_gate"],
      },
    });
    checks.seedOk = r1.ok;
    if (!r1.ok) issues.push(`[ALMANAC] seed_almanac rejected: HTTP ${r1.status}`);
    await page.evaluate(() => window.__GT2?.game?.almanac?.load?.(true)).catch(() => {});
    await page.waitForTimeout(500);
    await page.evaluate(() => window.__GT2?.game?.modals?.openTab?.('almanac')).catch(() => {});
    await page.waitForTimeout(600);
    const counts = await page.evaluate(() => {
      const entries = document.querySelectorAll("#almanac-grid .almanac-entry.discovered").length;
      const trophies = document.querySelectorAll("#almanac-trophies .almanac-trophy.earned").length;
      const secrets = document.querySelectorAll("#almanac-secret-deeds .almanac-secret-trophy.earned").length;
      return { entries, trophies, secrets };
    });
    checks.discoveredEntries = counts.entries;
    checks.earnedTrophies = counts.trophies;
    checks.earnedSecretTrophies = counts.secrets;
    if (counts.entries <= 0) issues.push("[ALMANAC] #almanac-grid .almanac-entry.discovered count is 0");
    if (counts.trophies <= 0) issues.push("[ALMANAC] #almanac-trophies .almanac-trophy.earned count is 0 (expected trophy_leshy_confidant)");
    if (counts.secrets <= 0) issues.push("[ALMANAC] #almanac-secret-deeds .almanac-secret-trophy.earned count is 0 (expected trophy_secret_antler_gate)");
    const shot = await screenshot("07-almanac.png");
    return { pass: checks.seedOk && counts.entries > 0 && counts.trophies > 0 && counts.secrets > 0, checks, screenshot: shot };
  },
};

const BUILTIN_ORDER = ["shrines", "npcs", "cryptids", "relics", "hybrids", "climate", "combo", "almanac"];

/** Resolve --scenario into a list of runnable scenario objects. */
function resolveScenarios(scenarioArg) {
  if (scenarioArg === "all") {
    return BUILTIN_ORDER.map((name) => ({ name, builtin: true }));
  }
  if (BUILTIN_ORDER.includes(scenarioArg)) {
    return [{ name: scenarioArg, builtin: true }];
  }
  // Custom JSON scenario file: { name, commands, waitMs, assertSelectors, openTab }
  const filePath = path.resolve(scenarioArg);
  if (!fs.existsSync(filePath)) {
    throw new Error(`--scenario '${scenarioArg}' is neither a built-in (${BUILTIN_ORDER.join("|")}|all) nor an existing .json file`);
  }
  const cfg = JSON.parse(fs.readFileSync(filePath, "utf8"));
  return [{ name: cfg.name || path.basename(filePath, ".json"), builtin: false, cfg }];
}

/** Run one custom JSON scenario against the dev director endpoint. */
async function runCustomScenario(ctx, cfg) {
  const { page, callDirector, screenshot, issues } = ctx;
  const checks = {};
  const r1 = await callDirector(ctx.baseUrl, cfg);
  checks.directorCallOk = r1.ok;
  if (!r1.ok) issues.push(`[${ctx.name}] /api/dev/director rejected custom scenario: HTTP ${r1.status}`);
  if (cfg.waitMs) await page.waitForTimeout(cfg.waitMs);
  if (cfg.openTab) {
    await page.evaluate((tab) => window.__GT2?.game?.modals?.openTab?.(tab), cfg.openTab).catch(() => {});
    await page.waitForTimeout(500);
  }
  const failedSelectors = [];
  const selectorResults = {};
  for (const sel of cfg.assertSelectors || []) {
    const visible = await page.evaluate((s) => {
      const el = document.querySelector(s);
      if (!el) return false;
      const style = getComputedStyle(el);
      return style.display !== "none" && style.visibility !== "hidden" && Number(style.opacity) !== 0;
    }, sel);
    selectorResults[sel] = visible;
    if (!visible) failedSelectors.push(sel);
  }
  checks.assertSelectors = selectorResults;
  for (const sel of failedSelectors) issues.push(`[${ctx.name}] assert selector not visible: ${sel}`);
  const shot = await screenshot(`${ctx.name}.png`);
  return { pass: checks.directorCallOk && failedSelectors.length === 0, checks, screenshot: shot };
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

export async function runDirectorAudit(options = {}) {
  const scenarioArg = options.scenario ?? "all";
  const outDir = options.outDir || DEFAULT_OUT_DIR;
  const skipBuild = Boolean(options.skipBuild);

  const t0 = Date.now();
  const issues = [];
  const screenshots = [];
  const results = [];

  fs.mkdirSync(outDir, { recursive: true });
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

  const scenarios = resolveScenarios(scenarioArg);

  const serverBin = fs.existsSync(binDebug) ? binDebug : binRelease;
  const port = await getFreePort();
  const dbPath = `/tmp/gt2-director-${process.pid}-${Date.now()}.db`;
  const baseUrl = `http://127.0.0.1:${port}`;

  const serverLogs = [];
  const serverProc = spawn(serverBin, [], {
    cwd: REPO_ROOT,
    env: {
      ...process.env,
      GT2_DEV_TEST: "1",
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
    page.on("console", (msg) => {
      if (msg.type() === "error") {
        const text = msg.text();
        if (text.includes("favicon.ico") || text.startsWith("Failed to load resource:")) return;
        consoleErrors.push(text);
      }
    });
    page.on("pageerror", (err) => consoleErrors.push(String(err)));

    await page.goto(baseUrl, { waitUntil: "networkidle", timeout: 15000 });
    await page.waitForFunction(
      () =>
        Boolean(
          window.__GT2?.game?.joined &&
            window.__GT2?.snapshots?.localPos &&
            window.__GT2?.game?.selfState
        ),
      null,
      { timeout: 10000 }
    );
    await page.waitForTimeout(400);

    // God-mode the player so Raider bots cannot kill it mid-audit
    // (player_id omitted -> the server auto-resolves the latest human).
    const godMode = await callDirector(baseUrl, { commands: [{ type: "set_god_mode" }] });
    if (!godMode.ok) {
      issues.push(`[DIRECTOR] set_god_mode rejected: HTTP ${godMode.status} — Raider bots may kill the player mid-audit`);
    }

    // Director endpoint reachability probe (player_id omitted -> auto-resolve).
    const probe = await callDirector(baseUrl, { commands: [] });
    if (!probe.ok) {
      issues.push(`[DIRECTOR] POST /api/dev/director unreachable: HTTP ${probe.status} — was the server built with GT2_DEV_TEST=1 dev-director support?`);
    }

    const screenshot = (name) => {
      const p = path.join(outDir, name);
      return page
        .screenshot({ path: p })
        .then(() => {
          screenshots.push(p);
          return p;
        })
        .catch(() => null);
    };

    const ctx = {
      page,
      baseUrl,
      callDirector,
      screenshot,
      issues,
      name: "",
    };

    for (const sc of scenarios) {
      ctx.name = sc.name;
      const startedAt = Date.now();
      let outcome;
      try {
        outcome = sc.builtin
          ? await SCENARIOS[sc.name](ctx)
          : await runCustomScenario(ctx, sc.cfg);
      } catch (err) {
        issues.push(`[${sc.name}] scenario threw: ${String(err && err.message ? err.message : err)}`);
        outcome = { pass: false, checks: { error: String(err) }, screenshot: null };
      }
      results.push({
        name: sc.name,
        pass: outcome.pass === true,
        checks: outcome.checks,
        screenshot: outcome.screenshot,
        durationSecs: Math.round(((Date.now() - startedAt) / 1000) * 10) / 10,
      });
    }

    const passed = results.filter((r) => r.pass).length;
    const failed = results.length - passed;
    const sessionSecs = Math.round(((Date.now() - t0) / 1000) * 10) / 10;

    if (consoleErrors.length > 0) {
      issues.push(`[CONSOLE] ${consoleErrors.length} console error(s) during session: ${consoleErrors.slice(0, 5).join(" | ")}`);
    }

    const report = {
      ok: failed === 0 && issues.length === 0 && results.length > 0,
      scenariosRun: results.length,
      passed,
      failed,
      results,
      screenshots,
      issues,
      sessionSecs,
      dbPath,
      port,
      baseUrl,
      serverLogs: serverLogs.join("").slice(-4000),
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
// CLI entrypoint: `node scripts/director-audit.mjs [--scenario all|name|path.json] [--skip-build] [--out-dir DIR]`
// Prints the JSON report to stdout and exits 0 (pass) / 1 (fail) / 2 (infra).
// ---------------------------------------------------------------------------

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

const isDirectRun = process.argv[1] && path.resolve(process.argv[1]) === __filename;

if (isDirectRun) {
  const opts = parseArgs(process.argv.slice(2));
  let report;
  try {
    report = await runDirectorAudit(opts);
  } catch (err) {
    const errReport = {
      ok: false,
      stage: "director_audit_infra",
      scenario: opts.scenario,
      error: String(err && err.stack ? err.stack : err),
    };
    try {
      fs.mkdirSync(path.dirname(REPORT_PATH), { recursive: true });
      fs.writeFileSync(REPORT_PATH, JSON.stringify(errReport, null, 2));
    } catch {
      // best-effort persistence
    }
    console.error(`[director-audit] infra failure: ${errReport.error}`);
    process.stdout.write(JSON.stringify(errReport, null, 2) + "\n", () => exitAfterDrain(2));
    report = null;
  }
  if (report) {
    const code = report.ok !== true ? 1 : 0;
    exitCode = code;
    process.stdout.write(JSON.stringify(report, null, 2) + "\n", () => {
      if (!report || report.ok !== true) {
        console.error(`[director-audit] FAILED: ${report?.failed ?? 1} scenario(s)/issue(s)`);
        if (Array.isArray(report?.issues) && report.issues.length > 0) {
          for (const issue of report.issues) console.error(`  - ${issue}`);
        }
      } else {
        console.error(`[director-audit] PASSED: ${report.passed}/${report.scenariosRun} scenarios in ${report.sessionSecs}s`);
      }
      exitAfterDrain(code);
    });
  }
}
