// G13: the hub at rest for a minute: every background loop together, on a database with no device (`--fleet fleet_empty`).
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import { atRest, slowest } from "./at-rest.ts";

export const idle: Command = async (root, args) => {
  const context = benchContext(root, args, 18459);
  const seconds = numberOf(args, "--seconds", 60);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 10_000));
    const rest = await atRest(hub, seconds);
    if (rest.statements === 0) throw new BenchError("the hub ran no statement: its loops do not run");
    const perMinute = (value: number): number => (value * 60) / rest.seconds;
    const often = [...rest.rows].sort((a, b) => b.calls - a.calls).slice(0, 15).map((row) => `${row.calls}x ${row.query}`).join(" || ");
    record({
      metric: "g13-hub-idle", commit: context.commit, unit: "ms",
      clock: {
        start: "the processor time of the hub and of the processes of its database, from ps",
        stop: `the same after ${seconds} s, for each minute`,
        where: "the hub at rest with no client",
      },
      samples: [perMinute(rest.hubMs + rest.databaseMs)],
      counts: {
        run, fleet: context.fleet, seconds: rest.seconds, hub_ms: rest.hubMs, database_ms: rest.databaseMs, statements: rest.statements,
        statement_ms: rest.statementMs, most_called: often, slowest: slowest(rest.rows, 10),
      },
      notes: ["ps counts in steps of 10 ms on macOS; the time of the database holds its own background processes"],
    });
    console.log(`METRIC Idle.cpu ${perMinute(rest.hubMs + rest.databaseMs).toFixed(1)} ms`);
    console.log(`METRIC Idle.cpu.hub ${perMinute(rest.hubMs).toFixed(1)} ms`);
    console.log(`METRIC Idle.cpu.database ${perMinute(rest.databaseMs).toFixed(1)} ms`);
    console.log(`METRIC Idle.statements ${perMinute(rest.statements).toFixed(1)} count`);
    console.log(`METRIC Idle.statements.time ${perMinute(rest.statementMs).toFixed(1)} ms`);
  });
};
