// W22: messages of 100 bytes over an open WebSocket of a public name, each given back by the application; and a message that is answered
// with two in a row, where a socket that waits to fill a packet holds the second. Each is followed by the same one to the application itself.
import { connect as connectPlain, type Socket } from "node:net";
import { connect as connectTls } from "node:tls";
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { BenchError } from "../../../hub/runs.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { ASKS_FOR_TWO, liveEcho, MESSAGE_BYTES } from "../applications.ts";
import { behindProxy, onePublicName, printMetrics } from "../serving.ts";

const NOT_COUNTED = 200;
const ONE = Buffer.alloc(MESSAGE_BYTES, "a message ");
const TWO = Buffer.alloc(MESSAGE_BYTES, ASKS_FOR_TWO);

/** Writes `bytes` and gives the ms until `whole` says that the answer is complete. */
export function exchange(socket: Socket, bytes: string | Buffer, whole: (answer: Buffer) => boolean): Promise<number> {
  return new Promise((resolve, reject) => {
    let answer = Buffer.alloc(0);
    const onClose = (): void => reject(new BenchError(`the connection closed after ${answer.length} bytes of an answer`));
    const onData = (more: Buffer): void => {
      answer = Buffer.concat([answer, more]);
      if (!whole(answer)) return;
      const ms = performance.now() - from;
      socket.off("data", onData);
      socket.off("close", onClose);
      resolve(ms);
    };
    socket.on("data", onData);
    socket.on("close", onClose);
    const from = performance.now();
    socket.write(bytes);
  });
}

/** Asks for a WebSocket on `socket` when it is `open`, and gives it back when the application has taken the upgrade. */
export async function upgraded(socket: Socket, open: "connect" | "secureConnect", name: string): Promise<Socket> {
  await new Promise<void>((resolve, reject) => {
    socket.once(open, () => resolve());
    socket.once("error", reject);
  });
  const head = `GET /live HTTP/1.1\r\nhost: ${name}\r\nupgrade: websocket\r\nconnection: upgrade\r\nsec-websocket-version: 13\r\nsec-websocket-key: YW5pbWEgYmVuY2ggMDAwMA==\r\n\r\n`;
  await exchange(socket, head, (answer) => {
    const text = answer.toString("latin1");
    if (!"HTTP/1.1 101 ".startsWith(text.slice(0, 13))) throw new BenchError(`no upgrade: ${text.slice(0, 60)}`);
    return text.endsWith("\r\n\r\n");
  });
  return socket;
}

/** The ms of each of `count` exchanges of `message`, over the proxy and then directly. */
async function rounds([proxied, direct]: [Socket, Socket], message: Buffer, { count, answers }: { count: number; answers: number }): Promise<[number[], number[]]> {
  const wanted = Buffer.concat(Array<Buffer>(answers).fill(message));
  const whole = (answer: Buffer): boolean => {
    if (answer.length < wanted.length) return false;
    if (!answer.equals(wanted)) throw new BenchError("the answer is not the message");
    return true;
  };
  const [over, straight]: [number[], number[]] = [[], []];
  for (let at = 0; at < count; at++) {
    over.push(await exchange(proxied, message, whole));
    straight.push(await exchange(direct, message, whole));
  }
  return [over, straight];
}

export const proxyLiveConnection: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const messages = numberOf(args, "--messages", 2000);
  const pairs = numberOf(args, "--pairs", 300);
  const visited = onePublicName();
  await behindProxy(tree, { names: [visited], application: liveEcho }, async (hub, proxy) => {
    const secure = connectTls({ port: proxy.port, host: "127.0.0.1", servername: visited.name, secureContext: visited.context, ALPNProtocols: ["http/1.1"] });
    const plain = connectPlain({ port: hub.applicationPort, host: "127.0.0.1", noDelay: true });
    const sockets: [Socket, Socket] = await Promise.all([upgraded(secure, "secureConnect", visited.name), upgraded(plain, "connect", visited.name)]);
    await rounds(sockets, ONE, { count: NOT_COUNTED, answers: 1 });
    const [one, oneDirect] = await rounds(sockets, ONE, { count: messages, answers: 1 });
    const [two, twoDirect] = await rounds(sockets, TWO, { count: pairs, answers: 2 });
    for (const socket of sockets) socket.destroy();
    if (hub.connects() !== 1) throw new BenchError(`${hub.connects()} connections to the application, not 1`);
    const path = record({
      metric: "w22-proxy-live-connection",
      commit: commitOf(tree, "HEAD"),
      unit: "ms",
      clock: { start: "just before the message is written", stop: "the last byte of its answer is read", where: "harness process, which is the hub, the application and the client; loopback" },
      samples: one,
      counts: { message_bytes: MESSAGE_BYTES, direct_median_ms: summarise(oneDirect).median, two_median_ms: summarise(two).median, two_direct_median_ms: summarise(twoDirect).median },
    });
    console.log(`w22-proxy-live-connection: ${messages} messages and ${pairs} pairs -> ${path}`);
    const added = one.map((ms, at) => ms - (oneDirect[at] ?? 0));
    const twoAdded = two.map((ms, at) => ms - (twoDirect[at] ?? 0));
    printMetrics({ proxy_message: one, proxy_message_added: added, proxy_message_direct: oneDirect, proxy_two: two, proxy_two_added: twoAdded, proxy_two_direct: twoDirect });
  });
  return 0;
};
