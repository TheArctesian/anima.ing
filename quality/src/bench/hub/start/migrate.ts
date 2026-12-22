// S6: `anima-hub migrate` on a fleet database that has no pending migration, as it runs before each start of the hub.
import { rmSync } from "node:fs";
import { join } from "node:path";
import { numberOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { removeClone } from "../../postgres.ts";
import { releaseBinary } from "../../processes.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { BenchError, benchContext } from "../runs.ts";
import { hubEnvironment, hubFolder, openFleet } from "../session.ts";

/** Always on a clone of the fleet cluster: `--requests` runs of the command, after one that is not timed. */
export const migrateCurrent: Command = async (root, args) => {
  const context = benchContext(root, args, 18445);
  const { server, database } = openFleet(context.fleet, true);
  const folder = hubFolder(server, database);
  try {
    const env = hubEnvironment(folder, join(folder, "owner.url"), context, context.port);
    const migrate = async (): Promise<number> => {
      const started = performance.now();
      const child = Bun.spawn([releaseBinary(context.tree, "anima-hub"), "migrate"], { env, stdout: "ignore", stderr: "inherit" });
      if ((await child.exited) !== 0) throw new BenchError(`anima-hub migrate ended with ${String(child.exitCode)}`);
      return performance.now() - started;
    };
    const first = await migrate();
    const samples: number[] = [];
    for (let i = 0; i < numberOf(args, "--requests", 20); i++) samples.push(await migrate());
    record({
      metric: "s6-hub-migrate",
      commit: context.commit,
      unit: "ms",
      clock: { start: "performance.now() just before the spawn of `anima-hub migrate`", stop: "the process ended with 0", where: "the harness (bun)" },
      samples,
      counts: { fleet: context.fleet, first_ms: first },
      notes: ["the owner role, on a database that the same binary migrated: nothing is pending"],
    });
    console.log(`METRIC hub_migrate ${summarise(samples).median.toFixed(3)} ms`);
    console.log(`METRIC hub_migrate_first ${first.toFixed(3)} ms`);
    return 0;
  } finally {
    rmSync(folder, { recursive: true, force: true });
    removeClone(server);
  }
};
