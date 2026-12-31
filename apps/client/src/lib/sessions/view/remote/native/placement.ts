import type { Area } from '$lib/desktop/remote-display/remote-display';

/** How far apart the points are at which the page is asked what lies over the pane: less than the smallest button. */
const STEP_PX = 24;

function areaOf(box: DOMRect): Area {
  return { x: box.x, y: box.y, width: box.width, height: box.height };
}

function isIn(box: DOMRect, x: number, y: number): boolean {
  return x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;
}

/** The largest part around `hit` that lies over the pane at the point: a whole menu, not one line of it. */
function cover(hit: Element, pane: Element, x: number, y: number): DOMRect {
  let box = hit.getBoundingClientRect();
  for (let part = hit.parentElement; part !== null && !part.contains(pane); part = part.parentElement) {
    const around = part.getBoundingClientRect();
    if (isIn(around, x, y)) box = around;
  }
  return box;
}

/** The areas of `pane` that a menu, a prompt or a notice of the page covers; the native picture leaves them free. */
export function coveredAreas(pane: Element, page: Pick<Document, 'elementFromPoint'> = document): Area[] {
  const box = pane.getBoundingClientRect();
  const covers: DOMRect[] = [];
  for (let y = box.top + STEP_PX / 2; y < box.bottom; y += STEP_PX) {
    for (let x = box.left + STEP_PX / 2; x < box.right; x += STEP_PX) {
      if (covers.some((area) => isIn(area, x, y))) continue;
      const hit = page.elementFromPoint(x, y);
      if (hit !== null && !pane.contains(hit) && !hit.contains(pane)) covers.push(cover(hit, pane, x, y));
    }
  }
  return covers.map(areaOf);
}

/** The place of `pane` on the screen; `undefined` while it is not shown. */
export function paneArea(pane: Element): Area | undefined {
  const box = pane.getBoundingClientRect();
  return box.width > 0 && box.height > 0 ? areaOf(box) : undefined;
}

/** How long the page is read each frame after a change, for a menu that opens with motion. */
const SETTLE_MS = 600;

/** Calls `place` with the place of `pane` and what covers it, first now and then at each change of the page. */
export function followPlace(pane: Element, place: (frame: Area | undefined, holes: readonly Area[]) => void): () => void {
  let last = '';
  let until = 0;
  let frame = 0;
  const read = () => {
    const area = paneArea(pane);
    const holes = area === undefined ? [] : coveredAreas(pane);
    const now = JSON.stringify([area, holes]);
    if (now !== last) {
      last = now;
      place(area, holes);
    }
    frame = performance.now() < until ? requestAnimationFrame(read) : 0;
  };
  const changed = () => {
    until = performance.now() + SETTLE_MS;
    if (frame === 0) frame = requestAnimationFrame(read);
  };
  const sizes = new ResizeObserver(changed);
  sizes.observe(pane);
  const page = new MutationObserver(changed);
  page.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class', 'style', 'hidden', 'open'] });
  window.addEventListener('resize', changed);
  read();
  return () => {
    cancelAnimationFrame(frame);
    sizes.disconnect();
    page.disconnect();
    window.removeEventListener('resize', changed);
    place(undefined, []);
  };
}
