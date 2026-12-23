// D16: the memory of the carried PostgreSQL with its own settings, all its processes together: with no client, with a hub at rest, and
// after 20 reads of the Devices screen. macOS only: `footprint` counts a page that several processes share one time.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { OPERATOR } from "../fleet.ts";
import { documentOf } from "../hub/documents/frozen.ts";
import { DEVICES_VARIABLES } from "../hub/operations.ts";
import { BenchError, problemOf, settle, waitForHealth } from "../hub/runs.ts";
import { graphql, hubEnvironment, hubFolder, insertToken, type HubSession } from "../hub/session.ts";
import { psql } from "../postgres.ts";
import { releaseBinary } from "../processes.ts";
import { record } from "../run-record.ts";
import { carriedContext, copyOfFleet, onPlace, serve, serverPid, signedIn, terminate, urlFileOf, type Place } from "./place.ts";

const PORT = 18473;

interface Footprint {
  "total footprint": number;
  processes: { pid: number; footprint: number }[];
}

/** The server and its processes that live now. */
function footprintOf(place: Place): { bytes: number; processes: number } {
  const server = serverPid(place);
  if (server === undefined) throw new BenchError("the server left no postmaster.pid");
  const folder = mkdtempSync(join(tmpdir(), "anima-footprint-"));
  try {
    const file = join(folder, "footprint.json");
    const done = Bun.spawnSync(["footprint", "-t", "-j", file, "-p", String(server)], { stdout: "ignore", stderr: "pipe" });
    if (!done.success) throw new BenchError(`footprint ended with ${done.exitCode}: ${done.stderr.toString()}`);
    const said = JSON.parse(readFileSync(file, "utf8")) as Footprint;
    return { bytes: said["total footprint"], processes: said.processes.length };
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** A hub on the place with the synthetic operator of the fleets, signed in with a synthetic token; `end` stops it and deletes its folder. */
function hubOn(place: Place, tree: string): { hub: HubSession; end: () => Promise<void> } {
  const owner = signedIn(place, "owner");
  const folder = hubFolder(owner, owner.database);
  const env = hubEnvironment(folder, urlFileOf(place, "hub"), { tree, fleet: "" }, PORT);
  const hubLog = join(folder, "hub.log");
  const program = releaseBinary(tree, "anima-hub");
  const made = Bun.spawnSync([program, "operator", "set", OPERATOR.username], { env, stdin: Buffer.from(`${OPERATOR.password}\n`), stdout: "ignore", stderr: "inherit" });
  if (made.exitCode !== 0) throw new BenchError(`anima-hub operator set ended with ${made.exitCode}`);
  const spawn = (): Bun.Subprocess => Bun.spawn([program], { env, stdout: Bun.file(hubLog), stderr: Bun.file(hubLog) });
  const token = insertToken(owner, owner.database);
  const spawnedAt = performance.now();
  const hub: HubSession = { origin: `http://127.0.0.1:${PORT}`, token, database: owner.database, server: owner, process: spawn(), spawnedAt, folder, hubLog, clone: false, spawn };
  const kill = (): void => hub.process.kill("SIGKILL");
  process.on("exit", kill);
  return {
    hub,
    end: async () => {
      hub.process.kill("SIGTERM");
      await hub.process.exited;
      process.off("exit", kill);
      rmSync(folder, { recursive: true, force: true });
    },
  };
}

export const serverMemory: Command = (root, args) => {
  const context = carriedContext(root, args);
  const [reads, restMs] = [numberOf(args, "--reads", 20), numberOf(args, "--rest-ms", 20_000)];
  return onPlace(copyOfFleet(context), async (place) => {
    const serving = await serve(place);
    await settle(2000);
    const phases = [{ name: "start", ...footprintOf(place) }];
    const { hub, end } = hubOn(place, context.tree);
    try {
      await waitForHealth(hub);
      await settle(restMs);
      phases.push({ name: "hub-rest", ...footprintOf(place) });
      for (let i = 0; i < reads; i++) {
        const problem = problemOf(await graphql(hub, documentOf("Devices"), DEVICES_VARIABLES));
        if (problem !== null) throw new BenchError(`Devices read failed: ${problem}`);
      }
      phases.push({ name: "after-reads", ...footprintOf(place) });
    } finally {
      await end();
    }
    const owner = signedIn(place, "owner");
    const sharedBuffers = psql(owner, owner.database, "SHOW shared_buffers;").trim();
    await terminate(serving, false);
    for (const { name, bytes, processes } of phases) {
      record({
        metric: `d16-server-memory.${name}`, commit: context.commit, unit: "bytes", samples: [bytes],
        clock: { start: "none (a size)", stop: `footprint of the server at "${name}"`, where: "the server and its child processes, shared pages counted once" },
        counts: { processes, reads, rest_ms: restMs, shared_buffers: sharedBuffers },
        notes: ["the PostgreSQL of this computer stands in for the carried tree; `serve` itself and the hub are not in it"],
      });
      console.log(`METRIC ServerMemory.${name} ${(bytes / 1e6).toFixed(2)} MB`);
      console.log(`METRIC ServerMemory.${name}.processes ${processes} count`);
    }
  });
};
