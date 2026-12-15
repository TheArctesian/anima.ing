// One file for each timed run in the run folder: the metric, the commit, the machine and the samples.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { summarise, type Summary } from "./samples.ts";

export const RUNS_DIR = process.env["ANIMA_BENCH_RUNS"] ?? join(homedir(), "anima-perf-run", "runs");

export interface Machine {
  load: string;
  governor: string;
  ac: string;
  cpus: string;
}

export interface RunRecord {
  metric: string;
  commit: string;
  started: string;
  machine: Machine;
  unit: string;
  clock: { start: string; stop: string; where: string };
  samples: number[];
  summary: Summary;
  counts?: Record<string, number | string>;
  notes?: string[];
}

function readOr(path: string, fallback: string): string {
  try {
    return readFileSync(path, "utf8").trim();
  } catch {
    return fallback;
  }
}

export function machineNow(): Machine {
  const affinity = Bun.spawnSync(["taskset", "-pc", String(process.pid)]).stdout.toString().split(":").at(-1)?.trim() ?? "";
  return {
    load: readOr("/proc/loadavg", "unknown").split(" ").slice(0, 3).join(" "),
    governor: readOr("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor", "unknown"),
    ac: readOr("/sys/class/power_supply/ACAD/online", readOr("/sys/class/power_supply/AC/online", "unknown")),
    cpus: affinity,
  };
}

export function record(base: Omit<RunRecord, "summary" | "machine" | "started"> & { started?: string }): string {
  mkdirSync(RUNS_DIR, { recursive: true });
  const started = base.started ?? new Date().toISOString();
  const full: RunRecord = { ...base, started, machine: machineNow(), summary: summarise(base.samples) };
  const path = join(RUNS_DIR, `${base.metric}-${base.commit.slice(0, 9)}-${started.replace(/[:.]/g, "")}.json`);
  writeFileSync(path, JSON.stringify(full, null, 2) + "\n");
  return path;
}
