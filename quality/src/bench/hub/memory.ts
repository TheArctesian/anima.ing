// G3: the resident memory of the hub at rest after the start, after 20 reads of the Devices screen and after 40.
import { readFileSync } from "node:fs";
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { record } from "../run-record.ts";
import { documentOf } from "./documents/frozen.ts";
import { DEVICES_VARIABLES } from "./operations.ts";
import { benchContext, eachRun, problemOf, settle, waitForHealth, BenchError } from "./runs.ts";
import { graphql } from "./session.ts";

export interface ProcessMemory {
  vmRssKiB: number;
  /** The most so far; only Linux tells it. */
  vmHwmKiB?: number;
}
/** VmRSS and VmHWM out of the text of /proc/<pid>/status (pure). */
export function parseMemory(status: string): ProcessMemory {
  const field = (name: string): number => {
    const match = new RegExp(`^${name}:\\s+(\\d+) kB`, "m").exec(status);
    if (match?.[1] === undefined) throw new BenchError(`no ${name} in /proc status`);
    return Number(match[1]);
  };
  return { vmRssKiB: field("VmRSS"), vmHwmKiB: field("VmHWM") };
}
/** On macOS `ps` gives the resident set, also in KiB. */
export function memoryOf(pid: number): ProcessMemory {
  if (process.platform === "linux") return parseMemory(readFileSync(`/proc/${pid}/status`, "utf8"));
  const vmRssKiB = Number(Bun.spawnSync(["ps", "-o", "rss=", "-p", String(pid)]).stdout.toString().trim());
  if (!(vmRssKiB > 0)) throw new BenchError(`ps gave no memory for process ${pid}`);
  return { vmRssKiB };
}
export const hubMemory: Command = async (root, args) => {
  const context = benchContext(root, args, 18447);
  const reads = numberOf(args, "--reads", 20);
  const restMs = numberOf(args, "--rest-ms", 5000);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(restMs);
    const readDevices = async (): Promise<ProcessMemory> => {
      for (let i = 0; i < reads; i++) {
        const problem = problemOf(await graphql(hub, documentOf("Devices"), DEVICES_VARIABLES));
        if (problem !== null) throw new BenchError(`Devices read failed: ${problem}`);
      }
      return memoryOf(hub.process.pid);
    };
    const rest = memoryOf(hub.process.pid);
    const phases = [["rest", rest, 0], ["after-reads", await readDevices(), reads], ["after-more-reads", await readDevices(), 2 * reads]] as const;
    const clock = { start: "after /health answered and the hub rested", stop: "the read of /proc/<pid>/status, or of ps on macOS", where: "the hub process, resident set in KiB" };
    for (const [name, memory, done] of phases) {
      record({
        metric: `g3-hub-memory.${name}`, commit: context.commit, unit: "KiB", clock, samples: [memory.vmRssKiB],
        counts: { run, fleet: context.fleet, ...(memory.vmHwmKiB === undefined ? {} : { vm_hwm_kib: memory.vmHwmKiB }), rss_growth_kib: memory.vmRssKiB - rest.vmRssKiB, rest_ms: restMs, reads: done },
      });
      console.log(`METRIC HubMemory.${name} ${(memory.vmRssKiB / 1024).toFixed(1)} MB`);
    }
  });
};
