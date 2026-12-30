// S90: the memory of a page that stays open on Code and sessions: with 20 threads of 2,000 entries opened, with five terminals of 5,000 lines, and after the person left all of them, three times over.
import { onDesk, rowOf, shows, sit, ON_TITLE, type Desk } from "../code/desk.ts";
import { longTalks, worldOf } from "../code/world.ts";
import type { Page } from "../engine.ts";
import { pageProcesses, processOf } from "../idle/minute.ts";
import { START_SCREEN, linkSelector } from "../screens.ts";
import { DEVICES } from "../sessions/list.ts";
import { openSessions, serveSessions } from "../sessions/tabs.ts";
import { STALL_MS, sampled, until } from "../watch.ts";
import { kept, tell, type Kept } from "./footprint.ts";

const TALKS = longTalks(20);
const TERMINALS = Array.from({ length: 5 }, () => 'button[aria-label="SSH to gpu-box"]');
/** More than the 5,000 lines that a terminal keeps, with the colours of each. */
const LOG_BYTES = 800 * 1024;
const world = worldOf(TALKS);

async function openThreads(page: Page): Promise<void> {
  await page.click(linkSelector("/code"));
  for (const talk of TALKS) {
    await until(page, `document.querySelector('${rowOf(talk)}')`, STALL_MS);
    await page.click(rowOf(talk), ON_TITLE);
    await until(page, `(${shows(talk)})()`, STALL_MS);
  }
  await page.waitForLoadState("networkidle");
}

async function closeSessions(page: Page): Promise<void> {
  for (let left = TERMINALS.length; left > 0; left--) {
    await page.click('[role="tablist"] button[aria-label^="Close"]', { timeout: STALL_MS });
    await until(page, `document.querySelectorAll('.xterm').length === ${left - 1}`, STALL_MS);
  }
}

/** One round of a day: the memory with the threads, with the terminals, and once all of it is closed. */
async function round(page: Page, pid: number): Promise<Record<"threads" | "terminals" | "closed", Kept>> {
  await openThreads(page);
  const threads = await kept(page, pid);
  await openSessions(page, TERMINALS);
  const terminals = await kept(page, pid);
  await closeSessions(page);
  await page.click(linkSelector(START_SCREEN));
  await until(page, "document.querySelector('[data-thread]') === null && location.pathname.startsWith('/settings')", STALL_MS);
  return { threads, terminals, closed: await kept(page, pid) };
}

async function dayOnce(desk: Desk): Promise<Record<string, Kept>> {
  const others = pageProcesses(desk.options.browser);
  const { context, page } = await sit(desk, world, { devices: DEVICES });
  try {
    const pid = processOf(others, desk.options.browser);
    const opened = await kept(page, pid);
    await serveSessions(page, LOG_BYTES);
    const first = await round(page, pid);
    const second = await round(page, pid);
    const third = await round(page, pid);
    return { opened, ...first, closed_second: second.closed, threads_third: third.threads, terminals_third: third.terminals, closed_third: third.closed };
  } finally {
    await context.close();
  }
}

export const s90MemoryCode = onDesk(async (desk) => {
  const { all: [phases], stalls } = await sampled(1, () => dayOnce(desk));
  const mb = (phase: string): number => phases?.[phase]?.mb ?? Number.NaN;
  tell(desk.options, {
    metric: "s90-memory-code", phases: phases ?? {}, counts: { stalls },
    growth: { closed: mb("closed_third") - mb("closed_second") },
    notes: [`${TALKS.length} threads of 2,000 entries and ${TERMINALS.length} SSH sessions with ${LOG_BYTES / 1024} KB of output each; closed is the page Settings with no session`, "a level rises most in the first two rounds, also without a leak: the growth is that of the third", "the stand-in shell keeps the updates of all threads in the page: that is inside each number, opened too"],
  });
}, () => Promise.resolve());
