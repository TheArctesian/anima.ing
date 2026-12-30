// What each timed sub-command of the hub shares: its options, the checks before a run, one hub for each run, polling.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { psql, removeClone, startServer, stopServer } from "../postgres.ts";
import { RUNS_DIR } from "../run-record.ts";
import { commitOf } from "../count/tree.ts";
import type { Target } from "./operations.ts";
import { seedsOf } from "./seeds/seed.ts";
import { graphql, startHub, stopHub, FLEET_CLUSTER, type Answer, type HubSession } from "./session.ts";

export class BenchError extends Error {}
export interface BenchContext {
  tree: string;
  commit: string;
  fleet: string;
  runs: number;
  port: number;
  /** `--clone`: each run on a copy-on-write clone of the fleet cluster (see `openFleet`). */
  clone: boolean;
  /** `--seed a,b`: extra rows for each run database (see `seeds/seed.ts`). */
  seeds: string[];
  /** `--data-keys`: the hub can seal positions and files. */
  dataKeys: boolean;
}
/** A `timeout` or a Ctrl-C ends the harness through `exit`, so that no hub is left holding the template database. */
process.once("SIGTERM", () => process.exit(143));
process.once("SIGINT", () => process.exit(130));
export function benchContext(root: string, args: string[], defaultPort: number): BenchContext {
  const tree = valueOf(args, "--tree") ?? root;
  const fleet = valueOf(args, "--fleet") ?? "fleet_1000";
  if (!existsSync(join(tree, "target", "release", "anima-hub"))) throw new BenchError(`no release anima-hub in ${tree}/target/release`);
  if (!existsSync(join(RUNS_DIR, `fleet-volumes-${fleet}.json`))) throw new BenchError(`fleet ${fleet} is not made: bench.ts fleet --kind ...`);
  return { tree, commit: commitOf(tree, "HEAD"), fleet, runs: numberOf(args, "--runs", 5), port: numberOf(args, "--port", defaultPort), clone: args.includes("--clone"), seeds: seedsOf(valueOf(args, "--seed")), dataKeys: args.includes("--data-keys") };
}
/** Run `body` once for each run, each on a hub of its own, and stop the server when no other harness run is left. */
export async function eachRun(context: BenchContext, body: (hub: HubSession, run: number) => Promise<void>, env?: Record<string, string>): Promise<number> {
  try {
    for (let run = 1; run <= context.runs; run++) {
      const hub = startHub({ tree: context.tree, fleet: context.fleet, port: context.port, clone: context.clone, seeds: context.seeds, dataKeys: context.dataKeys, ...(env === undefined ? {} : { env }) });
      const killOnExit = (): void => {
        hub.process.kill("SIGKILL");
        if (hub.clone) removeClone(hub.server);
      };
      process.on("exit", killOnExit);
      try {
        await body(hub, run);
      } finally {
        process.off("exit", killOnExit);
        await stopHub(hub, true);
      }
    }
    return 0;
  } catch (error) {
    if (!(error instanceof BenchError)) throw error;
    console.error(`bench: ${error.message}`);
    return 1;
  } finally {
    if (!context.clone) stopServer(startServer(FLEET_CLUSTER));
  }
}
/** `null` when the answer holds data and no error; otherwise why not. */
export function problemOf(answer: Answer): string | null {
  const body = answer.body as { data?: unknown; errors?: { message?: string }[] } | null;
  if (answer.status !== 200) return `HTTP ${answer.status}`;
  if (body?.errors !== undefined) return `GraphQL error: ${body.errors[0]?.message ?? "unknown"}`;
  return body?.data === undefined || body.data === null ? "no data" : null;
}
/** A connection refused is the normal answer before the listener is up (`null`); any other failure of fetch is a fault. */
export function refusal(error: unknown): null {
  // Bun names the same refusal in one of two ways, by the path that the connection took.
  if (error instanceof Error && ["ECONNREFUSED", "ConnectionRefused"].includes((error as { code?: string }).code ?? "")) return null;
  throw error;
}
export interface FirstAnswer {
  answer: Answer;
  /** Milliseconds from `spawnedAt` to the moment that the read came back with data. */
  ms: number;
  /** Milliseconds from `spawnedAt` to the first reply of any kind (the listener is up). */
  listeningMs: number | null;
  /** Polls that failed to connect or came back with a refusal. */
  failedPolls: number;
}
/** Send the read every millisecond until it answers with data. A refused connection is the normal answer before the listener is up. */
export async function pollUntilAnswered(hub: HubSession, query: string, variables: unknown, timeoutMs = 30_000): Promise<FirstAnswer> {
  let failedPolls = 0;
  let listeningMs: number | null = null;
  let last = "no reply";
  while (performance.now() - hub.spawnedAt < timeoutMs) {
    if (hub.process.exitCode !== null) throw new BenchError(`the hub exited with ${hub.process.exitCode}; see ${hub.hubLog}`);
    const answer = await graphql(hub, query, variables).catch(refusal);
    if (answer !== null) {
      listeningMs ??= performance.now() - hub.spawnedAt;
      const problem = problemOf(answer);
      if (problem === null) return { answer, ms: performance.now() - hub.spawnedAt, listeningMs, failedPolls };
      last = problem;
    }
    failedPolls++;
    await Bun.sleep(1);
  }
  throw new BenchError(`no answer with data in ${timeoutMs} ms (last: ${last})`);
}
/** Wait until `/health` answers (it needs no database and no sign-in). */
export async function waitForHealth(hub: HubSession, timeoutMs = 30_000): Promise<void> {
  while (performance.now() - hub.spawnedAt < timeoutMs) {
    if (hub.process.exitCode !== null) throw new BenchError(`the hub exited with ${hub.process.exitCode}; see ${hub.hubLog}`);
    const reply = await fetch(`${hub.origin}/health`).catch(refusal);
    if (reply?.ok === true) return;
    await Bun.sleep(1);
  }
  throw new BenchError(`/health did not answer in ${timeoutMs} ms`);
}
/** Let the start-up jobs of the hub (partitions, retention, first ticks) finish, so that they stay out of the numbers. */
export async function settle(ms: number): Promise<void> {
  await Bun.sleep(ms);
}
/** The device that the detail screens ask for: the first with checks from `name` on, or from the middle of the fleet (by name). */
export function targetOf(hub: HubSession, name = ""): Target {
  const line = psql(hub.server, hub.database, `SELECT d.id, (SELECT c.id FROM checks.checks c WHERE c.device_id = d.id AND c.type <> 'group' ORDER BY c.interval_seconds, c.id LIMIT 1)
    FROM devices.devices d
    WHERE EXISTS (SELECT 1 FROM checks.checks c WHERE c.device_id = d.id) AND d.name >= :'name'
    ORDER BY d.name OFFSET CASE WHEN :'name' = '' THEN (SELECT count(*) / 2 FROM devices.devices) ELSE 0 END LIMIT 1;`, { name }).trim();
  const [deviceId = "", checkId = ""] = line.split("|");
  if (deviceId === "") throw new BenchError(`the fleet ${hub.database} has no device with checks`);
  return { deviceId, checkId };
}
