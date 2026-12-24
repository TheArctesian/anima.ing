// The memory of the process of a page after a collection: its footprint, the number that the Activity Monitor of macOS shows.
import { usageOf } from "../../cpu-clock.ts";
import { memoryOf } from "../../hub/memory.ts";
import type { Page } from "../engine.ts";
import { write, type ClientOptions } from "../stack.ts";

/** `ri_phys_footprint` of `rusage_info` (sys/resource.h). */
const FOOTPRINT_AT = 72;
/** WebKit gives freed pages back to the system some time after a collection. */
const GIVE_BACK_MS = 2000;
const LOOKS = 10;
const BETWEEN_MS = 200;

/** The footprint of a process. Linux has no footprint: there it is the resident set. */
export const footprintOf = (pid: number): number => (process.platform === "darwin" ? Number(usageOf(pid).readBigUInt64LE(FOOTPRINT_AT)) : memoryOf(pid).vmRssKiB * 1024);

export interface Kept {
  mb: number;
  elements: number;
}

/** The least of ten looks after two collections: a page that works makes new garbage between them. */
export async function kept(page: Page, pid: number): Promise<Kept> {
  for (let at = 0; at < 2; at++) {
    await page.requestGC();
    await Bun.sleep(GIVE_BACK_MS);
  }
  let least = Number.POSITIVE_INFINITY;
  for (let look = 0; look < LOOKS; look++) {
    least = Math.min(least, footprintOf(pid));
    await Bun.sleep(BETWEEN_MS);
  }
  return { mb: least / 1e6, elements: await page.evaluate<number>("document.querySelectorAll('*').length") };
}

export interface Told {
  metric: string;
  /** The phases in their order; the last is the metric itself. */
  phases: Record<string, Kept>;
  /** What the last of some equal rounds added to the one before: a cache is full by then, a leak is not. */
  growth: Record<string, number>;
  counts: Record<string, number>;
  notes: string[];
}

/** One record and the METRIC lines. */
export function tell(options: ClientOptions, { metric, phases, growth, counts, notes }: Told): void {
  const last = Object.values(phases).at(-1);
  if (last === undefined) throw new Error("bench: no phase was measured");
  const sizes = Object.fromEntries([...Object.entries(phases).map(([name, { mb }]) => [name, mb] as const), ...Object.entries(growth).map(([name, mb]) => [`${name}_growth`, mb] as const)]);
  const elements = Object.fromEntries(Object.entries(phases).map(([name, one]) => [`${name}_elements`, one.elements]));
  write(options, {
    metric, unit: "MB", samples: [last.mb], counts: { ...sizes, ...elements, ...counts },
    clock: { start: "none (a level)", stop: "after two collections, the least of ten looks", where: `the footprint of the page's process, ${options.browser} headless` },
    notes: [...notes, "the processes for the network and the graphics are not inside"],
  });
  const name = metric.replace(/^s\d+-/, "").replaceAll("-", "_");
  console.log(`METRIC ${name} ${last.mb.toFixed(3)} MB`);
  for (const [phase, mb] of Object.entries(sizes)) console.log(`METRIC ${name}.${phase} ${mb.toFixed(3)} MB`);
  for (const [count, value] of Object.entries({ ...elements, ...counts })) console.log(`METRIC ${name}.${count} ${value} count`);
}
