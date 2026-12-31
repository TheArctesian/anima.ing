// S66: the files of a device beside its terminal: from the click on Files to the home folder, an upload of 100 MB over a link of 1 Gbit/s, and from the click on a folder to its 10,000 entries, the most that one message holds.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { clicked, onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { standIn } from "../detail/answers.ts";
import type { Page } from "../engine.ts";
import { STALL_MS, armWhen, painted } from "../watch.ts";
import { GIGABIT, atShell } from "./shell/shell.ts";
import { serveInPage } from "./tunnel.ts";

const HOME = "/home/ann";
const FEW = 40;
const MOST = 10_000;
const UPLOAD_BYTES = 100_000_000;

/** Folders are first in the list, so the folder of the metric is in view. */
const FILES = `(peer) => {
  const entry = (at) => ({ name: 'record-' + String((at * 7919) % ${MOST}).padStart(5, '0') + (at % 3 === 0 ? '.log.gz' : '-of-the-device.json'), kind: 'file', size: (at * 7919) % 9000000, modifiedAt: new Date(1766000000000 + at * 61000).toISOString() });
  const folders = {
    '.': { path: '${HOME}', entries: [{ name: 'records', kind: 'dir', size: null, modifiedAt: '2026-12-01T08:00:00Z' }, ...Array.from({ length: ${FEW - 1} }, (_, at) => entry(at))] },
    '${HOME}/records': { path: '${HOME}/records', entries: Array.from({ length: ${MOST} }, (_, at) => entry(at)) },
  };
  folders['${HOME}'] = folders['.'];
  const answers = Object.fromEntries(Object.entries(folders).map(([path, folder]) => [path, JSON.stringify({ type: 'entries', ...folder })]));
  let left = 0;
  peer.heard = (data) => {
    if (typeof data !== 'string') {
      left -= data.byteLength;
      if (left === 0) setTimeout(() => peer.say('{"type":"done"}'), peer.taken() - performance.now());
      return;
    }
    const message = JSON.parse(data);
    if (message.type === 'list') peer.say(answers[message.path]);
    if (message.type === 'upload') left = message.size;
  };
}`;

const ROWS = '[aria-label="Files on the device"] ul[aria-label="Entries"] > li';
const rows = (count: number): string => `() => document.querySelectorAll('${ROWS}').length === ${count}`;

/** From the choice of the file to the word that it is on the device. */
async function uploaded(page: Page, path: string): Promise<number> {
  await armWhen(page, "() => document.querySelector('[aria-label=\"Files on the device\"] [role=status]')?.textContent === 'Uploaded.'");
  await page.setInputFiles('[aria-label="Files on the device"] input[type=file]', path);
  const { shown, typed } = await painted(page, STALL_MS);
  if (typed === null || shown < typed) throw new Error("bench: the upload ended before it started");
  return shown - typed;
}

async function browseOnce(desk: Desk, file: string): Promise<Waits> {
  const { context, page } = await atShell(desk);
  try {
    const expiresAt = new Date(Date.now() + 30_000).toISOString();
    await standIn(context, { OpenFiles: ({ sessionId }) => ({ openFiles: { sessionId, token: "bench", tunnelPath: "/files", expiresAt } }) });
    await serveInPage(page, "/files", FILES, GIGABIT);
    const options = { timeout: STALL_MS };
    const home = await clicked(page, 'button[title="Files on the device"]', rows(FEW), options);
    const upload = await uploaded(page, file);
    const folder = await clicked(page, `${ROWS} button.open`, rows(MOST), options);
    return { files_folder: folder, files_open: home, files_upload: upload };
  } finally {
    await context.close();
  }
}

/** The file of the upload is on the disk, as the one that a person chooses. */
async function withUpload(use: (path: string) => Promise<void>): Promise<void> {
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-upload-"));
  try {
    const path = join(folder, "disk.img");
    await Bun.write(path, new Uint8Array(UPLOAD_BYTES).fill(7));
    await use(path);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

export const s66Files = onDesk((desk) => withUpload((path) => measured(desk, "s66", (at) => browseOnce(at, path), {
  notes: [
    `${MOST} entries in the folder, ${FEW} in the home folder; the far end of the tunnel is in the page and answers at once`,
    `the link alone takes ${UPLOAD_BYTES / GIGABIT} ms for the ${UPLOAD_BYTES / 1e6} MB of the upload`,
  ],
  clock: { start: "the click event, or the choice of the file", stop: "the first task after the frame with the content" },
})), (desk) => withUpload(async (path) => void (await browseOnce(desk, path))));
