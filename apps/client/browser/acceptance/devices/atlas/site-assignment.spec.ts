import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS, openDevices } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

const annex = '0190a000-0000-7000-8011-000000000002';
const place = { id: '0190a000-0000-7000-8011-000000000093', title: 'Workshop', parentId: null, latitude: 53.35, longitude: -6.26 };
const edit = (page: Page) => page.getByRole('button', { name: 'Set location', exact: true });
const menu = (page: Page) => page.locator('summary').filter({ hasText: 'Locations' });

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function syntheticSite(page: Page) {
  const assignments: unknown[] = [];
  const estimates: unknown[] = [];
  let siteIds: string[] = [];
  await onOperations(page, ['AtlasPlaces'], async route => {
    await route.fulfill({ json: { data: { places: [{ ...place, siteIds }] } } });
  });
  await onOperations(page, ['AssignSite'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { site: string; place: string | null } };
    assignments.push(variables);
    if (assignments.length === 1) {
      await route.fulfill({ json: { errors: [{ message: 'Site update refused.', extensions: { code: 'FORBIDDEN' } }] } });
      return;
    }
    siteIds = variables.place === place.id ? [variables.site] : [];
    await route.fulfill({ json: { data: { setSitePlace: { id: variables.site } } } });
  });
  await onOperations(page, ['EditDevicePlacement'], async route => {
    estimates.push((route.request().postDataJSON() as { variables: unknown }).variables);
    await route.fulfill({ json: { data: { setDevicePlacement: false } } });
  });
  return { assignments, estimates };
}

async function chooseSite(page: Page) {
  await edit(page).tap();
  await expect(page.getByLabel('Worldwide streets and 3D buildings')).not.toBeChecked();
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.nas);
  const automatic = page.getByRole('checkbox', { name: 'Automatic approximate location' });
  await expect(automatic).toBeChecked();
  await automatic.tap();
  const problem = page.getByText('The hub could not save automatic location.');
  await expect(problem).toBeVisible();
  await expect(automatic).toBeChecked();
  await capture(page, 'estimate-refused');
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.macMini);
  await expect(problem).toHaveCount(0);
  await expect(page.getByLabel('Shared place for lab')).toHaveValue('');
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.nas);
  const choice = page.getByLabel('Shared place for annex');
  const update = page.getByRole('button', { name: 'Update site on hub' });
  await expect(update).toBeDisabled();
  await choice.selectOption({ label: place.title });
  await expect(update).toBeEnabled();
  await update.press('Enter');
  await expect(page.getByText('Could not update the site on the hub.')).toBeVisible();
  await expect(choice).toHaveValue(place.id);
  await expect(page.getByText(/^0 of 8 mapped$/)).toBeVisible();
  await expect(update).toBeEnabled();
  await capture(page, 'site-refused');
  await update.tap();
  await expect(page.getByText('Site updated on the hub.')).toBeVisible();
  await expect(update).toBeDisabled();
  await expect(page.getByText(/^1 of 8 mapped$/)).toBeVisible();
  await capture(page, 'site-assigned');
  await edit(page).press('Enter');
}

async function openLocationsByKeyboard(page: Page) {
  const summary = menu(page);
  const option = test.info().project.name === 'webkit' && process.platform === 'darwin';
  await edit(page).focus();
  await expect(edit(page)).toBeFocused();
  await page.keyboard.press(option ? 'Alt+Shift+Tab' : 'Shift+Tab');
  await expect(summary).toBeFocused();
  await page.keyboard.press('Enter');
  const popup = page.locator('.atlas-locations[open] > div');
  await expect(popup).toBeInViewport({ ratio: 1 });
  await expect(summary).toBeFocused();
  await expect(summary).toHaveCSS('outline-style', 'solid');
  const caption = page.locator('.atlas-caption');
  await expect(caption).toBeInViewport({ ratio: 1 });
  const count = await caption.boundingBox();
  const box = await popup.boundingBox();
  if (!count || !box) throw new Error('Expected a device count and Locations menu');
  expect(box.y - (count.y + count.height)).toBeGreaterThanOrEqual(4);
  const focus = await summary.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    return { ring, bottom: rect.bottom + ring };
  });
  expect(focus.ring).toBeGreaterThan(0);
  expect(focus.bottom).toBeLessThan(box.y);
}

async function scopeInventory(page: Page) {
  await openLocationsByKeyboard(page);
  const workshop = page.getByRole('button', { name: 'Workshop · 1', exact: true });
  await expect(workshop).toBeInViewport({ ratio: 1 });
  await capture(page, 'locations');
  await workshop.press('Enter');
  await expect(workshop).toBeHidden();
  const map = page.getByRole('group', { name: '3D device map' });
  await expect(map).toBeFocused();
  const pin = map.locator('.atlas-pin');
  const fallback = page.getByText('The 3D map could not load. Devices are still available.');
  await expect.poll(async () => await fallback.isVisible() || await pin.count() === 1).toBe(true);
  if (!await fallback.isVisible()) {
    await expect(pin).toHaveAttribute('aria-label', /^Workshop, 1 device,/);
    await expect(pin).toHaveAttribute('aria-pressed', 'true');
  }
  await page.getByRole('button', { name: 'Show 1 device here' }).tap();
  const rows = page.getByRole('table', { name: 'Devices' });
  await expect(rows.getByRole('link', { name: 'nas', exact: true })).toBeVisible();
  const other = rows.getByRole('link', { name: 'mac-mini', exact: true });
  await expect(other).toHaveCount(0);
  await capture(page, 'scoped');
  await page.getByRole('button', { name: 'Show all devices', exact: true }).tap();
  await expect(other).toBeVisible();
}

async function unavailableMenu(page: Page) {
  // Exercise the no-WebGL path even on runners that can draw the globe.
  await page.addInitScript(() => { Reflect.deleteProperty(window, 'WebGL2RenderingContext'); });
  await openDevices(page);
  const status = page.getByText('The 3D map could not load. Devices are still available.', { exact: true });
  const groups = page.getByRole('button', { name: 'Edit groups', exact: true });
  await expect(status).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  await openLocationsByKeyboard(page);
  await expect(groups).toBeInViewport({ ratio: 1 });
  await expect(status).toBeInViewport({ ratio: 1 });
  // The status ignores pointer events, so a successful tap alone cannot rule out overlapping text.
  const popup = page.locator('.atlas-locations[open] > div');
  await expect(popup).toBeVisible();
  const message = await status.boundingBox();
  const box = await popup.boundingBox();
  if (!message || !box) throw new Error('Expected both the map status and Locations menu');
  expect(message.y + message.height).toBeLessThanOrEqual(box.y);
  expect(await groups.evaluate(node => {
    const { x, y, width, height } = node.getBoundingClientRect();
    return [0.25, 0.5, 0.75].every(fraction => node.contains(document.elementFromPoint(x + width * fraction, y + height / 2)));
  })).toBe(true);
  await capture(page, 'map-unavailable');
  await groups.tap();
  await expect(popup).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Device grouping' })).toBeVisible();
  await expect(status).toBeVisible();
}

for (const [width, theme] of [[1440, 'dark'], [1100, 'light']] as const) {
  test('D18-ATLAS: keep Locations clear of an unavailable globe at ' + width + 'px', async ({ page, watch, hub }) => {
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.setViewportSize({ width, height: 960 });
    await unavailableMenu(page);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });

  test('D18-ATLAS: recover a refused site assignment and filter by its location at ' + width + 'px', async ({ page, watch, hub }) => {
    const { assignments, estimates } = await syntheticSite(page);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.setViewportSize({ width, height: 960 });
    await openDevices(page);
    await page.evaluate(async () => { await document.fonts.ready; });
    await menu(page).tap();
    await expect(page.getByText('No mapped devices', { exact: true })).toBeVisible();
    await menu(page).tap();
    await chooseSite(page);
    await scopeInventory(page);

    // Phone inventory replaces the map. Returning to desktop must re-read the site assignment.
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(edit(page)).toHaveCount(0);
    await expect(menu(page)).toHaveCount(0);
    const phone = page.getByRole('list', { name: 'Devices', exact: true });
    await expect(phone.getByText('nas', { exact: true })).toBeVisible();
    await expect(phone.getByRole('button', { name: 'VNC to mac-mini' })).toBeVisible();
    await page.getByRole('searchbox', { name: 'Search by name' }).tap();
    await expect(page.getByRole('searchbox', { name: 'Search by name' })).toBeFocused();
    await capture(page, 'phone-inventory');

    await page.setViewportSize({ width, height: 960 });
    await edit(page).tap();
    await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.nas);
    const choice = page.getByLabel('Shared place for annex');
    await expect(choice).toHaveValue(place.id);
    await choice.selectOption({ label: 'No place' });
    await page.getByRole('button', { name: 'Update site on hub' }).tap();
    await expect(page.getByText(/^0 of 8 mapped$/)).toBeVisible();
    await edit(page).tap();
    await menu(page).tap();
    await expect(page.getByText('No mapped devices', { exact: true })).toBeVisible();
    await capture(page, 'site-unlinked');
    expect(assignments).toEqual([{ site: annex, place: place.id }, { site: annex, place: place.id }, { site: annex, place: null }]);
    expect(estimates).toEqual([{ deviceId: DEVICE_IDS.nas, input: { automaticLocation: false } }]);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
