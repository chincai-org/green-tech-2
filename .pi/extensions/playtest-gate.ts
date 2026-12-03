import { type ExtensionAPI, isToolCallEventType } from "@earendil-works/pi-coding-agent";
import { Type } from "typebox";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

function newestMtimeMs(dir: string): number {
  if (!fs.existsSync(dir)) return 0;
  let max = 0;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === "target" || entry.name === ".git" || entry.name === "node_modules") continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      max = Math.max(max, newestMtimeMs(full));
    } else if (/\.(rs|toml|sql|js|css|html)$/.test(entry.name)) {
      try {
        max = Math.max(max, fs.statSync(full).mtimeMs);
      } catch {
        // ignore
      }
    }
  }
  return max;
}

/** Issue tags that represent feel/quality gaps rather than hard correctness bugs. */
const EXPERIENCE_GAP_TAGS = ["EXPERIENCE_GAP", "AUDIO_SILENT", "JANK", "AI_DEAD", "UX_BUG", "HUD_CLIP"];

function issueTag(issue: string): string {
  const m = issue.match(/\[([A-Z_]+)\]/);
  return m ? m[1] : "UNKNOWN";
}

function fmtNum(v: unknown, fallback: string | number = "n/a"): string {
  return typeof v === "number" && Number.isFinite(v) ? String(v) : String(fallback);
}

function fmtBool(v: unknown): string {
  if (v === true) return "✅ yes";
  if (v === false) return "❌ no";
  return "— skipped";
}

/**
 * Formats the rich, structured Game Experience Scorecard for the main agent:
 * overall score/pass-fail, frame pacing, movement & netcode feel, pacing &
 * world density, combat/AI/juice, HUD & multi-viewport layout, and the split
 * between blocking issues and experience gaps.
 */
function formatExperienceScorecard(report: any, mode: string): string {
  const sc = report.experienceScorecard;
  const exp = report.experience || {};
  const fp = report.framePacing || {};
  const mv = report.movementTelemetry || {};
  const pacing = report.pacingTelemetry || {};
  const combat = report.combatAndAiTelemetry || {};
  const inter = report.interactionTelemetry || {};
  const issues: string[] = report.issues || [];

  const blockingIssues = issues.filter((i) => !EXPERIENCE_GAP_TAGS.includes(issueTag(i)));
  const experienceGaps = issues.filter((i) => EXPERIENCE_GAP_TAGS.includes(issueTag(i)));

  const L: string[] = [];
  L.push(`# 🎮 Game Experience Scorecard — ${report.ok ? "✅ PASS" : "❌ FAIL"}`);
  if (sc) {
    L.push(
      `**Overall Experience Score: ${fmtNum(sc.score, "0")}/100 (${String(sc.grade ?? "ungraded")})** · Mode: \`${mode}\` · Session: ${fmtNum(report.sessionSecs, "?")}s · Weights: frame ${sc.weights?.framePacing} / netcode ${sc.weights?.netcode} / juice ${sc.weights?.juice} / audio ${sc.weights?.audio} / AI ${sc.weights?.ai}`
    );
  } else {
    L.push(`No experience scorecard produced (Mode: \`${mode}\`, Session: ${fmtNum(report.sessionSecs, "?")}s) — the run failed before telemetry collection.`);
  }
  L.push("");

  // --- Frame Pacing -------------------------------------------------------
  const fs2 = fp.framePacing || sc?.breakdown?.framePacing || {};
  L.push("## ⚡ Frame Pacing");
  L.push(
    `- Avg FPS: **${fmtNum(fp.avgFps ?? fs2.avgFps)}** · p95 frame: **${fmtNum(fp.p95FrameMs ?? fs2.p95FrameMs, "n/a")}ms** · max frame: ${fmtNum(fp.maxFrameMs ?? fs2.maxFrameMs, "n/a")}ms · jank frames >33ms: ${fmtNum(fp.jankFramesOver33ms ?? fs2.jankFramesOver33ms, "n/a")}`
  );
  L.push(
    `- Snapshot cadence: ${fmtNum(fp.snapshotHz, "n/a")} Hz · input→ack p95 latency: ${fmtNum(fp.ackLatencyP95Ms, "n/a")}ms (${fmtNum(exp.ackCount, 0)} ack samples)`
  );
  L.push("");

  // --- Movement & Netcode Feel --------------------------------------------
  L.push("## 🏃 Movement & Netcode Feel");
  L.push(
    `- Walk (1.2s): client \`${fmtNum(mv.clientMovedPx)}px\` vs server \`${fmtNum(mv.serverMovedPx)}px\` (${fmtNum(mv.clientWalkPxPerSec)}px/s client vs ${fmtNum(mv.serverWalkPxPerSec)}px/s server) · reverse frames while walking: ${fmtNum(mv.reverseFramesWhileWalking, "n/a")}`
  );
  L.push(
    `- Sprint parity: ${fmtNum(mv.sprintClientPxPerSec, "n/a")}px/s client vs ${fmtNum(mv.sprintServerPxPerSec, "n/a")}px/s server (expected ~320) · hostiles near spawn: ${fmtNum(mv.hostileNearSpawn, "n/a")}`
  );
  L.push(
    `- Post-stop slideback: **${fmtNum(mv.postStopSlidebackPx)}px** (<= 6.0 required) · max client/server gap: **${fmtNum(mv.maxServerClientGapPx)}px** (<= 45.0 required) · DOM mutations: ${fmtNum(mv.domMutationsPerSec, "n/a")}/sec`
  );
  L.push("");

  // --- Pacing & World Density ----------------------------------------------
  L.push("## 🌍 Pacing & World Density");
  L.push(
    `- At spawn: nearest tree **${fmtNum(pacing.nearestTreeDistAtSpawn, "?")}px** · nearest enemy **${fmtNum(pacing.nearestEnemyDistAtSpawn, "?")}px** · entities in viewport **${fmtNum(pacing.entitiesInViewportAtSpawn, "?")}**`
  );
  L.push(
    `- Now: viewport density (mean entities/snapshot) **${fmtNum(exp.viewportDensity, "n/a")}** · last snapshot entities ${fmtNum(exp.lastSnapshotEntities, "n/a")}`
  );
  L.push(
    `- Time to first resource gain: ${pacing.timeToFirstResourceGainMs == null ? "n/a" : `${fmtNum(pacing.timeToFirstResourceGainMs)}ms`} · wood gained during hold-to-chop: ${fmtNum(inter.woodGainedDuringHold, "n/a")}`
  );
  if (combat.climate) {
    const c = combat.climate;
    L.push(
      `- Climate over session: carbon ${fmtNum(c.carbonStart)} → ${fmtNum(c.carbonEnd)} · temp ${fmtNum(c.tempStart)}°C → ${fmtNum(c.tempEnd)}°C · events seen: ${(c.activeEvents || []).join(", ") || "none"}`
    );
  }
  L.push("");

  // --- Combat, AI & Juice ---------------------------------------------------
  L.push("## ⚔️ Combat, AI & Juice");
  const ai = combat.aiEcosystem || {};
  const juice = combat.juice || sc?.breakdown?.juice || {};
  L.push(
    `- Juice: particles **${fmtNum(juice.particlesSpawned ?? exp.particlesSpawned, 0)}** · floating texts **${fmtNum(juice.floatingTextsSpawned ?? exp.floatingTextsSpawned, 0)}** · screen shakes **${fmtNum(juice.shakes ?? exp.shakes, 0)}**`
  );
  const cueList = Object.entries(exp.audioEvents || {})
    .map(([k, v]) => `${k}×${v}`)
    .join(", ");
  L.push(
    `- Audio: cues fired **${fmtNum((sc?.breakdown?.audio?.cuesFired), "n/a")}** (${cueList || "none"}) · dropped (headless lock) ${fmtNum(exp.audioDropped, 0)} · unlocked ${fmtBool(exp.audioUnlocked)}`
  );
  L.push(
    `- AI ecosystem: bot eco-score Δ **${fmtNum(ai.botEcoScoreDelta, 0)}** · kill-feed events **${fmtNum(ai.killFeedEvents, 0)}** · leaderboard rows ${fmtNum(ai.leaderboardRows, "n/a")}${ai.leaderboardChanged === true ? " (live/changed)" : ""} · lumberjacks seen in viewport ${fmtNum(combat.lumberjacksSeen, "n/a")}`
  );
  if (mode === "deep") {
    L.push(
      `- Deep combat: engaged ${fmtBool(combat.engaged)} · lumberjack HP decreased ${fmtBool(combat.lumberjackHpDecreased)} · removed after damage ${fmtBool(combat.lumberjackRemovedAfterDamage)} · wave refilled ${fmtBool(combat.waveRefilled)} · turret built ${fmtBool(combat.turretBuilt)} · police officer/projectile seen ${fmtBool(combat.officerOrProjectileSeen)} · damage feedback texts ${fmtNum(combat.damageFeedbackTexts, 0)}`
    );
    const eco = report.economyTelemetry || {};
    L.push(
      `- Deep economy (sandbox): checkout ${fmtBool(eco.checkoutOk)} · idempotent replay ${fmtBool(eco.idempotentReplay)} · declined card rejected ${fmtBool(eco.declinedCardRejected)} · bounty placed ${fmtBool(eco.bountyPlaced)}`
    );
  } else {
    L.push("- Deep combat/economy stages skipped (run `playtest_verify` with `mode: \"deep\"` for live Lumberjack combat, turret AI, sandbox checkout, bounty, and the combat filmstrip).");
  }
  L.push("");

  // --- HUD & Multi-Viewport Layout -----------------------------------------
  L.push("## 🖼️ HUD & Multi-Viewport Layout");
  for (const vp of report.viewport || []) {
    const overlapCount = (vp.overlaps || []).length;
    const clips: string[] = [];
    if (vp.guideControlsClipped) clips.push("#controls-guide clipped");
    if (vp.leaderboardClipped) clips.push("#leaderboard-panel clipped");
    L.push(
      `- ${vp.w}×${vp.h}: **${overlapCount} overlap(s)**${clips.length ? ` · ⚠️ ${clips.join(" + ")}` : " · no clipping"}`
    );
    for (const ov of vp.overlaps || []) {
      L.push(`    - \`${ov.panelA}\` ⤫ \`${ov.panelB}\` (${ov.overlapRect}, ${ov.overlapPx2}px²)`);
    }
  }
  L.push(
    `- Store modal open ${fmtBool(inter.modalOpen)} · Google sign-in ${fmtBool(inter.googleSignedIn)} · hotbar selection stable ${fmtBool(inter.hotbarStayedSelectedAfter250ms)} · tech pip bought ${fmtBool(inter.pipBought)} · sapling placed ${fmtBool(inter.saplingPlaced)} · police station built ${fmtBool(inter.policeStationBuilt)}`
  );
  if ((report.consoleErrors || []).length || (report.failedAssets || []).length) {
    L.push(
      `- ⚠️ Console errors: ${(report.consoleErrors || []).join(" | ") || "none"} · failed HTTP: ${(report.failedAssets || []).join(", ") || "none"}`
    );
  }
  L.push("");

  // --- Blocking Issues vs Experience Gaps ----------------------------------
  if (issues.length === 0) {
    L.push("## ✅ Zero Blocking Issues, Zero Experience Gaps");
    L.push("");
  } else {
    L.push("## 🚫 Blocking Issues (must fix before `git commit`)");
    if (blockingIssues.length === 0) {
      L.push("- None.");
    } else {
      for (const issue of blockingIssues) L.push(`- ${issue}`);
    }
    L.push("");
    L.push("## 📉 Experience Gaps (feel/quality deductions — also gate the pass status)");
    if (experienceGaps.length === 0) {
      L.push("- None.");
    } else {
      for (const issue of experienceGaps) L.push(`- ${issue}`);
    }
    L.push("");
  }

  const shotNames = (report.screenshots || []).map((p: string) => path.basename(p)).join("`, `");
  L.push(
    `Screenshots from this run: \`${shotNames || "none"}\` (key frames are attached above; all are cached at \`/tmp/gt2-playtest-latest/\`). Inspect them for visual clutter, sprite misalignment, or HUD overlap. (Cached report: \`.pi/playtest-last-report.json\`.)`
  );
  return L.join("\n");
}

/**
 * Formats the rich summary of a true autonomous full-round playtest run
 * (`scripts/playtest-round.mjs`): verdict, player progression, climate & world,
 * frame pacing / audio / juice, leaderboard, timeline highlights, issues, and
 * the full output artifact paths.
 */
function formatRoundPlaytestReport(report: any): string {
  const prog = report.progression || {};
  const climate = report.climate || report.climateAndWorld || report.climateTelemetry || {};
  const fp = report.framePacing || {};
  const audio = report.audio || {};
  const juice = report.juice || report.juiceTelemetry || {};
  const lb = report.leaderboard || {};
  const timeline: any[] = Array.isArray(report.timeline) ? report.timeline : [];
  const issues: string[] = Array.isArray(report.issues) ? report.issues : [];

  const L: string[] = [];
  L.push("# 🌱 Autonomous Full-Round Playtest — " + (report.ok ? "✅ PASS" : "❌ FAIL"));
  L.push(
    "**Mode: `round`** · Duration: " +
      fmtNum(report.durationSecs ?? report.sessionSecs, "?") +
      "s · Strategy: `" +
      String(report.strategy ?? "autonomous") +
      "`"
  );
  L.push("");

  // --- Player Progression ---------------------------------------------------
  L.push("## 🌿 Player Progression");
  L.push(
    "- Level: " +
      fmtNum(prog.levelStart ?? prog.level?.start, "?") +
      " → " +
      fmtNum(prog.levelEnd ?? prog.level?.end, "?") +
      " · XP: " +
      fmtNum(prog.xpStart ?? prog.xp?.start, "?") +
      " → " +
      fmtNum(prog.xpEnd ?? prog.xp?.end, "?")
  );
  L.push("- Final class: `" + String(prog.finalClass ?? report.finalClass ?? "n/a") + "`");
  const evos = prog.evolutions ?? report.evolutions;
  if (Array.isArray(evos)) {
    L.push("- Evolutions: " + (evos.map(String).join(" → ") || "none"));
  } else {
    L.push("- Evolutions: " + fmtNum(evos, "n/a"));
  }
  const pips = prog.techPips ?? report.techPips;
  if (pips == null) {
    L.push("- Tech pips: n/a");
  } else if (typeof pips === "object") {
    const pipStr = Object.entries(pips)
      .map(([branch, v]) => branch + " " + String(v))
      .join(", ");
    L.push("- Tech pips: " + (pipStr || "none"));
  } else {
    L.push("- Tech pips: " + fmtNum(pips, "n/a"));
  }
  L.push(
    "- Deaths: " +
      fmtNum(prog.deaths, 0) +
      " · respawns: " +
      fmtNum(prog.respawns, 0) +
      " · actions sent: " +
      fmtNum(prog.actionsSent ?? report.actionsSent, 0)
  );
  L.push("");

  // --- Climate & World -------------------------------------------------------
  L.push("## 🌍 Climate & World");
  L.push(
    "- Carbon: " +
      fmtNum(climate.carbonStart, "?") +
      " → " +
      fmtNum(climate.carbonEnd, "?") +
      " · Temperature: " +
      fmtNum(climate.tempStart, "?") +
      "°C → " +
      fmtNum(climate.tempEnd, "?") +
      "°C"
  );
  const transitions = climate.transitions || [];
  const transitionsStr = transitions.length
    ? transitions
        .map((t: any) => (typeof t === "string" ? t : String(t.from ?? "?") + " → " + String(t.to ?? "?")))
        .join(", ")
    : "none recorded";
  L.push("- Climate transitions: " + transitionsStr);
  const eventsSeen = climate.eventsSeen || climate.activeEvents || [];
  L.push("- Events seen: " + (eventsSeen.length ? eventsSeen.map(String).join(", ") : "none"));
  L.push("");

  // --- Frame Pacing, Audio & Juice -------------------------------------------
  L.push("## ⚡ Frame Pacing, Audio & Juice");
  L.push(
    "- Avg FPS: **" +
      fmtNum(fp.avgFps, "n/a") +
      "** · p95 frame: " +
      fmtNum(fp.p95FrameMs, "n/a") +
      "ms · max frame: " +
      fmtNum(fp.maxFrameMs, "n/a") +
      "ms · jank frames >33ms: " +
      fmtNum(fp.jankFramesOver33ms, "n/a")
  );
  const audioEvents = audio.events || audio.audioEvents || {};
  const cueList = Object.entries(audioEvents)
    .map(([k, v]) => k + "×" + String(v))
    .join(", ");
  L.push(
    "- Audio: cues fired " +
      fmtNum(audio.cuesFired ?? audio.audioCuesFired, "n/a") +
      (cueList ? " (" + cueList + ")" : "") +
      " · unlocked " +
      fmtBool(audio.unlocked)
  );
  L.push(
    "- Juice: particles " +
      fmtNum(juice.particlesSpawned, 0) +
      " · floating texts " +
      fmtNum(juice.floatingTextsSpawned, 0) +
      " · screen shakes " +
      fmtNum(juice.shakes, 0)
  );
  L.push("");

  // --- Leaderboard ------------------------------------------------------------
  L.push("## 🏆 Leaderboard");
  L.push(
    "- Self: rank " +
      fmtNum(lb.selfRank ?? lb.rank, "?") +
      " · score " +
      fmtNum(lb.selfScore ?? lb.score, "?")
  );
  const top5 = (lb.top5 || lb.top || []).slice(0, 5);
  if (top5.length === 0) {
    L.push("- Top 5: n/a");
  } else {
    for (const row of top5) {
      if (typeof row === "string") {
        L.push("    - " + row);
      } else {
        L.push(
          "    - " +
            fmtNum(row.rank, "?") +
            ". " +
            String(row.name ?? row.player ?? "?") +
            " — " +
            fmtNum(row.score, "n/a")
        );
      }
    }
  }
  L.push("");

  // --- Chronological Timeline Highlights --------------------------------------
  L.push("## 🕐 Timeline Highlights (up to 40 key events)");
  const events = timeline.slice(0, 40);
  if (events.length === 0) {
    L.push("- (no timeline events recorded)");
  } else {
    for (const ev of events) {
      if (typeof ev === "string") {
        L.push("- " + ev);
      } else {
        const t = ev.t ?? ev.time ?? ev.timestamp ?? ev.tick;
        const msg = ev.event ?? ev.msg ?? ev.message ?? ev.description;
        L.push("- " + (t == null ? "" : "t=" + fmtNum(t) + "s: ") + String(msg ?? JSON.stringify(ev)));
      }
    }
  }
  L.push("");

  // --- Issues ------------------------------------------------------------------
  L.push("## 🚫 Issues");
  if (issues.length === 0) {
    L.push("- None.");
  } else {
    for (const issue of issues) L.push("- " + issue);
  }
  L.push("");

  // --- Full Output Artifacts ----------------------------------------------------
  L.push("## 📁 Full Output Artifacts");
  L.push("- Report: `.pi/playtest-round-report.json`");
  L.push("- Log: `.pi/playtest-round-log.md`");
  if (report.serverLogPath) L.push("- Server log: `" + String(report.serverLogPath) + "`");
  if (report.browserLogPath) L.push("- Browser log: `" + String(report.browserLogPath) + "`");
  if (report.outDir) L.push("- Output dir: `" + String(report.outDir) + "`");
  const shotNames = (report.screenshots || []).map((p: string) => path.basename(String(p))).join("`, `");
  L.push(
    "Screenshots from this run: `" +
      (shotNames || "none") +
      "` (keyframes are attached above; all live under the run output dir). Inspect them for visual clutter, sprite misalignment, or HUD overlap."
  );
  return L.join("\n");
}

export default function playtestGateExtension(pi: ExtensionAPI) {
  let lastEditMs = 0;

  // Guardrail 1: Track edits, block spec tampering, and block git commits until playtest_verify is green
  pi.on("tool_call", async (event, ctx) => {
    const cwd = ctx.sessionManager.getCwd();

    if (isToolCallEventType("edit", event) || isToolCallEventType("write", event)) {
      const targetPath = String((event.input as { path?: string }).path || "");
      const base = path.basename(targetPath);
      if (base === "DESIGN.md" || base === "SPEC.md") {
        return {
          block: true,
          reason:
            "Blocked by playtest-gate: Modifying DESIGN.md or SPEC.md to match code is forbidden. Fix the simulation/client code to match DESIGN.md and SPEC.md instead.",
        };
      }
      if (targetPath.includes("reference/green-tech")) {
        return {
          block: true,
          reason: "Blocked by playtest-gate: reference/green-tech/ is immutable.",
        };
      }
      if (/\.(rs|toml|sql|js|css|html)$/.test(targetPath)) {
        lastEditMs = Date.now();
      }
    }

    if (isToolCallEventType("bash", event)) {
      const cmd = String(event.input.command || "");
      if (/\bgit\s+commit\b/.test(cmd)) {
        const reportPath = path.join(cwd, ".pi", "playtest-last-report.json");
        if (!fs.existsSync(reportPath)) {
          return {
            block: true,
            reason:
              "Blocked `git commit`: You must run the `playtest_verify` tool first so an isolated server + headless browser visually and quantitatively verifies the game.",
          };
        }
        try {
          const stat = fs.statSync(reportPath);
          const report = JSON.parse(fs.readFileSync(reportPath, "utf8"));
          const latestCodeMs = Math.max(
            lastEditMs,
            newestMtimeMs(path.join(cwd, "crates")),
            newestMtimeMs(path.join(cwd, "client"))
          );
          if (stat.mtimeMs < latestCodeMs) {
            return {
              block: true,
              reason:
                "Blocked `git commit`: Code in `crates/` or `client/` was modified after the last `playtest_verify` run. Call `playtest_verify` again before committing.",
            };
          }
          if (!report.ok) {
            return {
              block: true,
              reason: `Blocked \`git commit\`: Latest \`playtest_verify\` failed with ${report.issues?.length || 1} issue(s):\n- ${(report.issues || []).join("\n- ")}\nFix all reported issues and re-run \`playtest_verify\` before committing.`,
            };
          }
        } catch (err) {
          return {
            block: true,
            reason: `Blocked \`git commit\`: Could not validate .pi/playtest-last-report.json (${String(err)}). Run \`playtest_verify\` first.`,
          };
        }
      }
    }
  });

  // Custom Tool: playtest_verify
  pi.registerTool({
    name: "playtest_verify",
    label: "Playtest & Visual/Feel Gate",
    description:
      "Builds `green-tech-server`, spawns an isolated ephemeral server on a free port with a fresh SQLite DB, drives headless Chromium through a live gameplay session, and returns a structured Game Experience Scorecard (overall 0–100 score & pass/fail, frame pacing, movement/netcode feel, world density, combat/AI/juice, HUD multi-viewport layout, and blocking issues vs experience gaps) plus live PNG screenshots. `mode: 'standard'` runs the core stages; `mode: 'deep'` additionally exercises live Lumberjack combat, turret/police AI, sandbox economy/checkout, bounty, and captures a combat filmstrip; `mode: 'round'` runs a true autonomous full-round playtest (`scripts/playtest-round.mjs`) with full progression, combat, evolution, climate, and timeline logs.",
    promptSnippet:
      "Run isolated server + headless Chromium visual & game-feel verification; returns a Game Experience Scorecard (0-100 score, frame pacing, netcode feel, world density, combat/AI/juice, HUD layout) with live screenshots",
    promptGuidelines: [
      "Always call `playtest_verify` after modifying `crates/sim`, `crates/server`, or `client/` and before running `git commit` or claiming gameplay/UI fixes are complete.",
      "Never rely on an externally running server on port 3000; `playtest_verify` automatically compiles and spawns its own isolated ephemeral server.",
      "Use `mode: \"deep\"` when you need to verify combat feel, AI activity, audio/juice counters, or the sandbox economy — `mode: \"standard\"` is the faster default.",
    ],
    parameters: Type.Object({
      skipBuild: Type.Optional(
        Type.Boolean({
          description: "Skip `cargo build -p green-tech-server` only if no Rust files changed (default: false).",
        })
      ),
      mode: Type.Optional(
        Type.Union([Type.Literal("standard"), Type.Literal("deep"), Type.Literal("round")], {
          description:
            "Playtest depth: 'standard' (default) runs spawn/pacing, movement/frame-pacing, building/resources, and HUD audits; 'deep' additionally runs live Lumberjack combat, turret/police AI, sandbox economy/checkout, bounty flow, and a combat filmstrip (passed to the harness as --mode=...); 'round' runs a true autonomous full-round playtest via scripts/playtest-round.mjs with full progression, combat, evolution, climate, and timeline logs.",
        })
      ),
    }),

    async execute(_toolCallId, params, _signal, onUpdate, ctx) {
      const cwd = ctx.sessionManager.getCwd();
      const scriptPath = path.join(cwd, "scripts", "playtest-harness.mjs");
      const mode = params.mode === "deep" || params.mode === "round" ? params.mode : "standard";

      onUpdate?.({
        content: [
          {
            type: "text",
            text:
              mode === "round"
                ? "Running true autonomous full-round playtest (scripts/playtest-round.mjs): full progression, combat, evolution, and climate..."
                : `Building \`green-tech-server\`, spawning ephemeral server, and running headless Chromium playtest (mode: ${mode})...`,
          },
        ],
        details: { status: "running", mode },
      });

      if (mode === "round") {
        const roundScriptPath = path.join(cwd, "scripts", "playtest-round.mjs");
        const roundArgs = [roundScriptPath];
        if (params.skipBuild) roundArgs.push("--skip-build");
        const roundRes = spawnSync("node", roundArgs, {
          cwd,
          encoding: "utf8",
          timeout: 480000,
        });

        const roundReportPath = path.join(cwd, ".pi", "playtest-round-report.json");
        let roundReport: any = null;
        if (fs.existsSync(roundReportPath)) {
          try {
            roundReport = JSON.parse(fs.readFileSync(roundReportPath, "utf8"));
          } catch {
            // ignore parse error
          }
        }

        if (!roundReport) {
          return {
            content: [
              {
                type: "text",
                text: `playtest_verify (mode: round) failed to produce a report (exit ${roundRes.status}):\nSTDOUT:\n${roundRes.stdout}\nSTDERR:\n${roundRes.stderr}`,
              },
            ],
            details: { ok: false, exitCode: roundRes.status, mode },
          };
        }

        const roundContent: Array<
          { type: "text"; text: string } | { type: "image"; data: string; mimeType: string }
        > = [
          {
            type: "text",
            text: formatRoundPlaytestReport(roundReport),
          },
        ];

        // Attach up to 6 keyframe PNG screenshots from the round report.
        const ROUND_SHOT_CAP = 6;
        const roundShots: string[] = Array.isArray(roundReport.screenshots)
          ? roundReport.screenshots.map((p: unknown) => String(p))
          : [];
        const roundSelected = roundShots
          .sort((a: string, b: string) => a.localeCompare(b, undefined, { numeric: true }))
          .slice(0, ROUND_SHOT_CAP);
        for (const shotPath of roundSelected) {
          if (fs.existsSync(shotPath)) {
            roundContent.push({
              type: "image",
              data: fs.readFileSync(shotPath).toString("base64"),
              mimeType: "image/png",
            });
          }
        }

        return {
          content: roundContent,
          details: roundReport,
        };
      }

      const args = [scriptPath, `--mode=${mode}`];
      if (params.skipBuild) args.push("--skip-build");

      const res = spawnSync("node", args, {
        cwd,
        encoding: "utf8",
        timeout: mode === "deep" ? 420000 : 240000,
      });

      const reportPath = path.join(cwd, ".pi", "playtest-last-report.json");
      let report: any = null;
      if (fs.existsSync(reportPath)) {
        try {
          report = JSON.parse(fs.readFileSync(reportPath, "utf8"));
        } catch {
          // ignore parse error
        }
      }

      if (!report) {
        return {
          content: [
            {
              type: "text",
              text: `playtest_verify failed to produce a report (exit ${res.status}):\nSTDOUT:\n${res.stdout}\nSTDERR:\n${res.stderr}`,
            },
          ],
          details: { ok: false, exitCode: res.status, mode },
        };
      }

      const content: Array<
        { type: "text"; text: string } | { type: "image"; data: string; mimeType: string }
      > = [
        {
          type: "text",
          text: formatExperienceScorecard(report, report.mode || mode),
        },
      ];

      // Attach a curated set of PNG screenshots. Deep mode generates 11
      // shots (spawn, gameplay, filmstrip x6, climate, modal, evolution);
      // attaching all of them bloats the tool result, so we attach the named
      // keyframes (01-spawn, 02-gameplay, 03-modal, 06-evolution) plus at
      // most 2 chronological deep-mode frames (filmstrip/climate) — max 6.
      const CAP = 6;
      const shots: string[] = Array.isArray(report.screenshots) ? report.screenshots : [];
      const keyframeRe = /^0(1|2|3|6)-/;
      const keyframes = shots.filter((p: string) => keyframeRe.test(path.basename(String(p))));
      const deepExtras = shots
        .filter((p: string) => !keyframes.includes(p))
        .sort((a: string, b: string) => String(a).localeCompare(String(b), undefined, { numeric: true }))
        .slice(0, Math.max(0, CAP - keyframes.length));
      const selected = [...keyframes, ...deepExtras].slice(0, CAP);
      for (const shotPath of selected) {
        if (typeof shotPath === "string" && fs.existsSync(shotPath)) {
          const b64 = fs.readFileSync(shotPath).toString("base64");
          content.push({
            type: "image",
            data: b64,
            mimeType: "image/png",
          });
        }
      }

      return {
        content,
        details: report,
      };
    },
  });

  // Slash command: /playtest
  pi.registerCommand("playtest", {
    description:
      "Run isolated ephemeral server + headless Chromium playtest and send the Game Experience Scorecard (0–100 score, frame pacing, netcode feel, world density, combat/AI/juice, HUD layout, screenshots) to the agent",
    handler: async (args, _ctx) => {
      const arg = String(args || "").trim().toLowerCase();
      const mode = arg.startsWith("round")
        ? "round"
        : arg.startsWith("deep")
          ? "deep"
          : "standard";
      pi.sendUserMessage(
        `Run the \`playtest_verify\` tool now with mode "${mode}"${mode === "round" ? " for a true autonomous full-round playtest (full progression, combat, evolution, climate, and timeline logs)" : ""}, inspect the attached Game Experience Scorecard${mode === "round" ? "/full-round report" : ""}, frame-pacing/juice breakdown, and live screenshots, and fix all reported \`[HUD_OVERLAP]\`, \`[NETCODE_BUG]\`, \`[SIM_BUG]\`, \`[BALANCE_BUG]\`, \`[FEEL_FAIL]\`, \`[EXPERIENCE_GAP]\`, and \`[AI_DEAD]\` issues.`
      );
    },
  });
}
