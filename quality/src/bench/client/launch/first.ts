// S1: the start of the navigation to the first device row painted, in a new context with an empty cache, and two controls without the app.
import type { Command } from "../../command.ts";
import { summarise } from "../../samples.ts";
import { launch, pinToBrowserCpus, type Browser } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, freshVisit, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, painted, sampled } from "../watch.ts";

const NAVIGATION = `(() => {
  const nav = performance.getEntriesByType('navigation')[0];
  const paint = performance.getEntriesByName('first-contentful-paint')[0];
  return { responseStart: nav ? nav.responseStart : null, domContentLoaded: nav ? nav.domContentLoadedEventEnd : null, firstContentfulPaint: paint ? paint.startTime : null };
})()`;

/** The frame after `about:blank` or the plain text of `/health` loaded: the cost of the browser alone and of the hub path alone. */
const NEXT_FRAME = "new Promise((resolve) => requestAnimationFrame(() => resolve(performance.now())))";

interface Launch {
  frame: number;
  shown: number;
  counts: Record<string, number>;
}

async function appLaunch(browser: Browser, stack: Stack, timed: boolean): Promise<Launch> {
  const { context, page, traffic } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed });
  try {
    await page.goto(`${stack.signed.origin}/`, { waitUntil: "commit" });
    const { painted: frame, shown } = await painted(page, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    const timing = await page.evaluate<Record<string, number | null>>(NAVIGATION);
    const counts: Record<string, number> = countsOf(traffic.exchanges, traffic.socket);
    for (const [name, value] of Object.entries(timing)) if (value !== null) counts[`nav_${name}_ms`] = Math.round(value * 10) / 10;
    return { frame, shown, counts };
  } finally {
    await context.close();
  }
}

async function controlFrame(browser: Browser, stack: Stack, url: string): Promise<number> {
  const { context, page } = await freshVisit(browser, stack.signed);
  try {
    await page.goto(url);
    return await page.evaluate<number>(NEXT_FRAME);
  } finally {
    await context.close();
  }
}

async function runs(options: ClientOptions, browser: Browser, stack: Stack): Promise<void> {
  const clock = { start: "navigation start of the document (performance.timeOrigin), new context, empty cache", stop: "the animation frame after the first device row matched", where: `${options.browser} headless in the page, loopback, hub pinned apart from the browser` };
  const controls = [
    { metric: "s1-launch-control-blank", url: "about:blank", stop: "the next animation frame of about:blank" },
    { metric: "s1-launch-control-health", url: `${stack.signed.origin}/health`, stop: "the next animation frame of the plain text answer of /health (hub path, no app, no database)" },
  ];
  for (let run = 0; run < options.runs; run++) {
    const { all: launches, stalls } = await sampled(options.samples, () => appLaunch(browser, stack, true));
    const [counted] = (await sampled(1, () => appLaunch(browser, stack, false))).all;
    const counts = { ...counted?.counts, stalls };
    write(options, { metric: "s1-launch", unit: "ms", clock, samples: launches.map((one) => one.frame), counts, notes: ["counts are those of one more launch, which is not timed"] });
    print("launch_cold", launches.map((one) => one.shown), { ...counts, frame_ms: summarise(launches.map((one) => one.frame)).median });
    for (const control of controls) {
      const samples: number[] = [];
      for (let sample = 0; sample < options.samples; sample++) samples.push(await controlFrame(browser, stack, control.url));
      write(options, { metric: control.metric, unit: "ms", clock: { ...clock, stop: control.stop }, samples });
    }
  }
}

export const s1Launch: Command = async (root, args) => {
  const options = clientOptions(root, args, 18450);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    await appLaunch(browser, stack, true);
    await runs(options, browser, stack);
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
