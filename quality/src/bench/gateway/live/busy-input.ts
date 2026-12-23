// W5: a key or a move of the pointer while a video fills the screen, from the hub's instruction to the message at the device. The device has
// a new whole screen of video ready at each request, so the gateway is never idle. `harness_floor` is a byte through a loopback
// connection of the harness at the same moments: the share of the times that is the harness itself.
import { connect, createServer, type AddressInfo } from "node:net";
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { sleep } from "../../processes.ts";
import { rectangle } from "../desktop.ts";
import { encoded } from "../guacamole.ts";
import { areasOf } from "../picture.ts";
import { videoFrame } from "./colours.ts";
import { SCREEN, withDesktop, type DesktopSession } from "./desktop-session.ts";
import { reportSteps, unevenGap } from "./steps.ts";

const VIDEO_FRAMES = 4;

interface Echo {
  time: () => Promise<number>;
  stop: () => void;
}

async function startEcho(): Promise<Echo> {
  let arrived: (at: number) => void = () => undefined;
  const server = createServer({ noDelay: true }, (socket) => socket.on("data", () => arrived(performance.now())));
  await new Promise<void>((listening) => server.listen(0, "127.0.0.1", listening));
  const socket = connect({ port: (server.address() as AddressInfo).port, host: "127.0.0.1", noDelay: true });
  await new Promise<void>((connected) => socket.once("connect", connected));
  return {
    time: () => new Promise((resolve) => {
      const from = performance.now();
      arrived = (at) => resolve(at - from);
      socket.write("x");
    }),
    stop: () => {
      socket.destroy();
      server.close();
    },
  };
}

function inputAt(step: number): string {
  if (step % 3 === 0) return encoded("mouse", 300 + step * 5 % 1200, 400 + step % 300, 0);
  return encoded("key", 97 + step % 26, step % 3 === 1 ? 1 : 0);
}

async function sendOne({ hub, onInput, within }: DesktopSession, step: number): Promise<number> {
  const arrived = new Promise<number>((resolve) => onInput(resolve));
  const from = performance.now();
  hub.send(inputAt(step));
  return (await within(arrived)) - from;
}

/** Plays the video and counts the frames, and the images in them, that reach the hub. */
function startVideo({ change, onAsked, onFrame }: DesktopSession, video: Buffer[]): { frames: number; whole: number } {
  const seen = { frames: 0, whole: 0 };
  let next = 0;
  const show = (): void => void change(video[next++ % video.length] ?? Buffer.alloc(0));
  onFrame(({ instructions }) => {
    seen.frames++;
    if (areasOf(instructions).some(({ width, height }) => width === SCREEN.width && height === SCREEN.height)) seen.whole++;
  });
  onAsked(show);
  show();
  return seen;
}

export const vncTypeWhileBusy: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const video = Array.from({ length: VIDEO_FRAMES }, (_, frame) => rectangle(videoFrame(frame), { x: 0, y: 0, ...SCREEN }));
  const [times, floor]: [number[], number[]] = [[], []];
  let seen = { frames: 0, whole: 0 };
  let seconds = 0;
  const echo = await startEcho();
  try {
    await withDesktop(tree, async (session) => {
      seen = startVideo(session, video);
      await sleep(500);
      const [from, before] = [performance.now(), seen.frames];
      for (let step = 0; step < numberOf(args, "--inputs", 200); step++) {
        times.push(await sendOne(session, step));
        floor.push(await echo.time());
        await sleep(unevenGap(step, 10, 60));
      }
      seconds = (performance.now() - from) / 1000;
      seen.frames -= before;
    });
  } finally {
    echo.stop();
  }
  reportSteps({
    tree,
    metric: "w5-vnc-type-while-busy",
    clock: { start: "just before the hub's side writes `key` or `mouse`", stop: "the message is read at the device" },
    times: { vnc_busy_input: times, harness_floor: floor },
    counts: { update_bytes: video[0]?.length ?? 0, whole_screen_images: seen.whole },
    others: { vnc_busy_frames: `${(seen.frames / seconds).toFixed(2)} fps` },
  });
  return 0;
};
