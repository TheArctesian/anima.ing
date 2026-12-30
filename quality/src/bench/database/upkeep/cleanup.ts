// D10: one step of the daily clean-up of the hub, run as the hub runs it but rolled back, on a copy-on-write clone of a fleet. The clone
// leaves the page cache of the operating system cold, as a day of other work does.
import { valueOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { benchContext, BenchError } from "../../hub/runs.ts";
import { openFleet } from "../../hub/session.ts";
import { psql, removeClone, type Server } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { planOf, type Plan } from "./plan.ts";

interface Statement {
  name: string;
  /** `$1` stands for the bound that the hub gives. */
  sql: string;
  /** The read that finds the bound; it is not in the time. */
  bound?: string;
  /** False when a fleet with every parent in place gives it nothing to delete. */
  deletes: boolean;
}

/** The first day of a table of aggregates, which is what one daily run removes; the clock of the hub gives the same shape of statement. */
function oldestDay(table: string, key: string, parents: string): Statement {
  const name = table.split(".")[1] ?? table;
  return {
    name, deletes: true,
    sql: `DELETE FROM ${table} WHERE bucket < $1`,
    bound: `SELECT min(bucket) + interval '1 day' FROM ${table} WHERE ${key} = (SELECT id FROM ${parents} ORDER BY id LIMIT 1)`,
  };
}

/** The statements of crates/hub/src/fleet/checks/store/retention.rs and crates/hub/src/fleet/metrics/store/retention.rs. */
const STEPS: Record<string, Statement[]> = {
  "orphan-heartbeats": [{
    name: "heartbeats", deletes: false,
    sql: "DELETE FROM checks.heartbeats h WHERE NOT EXISTS (SELECT 1 FROM checks.checks c WHERE c.id = h.check_id)",
  }],
  "orphan-samples": [{
    name: "samples", deletes: false,
    sql: "DELETE FROM metrics.samples m WHERE NOT EXISTS (SELECT 1 FROM metrics.series s WHERE s.id = m.series_id)",
  }],
  "idle-series": [{
    name: "series", deletes: false,
    sql: `DELETE FROM metrics.series s
      WHERE NOT EXISTS (SELECT 1 FROM metrics.minute a WHERE a.series_id = s.id)
        AND NOT EXISTS (SELECT 1 FROM metrics.hour a WHERE a.series_id = s.id)
        AND NOT EXISTS (SELECT 1 FROM metrics.day a WHERE a.series_id = s.id)
        AND NOT EXISTS (SELECT 1 FROM metrics.samples m WHERE m.series_id = s.id AND m.at >= $1)`,
    bound: "SELECT now() - interval '7 days'",
  }],
  "trim-metric-aggregates": ["metrics.minute", "metrics.hour", "metrics.day"].map((table) => oldestDay(table, "series_id", "metrics.series")),
  "trim-uptime-aggregates": ["checks.uptime_minute", "checks.uptime_hour", "checks.uptime_day"].map((table) => oldestDay(table, "check_id", "checks.checks")),
};

/** Runs `statement` as the role of the hub and takes its changes back. The clock of each plan node is off, so only the whole is timed. */
function explain(server: Server, database: string, statement: Statement): Plan {
  const sql = statement.bound === undefined ? statement.sql
    : statement.sql.replace("$1", `'${psql(server, database, `${statement.bound};`).trim()}'::timestamptz`);
  const plan = planOf(psql({ ...server, user: "anima_hub" }, database, `BEGIN; EXPLAIN (ANALYZE, BUFFERS, TIMING OFF, FORMAT JSON) ${sql}; ROLLBACK;`));
  if (statement.deletes !== plan.deleted > 0) throw new BenchError(`${statement.name}: ${plan.deleted} rows were deleted`);
  if (plan.read === 0) throw new BenchError(`${statement.name}: no row was read`);
  return plan;
}

export const cleanup: Command = (root, args) => {
  const context = benchContext(root, args, 0);
  const step = valueOf(args, "--step") ?? "";
  const statements = STEPS[step];
  if (statements === undefined) throw new Error(`bench: --step is one of ${Object.keys(STEPS).join(", ")}`);
  const { server, database } = openFleet(context.fleet, true);
  const remove = (): void => removeClone(server);
  process.on("exit", remove);
  // Its work on the rows of the fleet's last advance would fall into some runs and not into others.
  psql(server, database, "ALTER SYSTEM SET autovacuum = off;");
  psql(server, database, "SELECT pg_reload_conf();");
  const plans = statements.map((statement) => ({ name: statement.name, ...explain(server, database, statement) }));
  const ms = plans.reduce((total, plan) => total + plan.ms, 0);
  record({
    metric: `d10-cleanup-${step}`, commit: context.commit, unit: "ms", samples: [ms],
    clock: { start: "the executor of PostgreSQL starts the statement", stop: "it ended, before the rollback", where: "EXPLAIN (ANALYZE, TIMING OFF), as the role of the hub" },
    counts: { fleet: context.fleet, plans: JSON.stringify(plans) },
    notes: ["the server of the harness flushes nothing to the disk (fsync, synchronous_commit and full_page_writes are off)"],
  });
  console.log(`METRIC cleanup ${ms.toFixed(1)} ms`);
  for (const plan of plans) {
    console.log(`METRIC cleanup.${plan.name} ${plan.ms.toFixed(1)} ms`);
    console.log(`METRIC cleanup.${plan.name}.deleted ${plan.deleted} count`);
    console.log(`METRIC cleanup.${plan.name}.rows_read ${plan.read} count`);
    console.log(`METRIC cleanup.${plan.name}.pages ${plan.pages} count`);
    console.log(`METRIC cleanup.${plan.name}.pages_from_disk ${plan.pagesFromDisk} count`);
  }
  return 0;
};
