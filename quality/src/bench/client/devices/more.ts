// S20: from the click on "Load more" to the next page of devices on the screen, page after page until the whole fleet is listed.
import type { Command } from "../../command.ts";
import { psql } from "../../postgres.ts";
import { summarise } from "../../samples.ts";
import { launch, pinToBrowserCpus, type Browser } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";

/** The page of the list (`PAGE_SIZE` in `lib/devices/query.ts`). */
const PAGE_ROWS = 200;
const MORE = '.more button:has-text("Load more")';
const ROWS = `document.querySelectorAll(${JSON.stringify(DEVICE_ROW)}).length`;

/** The rows that the list holds after each click, for a fleet of `total` devices (pure). */
export function pagesOf(total: number, page = PAGE_ROWS): number[] {
  const after: number[] = [];
  for (let rows = page; rows < total; rows += page) after.push(Math.min(rows + page, total));
  return after;
}

interface Loaded {
  pages: number[];
  counts: Record<string, number>;
}

async function loadAll(browser: Browser, stack: Stack, pages: number[], timed: boolean): Promise<Loaded> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `${ROWS} === ${PAGE_ROWS}`, STALL_MS);
    const took: number[] = [];
    for (const rows of pages) {
      await page.waitForLoadState("networkidle");
      await traffic.settle();
      traffic.reset();
      await armWhen(page, `() => ${ROWS} === ${rows}`);
      await page.click(MORE);
      const { shown, clicked } = await painted(page, STALL_MS);
      if (clicked === null || shown < clicked) throw new Error(`bench: ${rows} rows were on the screen before the click`);
      took.push(shown - clicked);
    }
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    return { pages: took, counts: countsOf(traffic.exchanges, traffic.socket) };
  } finally {
    await context.close();
  }
}

/** The devices that the hub lists: it leaves out a device with no `ssh_settings` row. */
function listed(stack: Stack): number {
  return Number(psql(stack.hub.server, stack.hub.database, "SELECT count(*) FROM devices.devices d JOIN devices.ssh_settings s ON s.device_id = d.id;").trim());
}

export const s20LoadMore: Command = async (root, args) => {
  const options = clientOptions(root, args, 18458);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    const pages = pagesOf(listed(stack));
    await sampled(1, () => loadAll(browser, stack, pages, true));
    for (let run = 0; run < options.runs; run++) {
      const { all, stalls } = await sampled(options.samples, () => loadAll(browser, stack, pages, true));
      const [counted] = (await sampled(1, () => loadAll(browser, stack, pages, false))).all;
      const medians = pages.map((_, at) => summarise(all.map((one) => one.pages[at] ?? Number.NaN)).median);
      const each = Object.fromEntries(pages.map((rows, at) => [`to_${rows}_ms`, medians[at] ?? Number.NaN]));
      const samples = all.map((one) => one.pages.at(-1) ?? Number.NaN);
      const counts = { ...counted?.counts, ...each, rows: pages.at(-1) ?? 0, stalls };
      write(options, {
        metric: "s20-load-more", unit: "ms", samples, counts,
        clock: { start: "the click on Load more that asks for the last page", stop: "the first task after the frame in which each device of the fleet has its row", where: `${options.browser} headless in the page, loopback` },
        notes: ["to_N_ms is the median of the click after which the list holds N rows; the counts are those of the last page"],
      });
      print("load_more_last", samples, counts);
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
