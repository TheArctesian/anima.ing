// W10: see a change in an RDP desktop of 1920 by 1080, from the hub's `key` to the `sync`: one letter, and another desktop on the whole
// screen, whose clock stops at its last frame. The device is that of W3; it has its updates ready, in tiles of 64 by 64 with RDP 6.0 compression.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import { encoded } from "../guacamole.ts";
import { drawn } from "../picture.ts";
import { gatewayBinary, startGateway } from "../program.ts";
import { accountOn, startRdpDevice, type RdpDevice } from "../rdp-open.ts";
import { SCREEN } from "./desktop-session.ts";
import { framesAfter, withSession, type JoinedSession } from "./joined.ts";
import { reportSteps, unevenGap } from "./steps.ts";

export interface RdpSession extends JoinedSession {
  /** Called with each line that the device writes. */
  onLine: RdpDevice["onLine"];
  /** The gateway's process of this session. */
  workers: () => number[];
}

/** Opens a session with the RDP device, started with `options`, and gives it to `use`. */
export async function withRdpDesktop(root: string, args: string[], use: (session: RdpSession) => Promise<void>, options: string[] = []): Promise<void> {
  const device = await startRdpDevice(root, args, options);
  const gateway = await startGateway(gatewayBinary(valueOf(args, "--tree") ?? root));
  try {
    const values = { hostname: "127.0.0.1", ...accountOn(device.port) };
    await withSession({ port: gateway.port, protocol: "rdp", values, view: SCREEN }, (session) => use({ ...session, onLine: device.onLine, workers: gateway.workers }));
  } finally {
    await gateway.stop();
    await device.stop();
  }
}

export interface Change {
  /** To the `sync` of the first and of the last frame of the change. */
  first: number;
  last: number;
  frames: string[][][];
}

/** Presses `key` and gives the change that the device answers with. */
export async function changeAfter(session: JoinedSession, key: string): Promise<Change> {
  const keysym = key.charCodeAt(0);
  const from = performance.now();
  const frames = await framesAfter(session, () => session.hub.send(encoded("key", keysym, 1)));
  session.hub.send(encoded("key", keysym, 0));
  return { first: (frames[0]?.at ?? Number.NaN) - from, last: (frames.at(-1)?.at ?? Number.NaN) - from, frames: frames.map(({ instructions }) => instructions) };
}

export const rdpChange: Command = async (root, args) => {
  const [letters, desktops]: [Change[], Change[]] = [[], []];
  await withRdpDesktop(root, args, async (session) => {
    const steps = numberOf(args, "--steps", 25);
    // The first of each is not counted.
    for (let step = 0; step <= steps; step++) {
      for (const [key, changes] of [["a", letters], ["b", desktops]] as const) {
        const change = await changeAfter(session, key);
        if (step > 0) changes.push(change);
        await sleep(unevenGap(step, 5, 60));
      }
    }
  });
  const covered = Math.min(...desktops.map(({ frames }) => drawn(frames, SCREEN).covered));
  if (covered < 1) throw new BenchError(`only ${(covered * 100).toFixed(1)} % of the screen was drawn`);
  if (letters.some(({ frames }) => frames.length !== 1 || drawn(frames, SCREEN).covered > 0.01)) throw new BenchError("a letter was not one small frame");
  reportSteps({
    tree: valueOf(args, "--tree") ?? root,
    metric: "w10-rdp-change",
    clock: { start: "just before the hub's side writes `key`", stop: "the `sync` of the last frame of the change is read" },
    times: { rdp_window_change: desktops.map(({ last }) => last), rdp_window_change_first_frame: desktops.map(({ first }) => first), rdp_letter: letters.map(({ last }) => last) },
    counts: { frames_of_a_desktop: desktops.map(({ frames }) => frames.length).join(" ") },
  });
  return 0;
};
