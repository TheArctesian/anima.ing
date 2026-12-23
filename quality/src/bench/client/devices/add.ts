// S25: from the click on "Add device" to its dialog on the screen with the focus in it.
import type { Command } from "../../command.ts";
import { summarise } from "../../samples.ts";
import { launch, pinToBrowserCpus, type Browser } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";

const ADD = '.head button:has-text("Add device")';
const DIALOG = '[role="dialog"]';
const FOCUSED = `() => document.querySelector('${DIALOG}')?.contains(document.activeElement) === true`;

interface Opened {
  first: number;
  again: number;
  counts: Record<string, number>;
}

/** Opens the dialog, closes it and opens it once more on one page. */
async function openings(browser: Browser, stack: Stack): Promise<Opened> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true });
  const open = async (): Promise<number> => {
    await armWhen(page, FOCUSED);
    await page.click(ADD);
    const { shown, clicked } = await painted(page, STALL_MS);
    if (clicked === null || shown < clicked) throw new Error("bench: the dialog was open before the click");
    return shown - clicked;
  };
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    traffic.reset();
    const first = await open();
    await page.keyboard.press("Escape");
    await until(page, `document.querySelector('${DIALOG}') === null`, STALL_MS);
    const again = await open();
    await traffic.settle();
    return { first, again, counts: countsOf(traffic.exchanges, traffic.socket) };
  } finally {
    await context.close();
  }
}

export const s25AddDevice: Command = async (root, args) => {
  const options = clientOptions(root, args, 18464);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    await sampled(1, () => openings(browser, stack));
    for (let run = 0; run < options.runs; run++) {
      const { all, stalls } = await sampled(options.samples, () => openings(browser, stack));
      const counts = { requests: all.at(-1)?.counts["requests"] ?? 0, again_ms: summarise(all.map((one) => one.again)).median, stalls };
      const samples = all.map((one) => one.first);
      write(options, {
        metric: "s25-add-device", unit: "ms", samples, counts,
        clock: { start: "the first click on Add device of a page", stop: "the first task after the frame with the dialog, which holds the focus", where: `${options.browser} headless in the page, loopback` },
        notes: ["the dialog still fades in after the stop", "again_ms is the second opening on the same page"],
      });
      print("add_device", samples, counts);
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
