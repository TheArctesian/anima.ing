// W14: the processor time that an open VNC desktop of 1920 by 1080 costs while nobody uses it, for each minute: with a still screen, and
// with a cursor that blinks twice a second. A few sessions of each run at once, each with its own gateway and worker process.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import { fineProcessorMs } from "../../cpu-clock.ts";
import { record } from "../../run-record.ts";
import { rectangle } from "../desktop.ts";
import { areasOf } from "../picture.ts";
import { typedLetter } from "../live/colours.ts";
import { withDesktop } from "../live/desktop-session.ts";

const CURSOR = { x: 320, y: 480, width: 8, height: 16 };
const BLINK_MS = 500;
const SETTLE_MS = 1000;

interface Idle {
  processor: number;
  frames: number;
}

async function leaveOpen(tree: string, blinks: boolean, ms: number): Promise<Idle> {
  const idle: Idle = { processor: 0, frames: 0 };
  await withDesktop(tree, async ({ change, onFrame, workers }) => {
    const looks = [rectangle(() => 0x202428, CURSOR), rectangle(typedLetter(CURSOR.x, CURSOR.y, 3), CURSOR)];
    let shown = 0;
    const blink = blinks ? setInterval(() => void change(looks[shown++ % 2] ?? Buffer.alloc(0)), BLINK_MS) : undefined;
    await sleep(SETTLE_MS);
    onFrame(({ instructions }) => {
      if (areasOf(instructions).length > 0) idle.frames++;
    });
    const [pid, ...others] = workers();
    if (pid === undefined || others.length > 0) throw new BenchError("not one worker process for one session");
    const before = fineProcessorMs(pid);
    await sleep(ms);
    idle.processor = fineProcessorMs(pid) - before;
    clearInterval(blink);
  });
  return idle;
}

export const idleSession: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const [seconds, sessions] = [numberOf(args, "--seconds", 60), numberOf(args, "--sessions", 3)];
  const open = (blinks: boolean): Promise<Idle[]> => Promise.all(Array.from({ length: sessions }, () => leaveOpen(tree, blinks, seconds * 1000)));
  const [still, blinking] = await Promise.all([open(false), open(true)]);
  const least = Math.floor(seconds * 1000 / BLINK_MS) - 2;
  if (still.some(({ frames }) => frames > 0) || blinking.some(({ frames }) => frames < least)) throw new BenchError("a still screen drew a frame, or a cursor did not blink");
  for (const [name, idles] of [["blinking", blinking], ["still", still]] as const) {
    const samples = idles.map(({ processor }) => processor * 60 / seconds);
    const path = record({
      metric: `w14-idle-session.${name}`,
      commit: commitOf(tree, "HEAD"),
      unit: "ms",
      clock: { start: "1 s after the first picture", stop: `${seconds} s later`, where: "the worker process of the session, user and system time for each minute" },
      samples,
      counts: { sessions, frames: idles[0]?.frames ?? 0 },
    });
    console.log(`w14-idle-session.${name}: ${samples.map((ms) => ms.toFixed(1)).join(" ")} ms, ${idles[0]?.frames} frames -> ${path}`);
    console.log(`METRIC idle_session_${name} ${(samples.reduce((total, one) => total + one, 0) / sessions).toFixed(3)} ms`);
  }
  return 0;
};
