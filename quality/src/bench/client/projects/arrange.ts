// S69: the frames while a person drags a project over the desk of 200 projects in groups, and from its drop on a folder to the new count of that folder.
import { onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import type { Page } from "../engine.ts";
import { STALL_MS, armWhen, painted, startFrames, stopFrames, until } from "../watch.ts";
import { GROUPS, PROJECTS, groupId } from "./hub.ts";
import { NOTE, allPages, openProjects, withProjects } from "./open.ts";

const STEP_MS = 16;
const STEPS = 150;
const DRAGGED = '.desk li.loose a[data-project]';
const FOLDER = `.desk .folder[data-group="${groupId(1)}"]`;
const COUNT = `Number(document.querySelector('${FOLDER} .count')?.textContent)`;

interface Point {
  x: number;
  y: number;
}

/** The release of the pointer, and how many places the drag passed: 0 would be a drag that met nothing. */
const DRAG_WATCH = `(() => {
  const drag = window.__drag = { released: null, over: 0 };
  document.addEventListener('pointerup', (event) => { drag.released = event.timeStamp; }, true);
  new MutationObserver((changes) => { drag.over += changes.filter(({ target }) => target.matches('.chip.target, .folder.target')).length; })
    .observe(document, { subtree: true, attributes: true, attributeFilter: ['class'] });
})();`;

const middleOf = (page: Page, selector: string): Promise<Point> =>
  page.evaluate<Point>(`(() => { const box = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x: box.x + box.width / 2, y: box.y + box.height / 2 }; })()`);

/** Back and forth over the boxes that are in the window, a row at a time. */
async function cross(page: Page, from: Point): Promise<void> {
  const [left, right, top, bottom] = [320, 1380, Math.min(from.y, 700), 860];
  for (let step = 0; step < STEPS; step++) {
    const turn = (step / STEPS) * 6;
    const along = turn % 2 < 1 ? turn % 1 : 1 - (turn % 1);
    await page.mouse.move(left + (right - left) * along, top + ((bottom - top) * step) / STEPS);
    await Bun.sleep(STEP_MS);
  }
}

async function dragOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withProjects(desk, { script: DRAG_WATCH });
  try {
    await openProjects(page);
    await allPages(page);
    await page.click('[aria-label="Show by"] [data-value="group"]');
    await until(page, `document.querySelectorAll('.desk a[data-project]').length === ${PROJECTS - 40} && document.querySelectorAll('.desk .folder').length === ${GROUPS}`, STALL_MS);
    await page.waitForLoadState("networkidle");
    const from = await middleOf(page, DRAGGED);
    const before = await page.evaluate<number>(COUNT);
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await startFrames(page);
    await cross(page, from);
    const { deltas } = await stopFrames(page);
    if (!(await page.evaluate<boolean>("document.querySelector('.drag-ghost') !== null && window.__drag.over > 10"))) throw new Error("bench: the drag passed no box");
    const folder = await middleOf(page, FOLDER);
    await page.mouse.move(folder.x, folder.y);
    await armWhen(page, `() => ${COUNT} === ${before + 1}`);
    await page.mouse.up();
    const { shown } = await painted(page, STALL_MS);
    return { projects_drag_frame: deltas, projects_drop: shown - (await page.evaluate<number>("window.__drag.released")) };
  } finally {
    await context.close();
  }
}

export const s69ProjectsArrange = onDesk((desk) => measured(desk, "s69", dragOnce, {
  notes: [
    `${PROJECTS} projects on the desk, 40 of them in ${GROUPS} folders, with no picture of their own; the pointer moves each ${STEP_MS} ms, ${STEPS} times`,
    "projects_drag_frame is each gap between two animation frames; projects_drop holds the change and the read of the groups after it", NOTE,
  ],
  clock: { start: "the frame before, or the release of the pointer", stop: "the next frame, or the first task after the frame with the new count" },
}), dragOnce);
