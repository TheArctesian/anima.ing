import type { Page } from '@playwright/test';
import { expect, test } from '../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 800, height: 600 } });

async function textSize(page: Page, size: string) {
  await page.evaluate(value => { document.documentElement.style.fontSize = value; }, size);
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

test('DS-03: enlarged desktop text makes room for Devices without saving a collapse', async ({ page, watch }) => {
  await page.goto('/devices');
  const nav = page.getByRole('navigation', { name: 'Main' });
  const collapse = nav.getByRole('button', { name: 'Collapse sidebar' });
  const expand = nav.getByRole('button', { name: 'Expand sidebar' });
  const stored = () => page.evaluate(() => localStorage.getItem('anima.nav.collapsed'));
  await expect(collapse).toHaveAttribute('aria-expanded', 'true');
  const original = await stored();
  await textSize(page, '200%');
  await expect(expand).toHaveAttribute('aria-expanded', 'false');
  expect(await page.getByRole('main').evaluate(el => el.clientWidth)).toBeGreaterThanOrEqual(680);
  await expect(nav.getByRole('link', { name: 'Devices' })).toHaveAttribute('aria-current', 'page');
  await expect(nav.getByRole('link', { name: 'Settings' })).toHaveAttribute('title', 'Settings');
  await capture(page, 'devices');
  const settings = nav.getByRole('link', { name: 'Settings' });
  await settings.focus();
  await expect(settings).toBeInViewport({ ratio: 0.99 });
  const live = nav.getByRole('button', { name: /^Live sessions/ });
  await expect(live.locator('.count')).toBeInViewport({ ratio: 0.99 });
  await live.press('Space');
  const panel = page.getByRole('group', { name: 'Live sessions' });
  await expect(panel).toBeInViewport({ ratio: 0.99 });
  await capture(page, 'sessions');
  await page.keyboard.press('Escape');
  await expect(live).toBeFocused();
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(collapse).toHaveAttribute('aria-expanded', 'true');
  expect(await stored()).toBe(original);
  await page.setViewportSize({ width: 800, height: 600 });
  await expand.press('Enter');
  await expect(collapse).toHaveAttribute('aria-expanded', 'true');
  await capture(page, 'open');
  await collapse.press('Enter');
  await expect(expand).toHaveAttribute('aria-expanded', 'false');
  await textSize(page, '100%');
  await expect(expand).toBeVisible();
  expect(await stored()).toBe('true');
  await expand.press('Enter');
  await expect(collapse).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test('DS-03: an enlarged overlay title bar keeps manual resizing and accessible names', async ({ page, watch }) => {
  await page.goto('/settings');
  await page.evaluate(() => { document.documentElement.dataset.titlebar = 'overlay'; });
  const nav = page.getByRole('navigation', { name: 'Main' });
  const split = nav.getByRole('separator', { name: 'Resize sidebar' });
  await expect(split).toHaveAttribute('aria-valuenow', '1');
  await textSize(page, '200%');
  await expect(split).toHaveAttribute('aria-valuenow', '0');
  await expect(nav.getByRole('button', { name: 'Expand sidebar' })).toBeInViewport();
  await capture(page, 'overlay');
  await split.press('ArrowRight');
  await expect(split).toHaveAttribute('aria-valuenow', '1');
  await split.press('ArrowLeft');
  await expect(split).toHaveAttribute('aria-valuenow', '0');
  await expect(nav.getByRole('link', { name: 'Devices' })).toHaveAttribute('title', 'Devices');
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(split).toHaveCount(0);
  await expect(nav.getByRole('link', { name: 'Devices' })).toBeInViewport();
  expect(watch.pageErrors).toEqual([]);
});
