// S18: from the input to the changed list of Devices: a search that leaves 100 devices, and a new order of the whole list.
import type { Command } from "../../command.ts";
import { psql } from "../../postgres.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";

const SEARCH = "device-005";
/** The rows that stay: Svelte marks a row that fades out as `inert`. */
const NAMES = `[...document.querySelectorAll('tbody tr:not([inert]) th.c-name a[data-device-id]')].map((link) => link.textContent)`;

interface Change {
  name: string;
  /** The names that the first rows show after the change, in this order. */
  first: string[];
  /** Rows that the change leaves on the first page. */
  rows: number;
  act: (page: Page) => Promise<void>;
  /** Which event starts the clock. */
  from: "typed" | "clicked";
}

interface Changed {
  ms: number;
  counts: Record<string, number>;
}

/** The first names that the hub lists in the order of names: it leaves out a device with no `ssh_settings` row. */
function namesFrom(stack: Stack, prefix: string): string[] {
  return psql(stack.hub.server, stack.hub.database, `SELECT name FROM devices.devices d JOIN devices.ssh_settings s ON s.device_id = d.id
    WHERE name LIKE '${prefix}%' ORDER BY name LIMIT 200;`).trim().split("\n");
}

function changesOf(stack: Stack): Change[] {
  const found = namesFrom(stack, SEARCH);
  const all = namesFrom(stack, "");
  return [
    { name: "devices_search", first: [], rows: found.length, from: "typed", act: (page) => page.fill('.toolbar input[type="search"]', SEARCH) },
    { name: "devices_sort", first: all.slice(0, 10), rows: all.length, from: "clicked", act: (page) => page.click('.toolbar .panel label:has-text("Name")') },
  ];
}

/** True in the page once exactly the expected list is on the screen. */
function shows(change: Change): string {
  const every = change.name === "devices_search" ? `names.every((name) => name.startsWith(${JSON.stringify(SEARCH)}))` : `${JSON.stringify(change.first)}.every((name, at) => names[at] === name)`;
  return `() => { const names = ${NAMES}; return names.length === ${change.rows} && ${every}; }`;
}

async function measureOne(browser: Browser, stack: Stack, change: Change, timed: boolean): Promise<Changed> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    if (change.from === "clicked") await page.click('.toolbar button:has-text("Status")');
    await traffic.settle();
    traffic.reset();
    if (await page.evaluate<boolean>(`(${shows(change)})()`)) throw new Error(`bench: ${change.name} is on the screen before the input`);
    await armWhen(page, shows(change));
    await change.act(page);
    const stamps = await painted(page, STALL_MS);
    const start = stamps[change.from];
    if (start === null || stamps.shown < start) throw new Error(`bench: ${change.name} has no input before its rows`);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    return { ms: stamps.shown - start, counts: { ...countsOf(traffic.exchanges, traffic.socket), rows: change.rows } };
  } finally {
    await context.close();
  }
}

export const s18DevicesFilter: Command = async (root, args) => {
  const options = clientOptions(root, args, 18457);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    for (const change of changesOf(stack)) {
      await sampled(1, () => measureOne(browser, stack, change, true));
      for (let run = 0; run < options.runs; run++) {
        const { all, stalls } = await sampled(options.samples, () => measureOne(browser, stack, change, true));
        const [counted] = (await sampled(1, () => measureOne(browser, stack, change, false))).all;
        const samples = all.map((one) => one.ms);
        const counts = { ...counted?.counts, stalls };
        write(options, {
          metric: change.name.replaceAll("_", "-"), unit: "ms", samples, counts,
          clock: { start: change.from === "typed" ? "the input event of the search field" : "the click on the order Name", stop: `the first task after the frame in which the list shows the ${change.rows} expected rows`, where: `${options.browser} headless in the page, loopback` },
          notes: change.from === "typed" ? ["the 200 ms that the field waits for more letters are inside"] : [],
        });
        print(change.name, samples, counts);
      }
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
