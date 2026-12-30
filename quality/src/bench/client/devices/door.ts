// The way to the hub that the harness can shut: a forward of bytes, so that the page meets a refused connection, as while a hub restarts.
import { connect, createServer, type Socket } from "node:net";
import { wallNow } from "../push.ts";

export interface Door {
  /** Ends each connection and refuses new ones. */
  shut(): Promise<void>;
  /** The time from which a connection is taken again, on the clock of `wallNow`. */
  open(): Promise<number>;
}

/** `port` leads to `hubPort`; it is shut until `open`. */
export function doorTo(port: number, hubPort: number): Door {
  const sockets = new Set<Socket>();
  const server = createServer((page) => {
    const hub = connect(hubPort, "127.0.0.1");
    for (const [one, other] of [[page, hub], [hub, page]] as const) {
      sockets.add(one);
      one.setNoDelay(true);
      one.on("error", () => other.destroy());
      one.on("close", () => {
        sockets.delete(one);
        other.destroy();
      });
      one.pipe(other);
    }
  });
  return {
    open: () => new Promise((resolve, reject) => {
      server.once("error", reject);
      server.listen(port, "127.0.0.1", () => {
        server.off("error", reject);
        resolve(wallNow());
      });
    }),
    shut: () => new Promise((resolve) => {
      server.close(() => resolve());
      for (const socket of sockets) socket.destroy();
    }),
  };
}
