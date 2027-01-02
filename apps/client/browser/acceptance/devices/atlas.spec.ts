import { expect, test } from '../../test-hub';
import { DEVICE_IDS, openDevices } from '../screens';

test.use({ signedIn: true });

test('D18-ATLAS: desktop opens with the map and keeps both inventory views and Logs', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 950 });
  await openDevices(page);
  const toggle = page.getByRole('button', { name: 'Map', exact: true });
  const list = page.getByRole('table', { name: 'Devices' });
  const grid = page.getByRole('list', { name: 'Devices' });
  const device = { name: 'mac-studio', exact: true };
  const compact = async (): Promise<void> => {
    const ratio = await page.locator('.devices-workspace').evaluate((workspace) => {
      const panel = workspace.querySelector('.results');
      return (panel?.getBoundingClientRect().width ?? Infinity) / workspace.clientWidth;
    });
    expect(ratio).toBeLessThan(0.5);
  };
  await expect(toggle).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('group', { name: '3D device map' })).toBeVisible();
  await page.getByRole('button', { name: 'Grid', exact: true }).click();
  await expect(grid.getByRole('link', device)).toBeVisible();
  await compact();
  await page.getByRole('button', { name: 'List', exact: true }).click();
  await expect(list.getByRole('link', device)).toBeVisible();
  await compact();
  await toggle.click();
  await expect(page.getByRole('group', { name: '3D device map' })).toHaveCount(0);
  await expect(list.getByRole('link', device)).toBeVisible();
  await expect(page.getByRole('region', { name: 'Logs' })).toBeVisible();
});

test('D18-ATLAS: the globe fills the page beside one panel, and nothing over it covers another part', async ({ page, hub }) => {
  hub.position(DEVICE_IDS.macMini, 40.71, -74);
  hub.position(DEVICE_IDS.nas, 52.52, 13.4);
  for (const [width, height] of [[1440, 900], [1024, 768]] as const) {
    await page.setViewportSize({ width, height });
    await openDevices(page);
    await expect(page.getByText(/^2 of \d+ mapped$/)).toBeVisible();
    const boxes = await page.evaluate(() => Object.fromEntries(Object.entries({
      panel: '.devices-workspace .inventory', map: '.atlas-surface', tools: '.atlas-toolbar', zoom: '.atlas-zoom', foot: '.atlas-foot', logs: 'section.panel header',
    }).map(([name, selector]) => {
      const { left, top, right, bottom } = document.querySelector(selector)?.getBoundingClientRect() ?? new DOMRect();
      return [name, { left, top, right, bottom }];
    })));
    const { map, ...parts } = boxes;
    expect(map?.right).toBe(width);
    expect(map?.bottom).toBe(height);
    const list = Object.entries(parts);
    for (const [name, a] of list) {
      expect(a.right, name).toBeGreaterThan(a.left);
      for (const [other, b] of list) {
        if (name >= other) continue;
        const apart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
        expect(apart, `${name} and ${other} at ${width}`).toBe(true);
      }
    }
    expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBe(height);
    await expect(page.getByRole('group', { name: 'Zoom' }).getByRole('button', { name: 'World' })).toBeVisible();
  }
});

test('D18-ATLAS: a shared device position survives reload and can be removed', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 950 });
  await openDevices(page);
  const edit = page.getByRole('button', { name: 'Set location', exact: true });
  await edit.click();
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.macMini);
  await page.getByLabel('Category').selectOption('cloud');
  await page.getByLabel('Location name').fill('Berkeley library');
  await page.getByLabel('Latitude').fill('37.87');
  await page.getByLabel('Longitude').fill('-122.27');
  await page.getByRole('button', { name: 'Save to hub' }).click();
  await expect(page.getByText(/^1 of \d+ mapped$/)).toBeVisible();

  await page.reload();
  await expect(page.getByText(/^1 of \d+ mapped$/)).toBeVisible();
  await edit.click();
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.macMini);
  await expect(page.getByLabel('Category')).toHaveValue('cloud');
  await expect(page.getByLabel('Location name')).toHaveValue('Berkeley library');
  await page.getByRole('button', { name: 'Remove location' }).click();
  await expect(page.getByText(/^0 of \d+ mapped$/)).toBeVisible();
});

test('D18-ATLAS-PINS: a pin holds only while the report of its device agrees', async ({ page, hub }) => {
  await page.setViewportSize({ width: 1440, height: 950 });
  hub.position(DEVICE_IDS.macMini, 37.87, -122.27);
  await openDevices(page);
  const edit = page.getByRole('button', { name: 'Set location', exact: true });
  await edit.click();
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.macMini);
  await page.getByLabel('Location name').fill('Berkeley library');
  await page.getByLabel('Latitude').fill('37.87');
  await page.getByLabel('Longitude').fill('-122.27');
  await page.getByRole('button', { name: 'Save to hub' }).click();
  const pinned = page.getByRole('button', { name: /^Berkeley library, 1 device/ });
  await expect(pinned).toHaveCount(1);

  hub.position(DEVICE_IDS.macMini, 46.85, 9.53);
  await page.reload();
  await expect(page.getByText(/^1 of \d+ mapped$/)).toBeVisible();
  await expect(page.getByRole('button', { name: /^mac-mini, 1 device/ })).toHaveCount(1);
  await expect(pinned).toHaveCount(0);
  await edit.click();
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.macMini);
  await expect(page.getByText(/Away from its shared pin/)).toBeVisible();
  await expect(page.getByLabel('Location name')).toHaveValue('Berkeley library');
});

test('D18-ATLAS-GROUPS: colocated machines group automatically and can be separated or restored', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 950 });
  await openDevices(page);
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  for (const id of [DEVICE_IDS.macMini, DEVICE_IDS.nas]) {
    await button('Set location').click();
    await page.getByLabel('Device', { exact: true }).selectOption(id);
    await page.getByLabel('Location name').fill('Lab');
    await page.getByLabel('Latitude').fill('53.35');
    await page.getByLabel('Longitude').fill('-6.26');
    await button('Save to hub').click();
  }
  const locations = page.locator('summary').filter({ hasText: 'Locations' });
  await locations.click();
  await expect(button('Lab · 2')).toBeVisible();
  await button('Edit groups').click();
  const member = page.getByRole('region', { name: 'Device grouping' }).getByRole('checkbox', { name: /mac-mini/ });
  await member.check();
  await button('Keep separate').click();
  await page.reload();
  await locations.click();
  await expect(button('Nearby locations · 2')).toBeVisible();
  await button('Edit groups').click();
  await expect(member).toHaveAccessibleName(/Separate/);
  await member.check();
  await button('Use automatic').click();
  await locations.click();
  await expect(button('Lab · 2')).toBeVisible();
});

test('D18-ATLAS-REPORTS: fresh reports group without setup and reopen with a shared name', async ({ page, hub }) => {
  await page.setViewportSize({ width: 1440, height: 950 });
  hub.position(DEVICE_IDS.macMini, 53.35, -6.26);
  hub.position(DEVICE_IDS.nas, 53.3501, -6.26);
  await openDevices(page);
  await expect(page.getByText(/^2 of \d+ mapped$/)).toBeVisible();
  const locations = page.locator('summary').filter({ hasText: 'Locations' });
  await locations.click();
  await expect(page.getByRole('button', { name: / · 2$/ })).toBeVisible();
  await page.getByRole('button', { name: 'Edit groups' }).click();
  const members = page.getByRole('region', { name: 'Device grouping' });
  for (const name of [/^mac-mini/, /^nas/i]) await members.getByRole('checkbox', { name }).check();
  await page.getByLabel('Group name').fill('Dublin office');
  await page.getByRole('button', { name: 'Group together' }).click();
  await expect(members).toBeHidden();
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await locations.click();
  await expect(page.getByRole('button', { name: 'Dublin office · 2' })).toBeVisible();
});

test('D18-ATLAS-AUTO: a hub opt-out applies only to the selected machine and survives reload', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 950 });
  await openDevices(page);
  const edit = page.getByRole('button', { name: 'Set location', exact: true });
  const device = page.getByLabel('Device', { exact: true });
  const automatic = page.getByRole('checkbox', { name: 'Automatic approximate location' });
  await edit.click();
  await device.selectOption(DEVICE_IDS.macMini);
  await expect(automatic).toBeChecked();
  await automatic.click();
  await expect(automatic).not.toBeChecked();
  await page.reload();
  await edit.click();
  await device.selectOption(DEVICE_IDS.macMini);
  await expect(automatic).not.toBeChecked();
  await device.selectOption(DEVICE_IDS.nas);
  await expect(automatic).toBeChecked();
  await device.selectOption(DEVICE_IDS.macMini);
  await automatic.click();
  await expect(automatic).toBeChecked();
});
