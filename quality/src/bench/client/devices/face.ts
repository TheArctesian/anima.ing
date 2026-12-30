// S21: from the click on Grid or List to the first page of devices in the other face; the client has the data, so no request is sent.
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus, type Browser } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { numberOf } from "../../arguments.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { countsOf } from "../traffic.ts";
import { STALL_MS, armWhen, painted, until } from "../watch.ts";

/** The longest wait for the other view. The page answers nothing while it builds the view: 2 to 10 minutes for 200 devices at b87f58a91. */
const SWITCH_MS = 1_200_000;
/** Longer than the cross-fade of the faces, so that the face that left is out of the document. */
const FADED_MS = 1000;
const CARD = "ul.grid article.card a[data-device-id]";
const count = (selector: string): string => `document.querySelectorAll(${JSON.stringify(selector)}).length`;

interface Switched {
  grid: number;
  /** Absent with `--to-grid`. */
  list?: number;
  rows: number;
  counts: Record<string, number>;
  /** The switch was not done at the limit, so its time is the limit and the true time is longer. */
  limited: boolean;
}

/** `limitMs` of 0 is no limit. A page that is still blocked at the limit answers nothing more: the caller closes its browser. */
async function switched(browser: Browser, stack: Stack, back: boolean, limitMs: number): Promise<Switched> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true });
  let limited = false;
  const turn = async (button: string, items: string, rows: number): Promise<number> => {
    if ((await page.evaluate<number>(count(items))) !== 0) throw new Error(`bench: ${items} is on the screen before the click on ${button}`);
    await armWhen(page, `() => ${count(items)} === ${rows}`);
    await page.click(`.toolbar .views button[aria-label="${button}"]`, { timeout: SWITCH_MS });
    const { shown, clicked } = await painted(page, SWITCH_MS);
    if (clicked === null || shown < clicked) throw new Error(`bench: no click on ${button} before its devices`);
    await Bun.sleep(FADED_MS);
    return shown - clicked;
  };
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    traffic.reset();
    const rows = await page.evaluate<number>(count(DEVICE_ROW));
    const turned = turn("Grid", CARD, rows);
    const grid = limitMs === 0 ? await turned : await Promise.race([turned, Bun.sleep(limitMs).then(() => null)]);
    if (grid === null) {
      limited = true;
      turned.catch(() => undefined);
      return { grid: limitMs, rows, limited, counts: countsOf(traffic.exchanges, traffic.socket) };
    }
    const list = back ? await turn("List", DEVICE_ROW, rows) : undefined;
    await traffic.settle();
    return { grid, ...(list === undefined ? {} : { list }), rows, limited, counts: countsOf(traffic.exchanges, traffic.socket) };
  } finally {
    if (!limited) await context.close();
  }
}

export const s21DevicesFace: Command = async (root, args) => {
  const options = clientOptions(root, args, 18460);
  /** `--to-grid`: leaves the way back out, which takes some minutes more. */
  const back = !args.includes("--to-grid");
  /** `--limit-ms`: only with `--to-grid`; a switch that takes longer counts as this long. */
  const limitMs = numberOf(args, "--limit-ms", 0);
  if (limitMs !== 0 && back) throw new Error("bench: --limit-ms needs --to-grid");
  pinToBrowserCpus();
  const stack = await startStack(options);
  let browser = await launch(options.tree, options.browser);
  try {
    for (let run = 0; run < options.runs; run++) {
      const all: Switched[] = [];
      while (all.length < options.samples) {
        const one = await switched(browser, stack, back, limitMs);
        all.push(one);
        if (!one.limited) continue;
        await browser.close();
        browser = await launch(options.tree, options.browser);
      }
      const counts = { ...all.at(-1)?.counts, rows: all.at(-1)?.rows ?? 0, limited: all.filter((one) => one.limited).length };
      for (const [name, samples] of [["devices_to_grid", all.map((one) => one.grid)], ["devices_to_list", all.flatMap((one) => one.list ?? [])]] as const) {
        if (samples.length === 0) continue;
        write(options, {
          metric: `s21-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts,
          clock: { start: "the click on the other view", stop: "the first task after the frame in which the other view shows each device of the first page", where: `${options.browser} headless in the page, loopback` },
          notes: ["no visit goes before the first sample; the counts are those of the whole visit after the list was there, without the bytes of the bodies",
            ...(limitMs === 0 ? [] : [`a switch not done after ${limitMs} ms counts as ${limitMs} ms, a lower bound; \`limited\` counts them`])],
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
