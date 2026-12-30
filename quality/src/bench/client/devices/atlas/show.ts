// S23: from the map's place in the document to a drawn globe with its pins: with the opening of Devices, and with the Map button.
import type { Command } from "../../../command.ts";
import { summarise } from "../../../samples.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../../engine.ts";
import { DEVICE_ROW, START_SCREEN, linkSelector } from "../../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../../stack.ts";
import { countsOf } from "../../traffic.ts";
import { STALL_MS, arm, painted, sampled, until } from "../../watch.ts";
import { MAP_RECORDER, PIN, complete, settledMap } from "./drawn.ts";

export const TOGGLE = ".toolbar button.map-toggle";

interface Shown {
  /** From the map in the document to the later one of the pins and the whole globe. */
  ms: number;
  fromClick: number;
  globe: number;
  pins: number;
  drawCalls: number;
}

async function shown(page: Page, act: () => Promise<void>): Promise<Shown> {
  await page.evaluate("window.__map.reset()");
  await arm(page, PIN);
  await act();
  const pins = await painted(page, STALL_MS);
  const { mounted, frames } = await settledMap(page, STALL_MS);
  const whole = complete(frames);
  if (mounted === null || whole === undefined || pins.clicked === null || mounted < pins.clicked) throw new Error("bench: the map was there before the click");
  const end = Math.max(pins.shown, whole.at);
  return { ms: end - mounted, fromClick: end - pins.clicked, globe: whole.at - mounted, pins: pins.shown - mounted, drawCalls: whole.calls };
}

interface Visited {
  opened: Shown;
  again: Shown;
  counts: Record<string, number>;
}

async function visitMap(browser: Browser, stack: Stack, timed: boolean): Promise<Visited> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed, script: MAP_RECORDER });
  try {
    await page.goto(`${stack.signed.origin}${START_SCREEN}`);
    await until(page, `document.querySelector('${linkSelector("/devices")}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    traffic.reset();
    const opened = await shown(page, () => page.click(linkSelector("/devices")));
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    const counts = { ...countsOf(traffic.exchanges, traffic.socket), pins: await page.evaluate<number>(`document.querySelectorAll('${PIN}').length`) };
    await page.click(TOGGLE);
    await until(page, "document.querySelector('.atlas') === null", STALL_MS);
    const again = await shown(page, () => page.click(TOGGLE));
    return { opened, again, counts };
  } finally {
    await context.close();
  }
}

export const s23DeviceMap: Command = async (root, args) => {
  const options = clientOptions(root, args, 18462);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    await sampled(1, () => visitMap(browser, stack, true));
    for (let run = 0; run < options.runs; run++) {
      const { all, stalls } = await sampled(options.samples, () => visitMap(browser, stack, true));
      const [counted] = (await sampled(1, () => visitMap(browser, stack, false))).all;
      for (const [name, each] of [["device_map", all.map((one) => one.opened)], ["device_map_again", all.map((one) => one.again)]] as const) {
        const median = (part: (one: Shown) => number): number => Math.round(summarise(each.map(part)).median * 10) / 10;
        const parts = { from_click_ms: median((one) => one.fromClick), globe_ms: median((one) => one.globe), pins_ms: median((one) => one.pins), draw_calls: median((one) => one.drawCalls) };
        const counts = { ...(name === "device_map" ? counted?.counts : {}), ...parts, stalls };
        const samples = each.map((one) => one.ms);
        write(options, {
          metric: `s23-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts,
          clock: { start: "the map is in the document", stop: "the later of the first task after the frame with the pins and the first frame with all draw calls of the settled globe", where: `${options.browser} headless in the page, loopback` },
          notes: [name === "device_map" ? "the pins wait for the list of Devices, which loads at the same time" : "the Map button: the list, the map library and the map data were loaded before"],
        });
        print(name, samples, counts);
      }
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
