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

export interface Opened {
  startedAt: number;
  readyAt: number;
  frames: Frame[];
  bytes: number;
}

/** Opens a session and keeps each frame until the picture is still. */
export function openSession(port: number, protocol: string, values: Record<string, string | number>, view: Size): Promise<Opened> {
  return new Promise((resolve, reject) => {
    const opened: Opened = { startedAt: performance.now(), readyAt: 0, frames: [], bytes: 0 };
    const reader = new InstructionReader();
    let frame: string[][] = [];
    let still: ReturnType<typeof setTimeout> | undefined;
    const socket = connect({ port, host: "127.0.0.1", noDelay: true });
    const finish = (error?: Error): void => {
      clearTimeout(still);
      clearTimeout(tooLong);
      socket.destroy();
      if (error === undefined) resolve(opened);
      else reject(error);
    };
    const tooLong = setTimeout(() => finish(new BenchError(`no still picture in ${LONGEST_WAIT_MS} ms`)), LONGEST_WAIT_MS);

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
      else if (opcode === "ready") opened.readyAt = at;
      else if (opcode === "error" || opcode === "disconnect") finish(new BenchError(`the gateway ended the session: ${args.join(" ")}`));
      else if (opcode === "sync") {
        socket.write(encoded("sync", args[0] ?? ""));
        opened.frames.push({ at, instructions: frame });
        frame = [];
        clearTimeout(still);
        still = setTimeout(finish, QUIET_MS);
      } else frame.push(instruction);
    };

    socket.on("connect", () => socket.write(encoded("select", protocol)));
    socket.on("data", (bytes: Buffer) => {
      const at = performance.now();
      opened.bytes += bytes.length;
      for (const instruction of reader.feed(bytes)) onInstruction(instruction, at);
    });
    socket.on("error", finish);
    socket.on("close", () => finish(new BenchError("the gateway closed the session")));
  });
}
