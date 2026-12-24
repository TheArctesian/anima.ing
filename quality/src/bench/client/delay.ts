// S8: from the push of one device to the change of its row, with the clock of the machine on both sides.
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { psql } from "../postgres.ts";
import { summarise } from "../samples.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "./engine.ts";
import { STALL_MS, until } from "./watch.ts";
import { enrolDevices, type Pusher } from "./push.ts";
import { DEVICE_ROW } from "./screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "./stack.ts";

/**
 * Watch the CPU meter of a device: stamped when it holds the pushed value, at the next frame, and in the first task after that
 * frame. Another change of the row (a check, a status, the age of a failure) is not the push.
 */
const ROW_WATCH = `(() => {
  const now = () => performance.timeOrigin + performance.now();
  const watch = { domAt: null, frameAt: null, shownAt: null, observer: null };
  watch.arm = (deviceId, value) => {
    watch.domAt = watch.frameAt = watch.shownAt = null;
    if (watch.observer) watch.observer.disconnect();
    const row = document.querySelector('tbody a[data-device-id="' + deviceId + '"]').closest('tr');
    row.scrollIntoView({ block: 'center', behavior: 'instant' });
    const holds = () => row.querySelector('.meter.cpu')?.getAttribute('aria-valuenow') === String(value);
    if (holds()) return false;
    watch.observer = new MutationObserver(() => {
      if (watch.domAt !== null || !holds()) return;
      watch.domAt = now();
      requestAnimationFrame(() => {
        watch.frameAt = now();
        const after = new MessageChannel();
        after.port1.onmessage = () => { watch.shownAt = now(); after.port1.close(); };
        after.port2.postMessage(null);
      });
    });
    watch.observer.observe(row, { childList: true, subtree: true, characterData: true, attributes: true });
    return true;
  };
  window.__rowWatch = watch;
})()`;

/** The devices whose row shows a CPU value, in the order of the list. */
const METERED = `[...document.querySelectorAll('tbody tr:has(.meter.cpu[aria-valuenow]) th.c-name a[data-device-id]')].map((link) => link.dataset.deviceId)`;
/** What a push sets the CPU to: two values, so that one of them is new to the row. */
const VALUES = [83, 11];

interface Seen {
  domAt: number | null;
  frameAt: number | null;
  shownAt: number | null;
}

interface Delays {
  shown: number;
  frame: number;
  dom: number;
  afterAck: number;
}

/** The delays of one push (ms) from the times of both sides; pure. */
export function delaysOf(push: { sentAt: number; ackAt: number }, seen: { domAt: number; frameAt: number; shownAt: number }): Delays {
  return { shown: seen.shownAt - push.sentAt, frame: seen.frameAt - push.sentAt, dom: seen.domAt - push.sentAt, afterAck: seen.frameAt - push.ackAt };
}

async function onePush(page: Page, pusher: Pusher, at: number): Promise<(Delays & { ackMs: number }) | null> {
  const armed = (value: number): Promise<boolean> => page.evaluate<boolean>(`window.__rowWatch.arm(${JSON.stringify(pusher.devices[at])}, ${value})`);
  let value = VALUES[0] ?? 0;
  if (!(await armed(value))) await armed((value = VALUES[1] ?? 0));
  const push = await pusher.one(at, value);
  if (!push.ok) return null;
  try {
    await until(page, "window.__rowWatch.shownAt !== null", 8000);
  } catch {
    return null;
  }
  const { domAt, frameAt, shownAt } = await page.evaluate<Seen>("({ domAt: window.__rowWatch.domAt, frameAt: window.__rowWatch.frameAt, shownAt: window.__rowWatch.shownAt })");
  if (domAt === null || frameAt === null || shownAt === null) return null;
  return { ...delaysOf(push, { domAt, frameAt, shownAt }), ackMs: push.ackAt - push.sentAt };
}

/** Devices of the first page that a daemon reports for and whose row shows a CPU value: a row that is down shows none. */
export async function meteredDevices(browser: Browser, stack: Stack, count: number): Promise<string[]> {
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, "window.__bench.painted !== null", STALL_MS);
    const daemons = new Set(psql(stack.hub.server, stack.hub.database, "SELECT id FROM devices.devices WHERE metrics_source = 'daemon';").trim().split("\n"));
    const found = (await page.evaluate<string[]>(METERED)).filter((id) => daemons.has(id)).slice(0, count);
    if (found.length === 0) throw new Error("bench: no row of the first page shows a CPU value of a daemon");
    return found;
  } finally {
    await context.close();
  }
}

async function oneRun(options: ClientOptions, browser: Browser, stack: Stack, pusher: Pusher): Promise<void> {
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, "window.__bench.painted !== null", STALL_MS);
    await page.waitForLoadState("networkidle");
    await page.evaluate(ROW_WATCH);
    const results: NonNullable<Awaited<ReturnType<typeof onePush>>>[] = [];
    let lost = 0;
    for (let round = 0; round < options.samples; round++) {
      const one = await onePush(page, pusher, round % pusher.devices.length);
      if (one === null) lost++;
      else results.push(one);
      await Bun.sleep(500);
    }
    if (lost > options.samples / 10) throw new Error(`bench: ${lost} of ${options.samples} pushes did not come to the screen`);
    const clock = { start: "just before the push request of one device leaves the harness", stop: "the animation frame after the CPU meter of that device held the pushed value", where: `${options.browser} headless; both clocks are performance.timeOrigin + performance.now() of one machine` };
    const counts = { lost, pushes: options.samples, devices: pusher.devices.length, ack_ms: summarise(results.map((one) => one.ackMs)).median };
    const shown = results.map((one) => one.shown);
    write(options, { metric: "s8-screen", unit: "ms", clock, samples: results.map((one) => one.frame), counts });
    write(options, { metric: "s8-screen-shown", unit: "ms", clock: { ...clock, stop: "the first task after that frame" }, samples: shown, counts });
    write(options, { metric: "s8-screen-dom", unit: "ms", clock: { ...clock, stop: "the mutation of the meter (before the frame)" }, samples: results.map((one) => one.dom), counts });
    write(options, { metric: "s8-screen-after-ack", unit: "ms", clock: { ...clock, start: "the hub's answer to the push reached the harness" }, samples: results.map((one) => one.afterAck), counts });
    print("s8_screen", shown, { ...counts, p95_ms: summarise(shown).p95, dom_ms: summarise(results.map((one) => one.dom)).median });
  } finally {
    await context.close();
  }
}

export const s8Screen: Command = async (root, args) => {
  const options = clientOptions(root, args, 18456);
  options.samples = numberOf(args, "--samples", 20);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    const pusher = await enrolDevices(stack, await meteredDevices(browser, stack, options.samples));
    for (let run = 0; run < options.runs; run++) await oneRun(options, browser, stack, pusher);
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
