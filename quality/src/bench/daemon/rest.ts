// S12: the daemon at rest. An enrolled `anima-daemon run` is left alone for 30 s, then for 120 s the harness reads the voluntary
// context switches and the processor time of each of its threads and counts the hub requests that pass a proxy on its link socket.
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { sleep, pinned, releaseBinary, waitForHub } from "../processes.ts";
import { startHub, stopHub } from "../hub/session.ts";
import { record } from "../run-record.ts";
import { commitOf } from "../count/tree.ts";
import { countByRoute, startCountingProxy, type SeenRequest } from "./counting-proxy.ts";
import { daemonHome, enrolDaemon } from "./enrol.ts";
import { busiestThreads, clockTicksPerSecond, deltaByName, readThreads, type ThreadCounters } from "./proc-stats.ts";

/** The 2 s sampling reading is a function and stays: one timer wake every 2 s. */
const SAMPLING_WAKEUPS_PER_SECOND = 0.5;
const STEP_SECONDS = 10;

export class DaemonExited extends Error {
  constructor(code: number | null, log: string) {
    super(`bench: anima-daemon run ended with exit ${String(code)} before the window closed; see ${log}`);
    this.name = "DaemonExited";
  }
}

const round = (value: number, places = 2): number => Math.round(value * 10 ** places) / 10 ** places;

interface Window {
  perSecond: number[];
  first: ThreadCounters[];
  last: ThreadCounters[];
  from: number;
  to: number;
}

/** The numbers of one window: wakeups, processor time and hub requests, in the unit of the scorecard (pure). */
export function restCounts(window: Window, seen: SeenRequest[], { ticksPerSecond, settle }: { ticksPerSecond: number; settle: number }): Record<string, number | string> {
  const elapsed = (window.to - window.from) / 1000;
  const threads = deltaByName(window.first, window.last);
  const wakeups = threads.reduce((sum, thread) => sum + thread.wakeups, 0);
  const ticks = threads.reduce((sum, thread) => sum + thread.ticks, 0);
  const requests = countByRoute(seen, window.from, window.to);
  const requestTotal = Object.values(requests).reduce((sum, count) => sum + count, 0);
  return {
    wakeups_per_second: round(wakeups / elapsed),
    sampling_wakeups_per_second_estimate: SAMPLING_WAKEUPS_PER_SECOND,
    other_wakeups_per_second_estimate: round(wakeups / elapsed - SAMPLING_WAKEUPS_PER_SECOND),
    processor_ms_per_minute: round(((ticks / ticksPerSecond) * 1000) / (elapsed / 60), 1),
    hub_requests_per_minute: round(requestTotal / (elapsed / 60), 1),
    threads: window.last.length,
    busiest_threads_wakeups_per_second: busiestThreads(window.first, window.last, elapsed, 6).join("; "),
    window_seconds: round(elapsed, 1),
    settle_seconds: settle,
    wakeups_by_thread_name_per_second: JSON.stringify(Object.fromEntries(threads.filter((thread) => thread.wakeups > 0).map((thread) => [thread.name, round(thread.wakeups / elapsed)]))),
    requests_by_route_per_minute: JSON.stringify(Object.fromEntries(Object.entries(requests).map(([route, count]) => [route, round(count / (elapsed / 60), 1)]))),
  };
}

/** Read the counters every `STEP_SECONDS` for `seconds`; each step gives one wakeups-per-second sample. */
async function watch(pid: number, seconds: number, exited: () => boolean, log: string): Promise<Window> {
  const first = readThreads(pid);
  const from = performance.now();
  let previous = first;
  let previousAt = from;
  const perSecond: number[] = [];
  for (let step = 0; step < seconds / STEP_SECONDS; step++) {
    await sleep(STEP_SECONDS * 1000);
    if (exited()) throw new DaemonExited(null, log);
    const now = readThreads(pid);
    const at = performance.now();
    const wakeups = deltaByName(previous, now).reduce((sum, thread) => sum + thread.wakeups, 0);
    perSecond.push(wakeups / ((at - previousAt) / 1000));
    previous = now;
    previousAt = at;
  }
  return { perSecond, first, last: previous, from, to: previousAt };
}

export async function daemonRest(root: string, args: string[]): Promise<number> {
  const tree = valueOf(args, "--tree") ?? root;
  const runs = numberOf(args, "--runs", 3);
  const settle = numberOf(args, "--settle", 30);
  const seconds = numberOf(args, "--window", 120);
  const port = numberOf(args, "--port", 18470);
  const hub = startHub({ tree, fleet: valueOf(args, "--fleet") ?? "fleet_small", port });
  const commit = commitOf(tree, "HEAD");
  const ticksPerSecond = clockTicksPerSecond();
  const socket = join(hub.folder, "link", "link.sock");
  const proxy = await startCountingProxy(socket, hub.origin);
  const home = daemonHome(hub.folder);
  const daemonLog = join(hub.folder, "daemon.log");
  try {
    await waitForHub(hub.origin);
    await enrolDaemon(hub, releaseBinary(tree, "anima-daemon"), home, socket);
    for (let run = 1; run <= runs; run++) {
      let ended = false;
      const child = Bun.spawn(pinned([releaseBinary(tree, "anima-daemon"), "run"]), {
        env: home.environment, stdin: "ignore", stdout: Bun.file(daemonLog), stderr: Bun.file(daemonLog),
      });
      void child.exited.then(() => { ended = true; });
      try {
        await sleep(settle * 1000);
        if (ended) throw new DaemonExited(child.exitCode, daemonLog);
        const window = await watch(child.pid, seconds, () => ended, daemonLog);
        const counts = restCounts(window, proxy.seen, { ticksPerSecond, settle });
        if (proxy.failures.length > 0) throw new Error(`bench: the link proxy failed ${proxy.failures.length} requests: ${proxy.failures[0]}`);
        const path = record({
          metric: "s12-daemon-rest",
          commit,
          unit: "wakeups/s",
          clock: {
            start: `${settle} s after the process start of \`anima-daemon run\` (enrolled, idle)`,
            stop: `${seconds} s later`,
            where: "voluntary_ctxt_switches of /proc/<pid>/task/*/status; utime+stime of /proc/<pid>/task/*/stat; requests counted at a unix-socket proxy",
          },
          samples: window.perSecond,
          counts,
          notes: [
            `run ${run}/${runs}; one sample is the wakeups per second over ${STEP_SECONDS} s; a voluntary switch is a wake that blocks again, not only a timer`,
            "the 2 s sampling is a function and stays; its share (0.5/s) is the estimate from its period, not measured apart",
          ],
        });
        console.log(`s12-daemon-rest run ${run}: ${String(counts["wakeups_per_second"])} wakeups/s, ${String(counts["processor_ms_per_minute"])} ms/min, ${String(counts["hub_requests_per_minute"])} req/min -> ${path}`);
      } finally {
        child.kill("SIGTERM");
        await child.exited;
      }
    }
    return 0;
  } finally {
    proxy.stop();
    await stopHub(hub);
  }
}
