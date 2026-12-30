// S6: from the spawn of the hub process to the first signed-in read, on the full database, that comes back with data.
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import type { Command } from "../../command.ts";
import { documentOf } from "../documents/frozen.ts";
import { DEVICES_VARIABLES } from "../operations.ts";
import { benchContext, eachRun, pollUntilAnswered, settle, type BenchContext } from "../runs.ts";
import { restartHub, type HubSession } from "../session.ts";
import { readStatements, resetStatements, totalCalls } from "../statements.ts";

/** `--restarts N`: stop the hub and start it again on the database that it just used; one record for all restarts of the run. */
async function restarts(context: BenchContext, hub: HubSession, run: number, count: number): Promise<void> {
  const samples: number[] = [];
  const listening: number[] = [];
  let statements = 0;
  for (let i = 0; i < count; i++) {
    await settle(2000);
    resetStatements(hub.server, hub.database);
    await restartHub(hub);
    const next = await pollUntilAnswered(hub, documentOf("Devices"), DEVICES_VARIABLES);
    statements = totalCalls(hub.server, hub.database);
    samples.push(next.ms);
    listening.push(next.listeningMs ?? Number.NaN);
  }
  record({
    metric: "s6-hub-restart",
    commit: context.commit,
    unit: "ms",
    clock: {
      start: "performance.now() after the old process ended, just before the spawn of the new one",
      stop: "the full client `Devices` document answered with data and no error, read to the end",
      where: "the harness (bun) on loopback, polled as in s6-hub-start",
    },
    samples,
    counts: { run, fleet: context.fleet, statements_with_shutdown: statements, listening_ms: summarise(listening).median },
    notes: ["the same database and PostgreSQL server as the start before it, two seconds after the last answer; the statements hold those of the shutdown"],
  });
  console.log(`METRIC hub_restart ${summarise(samples).median.toFixed(3)} ms`);
  console.log(`METRIC hub_restart_listening ${summarise(listening).median.toFixed(3)} ms`);
}

export const hubStart: Command = async (root, args) => {
  const context = benchContext(root, args, 18443);
  const query = documentOf("Devices");
  return eachRun(context, async (hub, run) => {
    const first = await pollUntilAnswered(hub, query, DEVICES_VARIABLES);
    const calls = totalCalls(hub.server, hub.database);
    const shapes = readStatements(hub.server, hub.database).length;
    const path = record({
      metric: "s6-hub-start",
      commit: context.commit,
      unit: "ms",
      clock: {
        start: "performance.now() just before Bun.spawn of `anima-hub`, under taskset on Linux (a new copy of the fleet, a new database, the token already in it)",
        stop: "the full client `Devices` document (first page, sort STATUS, first 200) answered with data and no error, read to the end",
        where: "the harness (bun) on loopback; polled about every 1.2 ms from the spawn, a refused connection is the normal answer before the listener is up",
      },
      samples: [first.ms],
      counts: {
        run, fleet: context.fleet, listening_ms: Math.round((first.listeningMs ?? Number.NaN) * 10) / 10, failed_polls: first.failedPolls,
        answer_ms: Math.round(first.answer.ms * 10) / 10, answer_bytes: first.answer.bytes,
        statements_before_answer: calls, statement_shapes: shapes,
      },
      notes: [
        "statements: pg_stat_statements of role anima_hub in the run database, read right after the answer (a psql spawn, about 10-20 ms later), so a few statements of background jobs after the answer can be in the count",
        context.clone
          ? "the database is a copy-on-write clone of the fleet cluster: cold in shared_buffers, partly cold in the page cache of the operating system"
          : "the database is a new FILE_COPY of the template: cold in shared_buffers, warm in the page cache of the operating system",
        "ANIMA_PROBE_DENY=0.0.0.0/0,::/0 keeps the scheduler from probing; the check scheduler itself still runs",
      ],
    });
    console.log(`s6-hub-start run ${run}: ${first.ms.toFixed(1)} ms (listening at ${first.listeningMs?.toFixed(1)} ms, ${calls} statements) -> ${path}`);
    console.log(`METRIC hub_start ${first.ms.toFixed(3)} ms`);
    console.log(`METRIC hub_start_listening ${(first.listeningMs ?? Number.NaN).toFixed(3)} ms`);
    console.log(`METRIC hub_start_statements ${calls} count`);
    const again = numberOf(args, "--restarts", 0);
    if (again > 0) await restarts(context, hub, run, again);
  });
};
