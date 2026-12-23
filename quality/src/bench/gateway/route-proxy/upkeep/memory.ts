// W27: the resident memory of the route proxy with 100 names: 10 s after its start, with 1,000 open WebSockets that each gave one message
// back, and after they closed. The caps for each route and each client are raised, because one client opens them all.
import type { Socket } from "node:net";
import { connect } from "node:tls";
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { memoryOf } from "../../../hub/memory.ts";
import { BenchError } from "../../../hub/runs.ts";
import { sleep } from "../../../processes.ts";
import { record } from "../../../run-record.ts";
import { liveEcho, MESSAGE_BYTES } from "../applications.ts";
import { certify } from "../certificates.ts";
import { publicNames } from "../names.ts";
import { behindProxy } from "../serving.ts";
import { exchange, upgraded } from "../traffic/live-connection.ts";
import { trusting, type Visited } from "../visit.ts";

const NAMES = 100;
const START_REST_MS = 10_000;
const REST_MS = 2000;
const OPENING_AT_A_TIME = 20;
const RAISED = {
  ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000", ANIMA_ROUTE_PROXY_CONNECTIONS: "10000",
  ANIMA_ROUTE_PROXY_OPEN_TOTAL: "10000", ANIMA_ROUTE_PROXY_OPEN_PER_CLIENT: "10000",
};
const MESSAGE = Buffer.alloc(MESSAGE_BYTES, "a message ");

async function openOne(port: number, { name, context }: Visited): Promise<Socket> {
  const socket = await upgraded(connect({ port, host: "127.0.0.1", servername: name, secureContext: context, ALPNProtocols: ["http/1.1"] }), "secureConnect", name);
  await exchange(socket, MESSAGE, (answer) => answer.equals(MESSAGE));
  return socket;
}

async function openAll(port: number, visited: Visited[], count: number): Promise<Socket[]> {
  const open: Socket[] = [];
  for (let from = 0; from < count; from += OPENING_AT_A_TIME) {
    const some = Array.from({ length: Math.min(OPENING_AT_A_TIME, count - from) }, (_, at) => visited[(from + at) % visited.length]);
    open.push(...await Promise.all(some.map((name) => {
      if (name === undefined) throw new BenchError("no name to visit");
      return openOne(port, name);
    })));
  }
  return open;
}

export const proxyMemory: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const connections = numberOf(args, "--connections", 1000);
  const names = certify(publicNames(NAMES));
  const [start, open, closed] = await behindProxy(tree, { names, application: liveEcho, settings: RAISED }, async (hub, { pid, port }) => {
    const read = (): number => memoryOf(pid).vmRssKiB;
    await sleep(START_REST_MS);
    const atStart = read();
    const sockets = await openAll(port, names.map(trusting), connections);
    await sleep(REST_MS);
    const whileOpen = read();
    if (hub.connects() !== connections || sockets.some((socket) => socket.destroyed)) throw new BenchError(`not ${connections} connections are open`);
    for (const socket of sockets) socket.destroy();
    await sleep(REST_MS);
    return [atStart, whileOpen, read()] as const;
  });
  const path = record({
    metric: "w27-proxy-memory",
    commit: commitOf(tree, "HEAD"),
    unit: "KiB",
    clock: { start: `${START_REST_MS} ms after the start`, stop: `${REST_MS} ms after the last connection closed`, where: "the proxy process, resident set in KiB with the pages of the program" },
    samples: [open],
    counts: { names: NAMES, connections, at_start_kib: start, after_closed_kib: closed },
  });
  const mb = (kib: number): string => `${(kib / 1024).toFixed(2)} MB`;
  console.log(`w27-proxy-memory: ${start} ${open} ${closed} KiB at the start, with ${connections} connections and after them -> ${path}`);
  console.log(`METRIC proxy_memory ${mb(open)}\nMETRIC proxy_memory_start ${mb(start)}\nMETRIC proxy_memory_closed ${mb(closed)}`);
  console.log(`METRIC proxy_memory_each ${((open - start) / connections).toFixed(2)} KiB`);
  return 0;
};
