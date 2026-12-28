import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

async function clearEdges(target: Locator) {
  await expect(target).toBeInViewport({ ratio: 0.99 });
  expect(await target.evaluate(el => {
    const box = el.getBoundingClientRect();
    return [box.top + 2, box.bottom - 2].every(y => el.contains(document.elementFromPoint(box.x + box.width / 2, y)));
  })).toBe(true);
}

export async function checkReview(panel: Locator, kind: string, destination: string) {
  const page = panel.page();
  const details = kind === 'Redirect'
    ? [panel.getByText(destination, { exact: true }), panel.getByText(/The route starts pending/)]
    : [panel.getByText(/UDP requires a direct network path/)];
  const edit = page.getByRole('button', { name: 'Back to edit' });
  const add = page.getByRole('button', { name: 'Add route', exact: true });
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath('first-review.png'), scale: 'css', animations: 'disabled' });
  for (const item of [panel.getByRole('heading'), ...details, edit, add]) await clearEdges(item);
  for (const action of [edit, add]) expect((await action.boundingBox())?.height).toBeGreaterThanOrEqual(44);
  const size = await page.evaluate(() => {
    const previous = document.documentElement.style.fontSize;
    document.documentElement.style.fontSize = '200%';
    return previous;
  });
  for (const item of [...details, edit, add]) {
    await item.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await clearEdges(item);
  }
  await page.screenshot({ path: test.info().outputPath('large-review.png'), scale: 'css', animations: 'disabled' });
  await page.evaluate(value => { document.documentElement.style.fontSize = value; }, size);
}
