// What the openings of a VNC and of an RDP desktop share: one session until its first whole picture, the checks of that picture, and
// the report of several openings.
import { commitOf } from "../count/tree.ts";
import { BenchError } from "../hub/runs.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import type { Size } from "./desktop.ts";
import { openSession } from "./hub-side.ts";
import { drawn, type Drawn } from "./picture.ts";

export interface Opening {
  startedAt: number;
  /** The `sync` of the frame that completes the first whole picture. */
  pictureAt: number;
  /** The gateway's `ready`: the worker process has started and has read the handshake. */
  readyMs: number;
  frames: number;
  bytes: number;
  picture: Drawn;
}

/** The size of the picture that the gateway sends: its last `size` for the screen. */
function pictureSize(frames: string[][][]): Size {
  const size = frames.flat().findLast(([opcode, layer]) => opcode === "size" && layer === "0");
  if (size === undefined) throw new BenchError("the gateway sent no size");
  return { width: Number(size[2]), height: Number(size[3]) };
}

/** Opens a desktop of `device`, its port and the account on it; fails unless the frames draw the whole screen. */
export async function openDesktop(gatewayPort: number, protocol: string, device: { port: number } & Record<string, string | number>, view: Size): Promise<Opening> {
  const opened = await openSession({ port: gatewayPort, protocol, values: { hostname: "127.0.0.1", ...device }, view });
  const last = opened.frames.findLast(({ instructions }) => instructions.some(([opcode]) => opcode === "img" || opcode === "rect"));
  if (last === undefined) throw new BenchError("the session drew nothing");
  const frames = opened.frames.map(({ instructions }) => instructions);
  const picture = drawn(frames, pictureSize(frames));
  if (picture.covered < 1) throw new BenchError(`only ${(picture.covered * 100).toFixed(1)} % of the screen was drawn`);
  return {
    startedAt: opened.startedAt,
    pictureAt: last.at,
    readyMs: opened.readyAt - opened.startedAt,
    frames: opened.frames.length,
    bytes: opened.bytes,
    picture,
  };
}

export interface Report {
  tree: string;
  metric: string;
  /** The name of the `METRIC` line: `vnc_open` or `rdp_open`. */
  line: string;
  openings: Opening[];
  /** Other times of the same openings, by the end of their `METRIC` name. */
  parts: Record<string, number[]>;
  counts: Record<string, string | number>;
  where: string;
}

export function report({ tree, metric, line, openings, parts, counts, where }: Report): void {
  const totals = openings.map(({ startedAt, pictureAt }) => pictureAt - startedAt);
  const last = openings.at(-1);
  const path = record({
    metric,
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the hub's side connects to the gateway", stop: "the `sync` of the last frame of the first whole picture is read", where },
    samples: totals,
    counts: { ...counts, bytes_to_hub: last?.bytes ?? 0, frames: last?.frames ?? 0, images: last?.picture.images ?? 0, rectangles: last?.picture.rectangles ?? 0 },
    notes: ["left out: the hub, the client's drawing and a real network", "the device's own work for its sign-in is in the time"],
  });
  console.log(`${metric}: ${openings.length} opens, ${last?.frames} frames, ${last?.bytes} bytes, ${JSON.stringify(last?.picture)} -> ${path}`);
  const median = (values: number[]): string => summarise(values).median.toFixed(3);
  console.log(`METRIC ${line} ${median(totals)} ms`);
  console.log(`METRIC ${line}_ready ${median(openings.map(({ readyMs }) => readyMs))} ms`);
  for (const [name, values] of Object.entries(parts)) console.log(`METRIC ${line}_${name} ${median(values)} ms`);
}
