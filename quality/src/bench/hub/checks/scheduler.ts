// G12: the check scheduler, which looks for due checks each second: what a minute of it costs the hub and the database with 10,000 checks.
// Every probe is refused before it connects, so the cost is that of the rounds and their beats. With `--address A`, an address of this
// machine, the HTTP checks go to a listener there, and to no other address.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { psql, type Server } from "../../postgres.ts";
import { processorMs } from "../../processes.ts";
import { record } from "../../run-record.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { readStatements, resetStatements } from "../statements.ts";
import { allBut } from "./one-address.ts";
import { upkeepDone } from "./upkeep.ts";

interface Minute {
  hubMs: number;
  databaseMs: number;
  seconds: number;
  beats: number;
  /** Checks that wait for more than five seconds at the end: work that the scheduler did not reach. */
  late: number;
  statements: number;
  statementMs: number;
  slowest: string;
}
/** The server and its processes that live now; one that ended takes its time with it. */
function databaseProcesses(server: Server): number[] {
  const main = Number(readFileSync(join(server.dir, "data", "postmaster.pid"), "utf8").split("\n")[0]);
  const children = Bun.spawnSync(["pgrep", "-P", String(main)]).stdout.toString().trim().split("\n");
  return [main, ...children.filter((line) => line !== "").map(Number)];
}
const countOf = (hub: HubSession, sql: string): number => Number(psql(hub.server, hub.database, sql).trim());

async function watch(hub: HubSession, seconds: number): Promise<Minute> {
  resetStatements(hub.server, hub.database);
  const from = new Date().toISOString();
  const started = performance.now();
  const before = { hub: processorMs([hub.process.pid]), database: processorMs(databaseProcesses(hub.server)) };
  await Bun.sleep(seconds * 1000);
  const hubMs = processorMs([hub.process.pid]) - before.hub;
  const databaseMs = processorMs(databaseProcesses(hub.server)) - before.database;
  const measured = (performance.now() - started) / 1000;
  const rows = readStatements(hub.server, hub.database).sort((a, b) => b.ms - a.ms);
  return {
    hubMs, databaseMs, seconds: measured,
    beats: countOf(hub, `SELECT count(*) FROM checks.heartbeats WHERE at >= '${from}';`),
    late: countOf(hub, "SELECT count(*) FROM checks.checks WHERE NOT paused AND type NOT IN ('push', 'group') AND next_due_at < now() - interval '5 seconds';"),
    statements: rows.reduce((total, row) => total + row.calls, 0),
    statementMs: rows.reduce((total, row) => total + row.ms, 0),
    slowest: rows.slice(0, 10).map((row) => `${row.ms.toFixed(0)} ms in ${row.calls}x ${row.query}`).join(" || "),
  };
}
function print(name: string, minute: Minute): void {
  const perRound = (value: number): string => (value / minute.seconds).toFixed(3);
  console.log(`METRIC ${name}.cpu ${perRound(minute.hubMs + minute.databaseMs)} ms`);
  console.log(`METRIC ${name}.cpu.hub ${perRound(minute.hubMs)} ms`);
  console.log(`METRIC ${name}.cpu.database ${perRound(minute.databaseMs)} ms`);
  console.log(`METRIC ${name}.beats ${perRound(minute.beats)} count`);
  console.log(`METRIC ${name}.late ${minute.late} count`);
  console.log(`METRIC ${name}.statements ${perRound(minute.statements)} count`);
  console.log(`METRIC ${name}.statements.time ${perRound(minute.statementMs)} ms`);
}
export const schedulerRounds: Command = async (root, args) => {
  const context = benchContext(root, args, 18458);
  const seconds = numberOf(args, "--seconds", 60);
  const address = valueOf(args, "--address");
  let asked = 0;
  const target = address === undefined ? undefined : Bun.serve({ hostname: address, port: 0, fetch: () => { asked++; return new Response("ok"); } });
  const env = address === undefined ? undefined : { ANIMA_PROBE_DENY: allBut(address) };
  try {
    return await eachRun(context, async (hub, run) => {
      if (target !== undefined) {
        psql(hub.server, hub.database, `UPDATE checks.checks SET config = jsonb_set(config, '{url}', to_jsonb('http://${address}:${target.port}/health'::text)) WHERE type = 'http';`);
      }
      await waitForHealth(hub);
      // The first rounds after a start also give each check that was due a new time, spread over its interval.
      await settle(numberOf(args, "--settle-ms", 2000));
      const upkeep = await upkeepDone(hub);
      asked = 0;
      const minute = await watch(hub, seconds);
      if (minute.beats === 0 || (target !== undefined && asked === 0)) throw new BenchError(`${minute.beats} beats and ${asked} requests in ${seconds} s`);
      const name = target === undefined ? "CheckRound" : "CheckRound.http";
      record({
        metric: `g12-check-scheduler.${name}`, commit: context.commit, unit: "ms",
        clock: {
          start: "the processor time of the hub and of the processes of its database, from ps",
          stop: `the same after ${seconds} s, divided by the seconds (one round each second)`,
          where: "the hub at rest on the fleet, with no client; the other background loops of the hub are in it too",
        },
        samples: [(minute.hubMs + minute.databaseMs) / minute.seconds],
        counts: { run, upkeep_s: upkeep, fleet: context.fleet, http_requests: asked, ...minute },
        notes: [target === undefined ? "every probe is refused by ANIMA_PROBE_DENY" : "HTTP checks reach a listener on this machine; every other address is refused"],
      });
      print(name, minute);
      if (target !== undefined) console.log(`METRIC ${name}.requests ${(asked / minute.seconds).toFixed(3)} count`);
    }, env);
  } finally {
    await target?.stop(true);
  }
};
