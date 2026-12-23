// S34: from the click on the export of Logs to the finished file with all events of the last 24 hours (`--seed events`: about 11,400, and those of the starting hub).
import type { Page } from "../engine.ts";
import { walkCommand, type Walk } from "../detail/steps.ts";
import { LOG_ROW } from "../screens.ts";

const BUTTON = '.pagehead button:has-text("CSV")';
/** A file of fewer bytes does not hold 10,000 events. */
const LEAST_BYTES = 1_000_000;

/** The page makes the address of the file when the file is whole. An attribute, because the watch does not see a text that changes. */
const WATCH_FILE = `(() => {
  const make = URL.createObjectURL.bind(URL);
  URL.createObjectURL = (file) => { document.documentElement.setAttribute('data-bench-exported', String(file.size)); return make(file); };
})()`;

const exportWalk = (): Walk => ({
  metric: "s34-logs-export",
  path: "/logs",
  ready: LOG_ROW,
  steps: [
    {
      name: "logs_export", from: "clicked",
      before: async (page: Page) => { await page.evaluate(WATCH_FILE); },
      act: (page: Page) => page.click(BUTTON),
      shown: `() => Number(document.documentElement.getAttribute('data-bench-exported')) > ${LEAST_BYTES}`,
    },
  ],
  notes: ["the end is the file in the memory of the page, before the browser saves it; op_Events_n is the number of pages of 100 events"],
});

export const s34LogsExport = walkCommand(18474, exportWalk);
