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
  const search = page.getByRole('searchbox', { name: 'Search by name' });
  const add = page.getByRole('button', { name: 'Add device', exact: true });
  await expect(add).toBeInViewport({ ratio: 1 });
  await expect(search).toBeInViewport({ ratio: 1 });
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
  await expect(add).toBeInViewport({ ratio: 1 });
  await expect(search).toBeInViewport({ ratio: 1 });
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

test('DEV-003: all map filters and views fit before scrolling at 200% OpenDyslexic', async ({ page, watch }) => {
  await page.setViewportSize({ width: 800, height: 900 });
  await page.addInitScript(() => {
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    localStorage.setItem('anima.theme', 'dark');
  });
  await page.goto('/devices');
  const inventory = page.locator('.devices-workspace.map .inventory');
  const add = inventory.getByRole('button', { name: 'Add device', exact: true });
  const counts = inventory.getByRole('group', { name: 'Show devices by status' }).getByRole('button');
  await expect(counts.first()).toBeVisible();
  await textSize(page, '200%');
  await expect(page.getByRole('button', { name: 'Expand sidebar' })).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  const filters = inventory.getByRole('search', { name: 'Filter devices' });
  const search = filters.getByRole('searchbox', { name: 'Search by name' });
  const sort = filters.getByRole('button', { name: 'Sort: Status' });
  const controls = [add, ...await counts.all(), search, filters.getByRole('button', { name: 'Tags' }),
    filters.getByRole('button', { name: 'Site' }), sort,
    ...['List', 'Grid', 'Map'].map(name => filters.getByRole('button', { name, exact: true }))];
  await capture(page, 'first-fold');
  for (const control of controls) {
    await expect(control).toBeInViewport({ ratio: 1, timeout: 2500 });
    expect(await control.evaluate(node => {
      const box = node.getBoundingClientRect();
      return [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
        node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y))));
    }), await control.ariaSnapshot()).toBe(true);
  }
  await add.focus();
  for (const control of controls.slice(1)) {
    await page.keyboard.press('Tab');
    await expect(control).toBeFocused();
  }
  expect(await inventory.evaluate(node => node.scrollTop)).toBe(0);
  await capture(page, 'map-focus');
  await sort.press('Enter');
  await expect(sort).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('Escape');
  await expect(sort).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});
