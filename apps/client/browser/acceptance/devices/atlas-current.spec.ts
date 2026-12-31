import type { Locator, Page } from '@playwright/test';
import { standInShell } from '../../design/shell';
import { onOperations } from '../../gallery/steps';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const address = '100.64.0.4';
const current = DEVICE_IDS.macMini;
const capture = (page: Page, name: string) => page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });

test.use({
  viewport: { width: 1440, height: 950 }, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === current ? { ...row, host: address } : row),
      }),
    });
    hub.position(current, 40.71, -74);
    await hub.signIn();
    await use(hub);
  },
});

async function openAtlas(page: Page, theme: string) {
  const context = page.context();
  await context.addInitScript(standInShell, { origin: HUB_ORIGIN, port: 41000, linkKey: 'fixture', token: BEARER_TOKEN });
  await context.addInitScript(({ theme, address }) => {
    localStorage.setItem('anima.theme', theme);
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (name, args) => name === 'this_machine_read'
      ? Promise.resolve({ name: 'mac-mini', user: 'ann', os: 'MACOS', vpnAddress: address, sshListening: true })
      : invoke(name, args);
  }, { theme, address });
  await onOperations(page, ['VpnLoginServer'], route => route.fulfill({ json: { data: { vpnLoginServer: 'https://vpn.example' } } }));
  await page.goto('/devices');
  await expect(page.getByText(/^1 of \d+ mapped$/)).toBeVisible();
  const locate = page.getByRole('button', { name: 'Show this computer on the map' });
  await expect(locate).toBeVisible();
  await page.evaluate(async () => { await document.fonts.ready; });
  return locate;
}

async function verifyBadge(container: Locator, role: 'row' | 'listitem') {
  const item = container.getByRole(role).filter({ has: container.page().getByRole('link', { name: 'mac-mini', exact: true }) });
  const badge = item.getByText('This Mac', { exact: true });
  await expect(container.getByText('This Mac', { exact: true })).toHaveCount(1);
  await badge.scrollIntoViewIfNeeded();
  await expect(badge).toBeInViewport({ ratio: 1 });
  expect(await badge.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2));
  })).toBe(true);
}

test('D18-ATLAS: select the current workstation pin and scope the list to its device', async ({ page, watch }, info) => {
  const locate = await openAtlas(page, 'dark');
  const table = page.getByRole('table', { name: 'Devices' });
  await page.getByRole('button', { name: 'List', exact: true }).click();
  await verifyBadge(table, 'row');
  const pin = page.getByRole('button', { name: /includes this computer/ });
  const unavailable = page.getByText('The 3D map could not load. Devices are still available.', { exact: true });
  // Headless engines without WebGL2 can still focus the current location from Map controls.
  const webgl = await page.evaluate(() => document.createElement('canvas').getContext('webgl2') !== null);
  if (webgl) {
    await expect(unavailable).toHaveCount(0);
    await expect(pin).toHaveAccessibleName(/, 1 device, Workstation, .*1 up, includes this computer$/);
    await expect(pin).toHaveAttribute('aria-pressed', 'false');
    await expect(pin).toBeInViewport({ ratio: 1 });
    await pin.click({ trial: true });
    await capture(page, 'current-pin');
    await pin.press('Enter');
    await expect(pin).toHaveAttribute('aria-pressed', 'true');
    await expect(pin).toBeInViewport({ ratio: 1 });
    await expect(unavailable).toHaveCount(0);
    await capture(page, 'selected-pin');
  } else {
    info.annotations.push({ type: 'WebGL2 unavailable', description: 'Map controls only. AtlasPin was not exercised.' });
    await expect(unavailable).toBeVisible();
    await expect(pin).toHaveCount(0);
    await capture(page, 'no-webgl');
    await locate.press('Enter');
  }
  await page.getByRole('button', { name: 'Show 1 device here' }).click();
  await expect(table.getByRole('link', { name: 'mac-studio', exact: true })).toHaveCount(0);
  await verifyBadge(table, 'row');
  const all = page.getByRole('button', { name: 'Show all devices' });
  await expect(all).toBeInViewport({ ratio: 1 });
  await capture(page, 'current-only');
  await all.click();
  await expect(table.getByRole('link', { name: 'mac-studio', exact: true })).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test.describe('Compact inventory', () => {
  test.use({ hasTouch: true });
  test('D18-ATLAS MOB-010: keep the current Mac identified in both grids and find its phone row', async ({ page, watch }) => {
    await openAtlas(page, 'light');
    const grid = page.getByRole('list', { name: 'Devices' });
    await page.getByRole('button', { name: 'Grid', exact: true }).tap();
    await verifyBadge(grid, 'listitem');
    await capture(page, 'current-beside-map');
    await page.getByRole('button', { name: 'Map', exact: true }).tap();
    await expect(page.getByRole('group', { name: '3D device map' })).toHaveCount(0);
    await verifyBadge(grid, 'listitem');
    await capture(page, 'current-grid');
    await page.setViewportSize({ width: 390, height: 844 });
    const search = page.getByRole('searchbox', { name: 'Search by name' });
    await search.tap();
    await page.keyboard.insertText('mac-mini');
    await expect(grid.getByRole('link')).toHaveCount(1);
    const device = grid.getByRole('link', { name: /mac-mini/ });
    await expect(device).toHaveAttribute('href', '/devices/' + current);
    await expect(grid.getByText('This Mac', { exact: true })).toHaveCount(0);
    await expect(grid.getByRole('button', { name: 'VNC to mac-mini' })).toBeInViewport({ ratio: 1 });
    await capture(page, 'phone-current-search');
    await device.tap();
    await expect(page.getByRole('heading', { name: 'mac-mini', level: 1 })).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
});
