// Starting and waiting for the processes of a measured run: the fast cores, the release binaries, the hub's readiness.
import { join } from "node:path";

/** The fast cores of the Linux machine (5.1 GHz); every timed process is pinned to them there. */
export const FAST_CPUS = "0-3,12-15";

export type Binary = "anima" | "anima-hub" | "anima-daemon" | "anima-database" | "anima-gateway" | "anima-route-proxy";

export function releaseBinary(tree: string, name: Binary): string {
  return join(tree, "target", "release", name);
}

/** The same command line, run on the fast cores. */
export function pinned(argv: string[], cpus: string = FAST_CPUS): string[] {
  return cpus === "" ? argv : ["taskset", "-c", cpus, ...argv];
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export class HubNotReady extends Error {
  constructor(origin: string, waitedMs: number) {
    super(`bench: the hub at ${origin} gave no /health answer in ${waitedMs} ms`);
    this.name = "HubNotReady";
  }
}

/** Poll `/health` until the hub answers; returns the milliseconds it took. */
export async function waitForHub(origin: string, limitMs = 90_000): Promise<number> {
  const started = performance.now();
  while (performance.now() - started < limitMs) {
    try {
      const answer = await fetch(`${origin}/health`);
      if (answer.ok) return performance.now() - started;
    } catch {
      // the port is not open yet: the next poll decides
    }
    await sleep(50);
  }
  throw new HubNotReady(origin, limitMs);
}

/** The milliseconds of a `cputime` of `ps`: `[[dd-]hh:]mm:ss[.cc]` (pure). */
export function cpuTimeMs(text: string): number {
  const [clock = "", days = "0"] = text.trim().split("-").reverse();
  return (clock.split(":").reduce((total, part) => total * 60 + Number(part), 0) + Number(days) * 86_400) * 1000;
}

/** The processor time that these processes used until now. `ps` counts in steps of 10 ms on macOS and of a second on Linux. */
export function processorMs(pids: number[]): number {
  const lines = Bun.spawnSync(["ps", "-o", "cputime=", "-p", pids.join(",")]).stdout.toString().trim().split("\n");
  return lines.reduce((total, line) => total + cpuTimeMs(line), 0);
}
