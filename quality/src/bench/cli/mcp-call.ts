// S10: one MCP tool call. `anima mcp --read-only` runs against the real hub (a fleet copy); the time of the process start to the
// answer of `initialize`, the first `anima_fleet_overview` call, and twenty warm calls in the same process. The same GraphQL
// document sent straight to the hub gives the hub's share.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { graphql, startHub, stopHub } from "../hub/session.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { commitOf } from "../count/tree.ts";
import { animaEnvironment, throwawayHome } from "./environment.ts";
import { McpFailed, openMcp } from "./mcp-session.ts";
import { pinned, releaseBinary, waitForHub } from "../processes.ts";

const WARM_CALLS = 20;
const OVERVIEW_DOCUMENT = ["crates", "anima-cli", "src", "mcp", "tools", "devices", "overview.graphql"];

interface ProcessRun {
  /** The first call, then the warm ones. */
  calls: number[];
  startToInitializeMs: number;
  initializeMs: number;
  resultBytes: number;
  exitCode: number;
}

/** One `anima mcp --read-only` process: start, initialize, the first call and the warm calls, then its end. */
async function oneProcess(tree: string, env: Record<string, string>): Promise<ProcessRun> {
  const spawned = performance.now();
  const session = openMcp(pinned([releaseBinary(tree, "anima"), "mcp", "--read-only"]), env);
  const initialize = await session.request("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "harness", version: "1" } });
  const startToInitializeMs = performance.now() - spawned;
  session.notify("notifications/initialized");
  const calls: number[] = [];
  let resultBytes = 0;
  for (let at = 0; at < 1 + WARM_CALLS; at++) {
    const call = await session.request("tools/call", { name: "anima_fleet_overview", arguments: {} });
    if (call.message.result?.isError !== false) throw new McpFailed("anima_fleet_overview", JSON.stringify(call.message).slice(0, 400));
    calls.push(call.ms);
    resultBytes = call.bytes;
  }
  const closed = await session.close();
  return { calls, startToInitializeMs, initializeMs: initialize.ms, resultBytes, exitCode: closed.exitCode };
}

export async function mcpCall(root: string, args: string[]): Promise<number> {
  const tree = valueOf(args, "--tree") ?? root;
  const runs = numberOf(args, "--runs", 5);
  const hub = startHub({ tree, fleet: valueOf(args, "--fleet") ?? "fleet_small", port: numberOf(args, "--port", 18465) });
  const home = throwawayHome();
  try {
    await waitForHub(hub.origin);
    const document = readFileSync(join(tree, ...OVERVIEW_DOCUMENT), "utf8");
    const direct: number[] = [];
    let directBytes = 0;
    for (let at = 0; at < 5 + WARM_CALLS; at++) {
      const answer = await graphql(hub, document);
      if (answer.status !== 200) throw new McpFailed("direct overview", `status ${answer.status}`);
      if (at >= 5) direct.push(answer.ms);
      directBytes = answer.bytes;
    }
    const commit = commitOf(tree, "HEAD");
    const env = animaEnvironment({ home, hub: hub.origin, token: hub.token });
    for (let run = 1; run <= runs; run++) {
      const { calls, startToInitializeMs, initializeMs, resultBytes, exitCode } = await oneProcess(tree, env);
      const warm = calls.slice(1);
      const path = record({
        metric: "s10-mcp",
        commit,
        unit: "ms",
        clock: {
          start: "write of `tools/call anima_fleet_overview` to the stdin of `anima mcp --read-only`",
          stop: "the answer line with the same id on its stdout",
          where: "harness process; anima pinned 0-3,12-15; hub warm on loopback with a fleet copy",
        },
        samples: warm,
        counts: {
          first_call_ms: Math.round((calls[0] ?? Number.NaN) * 100) / 100,
          start_to_initialize_ms: Math.round(startToInitializeMs * 100) / 100,
          initialize_answer_ms: Math.round(initializeMs * 100) / 100,
          direct_hub_median_ms: Math.round(summarise(direct).median * 100) / 100,
          direct_hub_p95_ms: Math.round(summarise(direct).p95 * 100) / 100,
          mcp_over_direct_median_ms: Math.round((summarise(warm).median - summarise(direct).median) * 100) / 100,
          tool_result_bytes: resultBytes,
          direct_answer_bytes: directBytes,
          anima_exit_code: exitCode,
        },
        notes: [`run ${run}/${runs}; fleet ${hub.database}; the hub was warmed with 5 direct requests first; the first call of each process is in counts, not in samples`],
      });
      console.log(`s10-mcp run ${run}: init ${startToInitializeMs.toFixed(1)} ms, first ${calls[0]?.toFixed(1)} ms, warm median ${summarise(warm).median.toFixed(2)} ms -> ${path}`);
    }
    return 0;
  } finally {
    await stopHub(hub);
  }
}
