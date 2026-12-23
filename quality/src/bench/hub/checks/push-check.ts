// G10: a script reports to a push check (`GET /push/{token}`): one report to each of many checks, as many machines with a cron job each send them.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { processorPerRequest } from "../daemon-routes/cpu.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { upkeepDone } from "./upkeep.ts";

/** A short window of its own for the statements, so that few of the background work fall in it. */
const COUNTED = 20;

/** The addresses of `count` different push checks; the tokens are synthetic (fleet.sql). */
function pushPaths(hub: HubSession, count: number): string[] {
  const tokens = psql(hub.server, hub.database, `SELECT push_token FROM checks.checks WHERE type = 'push' AND NOT paused ORDER BY id LIMIT ${count};`);
  const paths = tokens.trim().split("\n").map((token) => `/push/${token}?status=up&msg=backup%20done&ping=120`);
  if (paths.length < count) throw new BenchError(`the fleet has ${paths.length} push checks, not ${count}`);
  return paths;
}
async function report(hub: HubSession, path: string): Promise<number> {
  const started = performance.now();
  const reply = await fetch(`${hub.origin}${path}`);
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 200 || text !== "ok") throw new BenchError(`the push check answered HTTP ${reply.status}`);
  return ms;
}
/** The beats that carry the message of this harness: proof that each report was stored. */
const stored = (hub: HubSession): number =>
  Number(psql(hub.server, hub.database, "SELECT count(*) FROM checks.heartbeats WHERE message = 'backup done' AND at > now() - interval '1 hour';").trim());

export const pushChecks: Command = async (root, args) => {
  const context = benchContext(root, args, 18456);
  const requests = numberOf(args, "--requests", 500);
  const warmups = numberOf(args, "--warmups", 10);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const upkeep = await upkeepDone(hub);
    const paths = pushPaths(hub, warmups + requests + COUNTED);
    for (const path of paths.slice(0, warmups)) await report(hub, path);
    const samples: number[] = [];
    const processor = await processorPerRequest(hub, requests, async () => {
      for (const path of paths.slice(warmups, warmups + requests)) samples.push(await report(hub, path));
    });
    resetStatements(hub.server, hub.database);
    for (const path of paths.slice(warmups + requests)) await report(hub, path);
    const per = perRequest(readStatements(hub.server, hub.database), COUNTED);
    const beats = stored(hub);
    if (beats !== paths.length) throw new BenchError(`${paths.length} reports made ${beats} beats`);
    const time = summarise(samples);
    record({
      metric: "g10-push-check", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of GET /push/{token} with a status, a message and a ping",
        stop: "the whole response is read, in the harness (bun) on loopback",
        where: "client side, loopback; one report after the other, each to a different check of the fleet",
      },
      samples,
      counts: {
        run, upkeep_s: upkeep, fleet: context.fleet, requests, warmups, beats, statements_per_report: per.statements, rows_per_report: per.rows, statement_ms_per_report: per.ms,
        cpu_hub_ms: processor, top_statements: per.top.join(" || "),
      },
      notes: ["the processor time is without that of the hub at rest in as much time, measured just before"],
    });
    console.log(`METRIC PushCheck.p50 ${time.median.toFixed(3)} ms`);
    console.log(`METRIC PushCheck.p95 ${time.p95.toFixed(3)} ms`);
    console.log(`METRIC PushCheck.statements ${per.statements} count`);
    console.log(`METRIC PushCheck.statements.time ${per.ms.toFixed(3)} ms`);
    console.log(`METRIC PushCheck.cpu.hub ${processor.toFixed(3)} ms`);
  });
};
