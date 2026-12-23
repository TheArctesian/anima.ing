// W4: see a typed letter, from the hub's `key` to the `sync` of the frame that draws it. The device answers each key with one letter of
// 8 by 16. Half of the keys come alone; the others come while a program writes a line of text every 20 ms lower on the same screen.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { sleep } from "../../../processes.ts";
import { rectangle } from "../../desktop.ts";
import { encoded } from "../../guacamole.ts";
import { drawsAt } from "../../picture.ts";
import { page, typedLetter } from "../colours.ts";
import { withDesktop, type DesktopSession } from "../desktop-session.ts";
import { reportSteps, unevenGap } from "../steps.ts";

const PROMPT = { x: 320, y: 480 };
const OUTPUT = { x: 320, y: 720, width: 960, height: 18 };
const OUTPUT_LINES = 10;
const OUTPUT_EVERY_MS = 20;

/** Types one letter and gives the ms to the `sync` of the first frame that draws it. */
export async function typeOne({ hub, change, onFrame, onInput, within }: DesktopSession, key: number): Promise<number> {
  const cell = { x: PROMPT.x + key % 100 * 8, y: PROMPT.y, width: 8, height: 16 };
  const letter = rectangle(typedLetter(cell.x, cell.y, key + Math.floor(key / 100)), cell);
  onInput((_, presses) => {
    // The release of the key before comes late over a slow link.
    if (!presses) return;
    onInput(() => undefined);
    void change(letter);
  });
  const seen = new Promise<number>((resolve) => {
    onFrame(({ at, instructions }) => {
      if (drawsAt(instructions, { x: cell.x + 4, y: cell.y + 8 })) resolve(at);
    });
  });
  const pressedAt = performance.now();
  hub.send(encoded("key", 97 + key % 26, 1));
  const ms = (await within(seen)) - pressedAt;
  hub.send(encoded("key", 97 + key % 26, 0));
  return ms;
}

/** Writes lines until the function that it gives is called. */
function startOutput({ change }: DesktopSession): () => number {
  const lines = Array.from({ length: OUTPUT_LINES * 7 }, (_, at) => {
    const area = { ...OUTPUT, y: OUTPUT.y + at % OUTPUT_LINES * 18 };
    return rectangle(page(area.x, area.y, at), area);
  });
  let written = 0;
  const timer = setInterval(() => void change(lines[written++ % lines.length] ?? Buffer.alloc(0)), OUTPUT_EVERY_MS);
  return () => {
    clearInterval(timer);
    return written;
  };
}

export const vncType: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const keys = numberOf(args, "--keys", 60);
  const [alone, duringOutput]: [number[], number[]] = [[], []];
  let lines = 0;
  await withDesktop(tree, async (session) => {
    const type = async (into: number[], from: number): Promise<void> => {
      for (let key = from; key < from + keys; key++) {
        into.push(await typeOne(session, key));
        await sleep(unevenGap(key, 40, 120));
      }
    };
    await type(alone, 0);
    const stop = startOutput(session);
    await type(duringOutput, keys);
    lines = stop();
  });
  reportSteps({
    tree,
    metric: "w4-vnc-type",
    clock: { start: "just before the hub's side writes `key`", stop: "the `sync` of the first frame that draws the letter is read" },
    times: { vnc_type: alone, vnc_type_during_output: duringOutput },
    counts: { keys_alone: keys, keys_during_output: keys, lines_of_output: lines },
  });
  return 0;
};
