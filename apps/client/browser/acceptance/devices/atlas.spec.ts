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

test('D18-ATLAS: a shared device position survives reload until a fresh preview replaces it', async ({ page, hub }) => {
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
  const remove = page.getByRole('button', { name: 'Remove pin and use automatic location' });
  await expect(remove).toBeDisabled();
  hub.position(DEVICE_IDS.macMini, 53.35, -6.26);
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await expect(page.getByText(/System location · High confidence/)).toBeVisible();
  await remove.click();
  await expect(page.getByLabel('Location name')).toHaveValue('');
  await expect(page.getByLabel('Category')).toHaveValue('cloud');
  await expect(page.getByText(/^1 of \d+ mapped$/)).toBeVisible();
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
  const automatic = page.getByRole('checkbox', { name: 'Allow automatic location' });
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

test('D18-ATLAS-RESOLVE: clear clustered pins together and keep sharing consent separate', async ({ page, hub }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  hub.position(DEVICE_IDS.macMini, 51.51, -0.12);
  hub.position(DEVICE_IDS.nas, 51.51, -0.12);
  await openDevices(page);
  const edit = page.getByRole('button', { name: 'Set location', exact: true });
  const device = page.getByLabel('Device', { exact: true });
  for (const id of [DEVICE_IDS.macMini, DEVICE_IDS.nas]) {
    await edit.click();
    await device.selectOption(id);
    await page.getByLabel('Location name').fill('Lab');
    await page.getByLabel('Latitude').fill('53.35');
    await page.getByLabel('Longitude').fill('-6.26');
    await page.getByRole('button', { name: 'Save to hub' }).click();
    await expect(device).toBeHidden();
  }
  await edit.click();
  await device.selectOption(DEVICE_IDS.macMini);
  const share = page.getByRole('checkbox', { name: /Share measured positions/ });
  await share.click();
  await expect(share).toBeChecked();
  await page.getByText(/Review manual pins/).click();
  const clear = page.getByRole('button', { name: /Remove selected pins/ });
  await expect(clear).toBeDisabled();
  for (const name of [/^mac-mini/, /^nas/i]) await page.getByRole('checkbox', { name }).check();
  await clear.click();
  await expect(page.getByText(/Pins removed/)).toBeVisible();
  await page.reload();
  await edit.click();
  await device.selectOption(DEVICE_IDS.macMini);
  await expect(share).toBeChecked();
  await expect(page.getByLabel('Location name')).toHaveValue('');
  await device.selectOption(DEVICE_IDS.nas);
  await expect(share).not.toBeChecked();
  await expect(page.getByLabel('Location name')).toHaveValue('');
});
