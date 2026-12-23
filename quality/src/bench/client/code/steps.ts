// The steps of a metric of the page Code: each one has a name, and a sample of it is one wait of the person.
import { summarise } from "../../samples.ts";
import { print, write } from "../stack.ts";
import { sampled } from "../watch.ts";
import { whereOf, type Desk } from "./desk.ts";

export type Waits = Record<string, number | number[]>;

interface Told {
  notes: string[];
  /** Where a wait starts and stops, when it does not start with a click. */
  clock?: typeof CLICK;
}

const CLICK = { start: "the click event", stop: "the first task after the frame with the content" };

/** Repeats the steps `--samples` times and gives the samples of each step under its name. */
export async function measured(desk: Desk, id: string, once: (desk: Desk) => Promise<Waits>, { notes, clock = CLICK }: Told): Promise<void> {
  const { all, stalls } = await sampled(desk.options.samples, () => once(desk));
  for (const name of Object.keys(all[0] ?? {})) {
    const samples = all.flatMap((one) => one[name] ?? Number.NaN);
    const { p95, max } = summarise(samples);
    const counts = { p95_ms: p95, worst_ms: max, stalls };
    write(desk.options, { metric: `${id}-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts, clock: { ...clock, where: whereOf(desk) }, notes });
    print(name, samples, counts);
  }
}
