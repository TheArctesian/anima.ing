// A stand-in for `anima-link device` in the version gates (U9): a daemon reaches a hub of either
// version through it, as through the link (K8 Section 1). It puts the header that
// `link/hublink/deviceheader.go` writes before each connection, then passes the bytes both ways.
// It reads nothing of what it passes, so it parses no hostile input.
import { chmodSync } from "node:fs";
import { createConnection, createServer, type Server, type Socket } from "node:net";

/** The PROXY protocol header of version 2 for TCP over IPv6: 16 fixed bytes, then 36. */
export const HEADER_LENGTH = 52;
const START = [0x0d, 0x0a, 0x0d, 0x0a, 0x00, 0x0d, 0x0a, 0x51, 0x55, 0x49, 0x54, 0x0a, 0x21, 0x21, 0x00, 0x24];
/** The first 48 bits of each link address (`LINK_DEVICES` of the hub, `link/devices/address.go`). */
const LINK_PREFIX = [0xfd, 0x41, 0x4e, 0x49, 0x4d, 0x41];
const LARGEST_DEVICE = 0xffff;
const LARGEST_PORT = 0xffff;

/** The link address `fd41:4e49:4d41::<device>` of a device of the gate, 1 to 65535. */
export function linkAddress(device: number): Uint8Array {
  if (!Number.isInteger(device) || device < 1 || device > LARGEST_DEVICE) throw new Error(`no device number: ${device}`);
  const address = new Uint8Array(16);
  address.set(LINK_PREFIX);
  address[14] = device >> 8;
  address[15] = device & 0xff;
  return address;
}

/** The header that names `device` as the peer of one connection, from `port`. */
export function linkHeader(device: number, port: number): Uint8Array {
  if (!Number.isInteger(port) || port < 1 || port > LARGEST_PORT) throw new Error(`no port: ${port}`);
  const header = new Uint8Array(HEADER_LENGTH);
  header.set(START);
  header.set(linkAddress(device), 16);
  // The destination address stays `::`; the hub reads only the source.
  header[48] = port >> 8;
  header[49] = port & 0xff;
  return header;
}

export interface StandInLink {
  stop: () => Promise<void>;
}

function joined(daemon: Socket, hub: Socket): void {
  const end = () => {
    daemon.destroy();
    hub.destroy();
  };
  daemon.pipe(hub);
  hub.pipe(daemon);
  daemon.on("error", end).on("close", end);
  hub.on("error", end).on("close", end);
}

/**
 * Listens at `socket` (its folder must be the daemon's own, mode 0700) and sends each connection to
 * the hub socket that `hubSocket` names at the time of the connection, so that the gate can move
 * the daemon from one hub to the next. Undefined: no hub serves now.
 */
export async function startLink(socket: string, device: number, hubSocket: () => string | undefined): Promise<StandInLink> {
  let port = 40000;
  const open = new Set<Socket>();
  const server: Server = createServer((daemon) => {
    open.add(daemon);
    daemon.on("close", () => open.delete(daemon));
    const target = hubSocket();
    // No hub serves between two hubs: the daemon sees a closed connection, as through the link.
    if (target === undefined) {
      daemon.destroy();
      return;
    }
    port = port >= LARGEST_PORT ? 40000 : port + 1;
    const hub = createConnection(target);
    hub.write(linkHeader(device, port));
    open.add(hub);
    hub.on("close", () => open.delete(hub));
    joined(daemon, hub);
  });
  await new Promise<void>((resolve, reject) => {
    server.once("error", reject);
    server.listen(socket, () => {
      resolve();
    });
  });
  chmodSync(socket, 0o600);
  return {
    stop: () =>
      new Promise<void>((resolve) => {
        server.close(() => {
          resolve();
        });
        for (const each of open) each.destroy();
      }),
  };
}
