// S6: from the spawn of the hub process to the first signed-in read, on the full database, that comes back with data.
import { record } from "../run-record.ts";
import type { Command } from "../command.ts";
import { documentOf } from "./documents/frozen.ts";
import { DEVICES_VARIABLES } from "./operations.ts";
import { benchContext, eachRun, pollUntilAnswered } from "./runs.ts";
import { readStatements, totalCalls } from "./statements.ts";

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
        start: "performance.now() just before Bun.spawn of `taskset -c ... anima-hub` (a new copy of the fleet, a new database, the token already in it)",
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
        "the database is a new FILE_COPY of the template: cold in shared_buffers, warm in the page cache of the operating system",
        "ANIMA_PROBE_DENY=0.0.0.0/0,::/0 keeps the scheduler from probing; the check scheduler itself still runs",
      ],
    });
    console.log(`s6-hub-start run ${run}: ${first.ms.toFixed(1)} ms (listening at ${first.listeningMs?.toFixed(1)} ms, ${calls} statements) -> ${path}`);
  });
};
