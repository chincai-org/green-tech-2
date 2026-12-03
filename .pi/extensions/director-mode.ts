import { type ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { Type } from "typebox";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const REPORT_PATH = [".pi", "director-last-report.json"];
const SCRIPT_PATH = ["scripts", "director-audit.mjs"];
const RUN_TIMEOUT_MS = 300000;
const SHOT_CAP = 6;

const KNOWN_SCENARIOS = ["all", "shrines", "cryptids", "relics", "hybrids", "climate", "combo", "almanac"];

function fmtNum(v: unknown, fallback: string | number = "n/a"): string {
  return typeof v === "number" && Number.isFinite(v) ? String(v) : String(fallback);
}

function fmtBool(v: unknown): string {
  if (v === true) return "✅ yes";
  if (v === false) return "❌ no";
  return "— skipped";
}

function scenarioLabel(scenario: string): string {
  if (KNOWN_SCENARIOS.includes(scenario)) return scenario;
  return `${scenario} (custom scenario file)`;
}

/**
 * Normalizes a scenario's `checks` field, which may be an array of strings or
 * objects, or an object mapping check names to booleans/values (the shape
 * emitted by scripts/director-audit.mjs).
 */
function normalizeScenarioChecks(checks: unknown): { name: string; ok: boolean | null; detail: string }[] {
  const out: { name: string; ok: boolean | null; detail: string }[] = [];
  if (Array.isArray(checks)) {
    for (const c of checks) {
      if (typeof c === "string") {
        out.push({ name: c, ok: null, detail: "" });
      } else if (c != null) {
        const obj = c as Record<string, unknown>;
        const ok = obj.ok === true ? true : obj.ok === false ? false : null;
        out.push({
          name: String(obj.name ?? obj.check ?? obj.id ?? "check"),
          ok,
          detail: obj.detail != null ? String(obj.detail) : "",
        });
      }
    }
  } else if (checks != null && typeof checks === "object") {
    for (const [key, value] of Object.entries(checks as Record<string, unknown>)) {
      if (typeof value === "boolean") {
        out.push({ name: key, ok: value, detail: "" });
      } else if (value == null) {
        out.push({ name: key, ok: null, detail: "" });
      } else if (typeof value === "string" || typeof value === "number") {
        out.push({ name: key, ok: null, detail: String(value) });
      } else {
        out.push({ name: key, ok: null, detail: JSON.stringify(value) });
      }
    }
  }
  return out;
}

/**
 * Formats the structured Director Mode Audit Scorecard for the main agent:
 * overall pass/fail plus, for each scenario, its PASS/FAIL verdict, executed
 * checks, reported issues, and per-scenario/run timings.
 *
 * Supports the report JSON emitted by `scripts/director-audit.mjs`
 * (`results`, `scenariosRun`, `passed`, `failed`, `sessionSecs`, object-form
 * `checks`) as well as the legacy `scenarios` / `scenarioCount` shape.
 */
function formatDirectorScorecard(report: any, scenario: string): string {
  const L: string[] = [];
  L.push(`# 🎬 Director Mode Audit Scorecard — ${report.ok ? "✅ PASS" : "❌ FAIL"}`);

  // Build-failure report from the harness: { ok: false, stage, error }.
  if (report.stage != null || report.error != null) {
    L.push(
      `Audit aborted at stage \`${String(report.stage ?? "unknown")}\`: ${String(report.error ?? "unknown error")}`
    );
    return L.join("\n");
  }

  // --- Per-Scenario Results --------------------------------------------------
  // `results` is the current harness shape; `scenarios` is the legacy shape.
  const scenarios: any[] = Array.isArray(report.results)
    ? report.results
    : Array.isArray(report.scenarios)
      ? report.scenarios
      : [];
  const passedCount =
    typeof report.passed === "number" && Number.isFinite(report.passed)
      ? report.passed
      : scenarios.filter((sc) => sc.ok === true || sc.pass === true).length;
  const failedCount =
    typeof report.failed === "number" && Number.isFinite(report.failed)
      ? report.failed
      : scenarios.length - passedCount;
  const totalIssues =
    typeof report.totalIssues === "number" && Number.isFinite(report.totalIssues)
      ? report.totalIssues
      : (Array.isArray(report.issues) ? report.issues : []).length;

  L.push(
    `Scenario: \`${scenarioLabel(scenario)}\` · Scenarios audited: ${fmtNum(report.scenarioCount ?? report.scenariosRun ?? scenarios.length, 0)} · Passed: ${fmtNum(passedCount, 0)} · Failed: ${fmtNum(failedCount, 0)} · Total issues: ${fmtNum(totalIssues, 0)}`
  );
  if (report.ranAt) L.push(`Ran at: ${String(report.ranAt)}`);
  L.push("");

  if (scenarios.length === 0) {
    L.push("## ⚠️ No per-scenario results were recorded in this report.");
    L.push("");
  } else {
    L.push("## 🧪 Scenario Results");
    for (const sc of scenarios) {
      const name = String(sc.name ?? sc.scenario ?? sc.id ?? "unknown");
      const pass = sc.ok === true || sc.pass === true;
      const checks = normalizeScenarioChecks(sc.checks);
      const issues: string[] = Array.isArray(sc.issues) ? sc.issues : [];
      L.push(`### ${pass ? "✅" : "❌"} ${name} — ${pass ? "PASS" : "FAIL"}`);
      L.push(
        `- Checks: ${fmtNum(sc.checksPassed ?? checks.filter((c) => c.ok === true).length, 0)}/${fmtNum(sc.checksTotal ?? checks.length, 0)} passed · Issues: ${fmtNum(issues.length, 0)} · Duration: ${
          sc.durationMs != null ? `${fmtNum(sc.durationMs)}ms` : sc.durationSecs != null ? `${fmtNum(sc.durationSecs)}s` : "n/a"
        }`
      );
      if (checks.length > 0) {
        L.push("- Checks:");
        for (const c of checks) {
          const cOk = c.ok === true ? "✅" : c.ok === false ? "❌" : "—";
          const detail = c.detail ? ` — ${c.detail}` : "";
          L.push(`    - ${cOk} \`${c.name}\`${detail}`);
        }
      }
      if (issues.length > 0) {
        L.push("- Issues:");
        for (const i of issues) L.push(`    - ${typeof i === "string" ? i : JSON.stringify(i)}`);
      }
      L.push("");
    }
  }

  // --- Top-Level Issues -------------------------------------------------------
  const issues: string[] = Array.isArray(report.issues) ? report.issues : [];
  if (issues.length === 0) {
    L.push("## ✅ Zero Issues");
  } else {
    L.push("## 🚫 Issues (must be fixed before `git commit`)");
    for (const i of issues) L.push(`- ${typeof i === "string" ? i : JSON.stringify(i)}`);
  }
  L.push("");

  // --- Timings ------------------------------------------------------------------
  L.push("## ⏱️ Timings");
  if (report.buildMs != null) L.push(`- Server build: ${fmtNum(report.buildMs)}ms`);
  if (report.sessionMs != null) L.push(`- Headless Chromium session: ${fmtNum(report.sessionMs)}ms`);
  if (report.sessionSecs != null) L.push(`- Headless Chromium session: ${fmtNum(report.sessionSecs)}s`);
  if (report.totalMs != null) L.push(`- Total audit: ${fmtNum(report.totalMs)}ms`);
  for (const sc of scenarios) {
    const name = String(sc.name ?? sc.scenario ?? sc.id ?? "unknown");
    const dur =
      sc.durationMs != null
        ? `${fmtNum(sc.durationMs)}ms`
        : sc.durationSecs != null
          ? `${fmtNum(sc.durationSecs)}s`
          : "n/a";
    L.push(`- Scenario \`${name}\`: ${dur}`);
  }
  L.push("");

  const shotNames = (report.screenshots || [])
    .filter((p: unknown) => path.extname(String(p)).toLowerCase() === ".png")
    .map((p: unknown) => path.basename(String(p)))
    .join("`, `");
  L.push(
    `Screenshots from this run: \`${shotNames || "none"}\` (key frames are attached above). Inspect them for missing/incorrect hidden-feature visuals — shrine auras, cryptid overlays, relic orbs, hybrid strains, telegraph decals, combo badges, and Almanac/trophy UI. (Cached report: \`${REPORT_PATH.join("/")}\`.)`
  );
  return L.join("\n");
}

export default function directorModeExtension(pi: ExtensionAPI) {
  // Custom Tool: director_audit
  pi.registerTool({
    name: "director_audit",
    label: "Director Mode Audit (Hidden/Endgame/Living-World Features)",
    description:
      "Runs `scripts/director-audit.mjs` (builds `green-tech-server` unless skipped, spawns an isolated ephemeral server with `GT2_DEV_TEST=1`, drives it through `/api/dev/director` scenarios, and captures headless Chromium screenshots). Returns a Director Mode Audit Scorecard — per-scenario PASS/FAIL (shrines, cryptids, relics, hybrids, climate, combo SSS, almanac/trophies, or a custom JSON scenario file), executed checks, issues, and timings — plus up to 6 PNG screenshots. Use it to verify hidden, endgame, and living-world features that `playtest_verify` cannot reach in a normal session.",
    promptSnippet:
      "Run Director Mode audit of hidden/endgame/living-world features (shrines, cryptids, relics, hybrids, climate, combo SSS, almanac/trophies) via GT2_DEV_TEST=1 /api/dev/director scenarios + headless Chromium; returns per-scenario PASS/FAIL scorecard with screenshots",
    promptGuidelines: [
      "Call `director_audit` after implementing or changing hidden/endgame/living-world features (Shrines, Cryptids, Relics, Hybrids, Climate Events, Combo SSS, Almanac/Trophies) — `playtest_verify` alone cannot exercise those in a normal session.",
      "Pass `scenario: \"all\"` (default) for a full sweep, or a specific scenario such as `\"shrines\"`, `\"cryptids\"`, `\"relics\"`, `\"hybrids\"`, `\"climate\"`, `\"combo\"`, or `\"almanac\"`, or the path to a custom JSON scenario file.",
      "Set `skipBuild: true` only when no Rust files changed since the last build.",
    ],
    parameters: Type.Object({
      scenario: Type.Optional(
        Type.String({
          description:
            "Scenario to audit: 'all' (default) runs every built-in scenario; one of 'shrines' | 'cryptids' | 'relics' | 'hybrids' | 'climate' | 'combo' | 'almanac' runs a single scenario; any other string is treated as the path to a custom JSON scenario file (passed to the harness as --scenario=<value>).",
        })
      ),
      skipBuild: Type.Optional(
        Type.Boolean({
          description: "Skip `cargo build -p green-tech-server` only if no Rust files changed (default: false).",
        })
      ),
    }),

    async execute(_toolCallId, params, _signal, onUpdate, ctx) {
      const cwd = ctx.sessionManager.getCwd();
      const scriptPath = path.join(cwd, ...SCRIPT_PATH);
      const scenario = String(params.scenario || "all");
      const skipBuild = params.skipBuild === true;

      onUpdate?.({
        content: [
          {
            type: "text",
            text: `Running Director Mode audit (scenario: ${scenario}${skipBuild ? ", skip-build" : ""}): building server (if needed), spawning ephemeral GT2_DEV_TEST=1 server, driving /api/dev/director scenarios, and capturing headless Chromium screenshots...`,
          },
        ],
        details: { status: "running", scenario, skipBuild },
      });

      const args = [scriptPath, `--scenario=${scenario}`];
      if (skipBuild) args.push("--skip-build");

      const res = spawnSync("node", args, {
        cwd,
        encoding: "utf8",
        timeout: RUN_TIMEOUT_MS,
      });

      const reportPath = path.join(cwd, ...REPORT_PATH);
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
              text: `director_audit failed to produce a report (exit ${res.status}):\nSTDOUT:\n${res.stdout}\nSTDERR:\n${res.stderr}`,
            },
          ],
          details: { ok: false, exitCode: res.status, scenario, skipBuild },
        };
      }

      const content: Array<
        { type: "text"; text: string } | { type: "image"; data: string; mimeType: string }
      > = [
        {
          type: "text",
          text: formatDirectorScorecard(report, report.scenario || scenario),
        },
      ];

      // Attach up to 6 PNG screenshots from the report, in stable
      // natural-sort order so key frames land first.
      const shots: string[] = Array.isArray(report.screenshots)
        ? report.screenshots.map((p: unknown) => String(p))
        : [];
      const selected = shots
        .filter((p: string) => path.extname(p).toLowerCase() === ".png")
        .sort((a: string, b: string) => a.localeCompare(b, undefined, { numeric: true }))
        .slice(0, SHOT_CAP);
      for (const shotPath of selected) {
        if (fs.existsSync(shotPath)) {
          content.push({
            type: "image",
            data: fs.readFileSync(shotPath).toString("base64"),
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

  // Slash command: /director
  pi.registerCommand("director", {
    description:
      "Run the Director Mode audit for a scenario (all, shrines, cryptids, relics, hybrids, climate, combo, almanac, or a JSON scenario file path) and send the scorecard + screenshots to the agent",
    handler: async (args, _ctx) => {
      const scenario = String(args || "").trim() || "all";
      pi.sendUserMessage(
        `Run the \`director_audit\` tool now with scenario "${scenario}", then inspect the Director Mode Audit Scorecard (per-scenario PASS/FAIL, checks, issues, timings) and the attached screenshots. Fix every failing or disconnected hidden/endgame/living-world feature (Shrines, Cryptids, Relics, Hybrids, Climate Events, Combo SSS, Almanac/Trophies) it reports, then re-run \`director_audit\` until the scorecard passes.`
      );
    },
  });
}
