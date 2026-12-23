// S47, S48: the page Code from the click on its link to the list of 500 threads and from a click to a thread; then from thread to thread, one of them with 2,000 entries.
import type { Page } from "../engine.ts";
import { summarise } from "../../samples.ts";
import { START_SCREEN, linkSelector } from "../screens.ts";
import { print, write } from "../stack.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";
import { ON_TITLE, onDesk, openTalk, rowOf, shows, sit, type Desk } from "./desk.ts";
import { LONG, TYPICAL, worldOf, type Talk } from "./world.ts";

/** From the click to the first task after the frame that shows the content. */
async function clicked(page: Page, target: string, condition: string): Promise<number> {
  await armWhen(page, condition);
  await page.click(target, ON_TITLE);
  const { shown, clicked: at } = await painted(page, STALL_MS);
  if (at === null || shown < at) throw new Error(`bench: ${target} showed its content before the click`);
  return shown - at;
}

const ordinary = worldOf([TYPICAL]);
const both = worldOf([LONG, TYPICAL]);
/** The week of the list and the thread of the runner; the older ones are in Settled. */
const ROWS = "document.querySelectorAll('aside.inbox li.row').length";
const LISTED = `() => ${ROWS} >= 50 && document.querySelector('${rowOf(TYPICAL)}') !== null`;

interface Opened {
  list: number;
  /** The list once more in the same window: its scripts are loaded. */
  again: number;
  thread: number;
  counts: Record<string, number>;
}

async function openOnce(desk: Desk, counted: boolean): Promise<Opened> {
  const { context, page, traffic } = await sit(desk, ordinary, { counted });
  try {
    await traffic.settle();
    traffic.reset();
    const list = await clicked(page, linkSelector("/code"), LISTED);
    const thread = await clicked(page, rowOf(TYPICAL), shows(TYPICAL));
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    const scripts = traffic.exchanges.filter((one) => one.url.endsWith(".js"));
    const again = async (): Promise<number> => {
      await page.click(linkSelector(START_SCREEN));
      await until(page, `${ROWS} === 0`, STALL_MS);
      await page.waitForLoadState("networkidle");
      return clicked(page, linkSelector("/code"), LISTED);
    };
    const counts = { rows: await page.evaluate<number>(ROWS), js_files: scripts.length, js_bytes: scripts.reduce((sum, one) => sum + one.bytes, 0), requests: traffic.exchanges.length };
    return { list, thread, again: await again(), counts };
  } finally {
    await context.close();
  }
}

const CLOCK = { start: "the click event", stop: "the first task after the frame with the content" };
const where = (desk: Desk): string => `${desk.options.browser} headless in the page, in-browser synthetic hub and stand-in shell`;

export const s47CodeOpen = onDesk(async (desk) => {
  const { all, stalls } = await sampled(desk.options.samples, () => openOnce(desk, false));
  const counted = await openOnce(desk, true);
  for (const name of ["list", "thread", "again"] as const) {
    const samples = all.map((one) => one[name]);
    const counts = { ...counted.counts, stalls };
    write(desk.options, { metric: `s47-code-open-${name}`, unit: "ms", samples, counts, clock: { ...CLOCK, where: where(desk) }, notes: ["500 threads known to the runner, the 200 session files that the page asks for; the counts are those of one more visit, the first two clicks", "each script of the first click passes through the harness, not through the shell of the desktop application"] });
    print(`code_${name}`, samples, counts);
  }
  console.log(`METRIC code_open ${summarise(all.map((one) => one.list + one.thread)).median.toFixed(3)} ms`);
}, (desk) => openOnce(desk, false));

const SWITCHES = 4;

interface Switched {
  first: number;
  long: number[];
  short: number[];
}

async function switchOnce(desk: Desk): Promise<Switched> {
  const { context, page } = await sit(desk, both);
  const to = (talk: Talk): Promise<number> => clicked(page, rowOf(talk), shows(talk));
  try {
    await openTalk(page, TYPICAL);
    const first = await to(LONG);
    const switched: Switched = { first, long: [], short: [await to(TYPICAL)] };
    for (let at = 0; at < SWITCHES; at++) {
      switched.long.push(await to(LONG));
      switched.short.push(await to(TYPICAL));
    }
    return switched;
  } finally {
    await context.close();
  }
}

export const s48ThreadOpen = onDesk(async (desk) => {
  const { all, stalls } = await sampled(desk.options.samples, () => switchOnce(desk));
  const series = { thread_long: all.flatMap((one) => one.long), thread_long_first: all.map((one) => one.first), thread_short: all.flatMap((one) => one.short) };
  for (const [name, samples] of Object.entries(series)) {
    const counts = { worst_ms: summarise(samples).max, stalls };
    write(desk.options, { metric: `s48-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts, clock: { ...CLOCK, where: where(desk) }, notes: ["the long thread has 125 turns, 2,000 entries; the short one 6 turns, 96 entries"] });
    print(name, samples, counts);
  }
}, switchOnce);
