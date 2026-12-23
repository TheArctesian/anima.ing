// D15: the look for new positions of the phone that the reminders make each minute, also when no rule has a place, over a history of
// positions: `--fleet fleet_empty --seed places:1000000`. The database is migrated first, so that an index of this tree counts.
import { join } from "node:path";
import { rmSync } from "node:fs";
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { benchContext, BenchError } from "../hub/runs.ts";
import { hubEnvironment, hubFolder, openFleet } from "../hub/session.ts";
import { plant } from "../hub/seeds/seed.ts";
import { psql, removeClone } from "../postgres.ts";
import { releaseBinary } from "../processes.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { planOf, type Plan } from "./upkeep/plan.ts";

/** `samples_received` of crates/hub/src/engine/locations/store.rs, with the BATCH of crates/hub/src/engine/reminders/sweep.rs. */
const RECEIVED = `SELECT id, provider, account, sample_key, observed_at, received_at, sealed FROM locations.sample
  WHERE received_at > now() - interval '1 minute' AND received_at <= now() ORDER BY received_at, id LIMIT 5000`;
/** The one position of the last minute; it is written again for each look, so that it stays in the minute. */
const NEWEST = `INSERT INTO locations.sample (id, provider, account, sample_key, observed_at, received_at, sealed)
  VALUES (md5('bench-newest-fix')::uuid, 'owntracks', 'phone', 'newest-fix', now(), now(), decode(repeat(md5('newest'), 5), 'hex'))
  ON CONFLICT (id) DO UPDATE SET received_at = now();`;

export const newPositions: Command = (root, args) => {
  const context = benchContext(root, args, 18472);
  const { server, database } = openFleet(context.fleet, true);
  process.on("exit", () => removeClone(server));
  const folder = hubFolder(server, database);
  const migrated = Bun.spawnSync([releaseBinary(context.tree, "anima-hub"), "migrate"], {
    env: hubEnvironment(folder, join(folder, "owner.url"), context, context.port), stdout: "ignore", stderr: "inherit",
  });
  rmSync(folder, { recursive: true, force: true });
  if (migrated.exitCode !== 0) throw new BenchError(`anima-hub migrate ended with ${migrated.exitCode}`);
  plant(server, database, context.seeds);
  const look = (): Plan => {
    psql(server, database, NEWEST);
    const plan = planOf(psql({ ...server, user: "anima_hub" }, database, `EXPLAIN (ANALYZE, BUFFERS, TIMING OFF, FORMAT JSON) ${RECEIVED};`));
    if (plan.returned !== 1) throw new BenchError(`the look gave ${plan.returned} positions, not the newest one`);
    return plan;
  };
  look();
  const plans = Array.from({ length: numberOf(args, "--requests", 20) }, look);
  const rows = Number(psql(server, database, "SELECT count(*) FROM locations.sample;").trim());
  const samples = plans.map((plan) => plan.ms);
  const last = plans.at(-1);
  record({
    metric: "d15-new-positions", commit: context.commit, unit: "ms", samples,
    clock: { start: "the executor of PostgreSQL starts the statement", stop: "it ended", where: "EXPLAIN (ANALYZE, TIMING OFF), as the role of the hub" },
    counts: { fleet: context.fleet, rows, plan: JSON.stringify(last) },
    notes: ["the pages are in memory; a scan of the whole table may use the parallel workers of the server"],
  });
  console.log(`METRIC new_positions ${summarise(samples).median.toFixed(3)} ms`);
  console.log(`METRIC new_positions.rows ${rows} count`);
  console.log(`METRIC new_positions.pages ${last?.pages ?? 0} count`);
  return 0;
};
