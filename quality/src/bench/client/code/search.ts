// S52, S53: the command palette over the chats of the page and Find in a thread of 2,000 entries: from the keys to the open field, and from each letter to its results.
import { summarise } from "../../samples.ts";
import type { Page } from "../engine.ts";
import { print, write } from "../stack.ts";
import { KEY_WATCH, STALL_MS, sampled, until } from "../watch.ts";
import { MOD, eachKey, onDesk, openTalk, openedByKey, sit, whereOf, type Desk } from "./desk.ts";
import { LONG, TYPICAL, chatsNamed, worldOf } from "./world.ts";

type Series = Record<string, number[]>;

/** One record and one METRIC line for each series of keys. */
function report(desk: Desk, id: string, all: Series[], { notes, ...counts }: { notes: string[]; stalls: number; turns?: number }): void {
  for (const name of Object.keys(all[0] ?? {})) {
    const samples = all.flatMap((one) => one[name] ?? []);
    const { p95, max } = summarise(samples);
    const shown = { p95_ms: p95, worst_ms: max, ...counts };
    write(desk.options, {
      metric: `${id}-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts: shown,
      clock: { start: "the keydown event", stop: "the first task after the frame with the answer", where: whereOf(desk) }, notes,
    });
    print(name, samples, shown);
  }
}

const OPENINGS = 3;
const FIELD = "Search commands and chats";
const OPTION = '[role="listbox"][aria-label="Results"] [role="option"]';
const RECENT_CHATS = 12;
const OPEN = `() => document.activeElement?.getAttribute('aria-label') === '${FIELD}' && document.querySelectorAll('${OPTION}').length > ${RECENT_CHATS}`;
/** Each letter leaves chats to rank and to show; the last ones leave few. */
const QUERY = "step 19";

const lettersOf = (query: string): string[] => [...query].map((letter) => (letter === " " ? "Space" : letter));

async function paletteOnce(desk: Desk): Promise<Series> {
  const { context, page } = await sit(desk, worldOf([TYPICAL]), { script: KEY_WATCH });
  try {
    await openTalk(page, TYPICAL);
    const opened: number[] = [];
    const letters: number[] = [];
    for (let at = 0; at < OPENINGS; at++) {
      opened.push(await openedByKey(page, `${MOD}+k`, OPEN));
      letters.push(...(await eachKey(page, lettersOf(QUERY))));
      const found = await page.evaluate<number>(`[...document.querySelectorAll('${OPTION} .title')].filter((title) => title.textContent.includes('${QUERY}')).length`);
      if (found !== chatsNamed(QUERY)) throw new Error(`bench: the palette shows ${found} chats for ${QUERY}, not ${chatsNamed(QUERY)}`);
      await page.keyboard.press("Escape");
      await until(page, `document.querySelector('${OPTION}') === null`, STALL_MS);
    }
    return { palette_open: opened, palette_key: letters };
  } finally {
    await context.close();
  }
}

export const s52Palette = onDesk(async (desk) => {
  const { all, stalls } = await sampled(desk.options.samples, () => paletteOnce(desk));
  report(desk, "s52", all, { stalls, notes: [`${OPENINGS} openings in each window, then the letters of "${QUERY}"; the page holds 200 of the 500 threads, the limit of its request`, "the palette fades in after the measured frame"] });
}, paletteOnce);

const FIND = 'input[aria-label="Find in thread"]';
/** Once in each turn: its first letters pass the limit of 1,000 matches, its last ones read the whole thread. */
const WORD = "baseline";
const STEPS = 5;
const COUNT = `document.querySelector('[role="search"][aria-label="Find in thread"] .count')?.textContent`;

const turnsOf = (page: Page): Promise<number> => page.evaluate<number>("document.querySelectorAll('[data-turn-key]').length");

async function findOnce(desk: Desk): Promise<Series> {
  const { context, page } = await sit(desk, worldOf([LONG]), { script: KEY_WATCH });
  try {
    await openTalk(page, LONG);
    const opened = await openedByKey(page, `${MOD}+f`, `() => document.querySelector('${FIND}') !== null`);
    await until(page, `document.activeElement === document.querySelector('${FIND}')`, STALL_MS);
    const letters = await eachKey(page, lettersOf(WORD));
    const turns = await turnsOf(page);
    const found = await page.evaluate<string>(COUNT);
    if (turns !== LONG.turns || found !== `1/${turns}`) throw new Error(`bench: Find says ${found} in ${turns} turns`);
    const steps = await eachKey(page, Array.from({ length: STEPS }, () => "Enter"));
    const at = await page.evaluate<string>(COUNT);
    if (at !== `${STEPS + 1}/${turns}`) throw new Error(`bench: Find is at ${at} after ${STEPS} steps`);
    return { find_open: [opened], find_key: letters, find_step: steps };
  } finally {
    await context.close();
  }
}

export const s53ThreadFind = onDesk(async (desk) => {
  const { all, stalls } = await sampled(desk.options.samples, () => findOnce(desk));
  report(desk, "s53", all, { turns: LONG.turns, stalls, notes: [`the letters of "${WORD}", then ${STEPS} steps to the next match; the thread has 2,000 entries`] });
}, findOnce);
