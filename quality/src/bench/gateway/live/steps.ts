// The steps of a live session: the uneven time between two of them, and the report of their times.
import { commitOf } from "../../count/tree.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { grain } from "../desktop.ts";

/** From `least` to `most` ms, uneven but the same in each run, so that no step keeps time with the gateway's frames. */
export const unevenGap = (step: number, least: number, most: number): number => least + grain(step, 77) / 255 * (most - least);

export interface Report {
  tree: string;
  metric: string;
  clock: { start: string; stop: string };
  /** The times by the name of their `METRIC` line; the first is the time of the metric. */
  times: Record<string, number[]>;
  counts: Record<string, string | number>;
  /** More `METRIC` lines, each with its unit. */
  others?: Record<string, string>;
}

/** Writes the run and prints the median and the p95 of each group of times. */
export function reportSteps({ tree, metric, clock, times, counts, others = {} }: Report): void {
  const samples = Object.values(times)[0] ?? [];
  const path = record({
    metric,
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { ...clock, where: "harness process, which is the hub's side and the device; loopback" },
    samples,
    counts,
    notes: ["left out: the hub, the client's drawing and a real network"],
  });
  console.log(`${metric}: ${samples.length} steps, ${JSON.stringify(counts)} -> ${path}`);
  for (const [name, values] of Object.entries(times)) {
    const { median, p95 } = summarise(values);
    console.log(`METRIC ${name} ${median.toFixed(3)} ms\nMETRIC ${name}_p95 ${p95.toFixed(3)} ms`);
  }
  for (const [name, value] of Object.entries(others)) console.log(`METRIC ${name} ${value}`);
}
