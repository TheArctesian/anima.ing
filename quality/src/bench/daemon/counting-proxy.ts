// The hub's link socket for a daemon: a unix-socket proxy to the hub that counts each request that passes.
// The daemon refuses a plain-http hub and a port in an https origin, so it reaches a local hub only as `unix:/abs/link.sock`.
import { chmodSync, mkdirSync, rmSync } from "node:fs";
import { createServer, type IncomingMessage } from "node:http";
import { dirname } from "node:path";

export interface SeenRequest {
  /** `performance.now()` when the request arrived. */
  at: number;
  method: string;
  path: string;
}

export interface CountingProxy {
  seen: SeenRequest[];
  /** Requests that the proxy could not forward; a run with any is not a measurement of the daemon. */
  failures: string[];
  stop: () => void;
}

const DROPPED_REQUEST_HEADERS = new Set(["host", "content-length", "connection", "accept-encoding"]);
const DROPPED_ANSWER_HEADERS = new Set(["content-encoding", "content-length", "transfer-encoding", "connection"]);

/** The request path without its query, so that requests group by route. */
export function routeOf(path: string): string {
  return path.split("?")[0] ?? path;
}

/** Requests per route (pure). */
export function countByRoute(seen: SeenRequest[], from: number, to: number): Record<string, number> {
  const counts: Record<string, number> = {};
  for (const request of seen) {
    if (request.at < from || request.at >= to) continue;
    const key = `${request.method} ${routeOf(request.path)}`;
    counts[key] = (counts[key] ?? 0) + 1;
  }
  return counts;
}

async function readBody(request: IncomingMessage): Promise<Buffer> {
  const chunks: Buffer[] = [];
  for await (const chunk of request) chunks.push(chunk as Buffer);
  return Buffer.concat(chunks);
}

export async function startCountingProxy(socketPath: string, upstream: string): Promise<CountingProxy> {
  mkdirSync(dirname(socketPath), { recursive: true, mode: 0o700 });
  rmSync(socketPath, { force: true });
  const seen: SeenRequest[] = [];
  const failures: string[] = [];
  const server = createServer((request, response) => {
    const path = request.url ?? "/";
    const method = request.method ?? "GET";
    seen.push({ at: performance.now(), method, path });
    void (async () => {
      const headers = new Headers();
      for (const [name, value] of Object.entries(request.headers)) {
        if (!DROPPED_REQUEST_HEADERS.has(name) && typeof value === "string") headers.set(name, value);
      }
      headers.set("accept-encoding", "identity");
      const sent = method === "GET" || method === "HEAD" ? undefined : await readBody(request);
      const answer = await fetch(upstream + path, { method, headers, body: sent });
      const out = Object.fromEntries([...answer.headers].filter(([name]) => !DROPPED_ANSWER_HEADERS.has(name)));
      response.writeHead(answer.status, out);
      response.end(Buffer.from(await answer.arrayBuffer()));
    })().catch((error: unknown) => {
      failures.push(`${method} ${routeOf(path)}: ${String(error)}`);
      response.destroy();
    });
  });
  // a long poll to the hub holds a request for about 25 s: no timeout of the proxy may cut it
  server.requestTimeout = 0;
  server.headersTimeout = 0;
  server.timeout = 0;
  await new Promise<void>((resolve) => server.listen(socketPath, resolve));
  chmodSync(socketPath, 0o600);
  return { seen, failures, stop: () => { server.close(); server.closeAllConnections(); } };
}
