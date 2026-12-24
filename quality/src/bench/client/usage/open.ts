// S74: the dialog Agent usage from the Limits panel of Code: from the click to its chart and tables, from the choice of 90 days to the new figures, and to the list of 150 repositories.
import { clicked, onDesk, sit, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { worldOf } from "../code/world.ts";
import { linkSelector } from "../screens.ts";
import { STALL_MS } from "../watch.ts";
import { MODELS, REPOSITORIES, usageAnswers } from "./hub.ts";

const OPTIONS = { timeout: STALL_MS };
const USAGE = 'section[aria-label="Agent usage"]';
const rows = (count: number): string => `document.querySelectorAll('${USAGE} table tbody tr').length === ${count}`;
const chartOf = (days: number): string => `() => document.querySelectorAll('${USAGE} .day-chart .days > li').length === ${days} && ${rows(MODELS.length)}`;

async function readOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, worldOf([]), { answers: usageAnswers() });
  try {
    await page.click(linkSelector("/code"));
    await page.click('button[aria-label^="Limits:"]', OPTIONS);
    await page.waitForLoadState("networkidle");
    const open = await clicked(page, 'section[aria-label="Limits"] button.more', chartOf(30), OPTIONS);
    await page.waitForLoadState("networkidle");
    const days = await clicked(page, `${USAGE} [role="radiogroup"][aria-label="Days"] [data-value="90"]`, chartOf(90), OPTIONS);
    await page.waitForLoadState("networkidle");
    // The first line stands for all the repositories.
    const repositories = await clicked(page, `${USAGE} [role="tab"]:has-text("Repository")`, `() => ${rows(REPOSITORIES + 1)}`, OPTIONS);
    return { usage_and_filter: open + days, usage_open: open, usage_filter: days, usage_repositories: repositories };
  } finally {
    await context.close();
  }
}

export const s74AgentUsage = onDesk((desk) => measured(desk, "s74", readOnce, {
  notes: [
    `${MODELS.length} models and ${REPOSITORIES} repositories; the dialog offers at most 90 days, so a year of use never reaches the page; usage_and_filter is the sum of the opening and the choice of 90 days`,
    "each request passes through the harness, which answers at once: the sums of the hub are not inside",
  ],
}), readOnce);
