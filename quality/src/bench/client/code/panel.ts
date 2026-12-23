// S54, S55: the right panel of a thread: from the click to a list of 50 changed files and to the lines of a large one; from the click to 200 names of a folder and to a file as long as a preview gets.
import { summarise } from "../../samples.ts";
import type { Page } from "../engine.ts";
import { print, write } from "../stack.ts";
import { STALL_MS, sampled } from "../watch.ts";
import { clicked, onDesk, openTalk, sit, whereOf, type Desk } from "./desk.ts";
import { FOLDER, PREVIEW, changesOf } from "./workspace.ts";
import { TYPICAL, runningRow, worldOf } from "./world.ts";

const world = {
  ...worldOf([TYPICAL]),
  running: [{ ...runningRow(TYPICAL, "idle"), preview_files: true, workspace: { kind: "worktree", top: "/Users/you/worktrees/project-1", branch: "agent/devices" } }],
  files: FOLDER,
};
const changes = changesOf();

/** The answers that the stand-in shell of the gallery leaves to each test: the changes of a worktree and the text of a file. */
const ANSWERS = `(() => {
  const answers = {
    workspace_changes: { outcome: 'workspace_changes', result: { result: 'ready', turns: [1, 2, 3], changes: ${JSON.stringify(changes)} } },
    workspace_file: { outcome: 'workspace_file', result: { result: 'text', text: ${JSON.stringify(PREVIEW)}, truncated: true } },
  };
  const shell = window.__TAURI_INTERNALS__;
  const invoke = shell.invoke;
  shell.invoke = (command, args) => {
    const answer = command === 'agent_runner_call' ? answers[args?.action?.call] : undefined;
    return answer === undefined ? invoke(command, args) : Promise.resolve(answer);
  };
})()`;

async function atThread(desk: Desk): Promise<{ page: Page; close: () => Promise<void> }> {
  const { context, page } = await sit(desk, world);
  try {
    await page.evaluate(ANSWERS);
    await openTalk(page, TYPICAL);
    return { page, close: () => context.close() };
  } catch (error) {
    await context.close();
    throw error;
  }
}

const press = (page: Page, target: string, condition: string): Promise<number> => clicked(page, target, condition, { timeout: STALL_MS });
const drawn = (selector: string, count: number): string => `() => document.querySelectorAll('${selector}').length === ${count}`;

type Clicks = Record<string, number>;

async function measured(desk: Desk, id: string, once: (desk: Desk) => Promise<Clicks>, notes: string[]): Promise<void> {
  const { all, stalls } = await sampled(desk.options.samples, () => once(desk));
  for (const name of Object.keys(all[0] ?? {})) {
    const samples = all.map((one) => one[name] ?? Number.NaN);
    const counts = { worst_ms: summarise(samples).max, stalls };
    write(desk.options, { metric: `${id}-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts, clock: { start: "the click event", stop: "the first task after the frame with the content", where: whereOf(desk) }, notes });
    print(name, samples, counts);
  }
}

const [large, small] = changes.files;

async function diffOnce(desk: Desk): Promise<Clicks> {
  const { page, close } = await atThread(desk);
  const file = (at: typeof large): Promise<number> => press(page, `section[aria-label="Changes"] button.file:has([title="${at.path}"])`, drawn(`[aria-label="Diff of ${at.path}"] tr`, at.rows));
  try {
    const list = await press(page, 'button[aria-label="Toggle changes"]', drawn('section[aria-label="Changes"] article', changes.files.length));
    return { diff_list: list, diff_large: await file(large), diff_small: await file(small) };
  } finally {
    await close();
  }
}

export const s54Diff = onDesk((desk) => measured(desk, "s54", diffOnce, [
  `${changes.files.length} files, ${changes.files.reduce((sum, file) => sum + file.rows, 0)} rows, ${changes.files.reduce((sum, file) => sum + file.patch.length, 0)} bytes: near the most that the runner gives (1,500 lines a file, 256 KB in all)`,
  `the large file has ${large.rows} rows; the small one has ${small.rows}, and its click also closes the large one`,
]), diffOnce);

async function filesOnce(desk: Desk): Promise<Clicks> {
  const { page, close } = await atThread(desk);
  try {
    const list = drawn('section[aria-label="Workspace files"] button.entry', FOLDER.length);
    const folder = await press(page, 'button[aria-label="Toggle files"]', list);
    const text = await press(page, 'section[aria-label="Workspace files"] button.entry:has-text("module-199.rs")', drawn('[aria-label="File contents"] .row', PREVIEW.split("\n").length));
    return { files_folder: folder, files_text: text, files_back: await press(page, 'button[aria-label="Back to files"]', list) };
  } finally {
    await close();
  }
}

export const s55Files = onDesk((desk) => measured(desk, "s55", filesOnce, [
  `${FOLDER.length} names, the most that the page asks for; a file of ${PREVIEW.split("\n").length} lines and ${PREVIEW.length} characters, the most that the page takes (65,536)`,
  "the stand-in answers at once: the walk of the project by the runner is not inside",
]), filesOnce);
