// S58: the terminal of a worktree in Code: from the click to its panel, from "Open terminal" to the prompt, and from a key to its echo on the screen, which waits for the next read of the page.
import { onDesk, openTalk, clicked, sit, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { TYPICAL, runningRow, worldOf } from "../code/world.ts";
import type { Page } from "../engine.ts";
import { STALL_MS } from "../watch.ts";
import { DRAWN_WATCH, untilDrawn } from "./drawn.ts";

const world = {
  ...worldOf([TYPICAL]),
  running: [{ ...runningRow(TYPICAL, "idle"), local_terminal_capable: true, workspace: { kind: "worktree", top: "/Users/you/worktrees/project-1", branch: "agent/devices" } }],
};
const PROMPT = "you@studio project-1 % ";

/** The most bytes that the runner gives in one read (`TERMINAL_CHUNK_LIMIT`). */
const CHUNK_BYTES = 16_384;

/** A shell that prints its prompt at once and echoes each key at once: what is left is the wait of the page. */
const SHELL = `(() => {
  const output = [...new TextEncoder().encode(${JSON.stringify(PROMPT)})];
  const replies = {
    list_sessions: () => ({ kind: 'sessions', sessions: [] }),
    read: ({ after }) => {
      const bytes = output.slice(after, after + ${CHUNK_BYTES});
      return { kind: 'chunk', bytes, next: after + bytes.length, skipped: false, ended: false };
    },
    write: ({ bytes }) => { output.push(...bytes); return { kind: 'ready' }; },
  };
  const shell = window.__TAURI_INTERNALS__;
  const invoke = shell.invoke;
  shell.invoke = (command, args) => {
    const terminal = command === 'agent_runner_call' && args?.action?.call === 'local_terminal' ? args.action.terminal : undefined;
    if (terminal === undefined) return invoke(command, args);
    return Promise.resolve({ outcome: 'local_terminal', terminal: (replies[terminal.kind] ?? (() => ({ kind: 'ready' })))(terminal) });
  };
})()`;

/** The keys meet each part of the time between two reads (`POLL_MS`): an echo ends just after a read, so the pause after it sets the part. */
const KEYS = 12;
const POLL_MS = 180;

async function echoes(page: Page): Promise<number[]> {
  const waits: number[] = [];
  for (let at = 0; at < KEYS; at++) {
    await Bun.sleep(((at * 5) % KEYS) * (POLL_MS / KEYS));
    waits.push(await untilDrawn(page, PROMPT.length + at + 1, "keyed", () => page.keyboard.press("x")));
  }
  return waits;
}

async function useOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, world, { script: DRAWN_WATCH });
  try {
    await page.evaluate(SHELL);
    await openTalk(page, TYPICAL);
    const offered = "() => [...document.querySelectorAll('.drawer button')].some((button) => button.textContent.trim() === 'Open terminal')";
    const panel = await clicked(page, 'button[aria-label="Toggle terminal drawer"]', offered, { timeout: STALL_MS });
    const prompt = await untilDrawn(page, PROMPT.length, "clicked", () => page.click('.drawer button:text-is("Open terminal")'));
    return { terminal_open: panel + prompt, terminal_panel: panel, terminal_prompt: prompt, terminal_echo: await echoes(page) };
  } finally {
    await context.close();
  }
}

export const s58CodeTerminal = onDesk((desk) => measured(desk, "s58", useOnce, {
  notes: [
    "terminal_open is the two clicks together",
    `${KEYS} keys, one after the echo of the other, spread over the ${POLL_MS} ms between two reads of the page`,
    "the stand-in shell answers at once: the runner and the program in the terminal are not inside",
  ],
  clock: { start: "the click or the keydown event", stop: "the first task after the frame that draws the text" },
}), useOnce);
