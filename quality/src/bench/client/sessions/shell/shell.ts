// A shell at the far end of the SSH tunnel, inside the page: it echoes each key at once and prints a log.
import { sit, type Desk, type Seat } from "../../code/desk.ts";
import { worldOf } from "../../code/world.ts";
import type { Page } from "../../engine.ts";
import { linkSelector } from "../../screens.ts";
import { STALL_MS, until } from "../../watch.ts";
import { DRAWN_WATCH, untilDrawn } from "../drawn.ts";
import { serveInPage } from "../tunnel.ts";

const PROMPT = "ann@example-host:~$ ";
/** The cells of each line of the log; the last line of a run is longer, so that no other screen has as many cells. */
const LINE_CELLS = 100;
const END_CELLS = 120;
/** The hub passes what one read of the SSH channel gives. */
const MESSAGE_BYTES = 32 * 1024;

/** One line of a build log with the colours of a tool: a time, a level and a path. */
function lineOf(at: number): string {
  const [colour, level] = ([[32, "INFO"], [33, "WARN"], [36, "NOTE"]] as const)[at % 3] ?? [32, "INFO"];
  const text = ` crates/hub/src/devices/part_${at % 97}.rs:${at % 1013}: read the rows of one device in one statement, step ${at}`;
  return `\u001b[2m${String(at).padStart(8, "0")}\u001b[0m \u001b[1;${colour}m${level}\u001b[0m${text.padEnd(LINE_CELLS - 13, ".").slice(0, LINE_CELLS - 13)}\r\n`;
}

/** Lines of the log, `bytes` or a little more (pure). */
export function logOf(bytes: number): string {
  const lines: string[] = [];
  for (let [at, size] = [0, 0]; size < bytes; at++) {
    const line = lineOf(at);
    lines.push(line);
    size += line.length;
  }
  return lines.join("");
}

const LOG_BYTES = 1024 * 1024;
/** A link of 1 Gbit/s, in bytes each ms. */
export const GIGABIT = 125_000;

const SHELL = `(peer) => {
  const encoder = new TextEncoder();
  const say = (text) => peer.say(encoder.encode(text).buffer);
  const log = encoder.encode(${JSON.stringify(logOf(LOG_BYTES))});
  const shell = window.__shell = { size: null, print: null, sent: 0, last: 0 };
  shell.prompt = () => say('\\r\\n' + ${JSON.stringify(PROMPT)});
  /** Whole logs, at 'rate' bytes each ms or at once; then the last line. */
  shell.run = (logs, rate) => {
    const total = logs * log.length;
    const start = performance.now();
    shell.sent = 0;
    const next = () => {
      const due = rate === null ? total : (performance.now() - start) * rate;
      while (shell.sent < total && shell.sent < due) {
        const from = shell.sent % log.length;
        const part = log.slice(from, Math.min(log.length, from + ${MESSAGE_BYTES}));
        shell.sent += part.length;
        peer.say(part.buffer);
      }
      if (shell.sent < total) return void setTimeout(next);
      shell.last = performance.now();
      say('${"=".repeat(END_CELLS)}');
    };
    next();
  };
  peer.heard = (data) => {
    if (typeof data === 'string') {
      const message = JSON.parse(data);
      if (message.type !== 'resize') return;
      if (shell.size === null) say(${JSON.stringify(PROMPT)});
      shell.size = message;
      return;
    }
    if (shell.print !== null && new Uint8Array(data)[0] === 13) {
      say('\\r\\n');
      shell.run(shell.print.logs, shell.print.rate);
    } else peer.say(data.slice().buffer);
  };
}`;

interface Run {
  /** Of 1 MB. */
  logs: number;
  /** In bytes each ms; `null` for all at once. */
  rate: number | null;
}

/** Prints the log with the key Enter: from the key to its last line on the screen, and from the moment when the far end gave that line. */
export async function printed(page: Page, run: Run): Promise<{ shown: number; afterLast: number }> {
  await page.evaluate(`window.__shell.print = ${JSON.stringify(run)}`);
  const cells = await page.evaluate<number>(`(window.__shell.size.rows - 1) * ${LINE_CELLS} + ${END_CELLS}`);
  const shown = await untilDrawn(page, cells, "keyed", () => page.keyboard.press("Enter"));
  const afterLast = await page.evaluate<number>("window.__drawn.shown - window.__shell.last");
  await page.evaluate("window.__shell.print = null");
  return { shown, afterLast };
}

/** An open SSH session with the prompt on the screen. */
export async function atShell(desk: Desk): Promise<Seat> {
  const seat = await sit(desk, worldOf([]), { script: DRAWN_WATCH });
  const { page } = seat;
  await serveInPage(page, "/terminal", SHELL);
  await page.click(linkSelector("/devices"));
  const connect = 'button[aria-label="SSH to gpu-box"]';
  await until(page, `document.querySelector('${connect}')`, STALL_MS);
  await untilDrawn(page, PROMPT.length, "clicked", () => page.click(connect));
  const cols = await page.evaluate<number>("window.__shell.size.cols");
  if (cols <= END_CELLS) throw new Error(`bench: the terminal has ${cols} columns, too few for the last line of a run`);
  return seat;
}
