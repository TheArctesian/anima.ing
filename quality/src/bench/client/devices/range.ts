// S26: from the click on a time range of a device to its charts of that range.
import type { Command } from "../../command.ts";
import { psql } from "../../postgres.ts";
import { summarise } from "../../samples.ts";
import { launch, pinToBrowserCpus, type Browser } from "../engine.ts";
import { DETAIL_CHARTS } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";

/** The buttons in the order of the clicks: the page starts with the hour, so the hour comes last. */
const RANGES = [
  { name: "day", button: "24 hours", phrase: "last 24 hours" },
  { name: "week", button: "7 days", phrase: "last 7 days" },
  { name: "hour", button: "1 hour", phrase: "last hour" },
] as const;

const chartsOf = (phrase: string): string =>
  `() => [...document.querySelectorAll('.history .strip')].filter((strip) => strip.querySelector('[role="img"]')?.getAttribute('aria-label')?.includes('${phrase}') && strip.querySelector('svg.lines polyline')).length >= 3`;

interface Changed {
  ranges: Record<string, number>;
  counts: Record<string, number>;
}

/** A device with a graphics card, which has the most series of the fleet. */
function heaviest(stack: Stack): string {
  return psql(stack.hub.server, stack.hub.database, "SELECT device_id FROM metrics.series GROUP BY device_id ORDER BY count(*) DESC, device_id LIMIT 1;").trim();
}

async function change(browser: Browser, stack: Stack, device: string, timed: boolean): Promise<Changed> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed });
  try {
    await page.goto(`${stack.signed.origin}/devices/${device}`);
    await until(page, `document.querySelector('${DETAIL_CHARTS}')`, STALL_MS);
    const ranges: Record<string, number> = {};
    const counts: Record<string, number> = {};
    for (const { name, button, phrase } of RANGES) {
      await page.waitForLoadState("networkidle");
      await traffic.settle();
      traffic.reset();
      await armWhen(page, chartsOf(phrase));
      await page.click(`.metrics .range button:has-text("${button}")`);
      const { shown, clicked } = await painted(page, STALL_MS);
      if (clicked === null || shown < clicked) throw new Error(`bench: the charts of ${name} were on the screen before the click`);
      ranges[name] = shown - clicked;
      await page.waitForLoadState("networkidle");
      await traffic.settle();
      const seen = countsOf(traffic.exchanges, traffic.socket);
      Object.assign(counts, { [`${name}_requests`]: seen["requests"], [`${name}_bytes`]: seen["bytes"] });
    }
    return { ranges, counts };
  } finally {
    await context.close();
  }
}

export const s26ChartRange: Command = async (root, args) => {
  const options = clientOptions(root, args, 18466);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    const device = heaviest(stack);
    await sampled(1, () => change(browser, stack, device, true));
    for (let run = 0; run < options.runs; run++) {
      const { all, stalls } = await sampled(options.samples, () => change(browser, stack, device, true));
      const [counted] = (await sampled(1, () => change(browser, stack, device, false))).all;
      for (const { name, button } of RANGES) {
        const samples = all.map((one) => one.ranges[name] ?? Number.NaN);
        const counts = { requests: counted?.counts[`${name}_requests`] ?? 0, bytes: counted?.counts[`${name}_bytes`] ?? 0, stalls };
        write(options, {
          metric: `s26-chart-range-${name}`, unit: "ms", samples, counts,
          clock: { start: `the click on ${button}`, stop: "the first task after the frame with the lines of the first charts of that range", where: `${options.browser} headless in the page, loopback` },
        });
        print(`chart_range_${name}`, samples, counts);
      }
      // The slowest range by its median: the number that stands for the change of a range.
      console.log(`METRIC chart_range_slowest ${Math.max(...RANGES.map(({ name }) => summarise(all.map((one) => one.ranges[name] ?? Number.NaN)).median)).toFixed(3)} ms`);
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
