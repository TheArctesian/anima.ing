// G14: the daily retention, which a hub also does at its start: from the start until its last statement, and how long the pushes of a
// daemon take meanwhile. Give it the seed `retention`, so that days of raw rows are past their period.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { MACHINE, openSource, pushPoints, type Source } from "../ingest.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { readStatements } from "../statements.ts";
import { slowest } from "./at-rest.ts";

const LIMIT_MS = 600_000;
const LOOK_MS = 250;
const PUSH_EVERY_MS = 100;
/** The last statement of `keep` in crates/hub/src/upkeep.rs. */
const LAST = "DELETE FROM bots.triggers";

function dayPartitions(hub: HubSession): number {
  return Number(psql(hub.server, hub.database, `SELECT count(*) FROM pg_inherits WHERE inhparent IN ('checks.heartbeats'::regclass, 'metrics.samples'::regclass);`).trim());
}
/** Milliseconds from the spawn of the hub to the end of the last statement of the retention. */
export async function retentionEnd(hub: HubSession): Promise<number> {
  while (performance.now() - hub.spawnedAt < LIMIT_MS) {
    if (readStatements(hub.server, hub.database).some((row) => row.query.startsWith(LAST))) return performance.now() - hub.spawnedAt;
    await Bun.sleep(LOOK_MS);
  }
  throw new BenchError(`the retention did not end in ${LIMIT_MS} ms`);
}
/** One push after another, at most ten a second, for as long as `more` says. */
async function pushWhile(source: Source, more: (count: number) => boolean): Promise<number[]> {
  const samples: number[] = [];
  while (more(samples.length)) {
    const { ms } = await pushPoints(source, 1, MACHINE);
    samples.push(ms);
    await Bun.sleep(Math.max(0, PUSH_EVERY_MS - ms));
  }
  return samples;
}
export const retention: Command = async (root, args) => {
  const context = benchContext(root, args, 18460);
  return eachRun(context, async (hub, run) => {
    // The hub makes the partitions of the coming week itself, so the count of those that go is from the seed.
    const expired = Number(psql(hub.server, hub.database, "SELECT count(*) FROM bench_expired_days;").trim());
    const before = dayPartitions(hub);
    await waitForHealth(hub);
    const listeningMs = performance.now() - hub.spawnedAt;
    const source = await openSource(hub);
    let ended = false;
    const end = retentionEnd(hub).finally(() => { ended = true; });
    const during = await pushWhile(source, () => !ended);
    const endMs = await end;
    const rows = readStatements(hub.server, hub.database);
    const deleted = rows.filter((row) => /^DELETE/i.test(row.query)).reduce((total, row) => total + row.rows, 0);
    const left = Number(psql(hub.server, hub.database, "SELECT count(*) FROM bench_expired_days WHERE to_regclass(partition) IS NOT NULL;").trim());
    if (expired === 0 || left !== 0) throw new BenchError(`${left} of ${expired} expired day partitions are still there`);
    if (deleted === 0) throw new BenchError("the retention deleted no aggregate row");
    await settle(numberOf(args, "--settle-ms", 5000));
    const after = await pushWhile(source, (count) => count < 100);
    const [busy, quiet] = [summarise(during), summarise(after)];
    const takenMs = endMs - listeningMs;
    record({
      metric: "g14-retention", commit: context.commit, unit: "ms",
      clock: {
        start: "/health answered for the first time, when the background work of the hub starts",
        stop: `pg_stat_statements holds the last statement of the retention, looked for each ${LOOK_MS} ms`,
        where: "a fleet copy with days of raw rows past their period, and a push of 30 series ten times a second",
      },
      samples: [takenMs],
      counts: {
        run, fleet: context.fleet, listening_ms: listeningMs, expired_partitions: expired, partitions_before: before, deleted_rows: deleted,
        pushes_during: during.length, push_during_p50: busy.median, push_during_p95: busy.p95, push_during_max: busy.max,
        push_after_p50: quiet.median, push_after_p95: quiet.p95, push_after_max: quiet.max, slowest_statements: slowest(rows, 12),
      },
      notes: ["the other daily jobs and the check scheduler of the hub run in the same time"],
    });
    console.log(`METRIC Retention.time ${takenMs.toFixed(0)} ms`);
    console.log(`METRIC Retention.partitions ${expired} count`);
    console.log(`METRIC Retention.deleted ${deleted} count`);
    for (const [name, push] of [["during", busy], ["after", quiet]] as const) {
      console.log(`METRIC Retention.push.${name}.p50 ${push.median.toFixed(2)} ms`);
      console.log(`METRIC Retention.push.${name}.p95 ${push.p95.toFixed(2)} ms`);
      console.log(`METRIC Retention.push.${name}.max ${push.max.toFixed(2)} ms`);
    }
  });
};
