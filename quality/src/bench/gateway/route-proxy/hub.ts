// A stand-in hub for the route proxy on a Unix socket, as `crates/route-proxy/src/wire.rs` describes it, and the application behind it on a
// loopback port. Like the hub, it joins each `connect` to a new connection to the application.
import { mkdtempSync, rmSync } from "node:fs";
import { connect, createServer, type AddressInfo, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BenchError } from "../../hub/runs.ts";
import type { Application } from "./applications.ts";
import type { Certified } from "./certificates.ts";

const APPLICATION_ID = "00000000-0000-7000-8000-000000000001";

/** A UDP stream of the table: the proxy listens on `port`, and its datagrams go to the application as frames. */
export interface UdpStream {
  name: string;
  port: number;
}

export interface StandInHub {
  socket: string;
  /** The port of the application, for the same request without the proxy. */
  applicationPort: number;
  /** Settles when the proxy has been given its first table. */
  tableGiven: Promise<void>;
  /** Settles when the proxy has been given its table once more. */
  nextTable: () => Promise<void>;
  /** How many times the proxy has been given its table. */
  tablesGiven: () => number;
  /** Gives these names from the next read of the table. */
  serve: (names: Certified[]) => void;
  /** The connections to the application that the proxy asked for. */
  connects: () => number;
  stop: () => void;
}

function listening(server: Server, place: string | number): Promise<void> {
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    if (typeof place === "string") server.listen(place, resolve);
    else server.listen(place, "127.0.0.1", resolve);
  });
}

/** Reads the one line of the proxy's request; what follows it stays in the socket. */
function requestOf(socket: Socket, take: (request: unknown) => void): void {
  let line = Buffer.alloc(0);
  const onData = (bytes: Buffer): void => {
    line = Buffer.concat([line, bytes]);
    const end = line.indexOf(10);
    if (end === -1) return;
    socket.pause();
    socket.off("data", onData);
    if (end + 1 < line.length) socket.unshift(line.subarray(end + 1));
    take(JSON.parse(line.toString("utf8", 0, end)));
  };
  socket.on("data", onData);
}

const tableOf = (names: Certified[], streams: UdpStream[]): string => `${JSON.stringify({
  names: names.map(({ name, chain, key }) => ({ name, application: APPLICATION_ID, chain_pem: chain, key_pem: key })),
  streams: streams.map(({ name, port }) => ({ name, application: APPLICATION_ID, transport: "udp", listen_port: port, reach: "public" })),
})}\n`;

/** Serves `names` and `streams`, all of them with `application` behind them. */
export async function startHub(names: Certified[], application: Application, streams: UdpStream[] = []): Promise<StandInHub> {
  const sockets = new Set<Socket>();
  const keep = (socket: Socket): void => {
    sockets.add(socket);
    socket.on("error", () => socket.destroy());
    socket.on("close", () => sockets.delete(socket));
  };
  const serving = createServer({ noDelay: true }, (socket) => {
    keep(socket);
    application(socket);
  });
  await listening(serving, 0);
  const applicationPort = (serving.address() as AddressInfo).port;

  let table = tableOf(names, streams);
  let [connects, tables] = [0, 0];
  let reading = Promise.withResolvers<undefined>();
  const tableGiven = reading.promise;
  const given = (): void => {
    tables += 1;
    reading.resolve(undefined);
    reading = Promise.withResolvers<undefined>();
  };
  const hub = createServer((socket) => {
    keep(socket);
    requestOf(socket, (request) => {
      if (request === "table") socket.end(table, given);
      else if (typeof request === "object" && request !== null && "count" in request) socket.end();
      else if (typeof request === "object" && request !== null && "connect" in request) {
        connects += 1;
        const toApplication = connect({ port: applicationPort, host: "127.0.0.1", noDelay: true });
        keep(toApplication);
        toApplication.on("connect", () => {
          socket.write("ok\n");
          socket.pipe(toApplication);
          toApplication.pipe(socket);
        });
      } else throw new BenchError(`the proxy asked the hub for ${JSON.stringify(request)}`);
    });
  });
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-hub-"));
  const socket = join(folder, "hub.sock");
  await listening(hub, socket);
  return {
    socket,
    applicationPort,
    tableGiven,
    nextTable: () => reading.promise,
    tablesGiven: () => tables,
    serve: (changed) => {
      table = tableOf(changed, streams);
    },
    connects: () => connects,
    stop: () => {
      hub.close();
      serving.close();
      for (const open of sockets) open.destroy();
      rmSync(folder, { recursive: true, force: true });
    },
  };
}
