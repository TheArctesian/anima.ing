// S75: the page Library with 2,000 books: from the click to all of its covers, and from each letter of a search to its results.
import { clicked, eachKey, onDesk, sit, type Desk, type Seat } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { worldOf } from "../code/world.ts";
import type { Page } from "../engine.ts";
import { linkSelector } from "../screens.ts";
import { KEY_WATCH, STALL_MS, until } from "../watch.ts";
import { BOOKS, SUBJECTS, libraryAnswers } from "./books.ts";

const LINK = linkSelector("/library");
const SHOWN = "document.querySelectorAll('.library .collection > .volume').length";
/** A word of one subject alone: its first letter leaves nearly every book on the page, its last one a seventh. */
const QUERY = "garden";
const FOUND = Array.from({ length: BOOKS }, (_, at) => SUBJECTS[at % SUBJECTS.length] ?? "").filter((subject) => subject.includes(QUERY)).length;
export const NOTE = "each request passes through the harness, which answers at once: the hub is not inside";

export async function withLibrary(desk: Desk): Promise<Seat> {
  const seat = await sit(desk, worldOf([]), { script: KEY_WATCH, answers: libraryAnswers() });
  await until(seat.page, `document.querySelector('${LINK}')`, STALL_MS);
  return seat;
}

export const openLibrary = (page: Page): Promise<number> => clicked(page, LINK, `() => ${SHOWN} === ${BOOKS}`, { timeout: STALL_MS });

async function readOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withLibrary(desk);
  try {
    const open = await openLibrary(page);
    await page.waitForLoadState("networkidle");
    await page.click('input[aria-label="Search library"]');
    const letters = await eachKey(page, [...QUERY]);
    const found = await page.evaluate<number>(SHOWN);
    if (found !== FOUND) throw new Error(`bench: the search shows ${found} books, not ${FOUND}`);
    return { library_open: open, library_key: letters };
  } finally {
    await context.close();
  }
}

export const s75LibraryOpen = onDesk((desk) => measured(desk, "s75", readOnce, {
  notes: [`${BOOKS} books in pages of 200, read one after the other, with the drawn covers; library_key is each letter of "${QUERY}", which leaves ${FOUND} books`, NOTE],
  clock: { start: "the click or the keydown event", stop: "the first task after the frame with the content" },
}), readOnce);
