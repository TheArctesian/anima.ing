import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

test('SET-004: Settings keeps its section and search across navigation', async ({ page, watch }) => {
  await page.goto('/settings#settings-account');
  const search = page.locator('#settings-search');
  await search.fill('font');
  await page.locator('a[href="#settings-appearance"]').click();
  const original = await search.elementHandle();
  const nav = page.locator('#main-nav');
  await nav.getByRole('link', { name: 'Devices' }).click();
  await expect(search).toBeHidden();
  await nav.getByRole('link', { name: 'Settings' }).click();
  await expect(page).toHaveURL(/#settings-appearance$/);
  await expect(search).toHaveValue('font');
  await expect(page.getByRole('heading', { name: 'Appearance', exact: true })).toBeVisible();
  expect(await search.evaluate((node, previous) => node === previous, original)).toBe(true);
  expect(watch.pageErrors).toEqual([]);
});

test('HSE-016: Machines keeps its search and inventory when switching sections', async ({ page, hub, watch }) => {
  await page.goto('/hosting/machines');
  const search = page.getByLabel('Find by name or ID', { exact: true });
  await search.fill('mini');
  const machines = page.locator('[data-workspace="/hosting/machines"]');
  await page.getByRole('link', { name: 'Applications', exact: true }).first().click();
  await expect(machines).toBeHidden();
  await expect(page.locator('[data-workspace="/hosting"]')).toBeVisible();
  const reads = () => hub.recording.where({ operation: 'HostingMachines' }).length;
  const before = reads();
  expect(before).toBeGreaterThan(0);
  await page.goBack();
  await expect(search).toHaveValue('mini');
  expect(reads()).toBe(before);
  expect(watch.pageErrors).toEqual([]);
});
