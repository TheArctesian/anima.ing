// S70: from the click on a project of the desk to its Overview, from the click on Work to its three lists, and more pages of them until each holds 100.
import { clicked, onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import type { Page } from "../engine.ts";
import { STALL_MS, until } from "../watch.ts";
import { WORK, slugOf } from "./hub.ts";
import { NOTE, openProjects, withProjects } from "./open.ts";

const OPTIONS = { timeout: STALL_MS };
const LISTS = [["Issues", 30], ["Pull requests", 20], ["Workflow runs", 20]] as const;
const rowsOf = (list: string): string => `document.querySelectorAll('ul[aria-label="${list}"] > li').length`;
const FIRST_PAGES = LISTS.map(([list, page]) => `${rowsOf(list)} === ${page}`).join(" && ");
/** A project in no group, with a place where it runs. */
const SLUG = slugOf(41);

/** The button under one of the lists of the tab. */
export const moreOf = (list: string): string => `section:has([aria-label="${list}"]):not(:has(section)) button:has-text("Load more")`;

async function restOf(page: Page, list: string, first: number): Promise<number[]> {
  const waits: number[] = [];
  for (let count = 2 * first; count - first < WORK; count += first) waits.push(await clicked(page, moreOf(list), `() => ${rowsOf(list)} === ${Math.min(WORK, count)}`, OPTIONS));
  return waits;
}

async function readOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withProjects(desk);
  try {
    await openProjects(page);
    await page.click('[aria-label="Show by"] [data-value="group"]');
    const chip = `.desk a[href="/projects/${SLUG}"]`;
    await until(page, `document.querySelector('${chip}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    const overview = await clicked(page, chip, "() => document.querySelector('[role=tabpanel] .overview aside dl') !== null", OPTIONS);
    await page.waitForLoadState("networkidle");
    const work = await clicked(page, '[role="tab"]:has-text("Work")', `() => ${FIRST_PAGES}`, OPTIONS);
    const more: number[] = [];
    for (const [list, first] of LISTS) more.push(...(await restOf(page, list, first)));
    return { project_and_work: overview + work, project_overview: overview, project_work: work, project_work_more: more };
  } finally {
    await context.close();
  }
}

export const s70ProjectDetail = onDesk((desk) => measured(desk, "s70", readOnce, {
  notes: [`${WORK} issues, ${WORK} pull requests and ${WORK} runs of one repository, none of them at work; project_and_work is the sum of the two clicks`, NOTE],
}), readOnce);
