// W6: scroll a window of text of 1600 by 900 by three lines, which the device sends again as ZRLE. W7: the whole screen changes to another
// workspace of more than 256 colours; with `--mac` the screen is that of a Mac with three displays, 4104 by 3404 in a view of 1440 by 900,
// and `--stripes` gives it two colours only, as the byte budget in `crates/anima-gateway/tests/it/view.rs` has it.
// Both from the last byte of the device to the `sync` of the frame, and one frame for each change.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import { summarise } from "../../samples.ts";
import { rectangle, type Size } from "../desktop.ts";
import type { Frame } from "../hub-side.ts";
import { drawn } from "../picture.ts";
import { page, stripes, workspace } from "./colours.ts";
import { SCREEN, withDesktop, type DesktopSession, type Place } from "./desktop-session.ts";
import { reportSteps, unevenGap } from "./steps.ts";

const WINDOW = { x: 160, y: 90, width: 1600, height: 900 };
const LINES_IN_A_STEP = 3;
const FURTHEST_STEP = 12;

export interface Changed {
  fromLastByte: number;
  fromFirstByte: number;
  bytes: number;
  frame: Frame;
}

/** Shows `rectangles` as one update, which must give one frame. */
export async function showOne({ hub, change, onFrame, within }: DesktopSession, rectangles: Buffer[], gap: number): Promise<Changed> {
  const frames: Frame[] = [];
  const drawnFrame = new Promise<Frame>((resolve) => {
    onFrame((frame) => {
      frames.push(frame);
      resolve(frame);
    });
  });
  const [from, before] = [performance.now(), hub.bytes()];
  const sent = change(...rectangles);
  const frame = await within(drawnFrame);
  const lastByteAt = await within(sent);
  // Longer than the gateway's least time between two frames: the rest of a change in two frames would come now.
  await sleep(gap);
  if (frames.length !== 1) throw new BenchError(`${frames.length} frames for one change`);
  return { fromLastByte: frame.at - lastByteAt, fromFirstByte: frame.at - from, bytes: hub.bytes() - before, frame };
}

interface Shown {
  tree: string;
  metric: string;
  line: string;
  prepared: Buffer[];
  place?: Place;
}

/** Shows `prepared[at(step)]` for each step, after one step that is not counted. */
async function showAll({ tree, prepared, place }: Shown, steps: number, at: (step: number) => number): Promise<Changed[]> {
  const changes: Changed[] = [];
  await withDesktop(tree, async (session) => {
    for (let step = 0; step <= steps; step++) changes.push(await showOne(session, prepared.slice(at(step), at(step) + 1), unevenGap(step, 40, 90)));
  }, place);
  return changes.slice(1);
}

function report({ tree, metric, line, prepared }: Shown, changes: Changed[], size: Size = SCREEN): void {
  const bytes = summarise(changes.map((change) => change.bytes)).median;
  const picture = drawn([changes.at(-1)?.frame.instructions ?? []], size);
  reportSteps({
    tree,
    metric,
    clock: { start: "the last byte of the device's update has left", stop: "the `sync` of its frame is read" },
    times: { [line]: changes.map(({ fromLastByte }) => fromLastByte), [`${line}_from_first_byte`]: changes.map(({ fromFirstByte }) => fromFirstByte) },
    counts: { update_bytes: prepared[1]?.length ?? 0, bytes_to_hub: bytes, images: picture.images, rectangles: picture.rectangles, covered: picture.covered.toFixed(3) },
    others: { [`${line}_sent`]: `${(bytes / 1000).toFixed(3)} kB` },
  });
}

export const vncScroll: Command = async (root, args) => {
  const prepared = Array.from({ length: FURTHEST_STEP + 1 }, (_, step) => rectangle(page(WINDOW.x, WINDOW.y, step * LINES_IN_A_STEP), WINDOW));
  // Down to the furthest step, then up again.
  const at = (step: number): number => FURTHEST_STEP - Math.abs(FURTHEST_STEP - step % (FURTHEST_STEP * 2));
  const shown = { tree: valueOf(args, "--tree") ?? root, metric: "w6-vnc-scroll", line: "vnc_scroll", prepared };
  report(shown, await showAll(shown, numberOf(args, "--steps", 100), at));
  return 0;
};

export const MAC: Place = { size: { width: 4104, height: 3404 }, view: { width: 1440, height: 900 } };
/** The largest picture of the Mac's screen that fits the view. */
const MAC_PICTURE = { width: 1085, height: 900 };

export const vncWindowChange: Command = async (root, args) => {
  const mac = args.includes("--mac");
  const [size, picture] = mac ? [MAC.size ?? SCREEN, MAC_PICTURE] : [SCREEN, SCREEN];
  const line = mac ? "mac_window_change" : "vnc_window_change";
  const look = args.includes("--stripes") ? stripes : workspace;
  const prepared = [0, 1].map((which) => rectangle(look(which), { x: 0, y: 0, ...size }));
  const shown = { tree: valueOf(args, "--tree") ?? root, metric: `w7-${line.replaceAll("_", "-")}`, line, prepared, place: mac ? MAC : {} };
  const changes = await showAll(shown, numberOf(args, "--steps", 50), (step) => step % 2);
  const covered = drawn([changes.at(-1)?.frame.instructions ?? []], picture).covered;
  if (covered < 1) throw new BenchError(`only ${(covered * 100).toFixed(1)} % of the screen was drawn`);
  report(shown, changes, picture);
  return 0;
};
