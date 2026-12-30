// S81: a photo of 12 megapixels in the scanners of the page: from the choice of the file to the ISBN of a book, and to the invite of a QR code.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import type { Page } from "../engine.ts";
import { STALL_MS, armWhen, painted, until } from "../watch.ts";
import { isbnOf } from "./books.ts";
import { NOTE, openLibrary, withLibrary } from "./open.ts";
import { barcodeOf, photosOf } from "./photo.ts";

const EDITOR = 'dialog[aria-label="Library"] form';
const ISBN = `[...document.querySelectorAll('${EDITOR} label')].find((label) => label.textContent.trim() === 'ISBN')?.querySelector('input').value`;
const INVITE = "anima-invite.1.dGVzdC1jb2Rl.anima-link.1.test-address";
const JOIN = "/welcome/join";
const QR_FILE = '.scanner input[type="file"]:not([capture])';
/** Two books: the first scan also loads the reader. */
const BOOKS = [isbnOf(6001), isbnOf(6002)];

interface Photos {
  books: string[];
  invite: string;
}

async function chosen(page: Page, field: string, path: string, condition: string): Promise<number> {
  await armWhen(page, condition);
  await page.setInputFiles(field, path);
  const { shown, typed } = await painted(page, STALL_MS);
  if (typed === null || shown < typed) throw new Error("bench: the code was there before the choice of the photo");
  return shown - typed;
}

async function scanOnce(desk: Desk, photos: Photos): Promise<Waits> {
  const { context, page } = await withLibrary(desk);
  try {
    await openLibrary(page);
    await page.waitForLoadState("networkidle");
    await page.click('.library > header button:has-text("Add book")');
    await until(page, `document.querySelector('${EDITOR}')`, STALL_MS);
    const books: number[] = [];
    for (const [at, path] of photos.books.entries()) books.push(await chosen(page, `${EDITOR} input[type="file"][capture]`, path, `() => ${ISBN} === '${BOOKS[at]}'`));
    await page.goto(`${desk.stage.origin}${JOIN}`);
    await page.click('button:has-text("Scan QR code")');
    await until(page, `document.querySelector('${QR_FILE}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    const code = await chosen(page, QR_FILE, photos.invite, `() => document.querySelector('#invite')?.value === '${INVITE}'`);
    return { scan_barcode: books[0] ?? Number.NaN, scan_barcode_again: books[1] ?? Number.NaN, scan_qr: code };
  } finally {
    await context.close();
  }
}

/** The photos are on the disk, as those that a person chooses; the QR code is drawn from the encoder of the measured tree. */
async function withPhotos(desk: Desk, use: (photos: Photos) => Promise<void>): Promise<void> {
  const { qrMatrix } = (await import(join(desk.options.tree, "apps", "client", "src", "lib", "qr", "qr.ts"))) as { qrMatrix: (text: string) => boolean[][] };
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-photos-"));
  try {
    const drawn = await photosOf(desk.browser, [...BOOKS.map(barcodeOf), { modules: qrMatrix(INVITE), width: 1100, height: 1100 }]);
    const paths = drawn.map((_, at) => join(folder, `photo-${at}.jpg`));
    for (const [at, photo] of drawn.entries()) await Bun.write(paths[at] ?? "", photo);
    await use({ books: paths.slice(0, -1), invite: paths.at(-1) ?? "" });
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

export const s81LibraryScan = onDesk((desk) => withPhotos(desk, (photos) => measured(desk, "s81", (at) => scanOnce(at, photos), {
  notes: ["photos of 4032 x 3024 pixels with noise, the code turned by one degree; scan_barcode and scan_qr also load the reader", NOTE],
  clock: { start: "the choice of the file", stop: "the first task after the frame with the code in its field" },
})), (desk) => withPhotos(desk, async (photos) => void (await scanOnce(desk, photos))));
