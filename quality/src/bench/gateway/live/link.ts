// A slow link on loopback: a TCP proxy that holds each piece of bytes until a link of its profile would have carried it. The profiles and
// the sizes are those of crates/anima-gateway/tests/it/lab/slow_link. A byte through it and back gives the link's own round trip.
import { connect, createServer, type AddressInfo, type Server, type Socket } from "node:net";
import { summarise } from "../../samples.ts";

/** The most bytes that leave at once: smaller pieces follow the rate more closely. */
const PIECE = 16 * 1024;
/** The most bytes that the link holds in each direction, as the queue of a router does. */
const MOST_HELD = 256 * 1024;

export interface Profile {
  /** Added in each direction. */
  oneWayMs: number;
  bitsPerSecond?: number;
}

export const ROUND_TRIP_240_MS: Profile = { oneWayMs: 120 };
/** 4 Mbit/s and 20 ms in each direction. */
export const CAPPED: Profile = { oneWayMs: 20, bitsPerSecond: 4_000_000 };

export interface Link {
  port: number;
  stop: () => void;
}

/** The times at which the pieces of one direction arrive (pure): each waits for the one in front of it. */
export class Shaper {
  private freeAt = 0;

  constructor(private readonly profile: Profile) {}

  release(arrival: number, bytes: number): number {
    const { oneWayMs, bitsPerSecond = Infinity } = this.profile;
    this.freeAt = Math.max(arrival, this.freeAt) + bytes * 8000 / bitsPerSecond;
    return this.freeAt + oneWayMs;
  }
}

function carry(from: Socket, to: Socket, profile: Profile): void {
  const shaper = new Shaper(profile);
  const held: { at: number; bytes: Buffer }[] = [];
  let total = 0;
  const release = (): void => {
    for (let next = held[0]; next !== undefined && next.at <= performance.now(); next = held[0]) {
      held.shift();
      total -= next.bytes.length;
      to.write(next.bytes);
    }
    if (total < MOST_HELD) from.resume();
    if (held[0] !== undefined) setTimeout(release, Math.max(0, held[0].at - performance.now()));
  };
  from.on("data", (bytes: Buffer) => {
    const waits = held.length > 0;
    for (let at = 0; at < bytes.length; at += PIECE) {
      const piece = bytes.subarray(at, at + PIECE);
      held.push({ at: shaper.release(performance.now(), piece.length), bytes: piece });
    }
    total += bytes.length;
    if (total >= MOST_HELD) from.pause();
    if (!waits) release();
  });
}

async function listening(server: Server): Promise<number> {
  await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
  return (server.address() as AddressInfo).port;
}

/** A link to `port`; with no profile it is the port itself. */
export async function startLink(port: number, profile?: Profile): Promise<Link> {
  if (profile === undefined) return { port, stop: () => undefined };
  const sockets = new Set<Socket>();
  const server = createServer({ noDelay: true }, (near) => {
    const far = connect({ port, host: "127.0.0.1", noDelay: true });
    for (const socket of [near, far]) {
      sockets.add(socket);
      socket.on("error", () => socket.destroy());
    }
    near.on("close", () => far.destroy());
    far.on("close", () => near.destroy());
    carry(near, far, profile);
    carry(far, near, profile);
  });
  return {
    port: await listening(server),
    stop: () => {
      for (const socket of sockets) socket.destroy();
      server.close();
    },
  };
}

/** The link's own round trip: the median time of a few bytes there and back. */
export async function roundTripOf(profile: Profile): Promise<number> {
  const server = createServer({ noDelay: true }, (socket) => socket.on("data", (bytes: Buffer) => socket.write(bytes)));
  const link = await startLink(await listening(server), profile);
  const socket = connect({ port: link.port, host: "127.0.0.1", noDelay: true });
  const times: number[] = [];
  for (let at = 0; at < 5; at++) {
    const from = performance.now();
    const back = new Promise<void>((resolve) => socket.once("data", () => resolve()));
    socket.write("x");
    await back;
    times.push(performance.now() - from);
  }
  socket.destroy();
  link.stop();
  server.close();
  return summarise(times).median;
}
