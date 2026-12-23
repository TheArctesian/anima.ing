// D9: `anima-hub migrate` on an empty database of the carried server, as the first start of a new installation runs it.
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { BenchError } from "../hub/runs.ts";
import { hubEnvironment } from "../hub/session.ts";
import { psql } from "../postgres.ts";
import { releaseBinary } from "../processes.ts";
import { carriedContext, copyOfFleet, emptyDatabase, onPlace, serve, signedIn, terminate, urlFileOf, type Place } from "./place.ts";
import { report } from "./report.ts";

/** `anima-hub migrate` on the database of the place; returns its time and how many migrations the database records. */
export function migrate(tree: string, place: Place): { ms: number; migrations: number } {
  const owner = signedIn(place, "owner");
  const env = hubEnvironment(place.socketDir, urlFileOf(place, "owner"), { tree, fleet: "" }, 18999);
  const started = performance.now();
  const done = Bun.spawnSync([releaseBinary(tree, "anima-hub"), "migrate"], { env, stdout: "ignore", stderr: "inherit" });
  const ms = performance.now() - started;
  if (done.exitCode !== 0) throw new BenchError(`anima-hub migrate ended with ${done.exitCode}`);
  const migrations = Number(psql(owner, owner.database, "SELECT count(*) FROM public._sqlx_migrations WHERE success;").trim());
  if (migrations === 0) throw new BenchError("no migration was recorded");
  return { ms, migrations };
}

export const migrateFresh: Command = (root, args) => {
  const context = carriedContext(root, args);
  return onPlace(copyOfFleet(context), async (place) => {
    const serving = await serve(place);
    const samples: number[] = [];
    let migrations = 0;
    for (let i = 0; i < numberOf(args, "--requests", 3); i++) {
      emptyDatabase(place);
      const run = migrate(context.tree, place);
      samples.push(run.ms);
      migrations = run.migrations;
    }
    await terminate(serving, false);
    report(context, samples, {
      metric: "d9-migrate-fresh", name: "database_migrate_fresh", counts: { migrations },
      clock: { start: "performance.now() just before the spawn of `anima-hub migrate`", stop: "the process ended with 0", where: "the harness (bun)" },
      notes: ["the server of anima-database with its own settings, so each commit is flushed", "the programs are in the page cache of the operating system"],
    });
  });
};
