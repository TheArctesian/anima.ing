// S32: from the input to the new rows of the page Logs: a search, a severity, a longer time and a search over the whole log (`--seed events`).
import type { Page } from "../engine.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import { LOG_ROW } from "../screens.ts";

const FIND = 'input[aria-label="Find an event"]';
/** Ten devices of the fleet, with more than one page of events in a day. */
const DEVICES = "device-0051";
/** Twenty events of the seed, over the whole log. */
const RARE = "disk failure";
/** Off: a hub on the fleet starts with a warning for each device that it cannot read, and these fill the newest page. */
const WARNING = ".filters .chip.warning";
const since = (value: string): string => `.filters [data-value="${value}"]`;

const types = (text: string) => (page: Page): Promise<void> => page.fill(FIND, text);

/** The page takes the old rows away at a new filter, so rows that are there and all fit are the new ones. */
const rows = (fits: string): string =>
  `() => { const rows = [...document.querySelectorAll('${LOG_ROW}')]; return rows.length > 0 && ${fits}; }`;
const holding = (text: string): string => rows(`rows.every((row) => row.textContent.includes('${text}'))`);

const filterWalk = (): Walk => ({
  metric: "s32-logs-filter",
  path: "/logs",
  ready: LOG_ROW,
  steps: [
    { name: "logs_search", act: types(DEVICES), from: "typed", shown: holding(DEVICES) },
    { name: "logs_severity", before: types(""), act: clicks(WARNING), from: "clicked", shown: rows("rows.every((row) => !row.classList.contains('warning'))") },
    { name: "logs_week", before: clicks(WARNING), act: clicks(since("7d")), from: "clicked", shown: rows(`document.querySelector('${since("7d")}').getAttribute('aria-checked') === 'true'`) },
    { name: "logs_search_all", before: clicks(since("all")), act: types(RARE), from: "typed", shown: holding(RARE) },
  ],
  notes: ["the 250 ms that the field waits for more letters are inside the two searches", "1,000,000 events over 88 days; the counts above the rows may come later"],
});

export const s32LogsFilter = walkCommand(18472, filterWalk);
