// The text of a terminal is in a canvas, where no watch of the document sees it: the cells that WebGL is told to draw say when it is on the screen.
import type { Page } from "../engine.ts";
import { STALL_MS, until } from "../watch.ts";

/** xterm.js draws one instance for each cell up to the last character of each line (`GlyphRenderer.ts` of its WebGL addon); `shown` is the first task after the frame that drew exactly the cells that the metric waits for. */
export const DRAWN_WATCH = `(() => {
  const drawn = { cells: null, shown: null, last: 0 };
  const draw = WebGL2RenderingContext.prototype.drawElementsInstanced;
  WebGL2RenderingContext.prototype.drawElementsInstanced = function (mode, count, type, offset, instances) {
    draw.call(this, mode, count, type, offset, instances);
    drawn.last = Math.max(drawn.last, instances);
    if (drawn.cells !== instances) return;
    drawn.cells = null;
    const after = new MessageChannel();
    after.port1.onmessage = () => { drawn.shown = performance.now(); after.port1.close(); };
    after.port2.postMessage(null);
  };
  window.__drawn = drawn;
})();`;

/** From the last `click` or `key` of the page to the frame with that many cells; `act` makes the click or the key. */
export async function untilDrawn(page: Page, cells: number, from: "clicked" | "keyed", act: () => Promise<void>): Promise<number> {
  await page.evaluate(`Object.assign(window.__drawn, { cells: ${cells}, shown: null })`);
  await act();
  await until(page, "window.__drawn.shown !== null", STALL_MS);
  const waited = await page.evaluate<number>(`window.__drawn.shown - window.__bench.${from}`);
  if (!(waited > 0)) throw new Error(`bench: the terminal showed ${cells} cells before it was ${from}`);
  return waited;
}
