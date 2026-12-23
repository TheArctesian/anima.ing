// W17: the bytes that the gateway writes to the hub for one new line of a terminal of 80 by 25, the `sync` included. The device moves the
// lines up with a CopyRect and sends the new line; then the same lines from a device that sends its whole window again for each. A count.
import type { Command } from "../../command.ts";
import { valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { BenchError } from "../../hub/runs.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { copied, rectangle } from "../desktop.ts";
import { areasOf } from "../picture.ts";
import { showOne, type Changed } from "./changes.ts";
import { withDesktop } from "./desktop-session.ts";
import { unevenGap } from "./steps.ts";
import { LINE_HEIGHT, LINES, printed, TERMINAL, terminal } from "./terminal.ts";

const SCREEN = { width: 720, height: 480 };
const PRINTED = 60;
const ALL_BUT_LAST = { ...TERMINAL, height: TERMINAL.height - LINE_HEIGHT };
const LAST = { ...TERMINAL, y: TERMINAL.y + ALL_BUT_LAST.height, height: LINE_HEIGHT };

/** What the device sends when `lines` are on the screen and the last of them is new. */
type Sent = (lines: number[][]) => Buffer[];

const moved: Sent = (lines) => [copied(ALL_BUT_LAST, { x: TERMINAL.x, y: TERMINAL.y + LINE_HEIGHT }), rectangle(terminal(lines), LAST)];
const whole: Sent = (lines) => [rectangle(terminal(lines), TERMINAL)];

/** Prints the lines on a new screen, after the first window, which is not counted. */
async function print(tree: string, sent: Sent): Promise<Changed[]> {
  const text = printed(LINES + PRINTED);
  const changes: Changed[] = [];
  await withDesktop(tree, async (session) => {
    await showOne(session, whole(text.slice(0, LINES)), unevenGap(0, 40, 60));
    for (let line = 1; line <= PRINTED; line++) changes.push(await showOne(session, sent(text.slice(line, line + LINES)), unevenGap(line, 40, 60)));
  }, { size: SCREEN });
  return changes;
}

/** Fails when a frame did not move the lines and draw the new one only. */
function checkMoved(changes: Changed[]): void {
  for (const { frame: { instructions } } of changes) {
    const [area, ...others] = areasOf(instructions);
    const copies = instructions.filter(([opcode]) => opcode === "copy").length;
    if (copies !== 1 || area === undefined || others.length > 0 || area.y < LAST.y) throw new BenchError("a line was not one move and one image of the new line");
  }
}

export const textLineBytes: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const byMove = await print(tree, moved);
  checkMoved(byMove);
  const again = await print(tree, whole);
  const bytesOf = (changes: Changed[]): number[] => changes.map(({ bytes }) => bytes);
  const mean = (all: number[]): number => all.reduce((sum, one) => sum + one, 0) / all.length;
  const path = record({
    metric: "w17-text-line",
    commit: commitOf(tree, "HEAD"),
    unit: "bytes",
    samples: bytesOf(byMove),
    counts: { lines: PRINTED, mean_window_again: mean(bytesOf(again)), images_window_again: areasOf(again.at(-1)?.frame.instructions ?? []).length },
    clock: { start: "none (a count)", stop: "none (a count)", where: "harness process, which is the hub's side and the device; loopback" },
  });
  console.log(`w17-text-line: ${PRINTED} lines, largest ${summarise(bytesOf(byMove)).max} bytes -> ${path}`);
  console.log(`METRIC text_line ${(mean(bytesOf(byMove)) / 1000).toFixed(3)} KB\nMETRIC text_line_window_again ${(mean(bytesOf(again)) / 1000).toFixed(3)} KB`);
  return 0;
};
