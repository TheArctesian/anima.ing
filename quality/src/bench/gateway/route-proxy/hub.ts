// A stand-in hub for the route proxy on a Unix socket, as `crates/route-proxy/src/wire.rs` describes it, and the application behind it on a
// loopback port. Like the hub, it joins each `connect` to a new connection to the application.
import { mkdtempSync, rmSync } from "node:fs";
import { connect, createServer, type AddressInfo, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BenchError } from "../../hub/runs.ts";
import type { Certified } from "./certificates.ts";

const APPLICATION = "00000000-0000-7000-8000-000000000001";

export interface StandInHub {
  socket: string;
  /** The port of the application, for the same request without the proxy. */
  applicationPort: number;
  /** Settles when the proxy has been given its first table. */
  tableGiven: Promise<void>;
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

/** Serves `names`; `answer` is what the application writes to each request, after which it closes. */
export async function startHub(names: Certified[], answer: Buffer): Promise<StandInHub> {
  const sockets = new Set<Socket>();
  const keep = (socket: Socket): void => {
    sockets.add(socket);
    socket.on("error", () => socket.destroy());
    socket.on("close", () => sockets.delete(socket));
  };
  const application = createServer({ noDelay: true }, (socket) => {
    keep(socket);
    let head = "";
    socket.on("data", (bytes: Buffer) => {
      head += bytes.toString("latin1");
      if (head.includes("\r\n\r\n")) socket.end(answer);
    });
  });
  await listening(application, 0);
  const applicationPort = (application.address() as AddressInfo).port;

  const table = `${JSON.stringify({ names: names.map(({ name, chain, key }) => ({ name, application: APPLICATION, chain_pem: chain, key_pem: key })) })}\n`;
  let connects = 0;
  const { promise: tableGiven, resolve: given } = Promise.withResolvers<undefined>();
  const hub = createServer((socket) => {
    keep(socket);
    requestOf(socket, (request) => {
      if (request === "table") socket.end(table, () => given(undefined));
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
    connects: () => connects,
    stop: () => {
      hub.close();
      application.close();
      for (const open of sockets) open.destroy();
      rmSync(folder, { recursive: true, force: true });
    },
  };
}
