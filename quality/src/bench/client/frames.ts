// S5: frame gaps and long tasks of the Devices screen for 10 s while the hub ingests pushes for 1,000 devices; the control is the same 10 s with no push.
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "./engine.ts";
import { enrolDevices, firstDevices, type Pusher } from "./push.ts";
import { DEVICE_ROW } from "./screens.ts";
import { clientOptions, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "./stack.ts";
import { startFrames, stopFrames, until, type FrameLog } from "./watch.ts";

const FRAME_BUDGET_MS = 1000 / 60;

/** The numbers of a window: frames over one and two budgets, and the long tasks (Chromium only). */
export function frameCounts(log: FrameLog): Record<string, number> {
  const longMs = log.longTasks.reduce((sum, ms) => sum + ms, 0);
  const recordedMs = log.deltas.reduce((sum, ms) => sum + ms, 0);
  return {
    frames: log.deltas.length,
    /** The sum of the gaps: longer than the window when frames were late. */
    recorded_ms: Math.round(recordedMs),
    frames_per_second: Math.round((log.deltas.length / recordedMs) * 10000) / 10,
    frames_over_1_budget: log.deltas.filter((ms) => ms > FRAME_BUDGET_MS * 1.5).length,
    frames_over_2_budgets: log.deltas.filter((ms) => ms > FRAME_BUDGET_MS * 2.5).length,
    frames_over_50ms: log.deltas.filter((ms) => ms > 50).length,
    long_tasks: log.longTasks.length,
    long_task_ms_total: Math.round(longMs * 10) / 10,
    long_task_ms_max: Math.round(Math.max(0, ...log.longTasks) * 10) / 10,
    long_task_supported: log.longTaskSupport ? 1 : 0,
  };
}

interface Window {
  log: FrameLog;
  driven: Record<string, number>;
  /** Start of the recorder to the end of the read-back: longer than the window when the page was slow to answer. */
  wallMs: number;
}

async function window(page: Page, windowMs: number, drive?: (stop: () => boolean) => Promise<Record<string, number>>): Promise<Window> {
  await startFrames(page);
  const started = performance.now();
  const stop = (): boolean => performance.now() - started >= windowMs;
  const driven = drive === undefined ? (await Bun.sleep(windowMs), {}) : await drive(stop);
  const log = await stopFrames(page);
  return { log, driven, wallMs: Math.round(performance.now() - started) };
}

/** Round after round, each device a new value, until the window ends. */
async function drivePushes(pusher: Pusher, stop: () => boolean): Promise<Record<string, number>> {
  let rounds = 0;
  let taken = 0;
  let refused = 0;
  while (!stop() && pusher.remaining() > 0) {
    const done = await pusher.round((device) => 5 + ((device * 7 + rounds * 13) % 90));
    rounds++;
    taken += done.taken;
    refused += done.refused;
  }
  return { push_rounds: rounds, pushes_taken: taken, pushes_refused: refused, devices_changing: pusher.devices.length };
}

interface Setup {
  options: ClientOptions;
  browser: Browser;
  stack: Stack;
  pusher: Pusher;
  windowMs: number;
}

async function oneRun({ options, browser, stack, pusher, windowMs }: Setup): Promise<void> {
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, "window.__bench.painted !== null");
    await page.waitForLoadState("networkidle");
    const clock = { start: "first animation frame after the recorder starts", stop: `${windowMs / 1000} s later`, where: `${options.browser} headless, Devices screen open; a sample is the gap between two animation frames` };
    const idle = await window(page, windowMs);
    write(options, { metric: "s5-frames-control-idle", unit: "ms", clock, samples: idle.log.deltas, counts: { ...frameCounts(idle.log), window_wall_ms: idle.wallMs }, notes: ["same screen, no push"] });
    const busy = await window(page, windowMs, (stop) => drivePushes(pusher, stop));
    write(options, { metric: "s5-frames", unit: "ms", clock, samples: busy.log.deltas, counts: { ...frameCounts(busy.log), ...busy.driven, window_wall_ms: busy.wallMs }, notes: ["the hub's own check scheduler changes devices too (every probe is refused and writes a heartbeat)"] });
  } finally {
    await context.close();
  }
}

export const s5Frames: Command = async (root, args) => {
  const options = clientOptions(root, args, 18455);
  const windowMs = numberOf(args, "--window-ms", 10_000);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    const pusher = await enrolDevices(stack, firstDevices(stack, numberOf(args, "--changing", 1000)));
    for (let run = 0; run < options.runs; run++) await oneRun({ options, browser, stack, pusher, windowMs });
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
