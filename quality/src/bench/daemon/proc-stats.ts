// What /proc says about the threads of one process: voluntary context switches (one for each wakeup that blocks again) and processor time.
import { readdirSync, readFileSync } from "node:fs";

export interface ThreadCounters {
  tid: number;
  name: string;
  /** Voluntary context switches since the thread began. */
  voluntary: number;
  /** utime + stime in clock ticks. */
  ticks: number;
}

/** `Name:` and `voluntary_ctxt_switches:` of /proc/<pid>/task/<tid>/status (pure). */
export function parseStatus(text: string): { name: string; voluntary: number } {
  const field = (label: string): string => new RegExp(`^${label}:\\s*(.*)$`, "m").exec(text)?.[1]?.trim() ?? "";
  return { name: field("Name"), voluntary: Number(field("voluntary_ctxt_switches")) };
}

/** utime + stime of a /proc stat line; the name in parentheses may hold spaces and parentheses, so read after the last `)` (pure). */
export function parseStat(text: string): number {
  const fields = text.slice(text.lastIndexOf(")") + 2).split(" ");
  // after the name: state is field 3, utime and stime are fields 14 and 15 (1-based)
  return Number(fields[11]) + Number(fields[12]);
}

export function readThreads(pid: number): ThreadCounters[] {
  const base = `/proc/${pid}/task`;
  const threads: ThreadCounters[] = [];
  for (const entry of readdirSync(base)) {
    try {
      const status = parseStatus(readFileSync(`${base}/${entry}/status`, "utf8"));
      threads.push({ tid: Number(entry), name: status.name, voluntary: status.voluntary, ticks: parseStat(readFileSync(`${base}/${entry}/stat`, "utf8")) });
    } catch {
      // the thread ended between the listing and the read: it has no counters left to compare
    }
  }
  return threads;
}

export interface ThreadDelta {
  name: string;
  wakeups: number;
  ticks: number;
}

/** Per thread name, the change from `before` to `after`; a thread that began in between counts from zero (pure). */
export function deltaByName(before: ThreadCounters[], after: ThreadCounters[]): ThreadDelta[] {
  const earlier = new Map(before.map((thread) => [thread.tid, thread]));
  const byName = new Map<string, ThreadDelta>();
  for (const thread of after) {
    const base = earlier.get(thread.tid);
    const entry = byName.get(thread.name) ?? { name: thread.name, wakeups: 0, ticks: 0 };
    entry.wakeups += thread.voluntary - (base?.voluntary ?? 0);
    entry.ticks += thread.ticks - (base?.ticks ?? 0);
    byName.set(thread.name, entry);
  }
  return [...byName.values()].sort((a, b) => b.wakeups - a.wakeups);
}

/** The busiest threads of the window, as `name#tid: wakeups per second` (pure). */
export function busiestThreads(before: ThreadCounters[], after: ThreadCounters[], seconds: number, limit: number): string[] {
  const earlier = new Map(before.map((thread) => [thread.tid, thread.voluntary]));
  return after
    .map((thread) => ({ thread, wakeups: thread.voluntary - (earlier.get(thread.tid) ?? 0) }))
    .sort((a, b) => b.wakeups - a.wakeups)
    .slice(0, limit)
    .map(({ thread, wakeups }) => `${thread.name}#${thread.tid}: ${(Math.round((wakeups / seconds) * 10) / 10).toString()}`);
}

export function clockTicksPerSecond(): number {
  const done = Bun.spawnSync(["getconf", "CLK_TCK"]);
  return Number(done.stdout.toString().trim()) || 100;
}
