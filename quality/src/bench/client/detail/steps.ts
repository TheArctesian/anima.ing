// The steps that a person takes on one page, each from the input to its result on the screen.
import type { Command } from "../../command.ts";
import { psql } from "../../postgres.ts";
import { summarise } from "../../samples.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { frameCounts, lateMs, recorded, scroll, type Window } from "../frames.ts";
import { DETAIL_CONTENT } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "../stack.ts";
import { countsOf, type Traffic } from "../traffic.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";
import { standIn, type Answers } from "./answers.ts";

export interface Step {
  name: string;
  /** What a person does first, outside the clock. */
  before?: (page: Page) => Promise<void>;
  act: (page: Page) => Promise<void>;
  /** What starts the clock: an event of the person, or the last answer before the result, for a page that reads again by itself. */
  from: "clicked" | "typed" | "answered";
  /** The source of a function of the page: true once the result is in the document. */
  shown: string;
}

export interface Walk {
  metric: string;
  /** The page where the steps begin, and the selector that shows it is ready (the detail of a device unless given). */
  path: string;
  ready?: string;
  steps: Step[];
  /** The operations that the harness answers in place of the hub. */
  answers?: Answers;
  notes?: string[];
  /** After the last step of a timed visit: the wheel turns over this element for some seconds. */
  scrolled?: string;
}

interface Walked {
  /** From the input to the result on the screen, by step. */
  ms: Record<string, number>;
  /** The part of it until the last answer that came before the result. */
  answered: Record<string, number>;
  counts: Record<string, Record<string, number>>;
  scroll?: Window;
}

/** A device with a graphics card, which has the most series of the fleet. */
export function heaviest(stack: Stack): string {
  return psql(stack.hub.server, stack.hub.database, "SELECT device_id FROM metrics.series GROUP BY device_id ORDER BY count(*) DESC, device_id LIMIT 1;").trim();
}

/** The page of that device. */
export const heaviestPath = (stack: Stack): string => `/devices/${heaviest(stack)}`;

export const tab = (name: string): string => `#device-tab-${name}`;
export const clicks = (selector: string) => (page: Page): Promise<void> => page.click(selector);

const QUIET_MS = 500;
const SCROLL_MS = 3000;

/** Waits until no answer came for half a second: `networkidle` of Playwright is over once for each document. */
async function quiet(traffic: Traffic): Promise<void> {
  let seen = -1;
  while (seen !== traffic.exchanges.length) {
    seen = traffic.exchanges.length;
    await Bun.sleep(QUIET_MS);
  }
  await traffic.settle();
}

const lastAnswerAt = (end: number): string =>
  `performance.getEntriesByType('resource').filter((one) => one.name.endsWith('/graphql') && one.responseEnd <= ${end}).map((one) => one.responseEnd).sort((a, b) => b - a)[0] ?? null`;

const START: Record<Step["from"], string> = { clicked: "the click", typed: "the input event of the key", answered: "the end of the last answer of the hub" };

const lastAnswer = (start: number, end: number): string =>
  `Math.max(0, ...performance.getEntriesByType('resource').filter((one) => one.name.endsWith('/graphql') && one.startTime >= ${start} && one.responseEnd <= ${end}).map((one) => one.responseEnd - ${start}))`;

async function walkOnce(browser: Browser, stack: Stack, walk: Walk, timed: boolean): Promise<Walked> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed });
  const walked: Walked = { ms: {}, answered: {}, counts: {} };
  try {
    if (walk.answers !== undefined) await standIn(context, walk.answers);
    await page.goto(`${stack.signed.origin}${walk.path}`);
    await until(page, `document.querySelector(${JSON.stringify(walk.ready ?? DETAIL_CONTENT)})`, STALL_MS);
    for (const step of walk.steps) {
      await step.before?.(page);
      await quiet(traffic);
      traffic.reset();
      if (await page.evaluate<boolean>(`(${step.shown})()`)) throw new Error(`bench: the result of ${step.name} is on the screen before the input`);
      await page.evaluate("performance.clearResourceTimings()");
      await armWhen(page, step.shown);
      await step.act(page);
      const stamps = await painted(page, STALL_MS);
      const start = step.from === "answered" ? await page.evaluate<number | null>(lastAnswerAt(stamps.shown)) : stamps[step.from];
      if (start === null || stamps.shown < start) throw new Error(`bench: ${step.name} has no input before its result`);
      walked.ms[step.name] = stamps.shown - start;
      walked.answered[step.name] = await page.evaluate<number>(lastAnswer(start, stamps.shown));
      await quiet(traffic);
      walked.counts[step.name] = countsOf(traffic.exchanges, traffic.socket);
    }
    const { scrolled } = walk;
    if (timed && scrolled !== undefined) walked.scroll = await recorded(page, SCROLL_MS, (stop) => scroll(page, stop, scrolled));
    return walked;
  } finally {
    await context.close();
  }
}

/** The frames of the scroll of all visits together. */
function printScroll(options: ClientOptions, walk: Walk, windows: Window[]): void {
  const log = { deltas: windows.flatMap((one) => one.log.deltas), longTasks: windows.flatMap((one) => one.log.longTasks), longTaskSupport: windows.every((one) => one.log.longTaskSupport) };
  const { p95, max } = summarise(log.deltas);
  const counts = { ...frameCounts(log), p95_ms: p95, worst_ms: max, late_ms: lateMs(log.deltas), scrolled_px: Math.min(...windows.map((one) => one.driven["scrolled_px"] ?? 0)) };
  write(options, {
    metric: `${walk.metric}-scroll`, unit: "ms", samples: log.deltas, counts, notes: [`${windows.length} windows of ${SCROLL_MS / 1000} s, one after each timed visit`, ...(walk.notes ?? [])],
    clock: { start: "first animation frame after the recorder starts", stop: `${SCROLL_MS / 1000} s later`, where: `${options.browser} headless; a sample is the gap between two animation frames` },
  });
  print("scroll", log.deltas, counts);
}

async function measureRun(options: ClientOptions, browser: Browser, stack: Stack, walk: Walk): Promise<void> {
  const { all, stalls } = await sampled(options.samples, () => walkOnce(browser, stack, walk, true));
  const [counted] = (await sampled(1, () => walkOnce(browser, stack, walk, false))).all;
  const medians = walk.steps.map(({ name, from }) => {
    const samples = all.map((one) => one.ms[name] ?? Number.NaN);
    const counts = { ...counted?.counts[name], answered_ms: summarise(all.map((one) => one.answered[name] ?? Number.NaN)).median, stalls };
    write(options, {
      metric: `${walk.metric}-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts,
      clock: { start: START[from], stop: "the first task after the frame with the result", where: `${options.browser} headless in the page, loopback` },
      notes: ["answered_ms ends with the last answer before the result; counts are those of one more visit, which is not timed", ...(walk.notes ?? [])],
    });
    print(name, samples, counts);
    return summarise(samples).median;
  });
  const windows = all.flatMap((one) => one.scroll ?? []);
  if (windows.length > 0) printScroll(options, walk, windows);
  console.log(`METRIC slowest_step ${Math.max(...medians).toFixed(3)} ms`);
}

/** Takes the steps of a walk on a new page for each sample; the steps come from the running hub. */
export function walkCommand(port: number, walkOf: (stack: Stack) => Walk): Command {
  return async (root, args) => {
    const options = clientOptions(root, args, port);
    pinToBrowserCpus();
    const stack = await startStack(options);
    const browser = await launch(options.tree, options.browser);
    try {
      const walk = walkOf(stack);
      await sampled(1, () => walkOnce(browser, stack, walk, true));
      for (let run = 0; run < options.runs; run++) await measureRun(options, browser, stack, walk);
      return 0;
    } finally {
      await browser.close();
      await stopStack(stack);
    }
  };
}
