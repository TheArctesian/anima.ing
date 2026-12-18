// The programs that the version gates start (U9): short commands, programs that serve, and waits.
import { closeSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync } from "node:fs";
import { createServer } from "node:net";

export interface Outcome {
  code: number;
  stdout: string;
  stderr: string;
}

export interface RunOptions {
  env: Record<string, string>;
  /** Given on standard input and never written anywhere else: a password or an enrolment code. */
  stdin?: string;
  cwd?: string;
}

/** Reads both pipes while it waits, so that a full pipe cannot stall the child. */
export async function run(argv: string[], options: RunOptions): Promise<Outcome> {
  const child = Bun.spawn(argv, {
    env: options.env,
    cwd: options.cwd,
    stdin: options.stdin === undefined ? "ignore" : Buffer.from(options.stdin),
    stdout: "pipe",
    stderr: "pipe",
  });
  const [stdout, stderr] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  return { code: child.exitCode ?? 1, stdout, stderr };
}

export interface Serving {
  /** The exit code, when the program ended. */
  ended: () => number | undefined;
  /** Sends SIGTERM and waits for the end; SIGKILL after `limitMs`. */
  stop: (limitMs?: number) => Promise<number>;
  log: string;
}

/** Each program that serves now, so that the end of the gate stops each one, also after a failure. */
const SERVING = new Set<Serving>();

/** Starts a program that serves; its two outputs go to `log`, which holds no secret (LOG-007). */
export function serve(argv: string[], env: Record<string, string>, log: string): Serving {
  const out = openSync(log, "a", 0o600);
  const child = Bun.spawn(argv, { env, stdin: "ignore", stdout: out, stderr: out });
  closeSync(out);
  let code: number | undefined;
  const serving: Serving = {
    ended: () => code,
    log,
    stop: async (limitMs = 15_000) => {
      if (code !== undefined) return code;
      child.kill("SIGTERM");
      const timer = setTimeout(() => {
        child.kill("SIGKILL");
      }, limitMs);
      const exit = await child.exited;
      clearTimeout(timer);
      return exit;
    },
  };
  SERVING.add(serving);
  void child.exited.then((exit) => {
    code = exit;
    SERVING.delete(serving);
  });
  return serving;
}

/** Stops each program that `serve` started and that still runs. */
export async function stopEach(): Promise<void> {
  await Promise.all([...SERVING].map((serving) => serving.stop()));
}

/** The command line of process `pid`, or "" when it ended. */
function commandLine(pid: string): string {
  try {
    return readFileSync(`/proc/${pid}/cmdline`, "utf8");
  } catch {
    return "";
  }
}

/**
 * Ends each process whose command line names `folder`: a daemon starts a holder of its threads that
 * outlives it. Linux only (/proc); the gates run on Linux.
 */
export function endProcessesOf(folder: string): void {
  if (!existsSync("/proc")) return;
  for (const name of readdirSync("/proc")) {
    if (!/^[0-9]+$/.test(name) || Number(name) === process.pid) continue;
    if (commandLine(name).includes(folder)) {
      try {
        process.kill(Number(name), "SIGTERM");
      } catch {
        // It ended in between.
      }
    }
  }
}

/** The last lines of a log, for the message of a failed gate. */
export function tail(log: string, lines = 30): string {
  if (!existsSync(log)) return `(no log at ${log})`;
  return readFileSync(log, "utf8").split("\n").slice(-lines).join("\n");
}

export function privateFolder(path: string): string {
  mkdirSync(path, { recursive: true, mode: 0o700 });
  return path;
}

/** A free loopback port; the hub binds it at once after. */
export async function freePort(): Promise<number> {
  const server = createServer();
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const address = server.address();
  await new Promise<void>((resolve) => server.close(() => resolve()));
  if (address === null || typeof address === "string") throw new Error("no loopback port");
  return address.port;
}

export interface Clock {
  now: () => number;
  sleep: (ms: number) => Promise<void>;
}

export const SYSTEM_CLOCK: Clock = { now: () => Date.now(), sleep: (ms) => Bun.sleep(ms) };

/** Asks `probe` until it gives a value; fails with `what` after `limitMs` (CQ-021: the clock is a parameter). */
export async function until<T>(what: string, limitMs: number, probe: () => Promise<T | undefined>, clock: Clock = SYSTEM_CLOCK): Promise<T> {
  const end = clock.now() + limitMs;
  for (;;) {
    const value = await probe();
    if (value !== undefined) return value;
    if (clock.now() >= end) throw new Error(`${what}: not within ${limitMs / 1000} s`);
    await clock.sleep(250);
  }
}
