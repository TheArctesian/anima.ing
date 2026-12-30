// The code that runs inside the page: "painted" is the animation frame after the selector first matched, and the clock is the page's own.
import type { BrowserContext, Page } from "./engine.ts";

/**
 * Installed in each document before its own scripts. `arm(selector)` starts to watch for the selector; the first match
 * is stamped at the next `requestAnimationFrame` (the frame in which the element first exists). `clicked` is the time
 * stamp of the last click event, taken in the capture phase, and `typed` that of the last input event and `keyed` that of the last key. `shown` is taken in
 * the first task after that frame, so the style, layout and paint of the content are inside it. All stamps are `performance.now()`, whose zero is the start
 * of the navigation of the document.
 */
const BOOTSTRAP = `(() => {
  const bench = { painted: null, shown: null, clicked: null, typed: null, keyed: null, found: false, observer: null };
  bench.arm = (selector) => bench.armWhen(() => document.querySelector(selector) !== null);
  bench.armWhen = (matches) => {
    bench.painted = null;
    bench.shown = null;
    bench.found = false;
    if (bench.observer) bench.observer.disconnect();
    const check = () => {
      if (bench.found || !matches()) return;
      bench.found = true;
      requestAnimationFrame(() => {
        bench.painted = performance.now();
        const after = new MessageChannel();
        after.port1.onmessage = () => { bench.shown = performance.now(); after.port1.close(); };
        after.port2.postMessage(null);
      });
    };
    bench.observer = new MutationObserver(check);
    bench.observer.observe(document, { childList: true, subtree: true, attributes: true });
    check();
  };
  document.addEventListener('click', (event) => { bench.clicked = event.timeStamp; }, true);
  document.addEventListener('input', (event) => { bench.typed = event.timeStamp; }, true);
  document.addEventListener('keydown', (event) => { bench.keyed = event.timeStamp; }, true);
  window.__bench = bench;
})();`;

/** The frame recorder: the gaps between animation frames and the long tasks (Chromium only: WebKit has no 'longtask'). */
const FRAME_RECORDER = `(() => {
  const frames = { deltas: [], longTasks: [], running: false, turn: 0, longTaskSupport: true, observer: null };
  frames.start = () => {
    frames.running = true;
    frames.deltas = [];
    frames.longTasks = [];
    frames.longTaskSupport = PerformanceObserver.supportedEntryTypes.includes('longtask');
    if (frames.longTaskSupport) {
      frames.observer = new PerformanceObserver((list) => { for (const entry of list.getEntries()) frames.longTasks.push(entry.duration); });
      frames.observer.observe({ entryTypes: ['longtask'] });
    }
    // A frame of the recording before may still be due: it must not go on beside this one and count each frame twice.
    const turn = ++frames.turn;
    let last = performance.now();
    const tick = (now) => {
      if (!frames.running || frames.turn !== turn) return;
      frames.deltas.push(now - last);
      last = now;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame((now) => { last = now; requestAnimationFrame(tick); });
  };
  frames.stop = () => {
    frames.running = false;
    if (frames.observer) frames.observer.disconnect();
    return { deltas: frames.deltas, longTasks: frames.longTasks, longTaskSupport: frames.longTaskSupport };
  };
  window.__frames = frames;
})();`;

/** From the key to the first task after the next frame: the text of a field is no change of the document that a watch could see. */
export const KEY_WATCH = `(() => {
  const keys = [];
  document.addEventListener('keydown', (event) => {
    requestAnimationFrame(() => {
      const after = new MessageChannel();
      after.port1.onmessage = () => { keys.push(performance.now() - event.timeStamp); after.port1.close(); };
      after.port2.postMessage(null);
    });
  }, true);
  window.__keys = keys;
})();`;

/** Install the watchers in every document of the context; `selector` is armed before the first script when given. */
export async function install(context: BrowserContext, firstSelector?: string): Promise<void> {
  const arm = firstSelector === undefined ? "" : `window.__bench.arm(${JSON.stringify(firstSelector)});`;
  await context.addInitScript(`${BOOTSTRAP}${FRAME_RECORDER}${arm}`);
}

export interface Painted {
  /** `performance.now()` of the frame in which the selector first matched. */
  painted: number;
  /** The same clock in the first task after that frame was laid out and painted. */
  shown: number;
  /** Time stamp of the last input event, or `null`. */
  typed: number | null;
  /** Time stamp of the last key, or `null`. */
  keyed: number | null;
  /** Time stamp of the last click, or `null` when the document had none. */
  clicked: number | null;
}

export async function arm(page: Page, selector: string): Promise<void> {
  await page.evaluate(`window.__bench.arm(${JSON.stringify(selector)})`);
}

/** Watch for a condition, given as the source of a function of the page, in place of a selector. */
export async function armWhen(page: Page, condition: string): Promise<void> {
  await page.evaluate(`window.__bench.armWhen(${condition})`);
}

/** The page did not come to the state that a metric waits for. */
export class Stalled extends Error {}

/** In a timed visit: ten times what the slowest screen of the fleet takes. */
export const STALL_MS = 15_000;
const MOST_STALLS = 3;

export interface Sampled<T> {
  all: T[];
  /** Visits that stalled: the client had its answer and did not show it. They are counted and repeated, and are in no median. */
  stalls: number;
}

/** Repeat a timed visit until `count` of them came to their end. */
export async function sampled<T>(count: number, visit: () => Promise<T>): Promise<Sampled<T>> {
  const all: T[] = [];
  let stalls = 0;
  while (all.length < count) {
    try {
      all.push(await visit());
    } catch (error) {
      if (!(error instanceof Stalled) || ++stalls > MOST_STALLS) throw error;
    }
  }
  return { all, stalls };
}

/**
 * Wait until the expression is true in the page. The hub's CSP forbids `eval`, which `page.waitForFunction` needs, so
 * this polls with `evaluate` (the protocol, not the page, runs it).
 */
export async function until(page: Page, expression: string, timeoutMs = 60_000): Promise<void> {
  const deadline = performance.now() + timeoutMs;
  while (!(await page.evaluate<boolean>(`Boolean(${expression})`))) {
    if (performance.now() > deadline) throw new Stalled(`bench: timed out after ${timeoutMs} ms waiting for ${expression}`);
    await Bun.sleep(5);
  }
}

export async function painted(page: Page, timeoutMs = 60_000): Promise<Painted> {
  await until(page, "window.__bench && window.__bench.shown !== null", timeoutMs);
  return page.evaluate<Painted>("({ painted: window.__bench.painted, shown: window.__bench.shown, typed: window.__bench.typed, keyed: window.__bench.keyed, clicked: window.__bench.clicked })");
}

export interface FrameLog {
  deltas: number[];
  longTasks: number[];
  longTaskSupport: boolean;
}

export async function startFrames(page: Page): Promise<void> {
  await page.evaluate("window.__frames.start()");
}

export async function stopFrames(page: Page): Promise<FrameLog> {
  return page.evaluate<FrameLog>("window.__frames.stop()");
}
