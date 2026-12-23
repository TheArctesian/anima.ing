// S54, S55: the right panel of a thread: from the click to a list of 50 changed files and to the lines of a large one; from the click to 200 names of a folder and to a file as long as a preview gets.
import type { Page } from "../engine.ts";
import { STALL_MS } from "../watch.ts";
import { clicked, onDesk, openTalk, sit, type Desk } from "./desk.ts";
import { measured, type Waits } from "./steps.ts";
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

const [large, small] = changes.files;

async function diffOnce(desk: Desk): Promise<Waits> {
  const { page, close } = await atThread(desk);
  const file = (at: typeof large): Promise<number> => press(page, `section[aria-label="Changes"] button.file:has([title="${at.path}"])`, drawn(`[aria-label="Diff of ${at.path}"] tr`, at.rows));
  try {
    const list = await press(page, 'button[aria-label="Toggle changes"]', drawn('section[aria-label="Changes"] article', changes.files.length));
    return { diff_list: list, diff_large: await file(large), diff_small: await file(small) };
  } finally {
    await close();
  }
}

export const s54Diff = onDesk((desk) => measured(desk, "s54", diffOnce, {
  notes: [
    `${changes.files.length} files, ${changes.files.reduce((sum, file) => sum + file.rows, 0)} rows, ${changes.files.reduce((sum, file) => sum + file.patch.length, 0)} bytes: near the most that the runner gives (1,500 lines a file, 256 KB in all)`,
    `the large file has ${large.rows} rows; the small one has ${small.rows}, and its click also closes the large one`,
  ],
}), diffOnce);

async function filesOnce(desk: Desk): Promise<Waits> {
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

export const s55Files = onDesk((desk) => measured(desk, "s55", filesOnce, {
  notes: [
    `${FOLDER.length} names, the most that the page asks for; a file of ${PREVIEW.split("\n").length} lines and ${PREVIEW.length} characters, the most that the page takes (65,536)`,
    "the stand-in answers at once: the walk of the project by the runner is not inside",
  ],
}), filesOnce);
