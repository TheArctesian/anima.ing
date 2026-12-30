// What the device map drew: the draw calls of each frame of its canvas, seen from outside the application.
import type { Page } from "../../engine.ts";
import { Stalled } from "../../watch.ts";

export interface DrawnFrame {
  /** `performance.now()` after the last draw call of the frame. */
  at: number;
  calls: number;
}

export interface MapLog {
  /** `performance.now()` when the map came into the document. */
  mounted: number | null;
  frames: DrawnFrame[];
}

export const PIN = ".atlas .atlas-anchor";
/** The map has settled when it drew nothing for this long. */
const QUIET_MS = 700;

/** Runs before the scripts of the page; the draw calls of one frame share the time of the document timeline. */
export const MAP_RECORDER = `(() => {
  const log = { mounted: null, frames: [], last: null };
  log.reset = () => { log.mounted = null; log.frames = []; log.last = null; };
  const drew = () => {
    const frame = document.timeline.currentTime;
    if (frame !== log.last) log.frames.push({ at: 0, calls: 0 });
    log.last = frame;
    const current = log.frames[log.frames.length - 1];
    current.calls++;
    current.at = performance.now();
  };
  for (const name of ['drawElements', 'drawArrays']) {
    const draw = WebGL2RenderingContext.prototype[name];
    WebGL2RenderingContext.prototype[name] = function (...args) { draw.apply(this, args); drew(); };
  }
  new MutationObserver(() => {
    if (log.mounted === null && document.querySelector('.atlas-surface')) log.mounted = performance.now();
  }).observe(document, { childList: true, subtree: true });
  window.__map = log;
})();`;

/** The first frame that has as many draw calls as the settled map: land, water and lines are all there (pure). */
export function complete(frames: DrawnFrame[]): DrawnFrame | undefined {
  const settled = frames.at(-1);
  return settled === undefined ? undefined : frames.find((frame) => frame.calls >= settled.calls);
}

/** Wait until the map drew something and then rested, and give what it drew. */
export async function settledMap(page: Page, timeoutMs: number): Promise<MapLog> {
  const deadline = performance.now() + timeoutMs;
  while (!(await page.evaluate<boolean>(`window.__map.frames.length > 0 && performance.now() - window.__map.frames.at(-1).at > ${QUIET_MS}`))) {
    if (performance.now() > deadline) throw new Stalled(`bench: the map did not come to rest in ${timeoutMs} ms`);
    await Bun.sleep(50);
  }
  return page.evaluate<MapLog>("({ mounted: window.__map.mounted, frames: window.__map.frames })");
}
