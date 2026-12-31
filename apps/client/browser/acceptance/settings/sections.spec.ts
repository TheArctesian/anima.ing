import type { Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, viewport: { width: 390, height: 844 } });

const chips = (page: Page) => page.getByRole('navigation', { name: 'Settings sections' });

/** The page has drawn what changed, and its observers of sizes have answered. */
const drawn = (page: Page) => page.evaluate(() => new Promise((resolve) => { requestAnimationFrame(() => { requestAnimationFrame(resolve); }); }));

/** A chip gets wider, as when its font comes late. */
async function widen(page: Page, spacing: string): Promise<void> {
  await chips(page).getByRole('link', { name: 'Account', exact: true }).evaluate((link, space) => { link.style.letterSpacing = space; }, spacing);
  await drawn(page);
}

test('SET-004: the row of sections stays where the person moved it when a chip changes its size', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/settings`);
  const wanted = chips(page).getByRole('link', { name: 'Integrations', exact: true });
  await expect(page.getByRole('region', { name: 'Account', exact: true })).toBeVisible();
  await wanted.scrollIntoViewIfNeeded();
  await widen(page, '1px');
  await expect(wanted).toBeInViewport({ ratio: 1 });
  await wanted.click();
  await expect(page.getByRole('region', { name: 'Integrations', exact: true })).toBeVisible();
  await widen(page, '2px');
  await expect(wanted).toBeInViewport({ ratio: 1 });
});

test('SET-004: the open section is in view again when a wide window becomes narrow', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/settings#settings-integrations`);
  const open = chips(page).getByRole('link', { name: 'Integrations', exact: true });
  await expect(open).toBeInViewport({ ratio: 1 });
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(chips(page).getByRole('button').first()).toBeVisible();
  await drawn(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(open).toBeInViewport({ ratio: 1 });
});
