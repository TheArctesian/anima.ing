// S68: from the click on Projects to its tiles with the activity of those in view; then the page once more, and three more pages of tiles.
import { clicked, onDesk, sit, type Desk, type Seat } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { worldOf } from "../code/world.ts";
import type { Answers } from "../detail/answers.ts";
import type { Page } from "../engine.ts";
import { START_SCREEN, linkSelector } from "../screens.ts";
import { STALL_MS, until } from "../watch.ts";
import { PAGE, PROJECTS, forgeAnswers, listAnswers } from "./hub.ts";

const LINK = linkSelector("/projects");
const OPTIONS = { timeout: STALL_MS };
/** The tiles whose activity is in the window of the harness. */
const IN_VIEW = 4;
export const NOTE = "each request passes through the harness, which answers at once: the hub and GitHub are not inside";

const tiles = (count: number): string => `document.querySelectorAll('.projects li.entry').length === ${count}`;
const MORE = 'section.projects > button:has-text("Show more")';

/** A page with the extension Projects on and its link in the bar. */
export async function withProjects(desk: Desk, { script, answers = {} }: { script?: string; answers?: Answers } = {}): Promise<Seat> {
  const seat = await sit(desk, worldOf([]), { extensions: ["projects"], answers: { ...listAnswers(), ...forgeAnswers(), ...answers }, ...(script === undefined ? {} : { script }) });
  await until(seat.page, `document.querySelector('${LINK}')`, STALL_MS);
  return seat;
}

export const openProjects = (page: Page): Promise<number> => clicked(page, LINK, `() => ${tiles(PAGE)}`, OPTIONS);

/** Reads the other pages of the list, and gives the wait for each. */
export async function allPages(page: Page): Promise<number[]> {
  const waits: number[] = [];
  for (let count = 2 * PAGE; count <= PROJECTS; count += PAGE) waits.push(await clicked(page, MORE, `() => ${tiles(count)}`, OPTIONS));
  return waits;
}

async function openOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withProjects(desk);
  try {
    const first = await clicked(page, LINK, `() => ${tiles(PAGE)} && document.querySelectorAll('.projects li.entry .bars').length >= ${IN_VIEW}`, OPTIONS);
    await page.waitForLoadState("networkidle");
    await page.click(linkSelector(START_SCREEN));
    await until(page, "document.querySelector('.projects') === null", STALL_MS);
    const again = await openProjects(page);
    return { projects_open: first, projects_tiles_again: again, projects_more: await allPages(page) };
  } finally {
    await context.close();
  }
}

export const s68ProjectsOpen = onDesk((desk) => measured(desk, "s68", openOnce, {
  notes: [`${PROJECTS} projects in pages of ${PAGE}; projects_open ends when ${IN_VIEW} tiles have their activity, the other two when the tiles are there`, NOTE],
}), openOnce);
