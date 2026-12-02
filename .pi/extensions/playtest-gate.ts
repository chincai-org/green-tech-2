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
      "Builds `green-tech-server`, spawns an isolated ephemeral server on a free port with a fresh SQLite DB, drives headless Chromium through a live gameplay session (movement, chopping, hotbar building, tech pip upgrade, modal open), checks HUD bounding-box overlaps, client/server speed sync, and simulation invariants, and returns live PNG screenshots + pass/fail telemetry.",
    promptSnippet:
      "Run isolated server + headless Chromium visual & game-feel verification (returns screenshots + HUD/netcode/sim pass-fail metrics)",
    promptGuidelines: [
      "Always call `playtest_verify` after modifying `crates/sim`, `crates/server`, or `client/` and before running `git commit` or claiming gameplay/UI fixes are complete.",
      "Never rely on an externally running server on port 3000; `playtest_verify` automatically compiles and spawns its own isolated ephemeral server.",
    ],
    parameters: Type.Object({
      skipBuild: Type.Optional(
        Type.Boolean({
          description: "Skip `cargo build -p green-tech-server` only if no Rust files changed (default: false).",
        })
      ),
    }),

    async execute(_toolCallId, params, _signal, onUpdate, ctx) {
      const cwd = ctx.sessionManager.getCwd();
      const scriptPath = path.join(cwd, "scripts", "playtest-harness.mjs");

      onUpdate?.({
        content: [
          {
            type: "text",
            text: "Building `green-tech-server`, spawning ephemeral server, and running headless Chromium playtest...",
          },
        ],
        details: { status: "running" },
      });

      const args = [scriptPath];
      if (params.skipBuild) args.push("--skip-build");

      const res = spawnSync("node", args, {
        cwd,
        encoding: "utf8",
        timeout: 240000,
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
          details: { ok: false, exitCode: res.status },
        };
      }

      const summaryLines: string[] = [
        `# Autonomous Playtest & Visual/Feel Report — ${report.ok ? "✅ PASS" : "❌ FAIL"}`,
        `- **Ephemeral Server:** \`${report.ephemeralServer?.url || "N/A"}\` (auto-spawned & torn down cleanly)`,
        `- **Walking Feel:** client moved \`${report.movementTelemetry?.clientMovedPx}px\`, server moved \`${report.movementTelemetry?.serverMovedPx}px\`, post-stop slideback \`${report.movementTelemetry?.postStopSlidebackPx}px\`, max server/client gap \`${report.movementTelemetry?.maxServerClientGapPx}px\``,
        `- **DOM Mutation Rate:** \`${report.movementTelemetry?.domMutationsPerSec}/sec\``,
        `- **Interactions:** hotbar select=\`${report.interactionTelemetry?.hotbarStayedSelectedAfter250ms}\`, sapling placed=\`${report.interactionTelemetry?.saplingPlaced}\`, tech pip bought=\`${report.interactionTelemetry?.pipBought}\`, store modal open=\`${report.interactionTelemetry?.modalOpen}\``,
        `- **HUD Overlaps (1280×720):** \`${(report.hudOverlaps || []).length}\` collision(s)`,
        "",
      ];

      if (report.issues && report.issues.length > 0) {
        summaryLines.push("## ❌ Blocking Issues Detected (Must Fix Before Commit)");
        for (const issue of report.issues) {
          summaryLines.push(`- ${issue}`);
        }
        summaryLines.push("");
      } else {
        summaryLines.push("## ✅ All HUD, Netcode, Gameplay, and Simulation Feel Checks Passed!");
        summaryLines.push("");
      }

      summaryLines.push(
        "Inspect the attached live screenshots (`01-spawn-hud.png`, `02-gameplay-action.png`, `03-modal-store.png`) for any visual clutter, sprite misalignment, or HUD overlap."
      );

      const content: Array<
        { type: "text"; text: string } | { type: "image"; data: string; mimeType: string }
      > = [{ type: "text", text: summaryLines.join("\n") }];

      for (const shotPath of report.screenshots || []) {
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
    description: "Run isolated ephemeral server + headless Chromium visual/feel playtest and send results to the agent",
    handler: async (_args, _ctx) => {
      pi.sendUserMessage(
        "Run the `playtest_verify` tool now, inspect the attached screenshots and telemetry report, and fix all reported `[HUD_OVERLAP]`, `[NETCODE_BUG]`, `[SIM_BUG]`, `[BALANCE_BUG]`, and `[FEEL_FAIL]` issues."
      );
    },
  });
}
