// D12 and D13: the functions that make and drop the day partitions of `metrics.samples`, called as the role of the hub. The functions of
// the checks, the events and the notifications have the same shape.
import { numberOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { BenchError, benchContext } from "../../hub/runs.ts";
import { openFleet } from "../../hub/session.ts";
import { psql, removeClone, type Server } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";

const TODAY = "date_trunc('day', now(), 'UTC')";

/** The `Time:` lines that psql prints for each statement after `\timing on`. */
export function timesOf(output: string): number[] {
  return [...output.matchAll(/^Time: ([\d.]+) ms/gm)].map((match) => Number(match[1]));
}

/** A clone of the fleet that no autovacuum works in, removed when the process ends. */
function openClone(fleet: string): { server: Server; database: string } {
  const { server, database } = openFleet(fleet, true);
  process.on("exit", () => removeClone(server));
  psql(server, database, "ALTER SYSTEM SET autovacuum = off;");
  psql(server, database, "SELECT pg_reload_conf();");
  return { server, database };
}

function partitions(server: Server, database: string): string[] {
  return psql(server, database, `SELECT c.relname FROM pg_inherits i JOIN pg_class c ON c.oid = i.inhrelid
    WHERE i.inhparent = 'metrics.samples'::regclass ORDER BY 1;`).trim().split("\n");
}

/** Drops the days up to and with that of the partition `last`. */
const dropUpTo = (last: string): string => `SELECT metrics.drop_day_partitions_before(to_date(right('${last}', 8), 'YYYYMMDD') + 1, now());`;

/** One daily run on a hub that ran yesterday: the last of the eight days is new, and the oldest day is past its period. Both commit. */
export const partitionDay: Command = (root, args) => {
  const context = benchContext(root, args, 0);
  const { server, database } = openClone(context.fleet);
  const ensure = (first: number, days: number): string =>
    `SELECT metrics.ensure_day_partition(day) FROM generate_series(${TODAY} + interval '${first} days', ${TODAY} + interval '${first + days} days', interval '1 day') AS day;`;
  const hub = { ...server, user: "anima_hub" };
  // The first day of a fleet is a part of a day, so it goes before the timed run.
  psql(hub, database, `${ensure(0, 6)} ${dropUpTo(partitions(server, database)[0] ?? "")}`);
  const before = partitions(server, database);
  const oldest = before[0] ?? "";
  const bytes = Number(psql(server, database, `SELECT pg_total_relation_size('metrics.${oldest}');`).trim());
  const [ensureMs, dropMs] = timesOf(psql(hub, database, `\\timing on
    ${ensure(0, 7)}
    ${dropUpTo(oldest)}`));
  const after = partitions(server, database);
  const made = after.filter((name) => !before.includes(name)).length;
  const dropped = before.filter((name) => !after.includes(name));
  if (made !== 1 || dropped.join() !== oldest) throw new BenchError(`${made} partitions were made and [${dropped.join()}] dropped, not 1 and ${oldest}`);
  if (ensureMs === undefined || dropMs === undefined) throw new BenchError("psql gave no times");
  const ms = ensureMs + dropMs;
  record({
    metric: "d12-partition-day", commit: context.commit, unit: "ms", samples: [ms],
    clock: { start: "psql sends the statement", stop: "its answer came, after the commit", where: "psql \\timing on the socket, as the role of the hub" },
    counts: { fleet: context.fleet, ensure_ms: ensureMs, drop_ms: dropMs, partitions: before.length, dropped_bytes: bytes },
    notes: ["the server of the harness flushes nothing to the disk (fsync, synchronous_commit and full_page_writes are off)"],
  });
  console.log(`METRIC partition_day ${ms.toFixed(3)} ms`);
  console.log(`METRIC partition_day.ensure ${ensureMs.toFixed(3)} ms`);
  console.log(`METRIC partition_day.drop ${dropMs.toFixed(3)} ms`);
  console.log(`METRIC partition_day.partitions ${before.length} count`);
  console.log(`METRIC partition_day.dropped_bytes ${bytes} bytes`);
  return 0;
};

/** The look for today's partition, which exists, that each write of results pays for; the round trip of the statement is not in it. */
export const partitionCheck: Command = (root, args) => {
  const context = benchContext(root, args, 0);
  const calls = numberOf(args, "--calls", 10_000);
  const { server, database } = openClone(context.fleet);
  const hub = { ...server, user: "anima_hub" };
  psql(hub, database, `SELECT metrics.ensure_day_partition(${TODAY});`);
  const before = partitions(server, database).length;
  const round = `DO $$ BEGIN FOR i IN 1..${calls} LOOP PERFORM metrics.ensure_day_partition(${TODAY}); END LOOP; END $$;\n`;
  const samples = timesOf(psql(hub, database, `${round}\\timing on\n${round.repeat(numberOf(args, "--rounds", 10))}`)).map((ms) => ms / calls);
  if (samples.length === 0) throw new BenchError("psql gave no times");
  if (partitions(server, database).length !== before) throw new BenchError("a call made a partition");
  const { median } = summarise(samples);
  record({
    metric: "d13-partition-check", commit: context.commit, unit: "ms", samples,
    clock: { start: "psql sends a block that calls the function in a loop", stop: "its answer came", where: "psql \\timing on the socket, as the role of the hub" },
    counts: { fleet: context.fleet, calls, partitions: before },
    notes: ["one value is the mean of a call in one block"],
  });
  console.log(`METRIC partition_check ${median.toFixed(6)} ms`);
  console.log(`METRIC partition_check.calls ${calls * samples.length} count`);
  return 0;
};
