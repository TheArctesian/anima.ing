// W30: the memory of the process of one RDP session of 1920 by 1080 after its first picture, and after many changes of the
// whole screen that follow each other at once. The device is that of W3; its key `b` shows another desktop, as in W10. The metric is the footprint of
// macOS, which holds the pages that the system has compressed too: a computer short of memory makes the resident set smaller by chance.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { footprintOf } from "../../client/memory/footprint.ts";
import { memoryOf } from "../../hub/memory.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import { record } from "../../run-record.ts";
import { encoded } from "../guacamole.ts";
import { SCREEN } from "../live/desktop-session.ts";
import { withRdpDesktop, type RdpSession } from "../live/rdp-change.ts";
import { areasOf } from "../picture.ts";

const REST_MS = 1000;
const DESKTOP_KEY = "b".charCodeAt(0);

/** Shows another desktop, each of whose pixels differs, and waits until the frames have drawn as many pixels as the screen has. */
async function nextDesktop({ hub, onFrame, within }: RdpSession): Promise<number> {
  let left = SCREEN.width * SCREEN.height;
  let frames = 0;
  const shown = new Promise<void>((resolve) => onFrame(({ instructions }) => {
    const areas = areasOf(instructions);
    if (areas.length > 0) frames++;
    for (const { width, height } of areas) left -= width * height;
    if (left <= 0) resolve();
  }));
  hub.send(encoded("key", DESKTOP_KEY, 1) + encoded("key", DESKTOP_KEY, 0));
  await within(shown);
  return frames;
}

export const rdpSessionMemory: Command = async (root, args) => {
  const changes = numberOf(args, "--changes", 400);
  const readings: { footprint: number; resident: number }[] = [];
  let [frames, changingMs] = [0, 0];
  await withRdpDesktop(root, args, async (session) => {
    const [pid, ...others] = session.workers();
    if (pid === undefined || others.length > 0) throw new BenchError("not one worker process for one session");
    const read = async (): Promise<void> => {
      await sleep(REST_MS);
      readings.push({ footprint: footprintOf(pid) / 1024, resident: memoryOf(pid).vmRssKiB });
    };
    await read();
    for (let half = 0; half < 2; half++) {
      const from = performance.now();
      for (let at = 0; at < changes / 2; at++) frames += await nextDesktop(session);
      changingMs += performance.now() - from;
      await read();
    }
  });
  const [first, middle, last] = readings;
  if (first === undefined || middle === undefined || last === undefined) throw new BenchError("the memory was not read three times");
  const path = record({
    metric: "w30-rdp-session-memory",
    commit: commitOf(valueOf(args, "--tree") ?? root, "HEAD"),
    unit: "KiB",
    clock: { start: "after the first picture and a rest of 1 s", stop: "the read of rusage_info, or of /proc/<pid>/status", where: "the worker process of the session, footprint in KiB; on Linux the resident set" },
    samples: [last.footprint],
    counts: { changes, frames, changing_ms: Math.round(changingMs), after_first_picture_kib: first.footprint, after_half_kib: middle.footprint, resident_kib: last.resident },
  });
  console.log(`w30-rdp-session-memory: ${readings.map(({ footprint }) => footprint).join(" ")} KiB after 0, ${changes / 2} and ${changes} changes, ${frames} frames in ${Math.round(changingMs)} ms -> ${path}`);
  const mb = (kib: number): string => `${(kib / 1024).toFixed(2)} MB`;
  console.log(`METRIC rdp_session_memory ${mb(last.footprint)}\nMETRIC rdp_session_memory_first_picture ${mb(first.footprint)}\nMETRIC rdp_session_memory_late_growth ${mb(last.footprint - middle.footprint)}\nMETRIC rdp_session_memory_resident ${mb(last.resident)}`);
  return 0;
};
