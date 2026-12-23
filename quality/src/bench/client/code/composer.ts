// S50, S51: the composer beside a thread of 2,000 entries: from each key to the screen with a short prompt and with one of 100,000 characters, and from each key of an `@` name to its list.
import { summarise } from "../../samples.ts";
import type { Page } from "../engine.ts";
import { print, write } from "../stack.ts";
import { KEY_WATCH, STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";
import { onDesk, openTalk, sit, type Desk, type Seat } from "./desk.ts";
import { LONG, MENTION_STEPS, worldOf } from "./world.ts";

const world = worldOf([LONG]);
const EDITOR = '.code-editor-page[role="textbox"]';
const LENGTH = `document.querySelector('${EDITOR}').textContent.length`;
const KEYS = 12;
/** A paste of 32 KB or more becomes a file, so a long prompt comes in parts. */
const PASTES = 4;
const PASTED_CHARS = 25_000;
const LINE = "The store reads the rows of one device in one statement, then `graphql.rs` gives them to the page.\n";
const PASTED = LINE.repeat(Math.ceil(PASTED_CHARS / LINE.length)).slice(0, PASTED_CHARS);

async function atComposer(desk: Desk): Promise<Seat> {
  const seat = await sit(desk, world, { script: KEY_WATCH });
  await openTalk(seat.page, LONG);
  await seat.page.click(EDITOR);
  return seat;
}

/** Keys at the end of the prompt, each after the one before is on the screen; the pause moves each to a different part of a frame. */
async function typed(page: Page): Promise<number[]> {
  const before = await page.evaluate<number>(`(window.__keys.length = 0, ${LENGTH})`);
  for (let at = 0; at < KEYS; at++) {
    await page.keyboard.press("x");
    await until(page, `window.__keys.length === ${at + 1}`, STALL_MS);
    await Bun.sleep(40 + (at % 7) * 3);
  }
  const added = (await page.evaluate<number>(LENGTH)) - before;
  if (added !== KEYS) throw new Error(`bench: ${KEYS} keys added ${added} characters`);
  return page.evaluate<number[]>("[...window.__keys]");
}

async function paste(page: Page): Promise<void> {
  const before = await page.evaluate<number>(LENGTH);
  await page.evaluate(`(() => {
    const clipboardData = new DataTransfer();
    clipboardData.setData('text/plain', ${JSON.stringify(PASTED)});
    document.querySelector('${EDITOR}').dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
  })()`);
  await until(page, `${LENGTH} > ${before + PASTED_CHARS * 0.9}`, STALL_MS);
}

type Keys = Record<"composer_short" | "composer_long", number[]>;

async function typeOnce(desk: Desk): Promise<Keys & { characters: number }> {
  const { context, page } = await atComposer(desk);
  try {
    const short = await typed(page);
    for (let at = 0; at < PASTES; at++) await paste(page);
    const long = await typed(page);
    return { composer_short: short, composer_long: long, characters: await page.evaluate<number>(LENGTH) };
  } finally {
    await context.close();
  }
}

const where = (desk: Desk): string => `${desk.options.browser} headless in the page, in-browser synthetic hub and stand-in shell`;

export const s50ComposerType = onDesk(async (desk) => {
  const { all, stalls } = await sampled(desk.options.samples, () => typeOnce(desk));
  for (const name of ["composer_short", "composer_long"] as const) {
    const samples = all.flatMap((one) => one[name]);
    const { p95, max } = summarise(samples);
    const counts = { p95_ms: p95, worst_ms: max, characters: name === "composer_short" ? KEYS : (all[0]?.characters ?? 0), stalls };
    write(desk.options, {
      metric: `s50-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts,
      clock: { start: "the keydown event", stop: "the first task after the next frame", where: where(desk) },
      notes: [`${KEYS} keys at the end of the prompt; the wait for the next frame is inside`],
    });
    print(name, samples, counts);
  }
}, typeOnce);

const OPTIONS = "document.querySelectorAll('[role=\"listbox\"][aria-label=\"Files and folders\"] [role=\"option\"]').length";

async function mentionOnce(desk: Desk): Promise<number[]> {
  const { context, page } = await atComposer(desk);
  try {
    const waits: number[] = [];
    for (const { key, rows } of MENTION_STEPS) {
      await armWhen(page, `() => ${OPTIONS} === ${rows}`);
      await page.keyboard.press(key);
      const { shown, keyed } = await painted(page, STALL_MS);
      if (keyed === null || shown < keyed) throw new Error(`bench: the list of ${key} was on the screen before the key`);
      waits.push(shown - keyed);
    }
    return waits;
  } finally {
    await context.close();
  }
}

export const s51Mentions = onDesk(async (desk) => {
  const { all, stalls } = await sampled(desk.options.samples, () => mentionOnce(desk));
  const samples = all.flat();
  const counts = { p95_ms: summarise(samples).p95, worst_ms: summarise(samples).max, stalls };
  write(desk.options, {
    metric: "s51-mentions", unit: "ms", samples, counts,
    clock: { start: "the keydown event", stop: "the first task after the frame with the files of that name", where: where(desk) },
    notes: ["80, 75, 70, 60 and 50 files for @, @c, @co, @com and @comp; the page waits 120 ms after a key before it asks, and the stand-in answers at once"],
  });
  print("mentions", samples, counts);
}, mentionOnce);
