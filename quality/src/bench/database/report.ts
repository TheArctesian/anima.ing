// What each timed run of the carried database leaves: a record in the run folder and the METRIC lines.
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import type { CarriedContext } from "./place.ts";

export interface Outcome {
  metric: string;
  name: string;
  clock: { start: string; stop: string; where: string };
  /** A name that ends in `_ms` or `_bytes` is printed with that unit. */
  counts?: Record<string, number>;
  notes: string[];
}

function unitOf(count: string): string {
  if (count.endsWith("_ms")) return "ms";
  return count.endsWith("_bytes") ? "bytes" : "count";
}

export function report(context: CarriedContext, samples: number[], outcome: Outcome): void {
  const { name, ...rest } = outcome;
  record({ ...rest, commit: context.commit, unit: "ms", samples });
  console.log(`METRIC ${name} ${summarise(samples).median.toFixed(3)} ms`);
  for (const [count, value] of Object.entries(outcome.counts ?? {})) console.log(`METRIC ${name}.${count} ${value.toFixed(3)} ${unitOf(count)}`);
}
