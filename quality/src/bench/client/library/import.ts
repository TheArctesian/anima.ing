// S76: an export of 5,000 books in the import of the Library: from the choice of the file to its first book for review, and from Skip to the next one.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { clicked, onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { STALL_MS, armWhen, painted } from "../watch.ts";
import { BOOKS, EXPORTED, exportOf } from "./books.ts";
import { NOTE, openLibrary, withLibrary } from "./open.ts";

const OPTIONS = { timeout: STALL_MS };
const DIALOG = 'dialog[aria-label="Library"]';
const SKIPS = 10;
const reviews = (at: number): string => `() => [...document.querySelectorAll('${DIALOG} p')].some((line) => line.textContent.endsWith(' ${at} of ${EXPORTED}'))`;

/** Skip changes only texts, which the watch does not see: an attribute then changes with them. */
const WATCH_TEXT = `new MutationObserver((changes) => document.documentElement.setAttribute('data-bench-texts', String(changes[0].target.data)))
  .observe(document.querySelector('${DIALOG}'), { characterData: true, subtree: true })`;

async function importOnce(desk: Desk, file: string): Promise<Waits> {
  const { context, page } = await withLibrary(desk);
  try {
    await openLibrary(page);
    await page.waitForLoadState("networkidle");
    await page.click('.library > header button:has-text("Import")');
    await page.fill(`${DIALOG} label:has-text("Account label") input`, "bench");
    await armWhen(page, reviews(1));
    await page.setInputFiles(`${DIALOG} input[type="file"]`, file);
    const { shown, typed } = await painted(page, STALL_MS);
    if (typed === null || shown < typed) throw new Error("bench: the review started before the choice of the file");
    await page.evaluate(`void ${WATCH_TEXT}`);
    const next: number[] = [];
    for (let at = 2; at < 2 + SKIPS; at++) next.push(await clicked(page, `${DIALOG} button:text-is("Skip")`, reviews(at), OPTIONS));
    return { import_review: shown - typed, import_next: next };
  } finally {
    await context.close();
  }
}

/** The export is on the disk, as the one that a person chooses. */
async function withExport(use: (path: string) => Promise<void>): Promise<void> {
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-export-"));
  try {
    const path = join(folder, "goodreads_library_export.csv");
    await Bun.write(path, exportOf());
    await use(path);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

export const s76LibraryImport = onDesk((desk) => withExport((path) => measured(desk, "s76", (at) => importOnce(at, path), {
  notes: [`an export of Goodreads with ${EXPORTED} books beside a library of ${BOOKS}; the first books of the file are not in the library, so each is compared with every book by its name`, NOTE],
  clock: { start: "the choice of the file, or the click event", stop: "the first task after the frame with the book" },
})), (desk) => withExport(async (path) => void (await importOnce(desk, path))));
