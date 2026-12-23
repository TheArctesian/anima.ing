// W12: the client's window gets another size, or the phone turns: from the hub's `size` to the `sync` of the whole picture that fits it.
// VNC makes each picture from its copy of the screen, and so does RDP at first. An RDP device that can change its screen is asked for the new
// size after 300 ms, by design (crates/anima-gateway/src/rdp/sizing.rs). The test device has no such channel: a key makes it change its screen, and
// `rdp_resize_device` is the time from that key to the whole new picture. The user's wait for it is that time and the 300 ms.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import type { Size } from "../desktop.ts";
import { encoded } from "../guacamole.ts";
import { drawn, pictureSize } from "../picture.ts";
import { SCREEN, withDesktop } from "./desktop-session.ts";
import { framesAfter, type JoinedSession } from "./joined.ts";
import { changeAfter, withRdpDesktop } from "./rdp-change.ts";
import { reportSteps, unevenGap } from "./steps.ts";

const SMALLER = { width: 1280, height: 720 };
/** A smaller window, a tablet and the same turned, and the whole screen again. */
const VIEWS: Size[] = [{ width: 1600, height: 900 }, { width: 1180, height: 820 }, { width: 820, height: 1180 }, SCREEN];

function checkWhole(frames: string[][][], size: Size): void {
  const { covered } = drawn(frames, size);
  if (covered < 1) throw new BenchError(`only ${(covered * 100).toFixed(1)} % of the screen was drawn`);
}

/** Gives the session a new view, and the ms to the last frame of its picture. */
async function showIn(session: JoinedSession, view: Size): Promise<number> {
  const from = performance.now();
  const frames = await framesAfter(session, () => session.hub.send(encoded("size", view.width, view.height)));
  const drawings = frames.map(({ instructions }) => instructions);
  const size = pictureSize(drawings);
  if (size.width !== view.width && size.height !== view.height) throw new BenchError(`a picture of ${size.width}x${size.height} in a view of ${view.width}x${view.height}`);
  checkWhole(drawings, size);
  return (frames.at(-1)?.at ?? Number.NaN) - from;
}

async function deviceResized(session: JoinedSession, size: Size): Promise<number> {
  const { last, frames } = await changeAfter(session, "c");
  // The gateway sends no new `size` when the picture had it already.
  checkWhole(frames, size);
  return last;
}

export const resize: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const steps = numberOf(args, "--steps", 40);
  const [vnc, scaled, device]: number[][] = [[], [], []];
  await withDesktop(tree, async (session) => {
    // The views take different times, so one sample is the mean of a round of them all.
    for (let round = 0; round < steps / VIEWS.length; round++) {
      let total = 0;
      for (const [at, view] of VIEWS.entries()) {
        total += await showIn(session, view);
        await sleep(unevenGap(round * VIEWS.length + at, 5, 60));
      }
      vnc?.push(total / VIEWS.length);
    }
  });
  await withRdpDesktop(root, args, async (session) => {
    for (let step = 0; step < steps / 2; step++) {
      scaled?.push(await showIn(session, SMALLER));
      device?.push(await deviceResized(session, SMALLER));
      // The device's smaller screen fits this view as it is, so no picture comes until the device changes.
      session.hub.send(encoded("size", SCREEN.width, SCREEN.height));
      await sleep(unevenGap(step, 5, 60));
      device?.push(await deviceResized(session, SCREEN));
    }
  });
  reportSteps({
    tree,
    metric: "w12-resize",
    clock: { start: "just before the hub's side writes `size`, or the `key` that changes the device's screen", stop: "the `sync` of the last frame of the new picture is read" },
    times: { vnc_resize: vnc ?? [], rdp_resize_scaled: scaled ?? [], rdp_resize_device: device ?? [] },
    counts: { views: VIEWS.map(({ width, height }) => `${width}x${height}`).join(" ") },
  });
  return 0;
};
