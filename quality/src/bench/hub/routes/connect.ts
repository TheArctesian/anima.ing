// G16: a visitor's connection to a published application, the hub's share: from the request of the route proxy on the socket of the hub until
// the first byte of the application, with 100 published names; then a download through the same way. The application is the harness, on
// `--address A` of this machine, because the hub connects to no loopback address. The hub may connect to no other address.
import { mkdtempSync, rmSync } from "node:fs";
import { createConnection, createServer, type Server } from "node:net";
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { allBut } from "../checks/one-address.ts";
import { processorPerRequest } from "../daemon-routes/cpu.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { connect, exchange } from "./door.ts";
import { doorEnvironment, publish, type Published } from "./published.ts";

const ROUTES = 100;
const COUNTED = 20;
const MB = 1_000_000;
const DOWNLOAD = Buffer.alloc(100 * MB, "x");

/** The application: one byte for a `1`, 100 MB for a `d`. */
function application(address: string): Promise<{ server: Server; port: number }> {
  const server = createServer((socket) => {
    socket.on("error", () => undefined);
    socket.on("data", (asked) => socket.write(asked.toString() === "d" ? DOWNLOAD : "x"));
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, address, () => {
      const at = server.address();
      if (at === null || typeof at === "string") reject(new BenchError("the application has no port"));
      else resolve({ server, port: at.port });
    });
  });
}
interface Visit {
  okMs: number;
  firstByteMs: number;
}
async function visit(path: string, route: Published): Promise<Visit> {
  const { socket, ms, started } = await connect(path, route);
  await exchange(socket, "1", 1);
  const firstByteMs = performance.now() - started;
  socket.destroy();
  return { okMs: ms, firstByteMs };
}
/** The same byte with no hub between: what the harness itself needs for a new connection. */
async function direct(address: string, port: number): Promise<number> {
  const started = performance.now();
  const socket = createConnection(port, address);
  await exchange(socket, "1", 1);
  const ms = performance.now() - started;
  socket.destroy();
  return ms;
}
async function download(path: string, route: Published): Promise<number> {
  const { socket } = await connect(path, route);
  const started = performance.now();
  await exchange(socket, "d", DOWNLOAD.length);
  const seconds = (performance.now() - started) / 1000;
  socket.destroy();
  return DOWNLOAD.length / MB / seconds;
}
export const routeConnect: Command = async (root, args) => {
  const context = benchContext(root, args, 18462);
  const requests = numberOf(args, "--requests", 200);
  const address = valueOf(args, "--address");
  if (address === undefined) throw new Error("bench: g16-route-connect needs --address, an address of this machine that is not loopback");
  const { server, port } = await application(address);
  const folder = mkdtempSync("/tmp/anima-bench-routes-");
  const { env, socket: path } = doorEnvironment(folder);
  try {
    return await eachRun(context, async (hub, run) => {
      await waitForHealth(hub);
      await settle(numberOf(args, "--settle-ms", 2000));
      const routes = publish(hub, ROUTES, { address, port });
      const at = (i: number): Published => routes[(i * 7) % routes.length] ?? { name: "", application: "" };
      for (let i = 0; i < 10; i++) await visit(path, at(i));
      const visits: Visit[] = [];
      const processor = await processorPerRequest(hub, requests, async () => {
        for (let i = 0; i < requests; i++) visits.push(await visit(path, at(i)));
      });
      resetStatements(hub.server, hub.database);
      for (let i = 0; i < COUNTED; i++) await visit(path, at(i));
      const per = perRequest(readStatements(hub.server, hub.database), COUNTED);
      const directs: number[] = [];
      for (let i = 0; i < requests; i++) directs.push(await direct(address, port));
      const alone = summarise(directs).median;
      const speeds: number[] = [];
      for (let i = 0; i < 5; i++) speeds.push(await download(path, at(i)));
      const [first, ok, speed] = [summarise(visits.map((one) => one.firstByteMs)), summarise(visits.map((one) => one.okMs)), summarise(speeds)];
      record({
        metric: "g16-route-connect", commit: context.commit, unit: "ms",
        clock: {
          start: "performance.now() just before the connection to the socket of the hub (ANIMA_ROUTES_SOCKET), as the route proxy makes it",
          stop: "the first byte of the application, which it sends when it is asked for it",
          where: "the harness (bun) is the proxy and the application; one visitor after another, no TLS and no HTTP",
        },
        samples: visits.map((one) => one.firstByteMs),
        counts: {
          run, fleet: context.fleet, routes: ROUTES, requests, ok_p50_ms: ok.median, direct_p50_ms: alone, statements_per_connection: per.statements, rows_per_connection: per.rows,
          cpu_hub_ms: processor, download_mb_per_s: speed.median, top_statements: per.top.join(" || "),
        },
        notes: ["an application has four names", "the download is 100 MB over one connection; the harness sends and receives it, so its own work is inside"],
      });
      console.log(`METRIC RouteConnect.first-byte.p50 ${first.median.toFixed(3)} ms`);
      console.log(`METRIC RouteConnect.first-byte.p95 ${first.p95.toFixed(3)} ms`);
      console.log(`METRIC RouteConnect.ok.p50 ${ok.median.toFixed(3)} ms`);
      console.log(`METRIC RouteConnect.direct.p50 ${alone.toFixed(3)} ms`);
      console.log(`METRIC RouteConnect.statements ${per.statements} count`);
      console.log(`METRIC RouteConnect.cpu.hub ${processor.toFixed(3)} ms`);
      console.log(`METRIC RouteConnect.download ${speed.median.toFixed(1)} MB/s`);
    }, { ...env, ANIMA_PROBE_DENY: allBut(address) });
  } finally {
    server.close();
    rmSync(folder, { recursive: true, force: true });
  }
};
