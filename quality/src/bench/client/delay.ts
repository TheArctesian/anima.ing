// S8: from the push of one device to the change of its row, with the clock of the machine on both sides.
import { numberOf } from "../arguments.ts";
import type { Command } from "../command.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "./engine.ts";
import { until } from "./watch.ts";
import { enrolDevices, type Pusher } from "./push.ts";
import { DEVICE_ROW } from "./screens.ts";
import { clientOptions, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "./stack.ts";

/** Watch the row of a device: the first change of its text after `arm` is stamped when the DOM changed and one frame later. */
const ROW_WATCH = `(() => {
  const watch = { domAt: null, frameAt: null, observer: null };
  watch.arm = (deviceId) => {
    watch.domAt = null;
    watch.frameAt = null;
    if (watch.observer) watch.observer.disconnect();
    const row = document.querySelector('a[data-device-id="' + deviceId + '"]').closest('tr');
    const before = row.textContent;
    watch.observer = new MutationObserver(() => {
      if (watch.domAt !== null || row.textContent === before) return;
      watch.domAt = performance.timeOrigin + performance.now();
      requestAnimationFrame(() => { watch.frameAt = performance.timeOrigin + performance.now(); });
    });
    watch.observer.observe(row, { childList: true, subtree: true, characterData: true });
  };
  window.__rowWatch = watch;
})()`;

interface Seen {
  domAt: number | null;
  frameAt: number | null;
}

/** The three delays of one push (ms) from the times of both sides; pure. */
export function delaysOf(push: { sentAt: number; ackAt: number }, seen: { domAt: number; frameAt: number }): { frame: number; dom: number; afterAck: number } {
  return { frame: seen.frameAt - push.sentAt, dom: seen.domAt - push.sentAt, afterAck: seen.frameAt - push.ackAt };
}

async function onePush(page: Page, pusher: Pusher, deviceId: string, round: number): Promise<{ frame: number; dom: number; afterAck: number; ackMs: number } | null> {
  await page.evaluate(`window.__rowWatch.arm(${JSON.stringify(deviceId)})`);
  const push = await pusher.one(0, round % 2 === 0 ? 11 : 83);
  if (!push.ok) return null;
  try {
    await until(page, "window.__rowWatch.frameAt !== null", 8000);
  } catch {
    return null;
  }
  const seen = await page.evaluate<Seen>("({ domAt: window.__rowWatch.domAt, frameAt: window.__rowWatch.frameAt })");
  if (seen.domAt === null || seen.frameAt === null) return null;
  return { ...delaysOf(push, { domAt: seen.domAt, frameAt: seen.frameAt }), ackMs: push.ackAt - push.sentAt };
}

/** The device of the first row of the list, so that its row is in the page. */
async function firstRowDevice(browser: Browser, stack: Stack): Promise<string> {
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, "window.__bench.painted !== null");
    return await page.evaluate<string>(`document.querySelector(${JSON.stringify(DEVICE_ROW)}).dataset.deviceId`);
  } finally {
    await context.close();
  }
}

async function oneRun(options: ClientOptions, browser: Browser, stack: Stack, pusher: Pusher): Promise<void> {
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, "window.__bench.painted !== null");
    await page.waitForLoadState("networkidle");
    await context.addInitScript(ROW_WATCH);
    await page.evaluate(ROW_WATCH);
    const deviceId = pusher.devices[0];
    if (deviceId === undefined) throw new Error("bench: no device to push for");
    const results: NonNullable<Awaited<ReturnType<typeof onePush>>>[] = [];
    let lost = 0;
    for (let round = 0; round < options.samples; round++) {
      const one = await onePush(page, pusher, deviceId, round);
      if (one === null) lost++;
      else results.push(one);
      await Bun.sleep(1500);
    }
    const clock = { start: "just before the push request of one device leaves the harness", stop: "the animation frame after the row of that device changed its text", where: `${options.browser} headless; both clocks are performance.timeOrigin + performance.now() of one machine` };
    const counts = { lost, pushes: options.samples, ack_ms_median: [...results.map((one) => one.ackMs)].sort((a, b) => a - b)[Math.floor(results.length / 2)] ?? Number.NaN };
    write(options, { metric: "s8-screen", unit: "ms", clock, samples: results.map((one) => one.frame), counts });
    write(options, { metric: "s8-screen-dom", unit: "ms", clock: { ...clock, stop: "the mutation of the row text (before the frame)" }, samples: results.map((one) => one.dom), counts });
    write(options, { metric: "s8-screen-after-ack", unit: "ms", clock: { ...clock, start: "the hub's answer to the push reached the harness" }, samples: results.map((one) => one.afterAck), counts });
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
    const pusher = await enrolDevices(stack, [await firstRowDevice(browser, stack)]);
    for (let run = 0; run < options.runs; run++) await oneRun(options, browser, stack, pusher);
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
