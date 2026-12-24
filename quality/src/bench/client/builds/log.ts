// S73: the page Builds of the desktop application: from the click on Builds to its 50 releases, and from the click on a release to the last of the 20,000 lines of its log.
import { clicked, onDesk, sit, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { worldOf } from "../code/world.ts";
import { linkSelector } from "../screens.ts";
import { STALL_MS, until } from "../watch.ts";
import { LOG_LINES, RELEASES, buildAnswers, versionOf } from "./hub.ts";

const LINK = linkSelector("/builds");
const OPTIONS = { timeout: STALL_MS };
const RELEASE = 'nav[aria-label="Choose a release"] button';
const LOG = 'section[aria-label="Job log"]';

async function readOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, worldOf([]), { answers: buildAnswers() });
  try {
    await until(page, `document.querySelector('${LINK}')`, STALL_MS);
    const open = await clicked(page, LINK, `() => document.querySelectorAll('${RELEASE}').length === ${RELEASES}`, OPTIONS);
    await page.waitForLoadState("networkidle");
    // The count in the head of the log is cheap to watch; the lines are counted once, after the clock stops.
    const log = await clicked(page, `${RELEASE}:has-text("${versionOf(1)}")`, `() => document.querySelector('${LOG} .facts')?.textContent.includes('${LOG_LINES} lines') === true`, OPTIONS);
    const drawn = await page.evaluate<number>(`document.querySelectorAll('${LOG} pre > .line').length`);
    if (drawn !== LOG_LINES) throw new Error(`bench: the log shows ${drawn} lines, not ${LOG_LINES}`);
    return { builds_and_log: open + log, builds_open: open, builds_log: log };
  } finally {
    await context.close();
  }
}

export const s73BuildsLog = onDesk((desk) => measured(desk, "s73", readOnce, {
  notes: [
    `${RELEASES} releases of 3 jobs; the page reads the ${LOG_LINES} lines in pages of 500, one after the other, and draws each page as it comes; builds_and_log is the sum of the two clicks`,
    "each request passes through the harness, which answers at once, but the way through it is inside: 40 times for the log",
  ],
}), readOnce);
