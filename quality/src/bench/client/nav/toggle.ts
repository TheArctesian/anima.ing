// S83: the navigation bar beside a full page Devices, folded and unfolded, and a move between two light screens.
import { clicked } from "../code/desk.ts";
import type { Page } from "../engine.ts";
import { recorded } from "../frames.ts";
import { DEVICE_ROW, EXTENSION_ROW, linkSelector } from "../screens.ts";
import { onHub, openSettings, type Tour } from "../settings/visit.ts";
import { summarise } from "../../samples.ts";
import { visit } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, armWhen, painted, until } from "../watch.ts";

const OPTIONS = { timeout: STALL_MS };
const TOGGLE = '#main-nav button[aria-controls="main-nav"]';
const FOLDED = "document.documentElement.getAttribute('data-nav') === 'icons'";
/** The glide moves the parts of the page sideways; the rows of the list keep a `translate` of their own, which is down the page. */
const RESTS = `() => ![...document.querySelectorAll('[data-shifts-with-banner] [style*="translate"]')].some((part) => (Number.parseFloat(part.style.translate) || 0) !== 0)`;
const TRIPS = 3;

interface Fold {
  shown: number;
  rested: number;
  gaps: number[];
}

const width = (page: Page): Promise<number> => page.evaluate<number>("document.getElementById('main-nav').getBoundingClientRect().width");

async function toggle(page: Page, fold: boolean): Promise<Fold> {
  const before = await width(page);
  let [shown, rested] = [0, 0];
  const { log } = await recorded(page, 0, async () => {
    shown = await clicked(page, TOGGLE, `() => (${FOLDED}) === ${fold}`, OPTIONS);
    await armWhen(page, RESTS);
    const rest = await painted(page, STALL_MS);
    rested = rest.shown - (rest.clicked ?? Number.NaN);
    return {};
  });
  const after = await width(page);
  if (after < before !== fold) throw new Error(`bench: the bar went from ${before} to ${after} px`);
  return { shown, rested, gaps: log.deltas };
}

export const s83NavShell = onHub("s83", 18493, async (browser, stack): Promise<Tour> => {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    traffic.reset();
    const folds: Fold[] = [];
    for (let trip = 0; trip < TRIPS; trip++) folds.push(await toggle(page, true), await toggle(page, false));
    const counts = countsOf(traffic.exchanges, traffic.socket);
    await openSettings(page);
    const moves: number[] = [];
    for (let trip = 0; trip <= TRIPS; trip++) {
      const there = await clicked(page, linkSelector("/extensions"), `() => document.querySelector('${EXTENSION_ROW}') !== null`, OPTIONS);
      const back = await openSettings(page);
      // The first trip loads the scripts of the page.
      if (trip > 0) moves.push(there, back);
    }
    return {
      waits: { nav_toggle: folds.map((one) => one.shown), nav_rested: folds.map((one) => one.rested), nav_frames_p95: folds.map((one) => summarise(one.gaps).p95), nav_worst_frame: folds.map((one) => Math.max(...one.gaps)), nav_light: moves },
      counts,
    };
  } finally {
    await context.close();
  }
}, {
  notes: [
    "nav_toggle is the click to the bar in its new width, which it takes at once; nav_rested is the click to the end of the glide of the page, whose length is by design",
    "nav_frames_p95 and nav_worst_frame are the gaps between two animation frames from the click to the end of the glide; nav_light is Settings to Extensions and back, with their scripts loaded",
  ],
  stop: "the first task after the frame with the new state",
});
