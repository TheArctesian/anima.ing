import { readdirSync, readFileSync, readlinkSync } from "node:fs";
import { createServer } from "node:net";
import type { Endpoint } from "./probe.ts";

export function port() {
  return new Promise<number>((resolve, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      server.close(() => {
        if (!address || typeof address === "string") reject(new Error("No loopback port"));
        else resolve(address.port);
      });
    });
  });
}

function sockets(pids: Set<number>) {
  const inodes = new Set<string>();
  for (const pid of pids) {
    const folder = "/proc/" + String(pid) + "/fd/";
    for (const name of readdirSync(folder)) {
      try {
        const inode = /^socket:\[(\d+)\]$/u.exec(readlinkSync(folder + name))?.[1];
        if (inode) inodes.add(inode);
      } catch (error) {
        if (error instanceof Error && "code" in error && error.code === "ENOENT") continue;
        throw error;
      }
    }
  }
  return inodes;
}

export function bound(rows: string[], inodes: Set<string>, expected: number) {
  let found = false;
  for (const row of rows) {
    const fields = row.trim().split(/\s+/u);
    if (fields[3] !== "0A" || !inodes.has(fields[9])) continue;
    const [address, hex] = fields[1].split(":");
    if (address !== "0100007F" || Number.parseInt(hex, 16) !== expected) throw new Error("Unexpected worker listener");
    found = true;
  }
  return found;
}

export function listening(pids: Set<number>, expected: number) {
  const inodes = sockets(pids);
  const rows = ["tcp", "tcp6"].flatMap((table) => readFileSync("/proc/net/" + table, "utf8").split("\n"));
  return bound(rows, inodes, expected);
}

async function status(endpoint: Endpoint, signal: AbortSignal, authorized: boolean) {
  const response = await fetch("http://127.0.0.1:" + String(endpoint.port) + "/v1/models", {
    headers: authorized ? { Authorization: "Bearer " + String(endpoint.key) } : {},
    redirect: "error", signal: AbortSignal.any([signal, AbortSignal.timeout(5000)]),
  });
  await response.body?.cancel();
  return response.status;
}

// A ready endpoint is only permission to start the synthetic check.
export async function ready(endpoint: Endpoint, signal: AbortSignal) {
  const code = await status(endpoint, signal, true);
  if (code === 503) return false;
  if (code !== 200) throw new Error("Worker rejected its model list");
  const refused = await status(endpoint, signal, false);
  if (refused !== 401 && refused !== 403) throw new Error("Worker did not require authentication");
  return true;
}
