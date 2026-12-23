// S5: frame gaps and long tasks of the Devices screen for 10 s while the hub ingests pushes for 1,000 devices; the control is the same 10 s with no push.
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { summarise } from "../samples.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "./engine.ts";
import { enrolDevices, firstDevices, type Pusher } from "./push.ts";
import { DEVICE_ROW } from "./screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "./stack.ts";
import { startFrames, stopFrames, until, type FrameLog } from "./watch.ts";

const FRAME_BUDGET_MS = 1000 / 60;
/** How often a daemon pushes (`RHYTHM` in `crates/daemon/src/push/pacing.rs`). */
const DAEMON_RHYTHM_MS = 10_000;
/** One turn of the wheel, and the turns in one direction: down over a screen of rows and back. */
const WHEEL_PX = 120;
const WHEEL_EVERY_MS = 100;
const WHEEL_TURNS = 20;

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

/** The time that the frames of a window were late, over the budget of each (pure). */
export function lateMs(deltas: number[]): number {
  return Math.round(deltas.reduce((sum, ms) => sum + Math.max(0, ms - FRAME_BUDGET_MS), 0) * 10) / 10;
}

/** The slow frames of a window, and those of its control. */
export function besideControl(busy: FrameLog, idle: FrameLog): Record<string, number> {
  const [loaded, quiet] = [summarise(busy.deltas), summarise(idle.deltas)];
  return { p95_ms: loaded.p95, worst_ms: loaded.max, late_ms: lateMs(busy.deltas), control_p95_ms: quiet.p95, control_worst_ms: quiet.max, control_late_ms: lateMs(idle.deltas) };
}

const untilStopped = async (stop: () => boolean): Promise<Record<string, number>> => {
  while (!stop()) await Bun.sleep(50);
  return {};
};

export interface Window {
  log: FrameLog;
  driven: Record<string, number>;
  /** Start of the recorder to the end of the read-back: longer than the window when the page was slow to answer. */
  wallMs: number;
}

export async function recorded(page: Page, windowMs: number, drive: (stop: () => boolean) => Promise<Record<string, number>>): Promise<Window> {
  await startFrames(page);
  const started = performance.now();
  const stop = (): boolean => performance.now() - started >= windowMs;
  const driven = await drive(stop);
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

/** Each device pushes once in ten seconds, spread evenly, as the daemons of a real fleet do; a push does not wait for the one before. */
async function driveRhythm(pusher: Pusher, stop: () => boolean): Promise<Record<string, number>> {
  const started = performance.now();
  const sent: Promise<{ ok: boolean }>[] = [];
  for (let at = 0; !stop(); at++) {
    await Bun.sleep(Math.max(0, started + (at * DAEMON_RHYTHM_MS) / pusher.devices.length - performance.now()));
    sent.push(pusher.one(at % pusher.devices.length, 5 + ((at * 7) % 90)));
  }
  const answers = await Promise.all(sent);
  const taken = answers.filter((one) => one.ok).length;
  return { pushes_taken: taken, pushes_refused: answers.length - taken, devices_changing: pusher.devices.length };
}

/** Turns the wheel over a list until the window ends, and says how far the list moved: 0 would be a wheel that turned nothing. */
export async function scroll(page: Page, stop: () => boolean, list = ".device-list", pointer = { x: 640, y: 600 }): Promise<Record<string, number>> {
  const top = (): Promise<number> => page.evaluate<number>(`Math.round(document.querySelector(${JSON.stringify(list)}).getBoundingClientRect().top)`);
  const start = await top();
  let moved = 0;
  await page.mouse.move(pointer.x, pointer.y);
  for (let turn = 0; !stop(); turn++) {
    await page.mouse.wheel(0, Math.floor(turn / WHEEL_TURNS) % 2 === 0 ? WHEEL_PX : -WHEEL_PX);
    await Bun.sleep(WHEEL_EVERY_MS);
    if (turn % WHEEL_TURNS === WHEEL_TURNS - 1) moved = Math.max(moved, Math.abs((await top()) - start));
  }
  // A page that draws a frame a second takes fewer turns than one direction has.
  return { scrolled_px: Math.max(moved, Math.abs((await top()) - start)) };
}

/** The CPU of each row, to count the rows that the pushes changed. */
const SHOWN = `[...document.querySelectorAll('tbody tr.device')].map((row) => row.querySelector('.meter.cpu')?.getAttribute('aria-valuenow') ?? '')`;

interface Setup {
  options: ClientOptions;
  browser: Browser;
  stack: Stack;
  pusher: Pusher;
  windowMs: number;
  /** `--rhythm`: the pushes of a real fleet, not as many as the hub takes. */
  rhythm: boolean;
  /** `--scroll`: the wheel turns in both windows. */
  scrolls: boolean;
}

async function oneRun({ options, browser, stack, pusher, windowMs, rhythm, scrolls }: Setup): Promise<void> {
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, "window.__bench.painted !== null");
    await page.waitForLoadState("networkidle");
    const clock = { start: "first animation frame after the recorder starts", stop: `${windowMs / 1000} s later`, where: `${options.browser} headless, Devices screen open; a sample is the gap between two animation frames` };
    const drive = async (stop: () => boolean, pushes?: Promise<Record<string, number>>): Promise<Record<string, number>> => {
      const [driven, seen] = await Promise.all([pushes ?? {}, scrolls ? scroll(page, stop) : untilStopped(stop)]);
      return { ...driven, ...seen };
    };
    const idle = await recorded(page, windowMs, (stop) => drive(stop));
    write(options, { metric: "s5-frames-control-idle", unit: "ms", clock, samples: idle.log.deltas, counts: { ...frameCounts(idle.log), window_wall_ms: idle.wallMs }, notes: ["same screen, no push"] });
    const before = await page.evaluate<string[]>(SHOWN);
    const busy = await recorded(page, windowMs, (stop) => drive(stop, rhythm ? driveRhythm(pusher, stop) : drivePushes(pusher, stop)));
    const after = await page.evaluate<string[]>(SHOWN);
    const changed = after.filter((value, at) => value !== before[at]).length;
    const counts = { ...frameCounts(busy.log), ...busy.driven, rows_changed: changed, window_wall_ms: busy.wallMs };
    write(options, { metric: "s5-frames", unit: "ms", clock, samples: busy.log.deltas, counts, notes: ["the hub's own check scheduler changes devices too (every probe is refused and writes a heartbeat)"] });
    print("s5_frames", busy.log.deltas, { ...counts, ...besideControl(busy.log, idle.log) });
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
    for (let run = 0; run < options.runs; run++) await oneRun({ options, browser, stack, pusher, windowMs, rhythm: args.includes("--rhythm"), scrolls: args.includes("--scroll") });
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
