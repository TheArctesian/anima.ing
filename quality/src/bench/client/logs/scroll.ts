// S33: frame gaps while the wheel turns over 500 events of the page Logs and 20 new ones come each second; the control is the same with none (`--seed events`).
import { numberOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { besideControl, frameCounts, recorded, scroll } from "../frames.ts";
import { LOG_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "../stack.ts";
import { STALL_MS, until } from "../watch.ts";
import { LIVE_MARK, liveEvents, type LiveEvents } from "./live.ts";

/** `LOG_CAP` and `PAGE_SIZE` of the client. */
const MOST_ROWS = 500;
const PAGE_ROWS = 100;
const EVENTS_PER_SECOND = 20;
const LIST = '.work ol[aria-label="Log events"]';
const COUNT = `document.querySelectorAll('${LOG_ROW}').length`;
const SHOWN = `[...document.querySelectorAll('${LOG_ROW}')].filter((row) => row.textContent.includes('${LIVE_MARK}')).length`;

async function fill(page: Page): Promise<void> {
  for (let rows = PAGE_ROWS * 2; rows <= MOST_ROWS; rows += PAGE_ROWS) {
    await page.click('.work button:has-text("Load older")');
    await until(page, `${COUNT} >= ${rows}`, STALL_MS);
  }
}

async function sendUntil(live: LiveEvents, stop: () => boolean): Promise<Record<string, number>> {
  const started = performance.now();
  let sent = 0;
  for (let at = 0; !stop(); at++) {
    if (live.send(at)) sent++;
    await Bun.sleep(Math.max(0, started + ((at + 1) * 1000) / EVENTS_PER_SECOND - performance.now()));
  }
  return { events_sent: sent };
}

async function oneRun(options: ClientOptions, browser: Browser, stack: Stack, windowMs: number): Promise<void> {
  const { context, page } = await visit(browser, stack.signed, { timed: true });
  try {
    const live = await liveEvents(context);
    await page.goto(`${stack.signed.origin}/logs`);
    await until(page, `document.querySelector('${LOG_ROW}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await fill(page);
    const idle = await recorded(page, windowMs, (stop) => scroll(page, stop, LIST));
    const busy = await recorded(page, windowMs, async (stop) => {
      const [sent, moved] = await Promise.all([sendUntil(live, stop), scroll(page, stop, LIST)]);
      return { ...sent, ...moved };
    });
    const shown = await page.evaluate<number>(SHOWN);
    if (shown === 0) throw new Error("bench: the page shows none of the new events");
    const counts = { ...frameCounts(busy.log), ...busy.driven, control_scrolled_px: idle.driven["scrolled_px"] ?? 0, events_shown: shown, rows: await page.evaluate<number>(COUNT), window_wall_ms: busy.wallMs };
    write(options, {
      metric: "s33-logs-scroll", unit: "ms", samples: busy.log.deltas, counts: { ...counts, ...besideControl(busy.log, idle.log) },
      clock: { start: "first animation frame after the recorder starts", stop: `${windowMs / 1000} s later`, where: `${options.browser} headless, Logs open; a sample is the gap between two animation frames` },
      notes: [`${EVENTS_PER_SECOND} events a second come from the harness through the socket of the page; the control window has only those of the hub`],
    });
    print("s33_logs_scroll", busy.log.deltas, { ...counts, ...besideControl(busy.log, idle.log) });
  } finally {
    await context.close();
  }
}

export const s33LogsScroll: Command = async (root, args) => {
  const options = clientOptions(root, args, 18473);
  const windowMs = numberOf(args, "--window-ms", 10_000);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    for (let run = 0; run < options.runs; run++) await oneRun(options, browser, stack, windowMs);
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
