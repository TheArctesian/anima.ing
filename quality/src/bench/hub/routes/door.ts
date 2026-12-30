// The route proxy's side of the socket of the hub (`crates/route-proxy/src/wire.rs`): one request in a JSON line for each connection.
import { createConnection, type Socket } from "node:net";
import { BenchError } from "../runs.ts";
import type { Published } from "./published.ts";

const LIMIT_MS = 30_000;

export interface Opened {
  socket: Socket;
  /** From just before the connection to the socket of the hub until its answer. */
  ms: number;
  started: number;
}
/** Calls `take` with each part that comes until it gives true; an end or an error of the socket before that is a fault. */
function until(socket: Socket, take: (part: Buffer) => boolean): Promise<void> {
  return new Promise((resolve, reject) => {
    const failed = (): void => { leave(); reject(new BenchError("the hub closed the socket of the routes before its answer was whole")); };
    const late = setTimeout(failed, LIMIT_MS);
    const read = (part: Buffer): void => {
      if (!take(part)) return;
      leave();
      resolve();
    };
    const leave = (): void => {
      clearTimeout(late);
      socket.off("data", read).off("close", failed);
    };
    socket.on("data", read).on("close", failed);
  });
}
function ask(path: string, request: unknown): Socket {
  const socket = createConnection(path);
  socket.on("error", () => undefined);
  socket.write(`${JSON.stringify(request)}\n`);
  return socket;
}
/** The table of the names, as text. */
export async function table(path: string): Promise<{ text: string; ms: number }> {
  const started = performance.now();
  const socket = ask(path, "table");
  const parts: Buffer[] = [];
  await until(socket, (part) => { parts.push(part); return part.at(-1) === 10; });
  const ms = performance.now() - started;
  socket.destroy();
  return { text: Buffer.concat(parts).toString(), ms };
}
/** A connection to the application of `route`; the application must stay silent until it is asked. */
export async function connect(path: string, { name, application }: Published): Promise<Opened> {
  const started = performance.now();
  const socket = ask(path, { connect: { application, name } });
  let answer = "";
  await until(socket, (part) => { answer += part.toString(); return answer.endsWith("\n"); });
  const ms = performance.now() - started;
  if (answer !== "ok\n") throw new BenchError(`the hub answered ${answer.trim()} for ${name}`);
  return { socket, ms, started };
}
/** Sends `word` to the application and waits for `bytes` bytes of it. */
export async function exchange(socket: Socket, word: string, bytes: number): Promise<void> {
  let got = 0;
  const whole = until(socket, (part) => { got += part.length; return got >= bytes; });
  socket.write(word);
  await whole;
  if (got !== bytes) throw new BenchError(`${got} bytes came, not ${bytes}`);
}
