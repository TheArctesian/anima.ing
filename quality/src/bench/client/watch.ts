// The code that runs inside the page: "painted" is the animation frame after the selector first matched, and the clock is the page's own.
import type { BrowserContext, Page } from "./engine.ts";

/**
 * Installed in each document before its own scripts. `arm(selector)` starts to watch for the selector; the first match
 * is stamped at the next `requestAnimationFrame` (the frame in which the element first exists). `clicked` is the time
 * stamp of the last click event, taken in the capture phase. All stamps are `performance.now()`, whose zero is the start
 * of the navigation of the document.
 */
const BOOTSTRAP = `(() => {
  const bench = { painted: null, clicked: null, found: false, observer: null };
  bench.arm = (selector) => {
    bench.painted = null;
    bench.found = false;
    if (bench.observer) bench.observer.disconnect();
    const check = () => {
      if (bench.found || !document.querySelector(selector)) return;
      bench.found = true;
      requestAnimationFrame(() => { bench.painted = performance.now(); });
    };
    bench.observer = new MutationObserver(check);
    bench.observer.observe(document, { childList: true, subtree: true, attributes: true });
    check();
  };
  document.addEventListener('click', (event) => { bench.clicked = event.timeStamp; }, true);
  window.__bench = bench;
})();`;

/** The frame recorder: the gaps between animation frames and the long tasks (Chromium only: WebKit has no 'longtask'). */
const FRAME_RECORDER = `(() => {
  const frames = { deltas: [], longTasks: [], running: false, longTaskSupport: true, observer: null };
  frames.start = () => {
    frames.running = true;
    try {
      frames.observer = new PerformanceObserver((list) => { for (const entry of list.getEntries()) frames.longTasks.push(entry.duration); });
      frames.observer.observe({ entryTypes: ['longtask'] });
    } catch { frames.longTaskSupport = false; }
    let last = performance.now();
    const tick = (now) => {
      if (!frames.running) return;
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

/** Install the watchers in every document of the context; `selector` is armed before the first script when given. */
export async function install(context: BrowserContext, firstSelector?: string): Promise<void> {
  const arm = firstSelector === undefined ? "" : `window.__bench.arm(${JSON.stringify(firstSelector)});`;
  await context.addInitScript(`${BOOTSTRAP}${FRAME_RECORDER}${arm}`);
}

export interface Painted {
  /** `performance.now()` of the frame in which the selector first matched. */
  painted: number;
  /** Time stamp of the last click, or `null` when the document had none. */
  clicked: number | null;
}

export async function arm(page: Page, selector: string): Promise<void> {
  await page.evaluate(`window.__bench.arm(${JSON.stringify(selector)})`);
}

/**
 * Wait until the expression is true in the page. The hub's CSP forbids `eval`, which `page.waitForFunction` needs, so
 * this polls with `evaluate` (the protocol, not the page, runs it).
 */
export async function until(page: Page, expression: string, timeoutMs = 60_000): Promise<void> {
  const deadline = performance.now() + timeoutMs;
  while (!(await page.evaluate<boolean>(`Boolean(${expression})`))) {
    if (performance.now() > deadline) throw new Error(`bench: timed out after ${timeoutMs} ms waiting for ${expression}`);
    await Bun.sleep(5);
  }
}

export async function painted(page: Page, timeoutMs = 60_000): Promise<Painted> {
  await until(page, "window.__bench && window.__bench.painted !== null", timeoutMs);
  return page.evaluate<Painted>("({ painted: window.__bench.painted, clicked: window.__bench.clicked })");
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
