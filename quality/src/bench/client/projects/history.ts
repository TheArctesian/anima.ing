// S71: from the click on History to the commits, releases and branches of a repository; then ten more pages of 30 commits.
import { clicked, onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { STALL_MS, until } from "../watch.ts";
import { moreOf } from "./detail.ts";
import { BRANCHES, COMMITS, RELEASES } from "./hub.ts";
import { NOTE, openProjects, withProjects } from "./open.ts";

const OPTIONS = { timeout: STALL_MS };
const PAGE = 30;
const ROWS = 'ol[aria-label="Commits"] > li.row';
const commits = (count: number): string => `document.querySelectorAll('${ROWS}').length === ${count}`;
const listOf = (name: string, count: number): string => `document.querySelectorAll('ul[aria-label="${name}"] > li').length === ${count}`;

async function readOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withProjects(desk);
  try {
    await openProjects(page);
    await page.waitForLoadState("networkidle");
    // The link of a tile goes to History; a person comes here from Overview too.
    await page.click(".projects li.entry .name a");
    await until(page, commits(PAGE), STALL_MS);
    await page.click('[role="tab"]:has-text("Overview")');
    await until(page, "document.querySelector('[role=tabpanel] .overview aside dl')", STALL_MS);
    await page.waitForLoadState("networkidle");
    const open = await clicked(page, '[role="tab"]:has-text("History")', `() => ${commits(PAGE)} && ${listOf("Releases", RELEASES)} && ${listOf("Branches", BRANCHES)}`, OPTIONS);
    const more: number[] = [];
    for (let count = 2 * PAGE; count <= COMMITS; count += PAGE) more.push(await clicked(page, moreOf("Commits"), `() => ${commits(count)}`, OPTIONS));
    return { history_open: open, history_more: more, history_last_page: more.at(-1) ?? Number.NaN };
  } finally {
    await context.close();
  }
}

export const s71ProjectHistory = onDesk((desk) => measured(desk, "s71", readOnce, {
  notes: [`${COMMITS} commits in pages of ${PAGE}, a third of them merges with lanes side by side; ${BRANCHES} branches and ${RELEASES} releases`, NOTE],
}), readOnce);
