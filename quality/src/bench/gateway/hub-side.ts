// The hub's side of one session with the gateway: the handshake as `crates/guac-protocol/src/handshake.rs` sends it, then the frames,
// each answered at once with its `sync`.
import { connect } from "node:net";
import { BenchError } from "../hub/runs.ts";
import type { Size } from "./desktop.ts";
import { encoded, InstructionReader } from "./guacamole.ts";

const LONGEST_WAIT_MS = 30_000;
/** The device sends one update only, so no frame for this long is the end of the picture. */
const QUIET_MS = 400;

export interface Frame {
  at: number;
  instructions: string[][];
}

/** What a session tells the harness. */
export interface Listener {
  onReady?: (at: number) => void;
  onFrame: (frame: Frame) => void;
  /** Each instruction after the handshake but `sync`, as it comes. */
  onInstruction?: (instruction: string[], at: number) => void;
  /** The gateway's `error`, with its status; without this it is an end like the others. */
  onError?: (status: number, at: number) => void;
  /** The session ended before the harness closed it. */
  onEnd: (error: Error) => void;
}

export interface HubSide {
  bytes: () => number;
  send: (instructions: string) => void;
  close: () => void;
}

export interface Asked {
  port: number;
  protocol: string;
  /** The values of `connect`, by the names that the gateway asks for. */
  values: Record<string, string | number>;
  view: Size;
}

export interface Opened {
  startedAt: number;
  readyAt: number;
  frames: Frame[];
  bytes: number;
}

/** Starts a session, answers each `sync` at once and gives each frame to `listener`. */
export function joinSession({ port, protocol, values, view }: Asked, listener: Listener): HubSide {
  const reader = new InstructionReader();
  let frame: string[][] = [];
  let received = 0;
  const socket = connect({ port, host: "127.0.0.1", noDelay: true });
  const connectWith = (names: string[]): string => {
    const [version = "", ...rest] = names;
    return [
      encoded("size", view.width, view.height, 96), encoded("audio"), encoded("video"),
      encoded("image", "image/png", "image/jpeg", "image/webp"), encoded("timezone", "UTC"), encoded("name", "bench"),
      encoded("connect", version, ...rest.map((name) => values[name] ?? "")),
    ].join("");
  };
  const onInstruction = (instruction: string[], at: number): void => {
    const [opcode = "", ...args] = instruction;
    if (opcode === "args") socket.write(connectWith(args));
    else if (opcode === "ready") listener.onReady?.(at);
    else if (opcode === "error" && listener.onError !== undefined) listener.onError(Number(args[1]), at);
    else if (opcode === "error" || opcode === "disconnect") listener.onEnd(new BenchError(`the gateway ended the session: ${args.join(" ")}`));
    else if (opcode === "sync") {
      socket.write(encoded("sync", args[0] ?? ""));
      const instructions = frame;
      frame = [];
      listener.onFrame({ at, instructions });
    } else {
      frame.push(instruction);
      listener.onInstruction?.(instruction, at);
    }
  };
  const onClose = (): void => listener.onEnd(new BenchError("the gateway closed the session"));

  socket.on("connect", () => socket.write(encoded("select", protocol)));
  socket.on("data", (bytes: Buffer) => {
    const at = performance.now();
    received += bytes.length;
    for (const instruction of reader.feed(bytes)) onInstruction(instruction, at);
  });
  socket.on("error", listener.onEnd);
  socket.on("close", onClose);
  return {
    bytes: () => received,
    send: (instructions) => socket.write(instructions),
    close: () => {
      socket.off("close", onClose);
      socket.destroy();
    },
  };
}

/** Opens a session and keeps each frame until the picture is still. */
export function openSession(asked: Asked): Promise<Opened> {
  return new Promise((resolve, reject) => {
    const opened: Opened = { startedAt: performance.now(), readyAt: 0, frames: [], bytes: 0 };
    let still: ReturnType<typeof setTimeout> | undefined;
    const finish = (error?: Error): void => {
      clearTimeout(still);
      clearTimeout(tooLong);
      opened.bytes = side.bytes();
      side.close();
      if (error === undefined) resolve(opened);
      else reject(error);
    };
    const tooLong = setTimeout(() => finish(new BenchError(`no still picture in ${LONGEST_WAIT_MS} ms`)), LONGEST_WAIT_MS);
    const side = joinSession(asked, {
      onReady: (at) => (opened.readyAt = at),
      onFrame: (frame) => {
        opened.frames.push(frame);
        clearTimeout(still);
        still = setTimeout(finish, QUIET_MS);
      },
      onEnd: finish,
    });
  });
}
