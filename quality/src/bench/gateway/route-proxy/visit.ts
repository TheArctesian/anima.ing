// One visit of a client to a public name: a new connection with a full TLS handshake, one GET, and the whole answer. The TLS client of bun
// does not resume a session of TLS 1.3, so a resumed handshake is not here.
import { connect as connectPlain, type Socket } from "node:net";
import { connect as connectTls, createSecureContext, type SecureContext, type TLSSocket } from "node:tls";
import { BenchError } from "../../hub/runs.ts";
import type { Certified } from "./certificates.ts";

export interface Visit {
  /** From just before the connection to the last byte of the answer. */
  ms: number;
  /** From the same start to the end of the TLS handshake. */
  handshakeMs: number;
}

export interface Visited extends Certified {
  /** Trusts the certificate of this name only. */
  context: SecureContext;
}

export const trusting = (certified: Certified): Visited => ({ ...certified, context: createSecureContext({ ca: certified.chain }) });

/** The connection closed before the whole answer; `received` is what came. */
export class ClosedEarly extends BenchError {
  constructor(readonly received: string, of: number) {
    super(`the connection closed after ${received.length} of ${of} bytes: ${received.slice(0, 60)}`);
  }
}

/** The answer of a small page: a head and `bytes` of body. */
export function pageOf(bytes: number): Buffer {
  const head = `HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: ${bytes}\r\nconnection: close\r\n\r\n`;
  return Buffer.concat([Buffer.from(head), Buffer.alloc(bytes, "anima ")]);
}

/** Writes the GET on `socket` when it is `open`, and settles at the last byte of `answer`. */
function get(socket: Socket, open: "connect" | "secureConnect", name: string, answer: Buffer): Promise<{ openAt: number; endAt: number }> {
  return new Promise((resolve, reject) => {
    const parts: Buffer[] = [];
    let [received, openAt] = [0, 0];
    socket.on(open, () => {
      openAt = performance.now();
      socket.write(`GET /page HTTP/1.1\r\nhost: ${name}\r\nuser-agent: bench\r\naccept: */*\r\n\r\n`);
    });
    socket.on("data", (bytes: Buffer) => {
      parts.push(bytes);
      received += bytes.length;
      if (received < answer.length) return;
      const endAt = performance.now();
      if (Buffer.concat(parts).equals(answer)) resolve({ openAt, endAt });
      else reject(new BenchError("the answer is not that of the application"));
    });
    socket.on("error", reject);
    socket.on("close", () => {
      reject(new ClosedEarly(Buffer.concat(parts).toString("latin1"), answer.length));
    });
  });
}

export async function visit(port: number, { name, context }: Visited, answer: Buffer): Promise<Visit> {
  const startedAt = performance.now();
  const socket: TLSSocket = connectTls({
    port, host: "127.0.0.1", servername: name, secureContext: context, ALPNProtocols: ["http/1.1"],
  });
  try {
    const { openAt, endAt } = await get(socket, "secureConnect", name, answer);
    return { ms: endAt - startedAt, handshakeMs: openAt - startedAt };
  } finally {
    socket.destroy();
  }
}

/** The same request to the application itself, without TLS; gives its ms. */
export async function visitDirectly(port: number, name: string, answer: Buffer): Promise<number> {
  const startedAt = performance.now();
  const socket = connectPlain({ port, host: "127.0.0.1", noDelay: true });
  try {
    return (await get(socket, "connect", name, answer)).endAt - startedAt;
  } finally {
    socket.destroy();
  }
}
