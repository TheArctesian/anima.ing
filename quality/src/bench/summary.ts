// The sub-command `summary`: one line for each metric of a batch of runs (median of the run medians, spread, bar).
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { valueOf } from "./arguments.ts";
import { RUNS_DIR, type RunRecord } from "./run-record.ts";
import { summarise } from "./samples.ts";

/** The bar of the charter for each metric id (prefix), and the control it is compared with. */
const BARS: [prefix: string, bar: string, control?: string][] = [
  ["s1-launch", "100 ms to real content", "s1-launch.blank"],
  ["s2-", "16.7 ms if the client can know it, else 100 ms"],
  ["s3-", "16.7 ms if the client can know it, else 100 ms"],
  ["s4-", "16.7 ms if the client can know it, else 100 ms"],
  ["s5-", "p95 frame 16.7 ms, no long task"],
  ["s6-", "100 ms process start to first signed-in read", "c-axum-row.start"],
  ["s7-", "< 1 ms hub own time at p95 for a read", "c-axum-row.row"],
  ["s8-", "100 ms (a change that needs the hub)"],
  ["s9-", "10 ms own time", "start-exit control (in counts)"],
  ["s10-", "10 ms own time (proposed: an `anima` command)"],
  ["s11-", "100 ms above the device"],
  ["s12-", "no wakeup that does no work (2 s sampling stays)"],
  ["g", "guard: must not get worse"],
  ["c-", "control"],
];

function barOf(metric: string): { bar: string; control: string } {
  const hit = BARS.find(([prefix]) => metric.startsWith(prefix));
  return { bar: hit?.[1] ?? "", control: hit?.[2] ?? "" };
}

function readRecords(commit: string, since: string): RunRecord[] {
  return readdirSync(RUNS_DIR)
    .filter((name) => name.endsWith(".json"))
    .map((name) => {
      try {
        return JSON.parse(readFileSync(join(RUNS_DIR, name), "utf8")) as Partial<RunRecord>;
      } catch {
        return {};
      }
    })
    .filter((record): record is RunRecord =>
      typeof record.metric === "string" && Array.isArray(record.samples) && record.commit?.startsWith(commit) === true &&
      (record.started ?? "") >= since);
}

function format(value: number, unit: string): string {
  if (!Number.isFinite(value)) return "n/a";
  return `${value >= 100 ? value.toFixed(0) : value.toFixed(value >= 10 ? 1 : 3)} ${unit}`;
}

type Medians = Map<string, ReturnType<typeof summarise>>;

function row(metric: string, runs: RunRecord[], medians: Medians): string {
  const first = runs[0];
  if (first === undefined) return "";
  const of = medians.get(metric);
  const { bar, control } = barOf(metric);
  const controlMedian = medians.get(control)?.median;
  const above = of && controlMedian !== undefined ? format(of.median - controlMedian, first.unit) : "";
  const p95 = summarise(runs.map((run) => run.summary.p95)).median;
  const loads = runs.map((run) => run.machine.load.split(" ")[0]).join(", ");
  return `| ${metric} | ${first.clock.start} | ${first.clock.stop} | ${first.clock.where} | ${runs.length} | ` +
    `${format(of?.median ?? Number.NaN, first.unit)} | ${((of?.spread ?? 0) * 100).toFixed(0)} % | ${format(p95, first.unit)} | ` +
    `${control} | ${above} | ${bar} | ${loads} |`;
}

export function summary(_root: string, args: string[]): number {
  const commit = valueOf(args, "--commit") ?? "";
  const since = valueOf(args, "--since") ?? "";
  const groups = new Map<string, RunRecord[]>();
  for (const record of readRecords(commit, since)) groups.set(record.metric, [...(groups.get(record.metric) ?? []), record]);
  const medians: Medians = new Map([...groups].map(([metric, runs]) => [metric, summarise(runs.map((run) => run.summary.median))]));
  const lines = [
    `# Baseline summary (commit ${commit || "any"}, runs since ${since || "any"})`, "",
    "| metric | clock start | clock stop | where | runs | median | spread | p95 (median of runs) | control | above control | bar | load |",
    "|---|---|---|---|---|---|---|---|---|---|---|---|",
  ];
  for (const [metric, runs] of [...groups].sort(([a], [b]) => a.localeCompare(b))) lines.push(row(metric, runs, medians));
  const text = lines.join("\n") + "\n";
  const out = valueOf(args, "--out");
  if (out !== undefined) writeFileSync(out, text);
  process.stdout.write(text);
  return 0;
}
