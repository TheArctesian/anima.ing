// S59: a PDF in the chat with a local model: from the choice of the file to its row under the message, with the text of 200 pages read, and of one page.
import type { Page } from "../engine.ts";
import { linkSelector } from "../screens.ts";
import { STALL_MS, armWhen, painted, until } from "../watch.ts";
import { onDesk, sit, type Desk } from "./desk.ts";
import { pdfOf } from "./pdf.ts";
import { measured, type Waits } from "./steps.ts";
import { worldOf } from "./world.ts";

const world = { ...worldOf([]), plainChat: { model: "local-model", prompt: "Summarise", reply: "A summary." } };
/** The most pages that the page reads. */
const LONG_PAGES = 200;
const INPUT = '[aria-label="Chat composer"] input[type="file"]';
const FILES = '[aria-label="Chat composer"] .files';

/** The choice of the person: the file is in the field, and the field says so. */
async function attached(page: Page, name: string, pages: number): Promise<number> {
  await armWhen(page, `() => [...document.querySelectorAll('${FILES} bdi')].some((each) => each.textContent === '${name}') || document.querySelector('${FILES} [role="alert"]') !== null`);
  const start = await page.evaluate<number>(`(() => {
    const bytes = Uint8Array.from(atob('${pdfOf(pages).toString("base64")}'), (letter) => letter.charCodeAt(0));
    const chosen = new DataTransfer();
    chosen.items.add(new File([bytes], '${name}', { type: 'application/pdf' }));
    const field = document.querySelector('${INPUT}');
    field.files = chosen.files;
    const start = performance.now();
    field.dispatchEvent(new Event('change', { bubbles: true }));
    return start;
  })()`);
  const { shown } = await painted(page, STALL_MS);
  const problem = await page.evaluate<string | null>(`document.querySelector('${FILES} [role="alert"]')?.textContent ?? null`);
  if (problem !== null) throw new Error(`bench: the page refused ${name}: ${problem}`);
  return shown - start;
}

async function attachOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, world);
  try {
    await page.click(linkSelector("/code"));
    await page.click('button[aria-label="Chat mode"]');
    await until(page, `document.querySelector('${INPUT}:enabled')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    return { pdf_long: await attached(page, "long.pdf", LONG_PAGES), pdf_page: await attached(page, "page.pdf", 1) };
  } finally {
    await context.close();
  }
}

export const s59AttachPdf = onDesk((desk) => measured(desk, "s59", attachOnce, {
  notes: [
    `${LONG_PAGES} pages with ${Math.round(pdfOf(LONG_PAGES).length / 1024)} KB in all, compressed text in a standard font and no pictures; the page reads at most 200 pages and 120,000 characters`,
    "each file starts a worker of its own; one page is the time of that start",
  ],
  clock: { start: "the change event of the file field", stop: "the first task after the frame with the row of the file" },
}), attachOnce);
