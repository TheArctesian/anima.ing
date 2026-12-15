// hyperfine 2, pinned to the fast cores: run command lines without a shell and read back their times.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { FAST_CPUS } from "../processes.ts";
import { summarise, type Summary } from "../samples.ts";

export interface Timed {
  /** The name given to the command line. */
  name: string;
  argv: string[];
}

export interface Measured {
  name: string;
  timesMs: number[];
  summary: Summary;
  /** Median user plus system time of one run, in ms. */
  cpuMs: number;
  /** Median instructions and processor cycles of one run (hardware counters; NaN when the machine gives none). */
  instructions: number;
  cycles: number;
  /** Median peak resident memory of one run, in KiB. */
  peakKiB: number;
}

interface Reading {
  value?: number;
}

/** One run of the `measurements` list of hyperfine 2 (`--export-json`). */
interface HyperfineRun {
  time_wall_clock: Reading;
  time_user: Reading;
  time_system: Reading;
  memory_peak_resident?: Reading;
  cpu_cycles?: Reading;
  instructions?: Reading;
  exit_code?: number;
}

interface HyperfineResult {
  command: string;
  measurements: HyperfineRun[];
}

export class HyperfineFailed extends Error {
  constructor(detail: string) {
    super(`bench: hyperfine failed: ${detail}`);
    this.name = "HyperfineFailed";
  }
}

function medianOf(values: number[]): number {
  return summarise(values).median;
}

/** The `--export-json` text of hyperfine 2 as milliseconds and counts, in the order of the commands (pure). */
export function parseHyperfine(json: string, names: string[]): Measured[] {
  const { results } = JSON.parse(json) as { results: HyperfineResult[] };
  return results.map((result, at) => {
    const runs = result.measurements;
    const timesMs = runs.map((run) => (run.time_wall_clock.value ?? Number.NaN) * 1000);
    const counter = (read: (run: HyperfineRun) => number | undefined): number => medianOf(runs.map((run) => read(run) ?? Number.NaN));
    return {
      name: names[at] ?? result.command,
      timesMs,
      summary: summarise(timesMs),
      cpuMs: medianOf(runs.map((run) => ((run.time_user.value ?? 0) + (run.time_system.value ?? 0)) * 1000)),
      instructions: counter((run) => run.instructions?.value),
      cycles: counter((run) => run.cpu_cycles?.value),
      peakKiB: counter((run) => (run.memory_peak_resident?.value === undefined ? undefined : run.memory_peak_resident.value / 1024)),
    };
  });
}

export const HYPERFINE = join(homedir(), ".cargo", "bin", "hyperfine");

export interface HyperfineOptions {
  env: Record<string, string>;
  runs?: number;
  warmup?: number;
}

/** Run each command line `runs` times after `warmup` runs; a command that exits non-zero fails the call. Does not block the event loop. */
export async function runHyperfine(commands: Timed[], { env, runs = 20, warmup = 3 }: HyperfineOptions): Promise<Measured[]> {
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-hf-"));
  const out = join(folder, "result.json");
  try {
    const argv = [
      "taskset", "-c", FAST_CPUS, HYPERFINE, "-N", "--warmup", String(warmup), "--runs", String(runs), "--export-json", out,
      ...commands.flatMap((command) => ["--command-name", command.name, command.argv.join(" ")]),
    ];
    // asynchronous: the stub that the commands talk to runs in this process and must keep serving
    const child = Bun.spawn(argv, { env, stdout: "ignore", stderr: "pipe" });
    const [exitCode, stderr] = await Promise.all([child.exited, new Response(child.stderr).text()]);
    if (exitCode !== 0) throw new HyperfineFailed(stderr.slice(0, 600));
    return parseHyperfine(readFileSync(out, "utf8"), commands.map((command) => command.name));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}
