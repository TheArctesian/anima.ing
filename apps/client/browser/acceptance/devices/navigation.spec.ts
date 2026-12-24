import { DEVICE_IDS } from '../screens';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

test('DEV-002: Devices keeps its rows and controls on navigation without another inventory read', async ({ page, hub, watch }) => {
  await page.goto('/devices?view=grid&sort=NAME');
  const workspace = page.locator('.devices-workspace');
  const card = workspace.locator('article').first();
  await expect(card).toBeVisible();
  const first = await card.elementHandle();
  const map = workspace.getByRole('button', { name: 'Map', exact: true });
  await map.click();
  await expect(map).toHaveAttribute('aria-pressed', 'false');
  const nav = page.locator('#main-nav');
  await page.evaluate(() => window.scrollTo(0, 140));
  const top = await page.evaluate(() => window.scrollY);
  expect(top).toBeGreaterThan(0);
  await nav.getByRole('link', { name: 'Settings' }).click();
  await expect(workspace).toBeHidden();
  expect(hub.push('DeviceStatusChanged', {
    deviceStatusChanged: { deviceId: DEVICE_IDS.macMini, status: 'DOWN', at: '2026-12-17T04:00:00Z' },
  })).toBe(1);
  await nav.getByRole('link', { name: 'Devices' }).click();
  await expect(page).toHaveURL(/\/devices\?view=grid&sort=NAME$/);
  await expect(card).toBeVisible();
  await expect(map).toHaveAttribute('aria-pressed', 'false');
  expect(await card.evaluate((node, original) => node === original, first)).toBe(true);
  expect(hub.recording.where({ operation: 'Devices' })).toHaveLength(1);
  await expect(workspace.locator('article').filter({ hasText: 'mac-mini' }).locator('.pill:not([inert])')).toHaveText('Down');
  expect(await page.evaluate(() => window.scrollY)).toBe(top);
  expect(watch.pageErrors).toEqual([]);
});

test('DEV-003: Back from a device preserves the search and map list position', async ({ page, hub }) => {
  await page.setViewportSize({ width: 1200, height: 580 });
  await page.goto('/devices?view=grid&q=mac');
  const results = page.locator('.devices-workspace .results');
  const link = results.getByRole('link', { name: 'mac-mini', exact: true });
  await link.scrollIntoViewIfNeeded();
  const offset = await results.evaluate((node) => node.scrollTop);
  await link.click();
  await expect(page).toHaveURL(new RegExp(DEVICE_IDS.macMini));
  await page.goBack();
  await expect(link).toBeVisible();
  await expect(page.getByRole('searchbox', { name: 'Search by name' })).toHaveValue('mac');
  expect(await results.evaluate((node) => node.scrollTop)).toBe(offset);
  expect(hub.recording.where({ operation: 'Devices' })).toHaveLength(1);
});

test('DEV-003: reopening the same device keeps its selected tab', async ({ page, watch }) => {
  await page.goto(`/devices/${DEVICE_IDS.macMini}?tab=checks`);
  const panel = page.locator('#device-panel-checks');
  await expect(panel).toBeVisible();
  const original = await panel.elementHandle();
  await page.locator('#main-nav').getByRole('link', { name: 'Devices' }).click();
  await expect(panel).toBeHidden();
  await page.getByRole('link', { name: 'mac-mini', exact: true }).first().click();
  await expect(page).toHaveURL(/\?tab=checks$/);
  await expect(panel).toBeVisible();
  expect(await panel.evaluate((node, previous) => node === previous, original)).toBe(true);
  expect(watch.pageErrors).toEqual([]);
});
