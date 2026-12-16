#!/usr/bin/env bun
// HT-430, HT-431, HT-432. Serve the same copy through the stock local address.
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { compare, type Batch } from "./compare.ts";
import { monitor } from "./disk.ts";
import { run, type Trial } from "./stream.ts";

const help = `On a disposable same-user machine start the stock Anima model address.
Set ANIMA_MODEL_KEY privately. Verify the loopback listener belongs to that
address. Use a fresh session for each arm. Repeat with matching session IDs.

bun quality/src/bench/serving/run.ts record --arm desktop --session 1 --model NAME --out local1.json
    [--port 7342] [--wait 900] [--warm 20] [--tokens 64] [--clients 1] [--cold]
    [--range LOW,HIGH] [--cgroup /sys/fs/cgroup/SCOPE --drive nvme0n1 [--accounted dm-0]]
bun quality/src/bench/serving/run.ts compare local1.json local2.json --with split1.json split2.json

Select the arm using the isolated daemon policy before the run. An arm is a label,
never a routing override. --cold attests that the model worker was stopped before
this session. Otherwise discard the first batch as warmup. --range freezes a
prediction made before testing. Reserve distinct session numbers for held-out data.
Warm requests alternate short and long synthetic prompts. Output includes reasoning.
Use a memory-limited server scope with zero swap for spilling. Select the device
charged by io.stat with --accounted if it differs from the physical drive.
A late read requires counters on both devices to advance after the decode midpoint.
Inspect base.spillConfirmed and other.spillConfirmed separately. A resident split
may avoid baseline paging. Verify distinctPlacement and inspect engine and layers.
Do not infer residency or spilling from incomplete evidence.
Use at least 20 warm pairs and three cold starts. Rotate which arm runs first.
The tool closes its own connections. Stop the disposable daemons separately and
remove only the temporary weights created for this test. No global settings change.`;

function integer(text: string | undefined, min: number, max: number) {
  const n = Number(text);
  if (!Number.isSafeInteger(n) || n < min || n > max) throw new Error("Invalid benchmark option");
  return n;
}

function forecast(text?: string) {
  if (text === undefined) return null;
  const parts = text.split(",").map(Number);
  const [low, high] = parts;
  if (parts.length !== 2 || !parts.every(Number.isFinite) || low <= 0 || low > high) throw new Error("Bad projection");
  return { low, high };
}

function options(args: string[]) {
  const { values: v } = parseArgs({ args, options: {
    arm: { type: "string" }, model: { type: "string" }, out: { type: "string" },
    session: { type: "string" }, cold: { type: "boolean" }, range: { type: "string" },
    port: { type: "string" }, wait: { type: "string" }, tokens: { type: "string" },
    warm: { type: "string" }, clients: { type: "string" }, cgroup: { type: "string" },
    drive: { type: "string" }, accounted: { type: "string" },
  } });
  if (!v.model || !v.arm || !v.out || !process.env.ANIMA_MODEL_KEY) throw new Error("Missing option or key");
  const warm = integer(v.warm ?? "20", 1, 1000);
  const clients = integer(v.clients ?? "1", 1, 2);
  if (warm % clients) throw new Error("Warm count must divide evenly by clients");
  const disk = monitor(v.cgroup, v.drive, v.accounted);
  const trial: Trial = { model: v.model, disk, port: integer(v.port ?? "7342", 1024, 65535),
    tokens: integer(v.tokens ?? "64", 16, 2048), wait: integer(v.wait ?? "900", 0, 900) };
  const batch: Batch = {
    version: 1, model: v.model, tokens: trial.tokens, arm: v.arm, session: integer(v.session, 1, 100000),
    range: forecast(v.range), cold: v.cold ?? false, clients, rows: [],
    disk: disk ? { limitBytes: disk.limitBytes, swapMaxBytes: disk.swapMaxBytes, drive: disk.drive } : null,
  };
  return { trial, batch, warm, output: v.out };
}

async function record(args: string[]) {
  const { trial, batch, warm, output } = options(args);
  const halt = new AbortController();
  const stop = () => { halt.abort(); };
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    for (let i = 0; i <= warm; i += batch.clients) {
      const rows = await Promise.all(Array.from({ length: batch.clients }, (_, j) => run(trial, batch.session, i + j, halt.signal)));
      batch.rows.push(...rows);
    }
    writeFileSync(output, JSON.stringify(batch) + "\n", { mode: 0o600, flag: "wx" });
    console.log("Saved " + batch.rows.length + " requests.");
  } catch {
    console.error("Failed after " + batch.rows.length + " completed requests. No retry.");
    throw new Error("Benchmark failed");
  } finally {
    halt.abort();
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}

const [command, ...args] = Bun.argv.slice(2);
try {
  if (command === "record") await record(args);
  else if (command === "compare" && args.includes("--with")) {
    const load = (path: string) => JSON.parse(readFileSync(path, "utf8")) as Batch;
    const i = args.indexOf("--with");
    console.log(JSON.stringify(compare(args.slice(0, i).map(load), args.slice(i + 1).map(load)), null, 2));
  } else {
    console.log(help);
    if (command && command !== "--help") process.exitCode = 2;
  }
} catch {
  // External errors can contain headers or generated text.
  console.error("Benchmark refused or interrupted. Verify options, permissions, paired sessions and full streams. See --help.");
  process.exitCode = 1;
}
