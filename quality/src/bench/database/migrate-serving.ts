// D11: the answers of the previous hub while the hub of this tree migrates the database below it (ROL-069), on a whole fleet with 20,000
// sessions. The version gate asks the same of a database with one device. The read is the short one of that gate, because the whole
// Devices page takes longer than the migration and would hide its locks.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { counted, NO_ANSWERS, type Answers } from "../../../../deploy/versions/answers.ts";
import { numberOf, valueOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { benchContext, BenchError, problemOf, waitForHealth } from "../hub/runs.ts";
import { graphql, hubEnvironment, startHub, stopHub, type HubSession } from "../hub/session.ts";
import { retentionEnd } from "../hub/upkeep/retention.ts";
import { psql, removeClone } from "../postgres.ts";
import { releaseBinary } from "../processes.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";

const READ = "query { devices(first: 50) { edges { node { name } } } }";
const EVERY_MS = 2;
/** The locks of a migration end with its last transaction, so the answers just after it count too. */
const AFTER_MS = 1000;
const PORT = 18471;

const applied = (hub: HubSession): number => Number(psql(hub.server, hub.database, "SELECT count(*) FROM public._sqlx_migrations WHERE success;").trim());

/** `anima-hub migrate` of `tree` as the owner role, beside the hub that serves. */
async function migrate(tree: string, hub: HubSession): Promise<number> {
  const env = hubEnvironment(hub.folder, join(hub.folder, "owner.url"), { tree, fleet: "" }, PORT);
  const started = performance.now();
  const process = Bun.spawn([releaseBinary(tree, "anima-hub"), "migrate"], { env, stdout: "ignore", stderr: "inherit" });
  const code = await process.exited;
  if (code !== 0) throw new BenchError(`anima-hub migrate of ${tree} ended with ${code}`);
  return performance.now() - started;
}

async function askWhile(hub: HubSession, more: () => boolean): Promise<Answers> {
  let answers = NO_ANSWERS;
  while (more()) {
    const answer = await graphql(hub, READ);
    answers = counted(answers, answer.ms, problemOf(answer) ?? undefined);
    await Bun.sleep(EVERY_MS);
  }
  return answers;
}

interface Update {
  slowestMs: number;
  migrateMs: number;
  answers: number;
  /** The slowest answer in as long a time with no migration. */
  quietMs: number;
}

async function update(hub: HubSession, previous: string, tree: string): Promise<Update> {
  psql(hub.server, hub.database, readFileSync(join(import.meta.dir, "undo-since-0-8-42.sql"), "utf8"));
  const before = applied(hub);
  // The previous release refuses a database that is not its own, and finds nothing to do on one that is.
  await migrate(previous, hub);
  if (applied(hub) !== before) throw new BenchError("the previous release found migrations of its own to run");
  const quietEnd = performance.now() + AFTER_MS;
  const quiet = await askWhile(hub, () => performance.now() < quietEnd);
  let end = Number.POSITIVE_INFINITY;
  const asking = askWhile(hub, () => performance.now() < end);
  const migrateMs = await migrate(tree, hub).finally(() => { end = performance.now() + AFTER_MS; });
  const during = await asking;
  if (applied(hub) !== before + 4) throw new BenchError(`${applied(hub) - before} migrations ran, not 4`);
  for (const answers of [quiet, during]) if (answers.failed > 0) throw new BenchError(`${answers.failed} of ${answers.count} answers failed: ${answers.firstFailure ?? "?"}`);
  return { slowestMs: during.slowestMs, migrateMs, answers: during.count, quietMs: quiet.slowestMs };
}

export const migrateServing: Command = async (root, args) => {
  const context = benchContext(root, args, PORT);
  const previous = valueOf(args, "--previous");
  if (previous === undefined) throw new Error("bench: --previous names a folder with target/release/anima-hub of the release 0.8.42");
  const hub = startHub({ tree: previous, fleet: context.fleet, port: PORT, clone: true, seeds: ["sessions"] });
  const killOnExit = (): void => {
    hub.process.kill("SIGKILL");
    removeClone(hub.server);
  };
  process.on("exit", killOnExit);
  try {
    await waitForHealth(hub);
    // The hub cleans up at its start; an update comes long after that.
    await retentionEnd(hub);
    const updates: Update[] = [];
    for (let i = 0; i < numberOf(args, "--requests", 5); i++) updates.push(await update(hub, previous, context.tree));
    const of = (pick: (one: Update) => number): number => summarise(updates.map(pick)).median;
    record({
      metric: "d11-migrate-serving", commit: context.commit, unit: "ms", samples: updates.map((one) => one.slowestMs),
      clock: { start: "the previous hub is asked for the names of 50 devices", stop: "its answer came: the slowest of those from the start of the migration to 1 s after its end", where: "the harness, over loopback" },
      counts: { fleet: context.fleet, migrate_ms: of((one) => one.migrateMs), answers: of((one) => one.answers), slowest_quiet_ms: of((one) => one.quietMs) },
      notes: ["the server of the harness flushes nothing to the disk, so each commit is shorter than in production"],
    });
    console.log(`METRIC migrate_serving.slowest ${of((one) => one.slowestMs).toFixed(2)} ms`);
    console.log(`METRIC migrate_serving.slowest.max ${Math.max(...updates.map((one) => one.slowestMs)).toFixed(2)} ms`);
    console.log(`METRIC migrate_serving.slowest.quiet ${of((one) => one.quietMs).toFixed(2)} ms`);
    console.log(`METRIC migrate_serving.migrate ${of((one) => one.migrateMs).toFixed(2)} ms`);
    console.log(`METRIC migrate_serving.answers ${of((one) => one.answers)} count`);
    return 0;
  } catch (error) {
    if (!(error instanceof BenchError)) throw error;
    console.error(`bench: ${error.message}`);
    return 1;
  } finally {
    process.off("exit", killOnExit);
    await stopHub(hub, true);
  }
};
