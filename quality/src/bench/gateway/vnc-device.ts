// A stand-in VNC device on a loopback port (RFB 3.8, RFC 6143). It signs in with a VNC password, or by Apple's method (security type 30)
// as a Mac's Screen Sharing does, and answers the request for the whole screen with one prepared update.
import { createDecipheriv, createDiffieHellman, createHash, getDiffieHellman, type DiffieHellman } from "node:crypto";
import { createServer, type AddressInfo, type Socket } from "node:net";
import { BenchError } from "../hub/runs.ts";
import type { Size } from "./desktop.ts";

export type SignIn = { method: "password"; refuses?: boolean } | { method: "apple"; keyBytes: number };

/** The account of the harness, for this device only. */
export const ACCOUNT = { username: "bench", password: "bench-pw" };

const REASON = "Authentication failed";
const REFUSAL = Buffer.concat([Buffer.from([0, 0, 0, 1, 0, 0, 0, REASON.length]), Buffer.from(REASON)]);

/** What the device did in one session, with its times. */
export interface Served {
  connectedAt: number;
  /** The gateway answered the device's challenge. */
  answeredAt: number;
  /** The gateway asked for the whole screen, and the update began to leave. */
  askedAt: number;
  /** Sends bytes to the gateway; `sent` is called when the last one has left the process. */
  write: (bytes: Buffer, sent?: () => void) => void;
  /** The gateway's answer to Apple's challenge, checked after the clock has stopped. */
  appleAnswer?: Buffer;
}

export interface Device {
  port: number;
  sessions: Served[];
  /** Fails when the gateway did not send the account by Apple's method. */
  checkAccount: (served: Served) => void;
  stop: () => void;
}

/** Reads whole pieces from a socket. */
class Pieces {
  private unread: Buffer = Buffer.alloc(0);
  private waiting: { count: number; give: (bytes: Buffer) => void } | null = null;

  constructor(socket: Socket) {
    socket.on("data", (bytes: Buffer) => {
      this.unread = Buffer.concat([this.unread, bytes]);
      this.serve();
    });
  }

  take(count: number): Promise<Buffer> {
    return new Promise((give) => {
      this.waiting = { count, give };
      this.serve();
    });
  }

  private serve(): void {
    if (this.waiting === null || this.unread.length < this.waiting.count) return;
    const { count, give } = this.waiting;
    this.waiting = null;
    const taken = this.unread.subarray(0, count);
    this.unread = this.unread.subarray(count);
    give(taken);
  }
}

/** A message of the gateway after the sign-in: its type (RFC 6143 Section 7.5), the fixed part that follows, and the text of a `ClientCutText`. */
export type OnMessage = (type: number, body: Buffer, served: Served, text: Buffer) => void;

/** The bytes after the type of each message of the gateway, but for the variable parts. */
const BODY: Record<number, number> = { 0: 19, 2: 3, 3: 9, 4: 7, 5: 5, 6: 7, 150: 9, 248: 8 };

/** The prime of 1024 bits, the length that macOS uses (RFC 2409 Section 6.2); bun does not name this group. */
const PRIME_1024 = [
  "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404dd",
  "ef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a637ed6b0bff5cb6f406b7ed",
  "ee386bfb5a899fa5ae9f24117c4b1fe649286651ece65381ffffffffffffffff",
].join("");

const padded = (bytes: Buffer, length: number): Buffer => Buffer.concat([Buffer.alloc(length - bytes.length), bytes]);

/** The device's half of Apple's Diffie-Hellman exchange, on a standard prime of the length asked for. */
function exchangeOf(keyBytes: number): { keys: DiffieHellman; challenge: Buffer } {
  if (keyBytes !== 128 && keyBytes !== 512) throw new BenchError(`--key-bytes is 128 or 512, not ${keyBytes}`);
  const prime = keyBytes === 128 ? Buffer.from(PRIME_1024, "hex") : getDiffieHellman("modp16").getPrime();
  const keys = createDiffieHellman(prime, 2);
  keys.generateKeys();
  const head = Buffer.from([0, 2, keyBytes >> 8, keyBytes & 0xff]);
  return { keys, challenge: Buffer.concat([head, prime, padded(keys.getPublicKey(), keyBytes)]) };
}

function accountIn(answer: Buffer, keys: DiffieHellman, keyBytes: number): string {
  const secret = padded(keys.computeSecret(answer.subarray(128)), keyBytes);
  const cipher = createDecipheriv("aes-128-ecb", createHash("md5").update(secret).digest(), null).setAutoPadding(false);
  const fields = Buffer.concat([cipher.update(answer.subarray(0, 128)), cipher.final()]);
  const text = (from: number): string => fields.toString("latin1", from, fields.indexOf(0, from));
  return `${text(0)}:${text(64)}`;
}

export async function startDevice(signIn: SignIn, size: Size, screen: Buffer, onMessage?: OnMessage): Promise<Device> {
  const sessions: Served[] = [];
  const apple = signIn.method === "apple" ? { ...exchangeOf(signIn.keyBytes), keyBytes: signIn.keyBytes } : null;
  const sockets = new Set<Socket>();

  const signedIn = async (socket: Socket, pieces: Pieces, served: Served): Promise<void> => {
    socket.write(apple === null ? "RFB 003.008\n" : "RFB 003.889\n");
    await pieces.take(12);
    socket.write(Buffer.from([1, apple === null ? 2 : 30]));
    await pieces.take(1);
    socket.write(apple === null ? Buffer.alloc(16, 7) : apple.challenge);
    const answer = await pieces.take(apple === null ? 16 : 128 + apple.keyBytes);
    served.answeredAt = performance.now();
    if (apple !== null) served.appleAnswer = answer;
    // A refusal is the last thing that this device sends (RFC 6143 Section 7.1.3).
    socket.write(signIn.method === "password" && signIn.refuses === true ? REFUSAL : Buffer.alloc(4));
    await pieces.take(1);
    const init = Buffer.alloc(24);
    init.writeUInt16BE(size.width, 0);
    init.writeUInt16BE(size.height, 2);
    socket.write(init);
  };

  const serve = async (socket: Socket): Promise<void> => {
    const served: Served = { connectedAt: performance.now(), answeredAt: 0, askedAt: 0, write: (bytes, sent) => socket.write(bytes, sent) };
    sessions.push(served);
    const pieces = new Pieces(socket);
    await signedIn(socket, pieces, served);
    for (;;) {
      const type = (await pieces.take(1))[0] ?? -1;
      const length = BODY[type];
      if (length === undefined) throw new BenchError(`the gateway sent the device a message of type ${type}`);
      const body = await pieces.take(length);
      if (type === 2) await pieces.take(body.readUInt16BE(1) * 4);
      const text = type === 6 ? await pieces.take(body.readUInt32BE(3)) : Buffer.alloc(0);
      if (type === 248) await pieces.take(body[7] ?? 0);
      if (type === 3 && body[0] === 0) {
        served.askedAt = performance.now();
        socket.write(screen);
      }
      onMessage?.(type, body, served, text);
    }
  };

  const server = createServer({ noDelay: true }, (socket) => {
    sockets.add(socket);
    socket.on("error", () => socket.destroy());
    void serve(socket);
  });
  await new Promise<void>((listening) => server.listen(0, "127.0.0.1", listening));
  return {
    port: (server.address() as AddressInfo).port,
    sessions,
    checkAccount: ({ appleAnswer }) => {
      if (apple === null) return;
      const account = appleAnswer === undefined ? "nothing" : accountIn(appleAnswer, apple.keys, apple.keyBytes);
      if (account !== `${ACCOUNT.username}:${ACCOUNT.password}`) throw new BenchError("the gateway did not send the account by Apple's method");
    },
    stop: () => {
      for (const socket of sockets) socket.destroy();
      server.close();
    },
  };
}
