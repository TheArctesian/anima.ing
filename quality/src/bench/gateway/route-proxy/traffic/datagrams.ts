// W23: a datagram of 200 bytes through a public UDP stream and back: in a flow that is set up, with the default limits, and the first one of
// a new flow, for which the proxy asks the hub for a connection. Then the same with an echo on a UDP port of the harness, without the proxy.
import { createSocket, type Socket } from "node:dgram";
import { once } from "node:events";
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { BenchError } from "../../../hub/runs.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { echo } from "../applications.ts";
import { FIRST_NAME } from "../names.ts";
import { behindProxy, printMetrics } from "../serving.ts";

const DATAGRAM = Buffer.alloc(200, "a datagram ");
const NOT_COUNTED = 200;
const LONGEST_ANSWER_MS = 2000;
const MANY = "10000";
/** New flows come faster here than the default lets them, and all from one address. */
const NO_LIMITS = {
  ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000", ANIMA_ROUTE_PROXY_CONNECTIONS: MANY, ANIMA_ROUTE_PROXY_OPEN_PER_CLIENT: MANY,
  ANIMA_ROUTE_PROXY_OPEN_TOTAL: MANY, ANIMA_ROUTE_PROXY_UDP_FLOWS: MANY, ANIMA_ROUTE_PROXY_UDP_FLOWS_PER_NETWORK: MANY,
  ANIMA_ROUTE_PROXY_UDP_NEW_PER_SECOND: "100000",
};

async function bound(): Promise<Socket> {
  const socket = createSocket("udp4");
  socket.bind(0, "127.0.0.1");
  await once(socket, "listening");
  return socket;
}

async function freeUdpPort(): Promise<number> {
  const socket = await bound();
  const { port } = socket.address();
  socket.close();
  await once(socket, "close");
  return port;
}

/** Sends the datagram to `port`; gives the ms until it is back. */
function roundTrip(socket: Socket, port: number): Promise<number> {
  return new Promise((resolve, reject) => {
    const lost = setTimeout(() => reject(new BenchError(`no datagram came back in ${LONGEST_ANSWER_MS} ms`)), LONGEST_ANSWER_MS);
    socket.once("message", (answer: Buffer) => {
      const ms = performance.now() - from;
      clearTimeout(lost);
      if (answer.equals(DATAGRAM)) resolve(ms);
      else reject(new BenchError("the datagram that came back is not the one sent"));
    });
    const from = performance.now();
    socket.send(DATAGRAM, port, "127.0.0.1");
  });
}

/** Many datagrams from one source; the first ones set the flow up and are not counted. */
async function oneFlow(port: number, count: number): Promise<number[]> {
  const socket = await bound();
  const all: number[] = [];
  for (let at = 0; at < NOT_COUNTED + count; at++) all.push(await roundTrip(socket, port));
  socket.close();
  return all.slice(NOT_COUNTED);
}

/** One datagram from each of `count` sources. All stay open to the end, so that no source gets the port of an earlier one. */
async function newFlows(port: number, count: number): Promise<number[]> {
  const sources = await Promise.all(Array.from({ length: count }, bound));
  const all: number[] = [];
  for (const source of sources) all.push(await roundTrip(source, port));
  for (const source of sources) source.close();
  return all;
}

/** Runs `measure` on the port of a UDP stream, and checks how many connections the proxy asked for. */
async function throughProxy(tree: string, settings: Record<string, string>, { flows, measure }: { flows: number; measure: (port: number) => Promise<number[]> }): Promise<number[]> {
  const port = await freeUdpPort();
  return behindProxy(tree, { names: [], application: echo, streams: [{ name: FIRST_NAME, port }], settings }, async (hub) => {
    const samples = await measure(port);
    if (hub.connects() !== flows) throw new BenchError(`${hub.connects()} connections to the application for ${flows} flows`);
    return samples;
  });
}

export const proxyDatagrams: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const count = numberOf(args, "--datagrams", 2000);
  const flows = numberOf(args, "--flows", 200);
  const known = await throughProxy(tree, {}, { flows: 1, measure: (port) => oneFlow(port, count) });
  const first = await throughProxy(tree, NO_LIMITS, { flows, measure: (port) => newFlows(port, flows) });
  const application = await bound();
  application.on("message", (datagram: Buffer, { port, address }) => application.send(datagram, port, address));
  const direct = await oneFlow(application.address().port, count);
  application.close();
  const path = record({
    metric: "w23-proxy-datagrams",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the datagram is sent", stop: "it is back", where: "harness process, which is the hub, the application and the client; loopback" },
    samples: known,
    counts: { datagram_bytes: DATAGRAM.length, first_median_ms: summarise(first).median, direct_median_ms: summarise(direct).median, new_flows: flows },
  });
  console.log(`w23-proxy-datagrams: ${count} datagrams in one flow, ${flows} new flows -> ${path}`);
  printMetrics({ proxy_datagram: known, proxy_datagram_first: first, proxy_datagram_direct: direct });
  return 0;
};
