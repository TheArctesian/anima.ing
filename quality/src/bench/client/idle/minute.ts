// The work of a page that nobody touches: the processor time of its own process, its timers and frames, and what it asks of the hub.
import { fineProcessorMs } from "../../cpu-clock.ts";
import type { BrowserName, Page } from "../engine.ts";
import type { Traffic } from "../traffic.ts";

/** The process of a page in the list of `ps`, and in the services of a browser of `launchctl`. */
const PAGE_PROCESS: Record<BrowserName, RegExp> = { webkit: /WebKitWebProcess/u, chromium: /--type=renderer/u };
const PAGE_SERVICE = /^\s*(\d+)\s.*\scom\.apple\.WebKit\.WebContent\./gmu;

interface Process {
  pid: number;
  parent: number;
  command: string;
}

const output = (argv: string[]): string => Bun.spawnSync(argv, { stderr: "ignore" }).stdout.toString();

/** What this process started, and what those started (pure). */
export function below(all: Process[], root: number): Process[] {
  return all.filter((one) => one.parent === root).flatMap((one) => [one, ...below(all, one.pid)]);
}

/** The processes of the pages of a `launchctl print` of a browser: on macOS launchd is their parent, not the browser (pure). */
export const servedPages = (printed: string): number[] => [...printed.matchAll(PAGE_SERVICE)].map(([, pid]) => Number(pid)).filter((pid) => pid > 0);

/** The processes of the pages of the browser of this harness, and of no other browser of the computer. */
export function pageProcesses(browser: BrowserName): Set<number> {
  const all = output(["ps", "-axww", "-o", "pid=,ppid=,command="]).trim().split("\n").map((line): Process => {
    const [pid, parent, ...command] = line.trim().split(/\s+/u);
    return { pid: Number(pid), parent: Number(parent), command: command.join(" ") };
  });
  const own = below(all, process.pid);
  if (browser === "webkit" && process.platform === "darwin") return new Set(own.flatMap(({ pid }) => servedPages(output(["launchctl", "print", `pid/${pid}`]))));
  return new Set(own.filter(({ command }) => PAGE_PROCESS[browser].test(command)).map(({ pid }) => pid));
}

/** Runs before the scripts of the page: counts its timers and frames, and lets the harness say that the window is hidden. */
export const COUNT_WAKES = `(() => {
  const wakes = { timers: 0, frames: 0 };
  window.__wakes = wakes;
  for (const [name, count] of [['setTimeout', 'timers'], ['setInterval', 'timers'], ['requestAnimationFrame', 'frames']]) {
    const real = window[name].bind(window);
    window[name] = (run, ...rest) => real(typeof run === 'function' ? (...given) => { wakes[count]++; return run(...given); } : run, ...rest);
  }
  let hidden = false;
  Object.defineProperty(document, 'hidden', { configurable: true, get: () => hidden });
  Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => (hidden ? 'hidden' : 'visible') });
  window.__hide = (now) => { hidden = now; document.dispatchEvent(new Event('visibilitychange', { bubbles: true })); };
})();`;

export interface Rest {
  /** Each number is for a minute. */
  cpuMs: number;
  counts: Record<string, number>;
}

/** Watches the page for `windowMs` and scales what it did to a minute. */
export async function minuteOf(page: Page, traffic: Traffic, pid: number, windowMs: number): Promise<Rest> {
  await page.evaluate("Object.assign(window.__wakes, { timers: 0, frames: 0 })");
  traffic.reset();
  const [started, before] = [performance.now(), fineProcessorMs(pid)];
  await Bun.sleep(windowMs);
  const cpuMs = fineProcessorMs(pid) - before;
  const scale = 60_000 / (performance.now() - started);
  const wakes = await page.evaluate<Record<string, number>>("({ ...window.__wakes })");
  const seen = { ...wakes, requests: traffic.exchanges.length, socket_frames_in: traffic.socket.framesIn };
  return { cpuMs: cpuMs * scale, counts: Object.fromEntries(Object.entries(seen).map(([name, value]) => [name, Math.round(value * scale)])) };
}

/** The one process that came with the page. */
export function processOf(before: Set<number>, browser: BrowserName): number {
  const [pid, ...more] = [...pageProcesses(browser)].filter((one) => !before.has(one));
  if (pid === undefined || more.length > 0) throw new Error(`bench: ${more.length + (pid === undefined ? 0 : 1)} new page processes, not one`);
  return pid;
}
