// W15: the resident memory of the process of one VNC session after its first picture, and after many changes of the whole screen: a
// desktop of 1920 by 1080, and with `--mac` one of 4104 by 3404 in a view of 1440 by 900. The changes follow each other at once.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { memoryOf } from "../../hub/memory.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import { record } from "../../run-record.ts";
import { rectangle } from "../desktop.ts";
import type { Frame } from "../hub-side.ts";
import { areasOf } from "../picture.ts";
import { MAC } from "../live/changes.ts";
import { workspace } from "../live/colours.ts";
import { SCREEN, withDesktop } from "../live/desktop-session.ts";

const REST_MS = 1000;

export const sessionMemory: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const mac = args.includes("--mac");
  const changes = numberOf(args, "--changes", 400);
  const size = mac ? MAC.size ?? SCREEN : SCREEN;
  const looks = [0, 1].map((which) => rectangle(workspace(which), { x: 0, y: 0, ...size }));
  const readings: number[] = [];
  await withDesktop(tree, async ({ change, onFrame, within, workers }) => {
    const [pid, ...others] = workers();
    if (pid === undefined || others.length > 0) throw new BenchError("not one worker process for one session");
    const read = async (): Promise<void> => {
      await sleep(REST_MS);
      readings.push(memoryOf(pid).vmRssKiB);
    };
    await read();
    for (const from of [0, changes / 2]) {
      for (let at = from; at < from + changes / 2; at++) {
        const shown = new Promise<Frame>((resolve) => onFrame((frame) => {
          if (areasOf(frame.instructions).length > 0) resolve(frame);
        }));
        void change(looks[(at + 1) % 2] ?? Buffer.alloc(0));
        await within(shown);
      }
      await read();
    }
  }, mac ? MAC : {});
  const [first = 0, middle = 0, last = 0] = readings;
  const name = mac ? "session_memory_mac" : "session_memory";
  const path = record({
    metric: `w15-${name.replaceAll("_", "-")}`,
    commit: commitOf(tree, "HEAD"),
    unit: "KiB",
    clock: { start: "after the first picture and a rest of 1 s", stop: "the read of ps, or of /proc/<pid>/status", where: "the worker process of the session, resident set in KiB with the pages of the program" },
    samples: [last],
    counts: { changes, after_first_picture_kib: first, after_half_kib: middle },
  });
  console.log(`w15-${name}: ${readings.join(" ")} KiB after 0, ${changes / 2} and ${changes} changes -> ${path}`);
  const mb = (kib: number): string => `${(kib / 1024).toFixed(2)} MB`;
  console.log(`METRIC ${name} ${mb(last)}\nMETRIC ${name}_first_picture ${mb(first)}\nMETRIC ${name}_late_growth ${mb(last - middle)}`);
  return 0;
};
