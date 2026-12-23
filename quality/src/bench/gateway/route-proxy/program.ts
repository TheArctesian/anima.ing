// The release route proxy as a process of the harness, on a free loopback port. It gets only the environment that is given here.
import { createServer, type AddressInfo } from "node:net";
import { releaseBinary } from "../../processes.ts";
import type { StandInHub } from "./hub.ts";

export interface RouteProxy {
  port: number;
  pid: number;
  startedAt: number;
  stop: () => Promise<void>;
}

/** A port that is free now. The proxy does not say which port it took, so it cannot be given port 0. */
export async function freePort(): Promise<number> {
  const server = createServer();
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  await new Promise<void>((resolve) => server.close(() => resolve()));
  return port;
}

export async function startRouteProxy(tree: string, hub: StandInHub, settings: Record<string, string> = {}): Promise<RouteProxy> {
  const port = await freePort();
  const env = { ANIMA_ROUTE_PROXY_LISTEN: `127.0.0.1:${port}`, ANIMA_ROUTE_PROXY_HUB_SOCKET: hub.socket, ...settings };
  const startedAt = performance.now();
  const proxy = Bun.spawn([releaseBinary(tree, "anima-route-proxy")], { env, stdin: "ignore", stdout: "ignore", stderr: "inherit" });
  const kill = (): void => proxy.kill("SIGKILL");
  process.on("exit", kill);
  return {
    port,
    pid: proxy.pid,
    startedAt,
    stop: async () => {
      process.off("exit", kill);
      proxy.kill();
      await proxy.exited;
    },
  };
}
