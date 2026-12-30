// W9: watch a video of 1280 by 720 in a desktop of 1920 by 1080: the time from one frame to the next at the hub, which answers each at once.
// The device has a new picture ready at each request, so the gateway sets the rate. The processor time is that of the session's process.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { BenchError } from "../../hub/runs.ts";
import { processorMs, sleep } from "../../processes.ts";
import { rectangle, type Place, type Size } from "../desktop.ts";
import { areasOf } from "../picture.ts";
import { videoFrame } from "./colours.ts";
import { withDesktop, type DesktopSession } from "./desktop-session.ts";
import { reportSteps } from "./steps.ts";

const FRAMES = 4;
const WINDOW = { x: 320, y: 180, width: 1280, height: 720 };

/** The frames of a video in `area`, made before the clock starts. */
export const videoOf = (area: Place & Size): Buffer[] => Array.from({ length: FRAMES }, (_, frame) => rectangle(videoFrame(frame), area));

/** Shows the next frame of the video each time the gateway asks for a change. */
export function play({ change, onAsked }: DesktopSession, video: Buffer[]): void {
  let next = 0;
  const show = (): void => void change(video[next++ % video.length] ?? Buffer.alloc(0));
  onAsked(show);
  show();
}

export const vncVideo: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const seconds = numberOf(args, "--seconds", 10);
  const video = videoOf(WINDOW);
  const times: number[] = [];
  let [processor, bytes] = [0, 0];
  await withDesktop(tree, async (session) => {
    play(session, video);
    await sleep(500);
    const [processorBefore, bytesBefore] = [processorMs(session.workers()), session.hub.bytes()];
    session.onFrame(({ at, instructions }) => {
      if (areasOf(instructions).some(({ width, height }) => width >= WINDOW.width && height >= WINDOW.height)) times.push(at);
    });
    await sleep(seconds * 1000);
    [processor, bytes] = [processorMs(session.workers()) - processorBefore, session.hub.bytes() - bytesBefore];
  });
  if (times.length < 2) throw new BenchError("the video did not play");
  const gaps = times.slice(1).map((at, before) => at - (times[before] ?? Number.NaN));
  reportSteps({
    tree,
    metric: "w9-vnc-video",
    clock: { start: "the `sync` of a frame with the whole video is read", stop: "that of the next one is read" },
    times: { vnc_video_frame: gaps },
    counts: { update_bytes: video[0]?.length ?? 0, frames: times.length },
    others: {
      vnc_video_rate: `${(1000 * gaps.length / ((times.at(-1) ?? 0) - (times[0] ?? 0))).toFixed(2)} fps`,
      vnc_video_processor: `${(processor / times.length).toFixed(3)} ms`,
      vnc_video_sent: `${(bytes / 1000 / times.length).toFixed(1)} kB`,
    },
  });
  return 0;
};
