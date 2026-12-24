// S2, S3, S4: from a click to the content of the next screen painted (the click is stamped by the page), and what the screen sends.
import type { Command } from "../command.ts";
import { summarise } from "../samples.ts";
import { launch, pinToBrowserCpus, type Browser } from "./engine.ts";
import { DETAIL_CHARTS, DETAIL_CONTENT, DEVICE_ROW, EXTENSION_ROW, LOG_ROW, LOG_TIMELINE, PHONE_ATTENTION, PHONE_ROW, SCREENS, START_SCREEN, linkSelector } from "./screens.ts";
import { clientOptions, freshVisit, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "./stack.ts";
import { countsOf } from "./traffic.ts";
import { STALL_MS, arm, painted, sampled, until } from "./watch.ts";

/** One opening: the screen to start on, what to wait for there, what to click, and what shows the content of the next screen. */
interface Opening {
  metric: string;
  startPath: string;
  startReady: string;
  click: string;
  content: string;
  clickText: string;
  phone?: boolean;
}

interface Opened {
  ms: number;
  shownMs: number;
  counts: Record<string, number>;
}

async function open(browser: Browser, stack: Stack, opening: Opening, timed: boolean): Promise<Opened> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed, phone: opening.phone === true });
  try {
    await page.goto(`${stack.signed.origin}${opening.startPath}`);
    await until(page, `document.querySelector(${JSON.stringify(opening.startReady)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    traffic.reset();
    await arm(page, opening.content);
    await page.click(opening.click);
    const { painted: frame, shown, clicked } = await painted(page, STALL_MS);
    if (clicked === null || frame < clicked) throw new Error(`bench: \`${opening.content}\` was on the screen before the click (a selector that is true too early)`);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    return { ms: frame - clicked, shownMs: shown - clicked, counts: countsOf(traffic.exchanges, traffic.socket) };
  } finally {
    await context.close();
  }
}

async function measure(options: ClientOptions, opening: Opening, browser: Browser, stack: Stack): Promise<void> {
  const clock = { start: opening.clickText, stop: `the animation frame after \`${opening.content}\` matched`, where: `${options.browser} headless in the page (event time stamp of the click to performance.now()), loopback` };
  await sampled(1, () => open(browser, stack, opening, true));
  for (let run = 0; run < options.runs; run++) {
    const { all: opened, stalls } = await sampled(options.samples, () => open(browser, stack, opening, true));
    const [counted] = (await sampled(1, () => open(browser, stack, opening, false))).all;
    const counts = { ...counted?.counts, stalls };
    write(options, { metric: opening.metric, unit: "ms", clock, samples: opened.map((one) => one.ms), counts, notes: ["counts are those of one more opening, which is not timed, from the click until the network was idle for 500 ms"] });
    print(opening.metric.replaceAll("-", "_"), opened.map((one) => one.shownMs), { ...counts, frame_ms: summarise(opened.map((one) => one.ms)).median });
  }
}

/** Run each opening in one browser against one hub. */
async function withOpenings(root: string, args: string[], port: number, openings: (stack: Stack) => Opening[]): Promise<number> {
  const options = clientOptions(root, args, port);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    for (const opening of openings(stack)) await measure(options, opening, browser, stack);
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
}

const fromScreen = (metric: string, startPath: string, tap: string, content: string): Opening => ({
  metric, startPath, startReady: tap, click: tap, content, clickText: `click on \`${tap}\`, on ${startPath}`,
});

export const s2DevicesOpen: Command = (root, args) =>
  withOpenings(root, args, 18451, () => [fromScreen("s2-devices-open", START_SCREEN, linkSelector("/devices"), DEVICE_ROW)]);

/** The first row, and the failed job history, which stands above the rows once the reads of "Needs you" came to their end. */
export const s22DevicesPhone: Command = (root, args) =>
  withOpenings(root, args, 18459, () => [
    { ...fromScreen("s22-devices-phone", START_SCREEN, linkSelector("/devices"), PHONE_ROW), phone: true },
    { ...fromScreen("s22-devices-phone-attention", START_SCREEN, linkSelector("/devices"), PHONE_ATTENTION), phone: true },
  ]);

/**
 * Needs `--seed events`: the fleet has no event. The link is the title of the logs panel of Devices, the only one outside the phone
 * layout. The second opening also waits for the counts of the hub over the events.
 */
export const s31LogsOpen: Command = (root, args) =>
  withOpenings(root, args, 18471, () => [
    { ...fromScreen("s31-logs-open", "/devices", linkSelector("/logs"), LOG_ROW), startReady: DEVICE_ROW },
    { ...fromScreen("s31-logs-timeline", "/devices", linkSelector("/logs"), LOG_TIMELINE), startReady: DEVICE_ROW },
  ]);

export const s3DetailOpen: Command = (root, args) =>
  withOpenings(root, args, 18452, () => [["s3-detail-open", DETAIL_CONTENT] as const, ["s3-detail-charts", DETAIL_CHARTS] as const].map(([metric, content]) => ({
    metric, startPath: "/devices", startReady: DEVICE_ROW, click: DEVICE_ROW, content,
    clickText: "click on the first device row link of the Devices table",
  })));

export const s4HeavyOpen: Command = (root, args) =>
  withOpenings(root, args, 18453, () => ["hosting"].map((name) => {
    const screen = SCREENS[name];
    if (screen === undefined) throw new Error(`bench: no screen ${name}`);
    return fromScreen(`s4-heavy-open-${name}`, screen.from, screen.tap, screen.content);
  }));

/** The lightest screen of the navigation: what a screen costs without its own work. */
export const s79ExtensionsOpen: Command = (root, args) =>
  withOpenings(root, args, 18489, () => [fromScreen("s79-extensions-open", START_SCREEN, linkSelector("/extensions"), EXTENSION_ROW)]);

const NAV_LINKS = `[...new Set([...document.querySelectorAll('nav a[href^="/"]')].map((link) => link.getAttribute('href')))]`;

/** The numbers of one tap on a navigation link: requests, GraphQL requests and bytes until the network is idle. */
async function surveyOne(browser: Browser, stack: Stack, href: string): Promise<Record<string, number>> {
  const { context, page, traffic } = await freshVisit(browser, stack.signed);
  try {
    await page.goto(`${stack.signed.origin}${START_SCREEN}`);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    traffic.reset();
    await page.click(linkSelector(href));
    await Bun.sleep(1500);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    const seen = countsOf(traffic.exchanges, traffic.socket);
    const name = href.slice(1);
    return { [`${name}_requests`]: seen["requests"] ?? 0, [`${name}_graphql`]: seen["graphql_requests"] ?? 0, [`${name}_bytes`]: seen["bytes"] ?? 0 };
  } finally {
    await context.close();
  }
}

/** The links that the navigation of the screen `/settings` holds. */
async function navigationLinks(browser: Browser, stack: Stack): Promise<string[]> {
  const { context, page } = await freshVisit(browser, stack.signed);
  try {
    await page.goto(`${stack.signed.origin}${START_SCREEN}`);
    await until(page, `document.querySelector('nav a[href^="/"]')`);
    return (await page.evaluate<string[]>(NAV_LINKS)).filter((href) => href !== START_SCREEN);
  } finally {
    await context.close();
  }
}

/** Which screens send the most: one visit to each navigation link from /settings, counted until the network is idle. */
export const s4Survey: Command = async (root, args) => {
  const options = clientOptions(root, args, 18454);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    const links = await navigationLinks(browser, stack);
    const counts: Record<string, number> = {};
    for (const href of links) Object.assign(counts, await surveyOne(browser, stack, href));
    write(options, {
      metric: "s4-survey", unit: "bytes", samples: links.map((href) => counts[`${href.slice(1)}_bytes`] ?? 0), counts,
      clock: { start: `click on a navigation link, on ${START_SCREEN}`, stop: "the network idle for 500 ms after a 1.5 s wait", where: `${options.browser} headless, bytes of the decoded bodies` },
      notes: [`samples are the bytes of ${links.join(", ")} in this order (links found in the navigation of ${START_SCREEN})`],
    });
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
