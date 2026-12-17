import { expect, type Locator, type Page } from '@playwright/test';

export async function checkManagedLayout(page: Page): Promise<void> {
  const expanded = page.locator('table[aria-label^="Details for"]').filter({ has: page.locator('tr.run-summary') });
  await expect(expanded.locator('..').getByRole('link', { name: /atlas/ }).first()).toContainText('atlas');
  await expect(expanded.locator('tr.run-summary')).toHaveCount(1);
  await expect(expanded.getByRole('button', { name: 'mosaic on atlas', exact: true })).toHaveCount(0);
}

export async function checkStandaloneLayout(row: Locator, imageName: string): Promise<void> {
  await expect(row.getByText(imageName, { exact: true })).toBeVisible();
  const actions = ['Details of mosaic', 'Log of mosaic', 'Ports and networks for mosaic', 'Actions for mosaic'];
  for (const action of actions) await row.getByRole('button', { name: action, exact: true }).click({ trial: true });
  const image = row.getByText(imageName, { exact: true });
  const layout = await image.evaluate((element) => {
    const row = element.closest('tr');
    if (row === null) throw new Error('The image must be in the container row.');
    const range = document.createRange();
    range.selectNodeContents(element);
    const lines = Array.from(range.getClientRects());
    const rowRect = row.getBoundingClientRect();
    const controls = Array.from(row.querySelectorAll('.action button'), (action) => action.getBoundingClientRect());
    return {
      lines: lines.length,
      fits: lines.every((line) => line.left >= rowRect.left && line.right <= rowRect.right),
      overlapping: lines.some((line) => controls.some((action) =>
        line.left < action.right && line.right > action.left && line.top < action.bottom && line.bottom > action.top,
      )),
    };
  });
  expect(layout.lines).toBeGreaterThan(1);
  expect(layout.lines).toBeLessThanOrEqual(7);
  expect(layout.fits).toBe(true);
  expect(layout.overlapping).toBe(false);
}
