// D1 to D5: the life of the carried database, as a computer sees it: first start, start, start after a kill, stop, and `status`.
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { BenchError } from "../hub/runs.ts";
import { carriedContext, clusterMadeAt, commandLine, copyOfFleet, emptyPlace, FLEET_ROOT, killAll, loggedAt, onPlace, placeAt, requireFleet, serve, terminate, type CarriedContext } from "./place.ts";
import { writeSamples } from "./samples.ts";

const READY = { start: "performance.now() just before the spawn of `anima-database serve`", stop: "its line `ready`", where: "the harness (bun)" };
const ROWS = 200_000;

interface Outcome {
  metric: string;
  name: string;
  clock: { start: string; stop: string; where: string };
  counts?: Record<string, number>;
  notes: string[];
}

function report(context: CarriedContext, samples: number[], outcome: Outcome): void {
  const { name, ...rest } = outcome;
  record({ ...rest, commit: context.commit, unit: "ms", samples });
  console.log(`METRIC ${name} ${summarise(samples).median.toFixed(3)} ms`);
  for (const [count, value] of Object.entries(outcome.counts ?? {})) console.log(`METRIC ${name}.${count} ${value.toFixed(3)} ${count.endsWith("_ms") ? "ms" : "count"}`);
}

/** D1: a root that is not there, up to `ready`: initdb, the server, the roles and the URL files. */
export const firstStart: Command = (root, args) => {
  const context = carriedContext(root, args);
  return onPlace(emptyPlace(context), async (place) => {
    const serving = await serve(place);
    await terminate(serving, false);
    report(context, [serving.readyMs], {
      metric: "d1-first-start", name: "database_first_start", clock: READY,
      counts: { initdb_to_server_ms: loggedAt(place, "starting PostgreSQL") - clusterMadeAt(place) },
      notes: ["the programs are in the page cache of the operating system", "initdb_to_server: on macOS nearly all of it is `tmutil addexclusion`"],
    });
  });
};

/** D2: the small fleet, which the run before stopped with SIGTERM. The first start of the run is not timed. */
export const cleanStart: Command = (root, args) => {
  requireFleet();
  const context = carriedContext(root, args);
  return onPlace(placeAt(context, FLEET_ROOT), async (place) => {
    await terminate(await serve(place), false);
    const samples: number[] = [];
    for (let i = 0; i < numberOf(args, "--requests", 5); i++) {
      const serving = await serve(place);
      samples.push(serving.readyMs);
      await terminate(serving, false);
    }
    report(context, samples, { metric: "d2-start", name: "database_start", clock: READY, notes: ["warm: the files are in the page cache of the operating system"] });
  });
};

/** D3: the start that replays the write-ahead log of the samples written just before the kill. */
export const startAfterKill: Command = (root, args) => {
  const context = carriedContext(root, args);
  return onPlace(copyOfFleet(context), async (place) => {
    const first = await serve(place);
    const rows = writeSamples(place, numberOf(args, "--rows", ROWS));
    await killAll(first);
    const again = await serve(place);
    await terminate(again, true);
    report(context, [again.readyMs], {
      metric: "d3-start-after-kill", name: "database_start_after_kill", clock: READY,
      counts: {
        rows,
        flush_files_ms: loggedAt(place, "automatic recovery in progress") - loggedAt(place, "database system was interrupted"),
        replay_ms: loggedAt(place, "redo done at") - loggedAt(place, "redo starts at"),
      },
      notes: ["SIGKILL of serve and of its server; the page cache of the operating system stays, which a power cut would empty",
        "flush_files: the server flushes every file of the cluster before it replays; both parts are from its log"],
    });
  });
};

/** D4: SIGTERM up to the exit of `serve`, with the checkpoint of the samples written just before. */
export const stop: Command = (root, args) => {
  const context = carriedContext(root, args);
  return onPlace(copyOfFleet(context), async (place) => {
    const serving = await serve(place);
    const rows = writeSamples(place, numberOf(args, "--rows", ROWS));
    const ms = await terminate(serving, false);
    report(context, [ms], {
      metric: "d4-stop", name: "database_stop", counts: { rows },
      clock: { start: "performance.now() just before SIGTERM to `anima-database serve`", stop: "the process ended with 0", where: "the harness (bun)" },
      notes: ["no client is connected at the signal"],
    });
  });
};

/** D5: `anima-database status` while the server runs. */
export const status: Command = (root, args) => {
  requireFleet();
  const context = carriedContext(root, args);
  return onPlace(placeAt(context, FLEET_ROOT), async (place) => {
    const serving = await serve(place);
    const samples: number[] = [];
    // The first run is not timed.
    for (let i = 0; i <= numberOf(args, "--requests", 50); i++) {
      const started = performance.now();
      const answer = Bun.spawnSync(commandLine(place, "status"));
      const ms = performance.now() - started;
      if (!answer.stdout.toString().includes("server: accepts connections")) throw new BenchError(`status said ${answer.stdout.toString()}`);
      if (i > 0) samples.push(ms);
    }
    await terminate(serving, false);
    report(context, samples, {
      metric: "d5-status", name: "database_status", notes: [],
      clock: { start: "performance.now() just before the spawn of `anima-database status`", stop: "the process ended", where: "the harness (bun)" },
    });
  });
};
