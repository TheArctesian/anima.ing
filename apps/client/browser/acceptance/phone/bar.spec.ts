import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true });

test('MOB-010: the five items of the phone bar fit on a small phone, and Settings opens the logs', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto(`${HUB_ORIGIN}/devices`);
  const bar = page.locator('#main-nav');
  const items = bar.locator('a');
  await expect(items).toHaveText(['Devices', 'Hosting', 'Code', 'Extensions', 'Settings']);
  const boxes = await items.evaluateAll((links) => links.map((link) => {
    const words = link.querySelector('.words')?.getBoundingClientRect();
    const item = link.getBoundingClientRect();
    return { wide: item.width, high: item.height, fits: words !== undefined && words.left >= item.left && words.right <= item.right };
  }));
  for (const box of boxes) {
    expect(box.fits).toBe(true);
    expect(Math.min(box.wide, box.high)).toBeGreaterThanOrEqual(44);
  }

  await items.filter({ hasText: 'Settings' }).click();
  await page.getByRole('navigation', { name: 'Settings sections' }).getByRole('link', { name: 'Logs', exact: true }).click();
  await expect(page).toHaveURL(/\/logs$/u);
  await expect(bar.locator('[aria-current="page"]')).toHaveText('Settings');
});
