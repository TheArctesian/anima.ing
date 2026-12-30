// S89: the memory of a page that stays open on Devices: after what the 200 devices of its list push in ten minutes, given as fast as the hub takes it, then after 30 devices were
// opened and left. Each half of both is a round of its own: a level that rises in the first alone is no leak. Use it with
// `--seed readings,still,paused --settle-ms 10000`: the check results of the whole fleet keep the page so busy that a click on a device waits longer than `STALL_MS`.
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { pageProcesses, processOf } from "../idle/minute.ts";
import { enrolDevices, firstDevices, type Pusher } from "../push.ts";
import { DETAIL_CONTENT, DEVICE_ROW, linkSelector } from "../screens.ts";
import { clientOptions, startStack, stopStack, visit, type ClientOptions, type Stack } from "../stack.ts";
import { STALL_MS, Stalled, sampled, until } from "../watch.ts";
import { kept, tell, type Kept } from "./footprint.ts";

/** The rows of the first page of the list. */
const CHANGING = 200;
/** A daemon pushes each 10 s: 30 rounds are five minutes. */
const ROUNDS = 30;
const VISITS = 15;
/** The page ends the work of the last pushes. */
const CALM_MS = 3000;

async function pushAll(pusher: Pusher, first: number): Promise<number> {
  let taken = 0;
  for (let round = first; round < first + ROUNDS; round++) taken += (await pusher.round((device) => 5 + ((device * 7 + round * 13) % 90))).taken;
  await Bun.sleep(CALM_MS);
  return taken;
}

/** Returns the devices whose detail never showed its content: a new page in their place would lose the memory of the day. */
async function openAndLeave(page: Page, devices: string[]): Promise<number> {
  let stalled = 0;
  for (const id of devices) {
    await page.click(`tbody tr th.c-name a[data-device-id="${id}"]`, { timeout: STALL_MS });
    try {
      await until(page, `document.querySelector('${DETAIL_CONTENT}')`, STALL_MS);
      await page.waitForLoadState("networkidle");
    } catch (error) {
      if (!(error instanceof Stalled)) throw error;
      stalled++;
    }
    await page.click(linkSelector("/devices"), { timeout: STALL_MS });
    await until(page, `document.querySelector('${DETAIL_CONTENT}') === null && document.querySelector('${DEVICE_ROW}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
  }
  return stalled;
}

interface Day {
  phases: Record<string, Kept>;
  counts: Record<string, number>;
}

async function dayOnce(options: ClientOptions, browser: Browser, stack: Stack, pusher: Pusher): Promise<Day> {
  const others = pageProcesses(options.browser);
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    const pid = processOf(others, options.browser);
    await Bun.sleep(CALM_MS);
    const phases: Record<string, Kept> = { opened: await kept(page, pid) };
    traffic.reset();
    const first = await pushAll(pusher, 0);
    phases["pushed"] = await kept(page, pid);
    const taken = first + (await pushAll(pusher, ROUNDS));
    const framesIn = traffic.socket.framesIn;
    phases["pushed_again"] = await kept(page, pid);
    const rows = await page.evaluate<string[]>(`[...document.querySelectorAll('${DEVICE_ROW}')].map((row) => row.getAttribute('data-device-id'))`);
    if (rows.length < 2 * VISITS) throw new Error(`bench: ${rows.length} devices in the list, not ${2 * VISITS}`);
    let stalled = await openAndLeave(page, rows.slice(0, VISITS));
    phases["visited"] = await kept(page, pid);
    stalled += await openAndLeave(page, rows.slice(VISITS, 2 * VISITS));
    phases["visited_again"] = await kept(page, pid);
    return { phases, counts: { pushes_taken: taken, socket_frames_in: framesIn, devices_opened: 2 * VISITS, details_stalled: stalled } };
  } finally {
    await context.close();
  }
}

export const s89MemoryDevices: Command = async (root, args) => {
  const options = clientOptions(root, args, 18498);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    const pusher = await enrolDevices(stack, firstDevices(stack, CHANGING));
    for (let run = 0; run < options.runs; run++) {
      const { all: [day], stalls } = await sampled(1, () => dayOnce(options, browser, stack, pusher));
      if (day === undefined) throw new Error("bench: no day was measured");
      const mb = (phase: string): number => day.phases[phase]?.mb ?? Number.NaN;
      tell(options, {
        metric: "s89-memory-devices", phases: day.phases, counts: { ...day.counts, stalls },
        growth: { push: mb("pushed_again") - mb("pushed"), visit: mb("visited_again") - mb("visited") },
        notes: [`${2 * ROUNDS} rounds of pushes of ${pusher.devices.length} devices, then ${2 * VISITS} different devices opened and left; no check runs`],
      });
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
