// One hub and one browser for the metrics of the page Settings: a visit that is not measured, then `--runs`.
import type { Command } from "../../command.ts";
import { summarise } from "../../samples.ts";
import { clicked } from "../code/desk.ts";
import type { Waits } from "../code/steps.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { DEVICE_ROW, linkSelector } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, sampled, until } from "../watch.ts";

export interface Tour {
  waits: Waits;
  counts: Record<string, number>;
}

interface Told {
  notes: string[];
  stop: string;
}

export interface Opened {
  page: Page;
  /** From the click on Settings to the name of the signed-in person. */
  open: number;
  /** What the page asked for from the click until the network was idle. */
  counts: Record<string, number>;
}

const SIGNED_IN = "() => (document.querySelector('.settings-page .who:not(.pending) strong')?.textContent ?? '') !== ''";
const OPTIONS = { timeout: STALL_MS };

export const openSettings = (page: Page): Promise<number> => clicked(page, linkSelector("/settings"), SIGNED_IN, OPTIONS);

/** The person comes from a full page Devices. */
export async function fromDevices(browser: Browser, stack: Stack, use: (opened: Opened) => Promise<Tour>, script = ""): Promise<Tour> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true, script });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    traffic.reset();
    const open = await openSettings(page);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    return await use({ page, open, counts: countsOf(traffic.exchanges, traffic.socket) });
  } finally {
    await context.close();
  }
}

/** The link of a section in the list beside the panels, and the condition that its panel is the one on the screen, with nothing left to load. */
export const showSection = (page: Page, id: string): Promise<number> => clicked(page, `nav[aria-label="Settings sections"] a[href="#${id}"]`, `() => {
  const section = document.querySelector('.settings-page [data-section="${id}"]');
  return section !== null && section.closest('.panel[hidden]') === null && section.querySelector('[aria-busy="true"]') === null && !section.textContent.includes('Loading the updates');
}`, OPTIONS);

export const onHub = (id: string, port: number, once: (browser: Browser, stack: Stack) => Promise<Tour>, { notes, stop }: Told): Command => async (root, args) => {
  const options = clientOptions(root, args, port);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    await sampled(1, () => once(browser, stack));
    for (let run = 0; run < options.runs; run++) {
      const { all, stalls } = await sampled(options.samples, () => once(browser, stack));
      const names = Object.keys(all[0]?.waits ?? {});
      for (const name of names) {
        const samples = all.flatMap((one) => one.waits[name] ?? Number.NaN);
        const { p95, max } = summarise(samples);
        const counts = { ...(name === names[0] ? all.at(-1)?.counts : {}), p95_ms: p95, worst_ms: max, stalls };
        const clock = { start: "the click event", stop, where: `${options.browser} headless in the page, loopback` };
        write(options, { metric: `${id}-${name.replaceAll("_", "-")}`, unit: "ms", clock, samples, counts, notes });
        print(name, samples, counts);
      }
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
