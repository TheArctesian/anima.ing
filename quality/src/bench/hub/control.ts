// The control of S6 and of the read operations: an axum process with no Anima code that reads one row of the same PostgreSQL.
import { existsSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { databaseUrl, psql, startServer, stopServer } from "../postgres.ts";
import { record } from "../run-record.ts";
import { BenchError, benchContext, refusal, type BenchContext } from "./runs.ts";
import { FLEET_CLUSTER, hubFolder, runDatabase } from "./session.ts";

/** The cargo target of the controls crate: `cargo build --release --manifest-path quality/src/bench/controls/Cargo.toml`. */
export const CONTROLS_TARGET = process.env["ANIMA_BENCH_CONTROLS_TARGET"] ?? join(homedir(), "anima-perf-run", "controls-target");
async function timed(url: string, requests: number, warmups: number): Promise<number[]> {
  const samples: number[] = [];
  for (let i = 0; i < warmups + requests; i++) {
    const started = performance.now();
    const reply = await fetch(url);
    await reply.text();
    if (!reply.ok) throw new BenchError(`${url} answered HTTP ${reply.status}`);
    if (i >= warmups) samples.push(performance.now() - started);
  }
  return samples;
}
async function firstRow(url: string, child: Bun.Subprocess, spawnedAt: number): Promise<number> {
  while (performance.now() - spawnedAt < 30_000) {
    if (child.exitCode !== null) throw new BenchError(`the control exited with ${child.exitCode}`);
    const reply = await fetch(url).catch(refusal);
    if (reply?.ok === true) return performance.now() - spawnedAt;
    await Bun.sleep(1);
  }
  throw new BenchError("the control did not answer /row in 30 s");
}
async function oneRun(context: BenchContext, run: number, binary: string, requests: number): Promise<void> {
  const server = startServer(FLEET_CLUSTER);
  const database = runDatabase(server, context.fleet);
  const folder = hubFolder(server, database);
  try {
    const url = databaseUrl({ ...server, user: "anima_hub" }, database);
    const origin = `127.0.0.1:${context.port}`;
    const spawnedAt = performance.now();
    const child = Bun.spawn(["taskset", "-c", "0-3,12-15", binary, url, origin], { stdout: "ignore", stderr: Bun.file(join(folder, "control.log")) });
    const killOnExit = (): void => void child.kill("SIGKILL");
    process.on("exit", killOnExit);
    try {
      const startMs = await firstRow(`http://${origin}/row`, child, spawnedAt);
      const base = { commit: context.commit, unit: "ms" };
      const where = "the harness (bun) on loopback; axum with one sqlx pool and no Anima code (crates quality/src/bench/controls)";
      record({ ...base, metric: "c-axum-row.start", samples: [startMs], counts: { run, fleet: context.fleet },
        clock: { start: "performance.now() just before Bun.spawn of the control", stop: "GET /row answered 200 (one row of devices.devices read)", where } });
      for (const route of ["row", "nodb"]) {
        const samples = await timed(`http://${origin}/${route}`, requests, 5);
        record({ ...base, metric: `c-axum-row.${route}`, samples, counts: { run, fleet: context.fleet, requests },
          clock: { start: "performance.now() just before fetch() of GET /" + route, stop: "the body is read", where } });
      }
      console.log(`c-axum-row run ${run}: start to first /row ${startMs.toFixed(1)} ms`);
    } finally {
      process.off("exit", killOnExit);
      child.kill("SIGTERM");
      await child.exited;
    }
  } finally {
    psql(server, "postgres", `DROP DATABASE IF EXISTS ${database} WITH (FORCE);`);
    rmSync(folder, { recursive: true, force: true });
  }
}
export const axumRow: Command = async (root, args) => {
  const context = benchContext(root, args, 18449);
  const binary = join(CONTROLS_TARGET, "release", "one-row");
  if (!existsSync(binary)) throw new BenchError(`${binary} is not built; see CONTROLS_TARGET in control.ts`);
  try {
    for (let run = 1; run <= context.runs; run++) await oneRun(context, run, binary, numberOf(args, "--requests", 50));
    return 0;
  } catch (error) {
    if (!(error instanceof BenchError)) throw error;
    console.error(`bench: ${error.message}`);
    return 1;
  } finally {
    stopServer(startServer(FLEET_CLUSTER));
  }
};
