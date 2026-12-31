import type { Locator } from '@playwright/test';
import { expect } from '../../test-hub';

/** The frameless shell's opaque window strip sits above even a fully visible modal. */
export async function expectUpdateDialog(dialog: Locator) {
  await dialog.page().evaluate(async () => { await document.fonts.ready; });
  const portal = dialog.page().locator('.portal').filter({ has: dialog });
  await expect(portal.locator('.scrim')).toHaveCSS('opacity', '1');
  await expect(dialog).toHaveCSS('opacity', '1');
  await expect(dialog).toBeInViewport({ ratio: 1 });
  await expect(dialog.getByRole('heading')).toBeInViewport({ ratio: 1 });
  const geometry = await dialog.evaluate(async node => {
    const frame = () => new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
    const measure = () => {
      const { top, left, bottom, right } = node.getBoundingClientRect();
      return { top, left, bottom, right };
    };
    await frame();
    const before = measure();
    await frame();
    const box = measure();
    const strip = document.querySelector('.strip[data-tauri-drag-region]')?.getBoundingClientRect();
    const x = (box.left + box.right) / 2;
    const y = (box.top + box.bottom) / 2;
    const hit = (left: number, top: number) => node.contains(document.elementFromPoint(left, top));
    return {
      box, before, width: innerWidth, height: innerHeight, stripBottom: strip?.bottom ?? 0,
      edges: [hit(x, box.top + 1), hit(x, box.bottom - 1), hit(box.left + 1, y), hit(box.right - 1, y)],
    };
  });
  expect(geometry.box).toEqual(geometry.before);
  expect(geometry.box.top).toBeGreaterThanOrEqual(geometry.stripBottom);
  expect(geometry.box.left).toBeGreaterThanOrEqual(0);
  expect(geometry.box.right).toBeLessThanOrEqual(geometry.width);
  expect(geometry.box.bottom).toBeLessThanOrEqual(geometry.height);
  expect(geometry.edges).toEqual([true, true, true, true]);
}
