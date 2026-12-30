import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function pair(page: Page) {
  const nodes = [
    { id: '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b', name: 'atlas', host: 'fd00::1' },
    { id: '193f1cef-4f9e-4dbf-9f3a-698c57d8a92c', name: 'birch', host: 'fd00::2' },
  ];
  const edges = nodes.map(node => ({ node: {
    ...node, os: 'ANDROID', status: 'UP', metricsSource: 'DAEMON', metricsStale: false, readings: null,
    ssh: { enabled: false, credentialStored: false, hostKey: null }, work: null,
  } }));
  const devices = { edges, pageInfo: { hasNextPage: false, endCursor: null } };
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: { data: { devices } } }));
  // Same display name and reversed order. Only the enrolled address identifies a machine.
  const linkDevices = [
    { key: 'second', address: 'fd00::2', fingerprint: 'B222' },
    { key: 'first', address: 'fd00::1', fingerprint: 'A111' },
  ].map(link => ({ ...link, name: 'Pixel', path: 'DIRECT', streams: 0, relay: null, expiresAt: null,
    lastPresent: null, sentBytes: null, receivedBytes: null, lastHandshake: null }));
  await onOperations(page, ['LinkDevices'], route => route.fulfill({ json: { data: { linkDevices } } }));
  const calls: { key: string; action: string }[] = [];
  await onOperations(page, ['AndroidApplications'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { key: string; action: string } };
    calls.push(variables);
    const paused = variables.key === 'first';
    const androidApplications = {
      active: paused ? 'caddy' : '', running: paused ? ['caddy'] : [], paused, alpineEnabled: null,
      installed: paused ? ['caddy', 'valkey'] : [], bundled: ['caddy', 'valkey'],
    };
    return route.fulfill({ json: { data: { androidApplications } } });
  });
  return calls;
}

async function reveal(target: Locator, name?: string) {
  await expect(target).toBeVisible();
  await target.page().evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { top, bottom, left, right } = node.getBoundingClientRect();
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return left >= 0 && right <= innerWidth && (!nav || innerWidth >= 768 || bottom <= nav.top) &&
      node.contains(document.elementFromPoint((left + right) / 2, (top + bottom) / 2));
  })).toBe(true);
  if (name) await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function activate(target: Locator, phone: boolean) {
  await reveal(target);
  if (phone) await target.tap();
  else await target.press('Enter');
}

async function controlsColumn(table: Locator, row: Locator) {
  const header = table.getByRole('columnheader', { name: 'Route or controls' });
  const bounds = await header.boundingBox();
  if (!bounds) throw new Error('Missing controls header');
  const action = row.getByRole('button');
  await expect(row.locator('[aria-label="CPU unavailable"]')).toHaveText('—');
  await expect(row.locator('[aria-label="Memory unavailable"]')).toHaveText('—');
  expect(await action.evaluate((node, column) => {
    const box = node.getBoundingClientRect();
    return box.left >= column.x && box.right <= column.x + column.width;
  }, bounds)).toBe(true);
}

async function inventory(page: Page, phone: boolean) {
  await page.goto('/hosting/machines');
  const machines = page.getByRole('region', { name: 'Machine inventory' });
  for (const [name, count] of [['atlas', '2'], ['birch', '0']] as const) {
    const row = machines.locator('tr').filter({ has: page.getByRole('link', { name, exact: true }) });
    await expect(row.getByText('Android · On-device workloads')).toBeVisible();
    await expect(row.locator('td[data-label="Applications"]')).toHaveText(count);
    await expect(row.locator('[aria-label="Models not managed on Android"]')).toHaveText('—');
    await expect(row.locator('[aria-label="Volumes not managed on Android"]')).toHaveText('—');
    await expect(row.getByRole('button', { name: /Clean up/u })).toHaveCount(0);
    await reveal(row, name + '-inventory');
  }

  await page.goto('/hosting');
  const table = page.locator('table[aria-label="Applications across machines"]');
  const paused = table.locator('tbody').filter({ hasText: 'atlas · Android · PRoot A111' });
  await expect(paused.getByText(/Paused for device resources/u)).toBeVisible();
  const caddy = paused.locator('tr').filter({ hasText: 'Caddy' });
  await expect(caddy.getByText('Paused', { exact: true })).toBeVisible();
  await expect(caddy.getByRole('button', { name: 'Stop' })).toBeEnabled();
  const valkey = paused.locator('tr').filter({ hasText: 'Valkey' });
  await expect(valkey.getByText('Stopped', { exact: true })).toBeVisible();
  await expect(valkey.getByRole('button', { name: 'Start' })).toBeDisabled();
  await expect(page.getByRole('button', { name: 'Deploy Compose' })).toHaveCount(0);
  if (!phone) {
    await controlsColumn(table, caddy);
    await controlsColumn(table, valkey);
  }
  await reveal(valkey, 'paused');
  const empty = table.locator('tbody').filter({ hasText: 'birch · Android · PRoot B222' });
  const install = empty.getByRole('link', { name: 'Install from the catalogue' });
  await expect(install).toHaveAttribute('href', '/hosting/catalogue');
  if (phone) expect(await install.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  await activate(install, phone);
}

async function review(page: Page, phone: boolean) {
  await expect(page).toHaveURL('/hosting/catalogue');
  const summary = page.getByText('Paired Android devices', { exact: true });
  await activate(summary, phone);
  const panel = page.locator('details').filter({ has: summary });
  const picker = panel.getByRole('combobox', { name: 'Paired device' });
  await picker.selectOption({ label: 'Pixel · B222' });
  await expect(picker).toHaveValue('second');
  await activate(panel.getByRole('button', { name: 'Refresh status' }), phone);
  await expect(panel.getByRole('status')).toHaveText('No service running');
  const recipe = panel.locator('.recipe').filter({ hasText: 'Valkey' });
  const open = recipe.getByRole('button', { name: 'Review install' });
  await activate(open, phone);
  await expect(recipe).toContainText('Install and start Valkey on Pixel (B222)? Data stays on the device after stopping.');
  await expect(recipe.getByRole('button', { name: 'Install and start' })).toBeEnabled();
  const cancel = recipe.getByRole('button', { name: 'Cancel' });
  await reveal(recipe, 'confirm-target');
  await activate(cancel, phone);
  await expect(panel.getByRole('button', { name: 'Install and start' })).toHaveCount(0);
  await expect(picker).toHaveValue('second');
  await expect(panel.getByRole('status')).toHaveText('No service running');
  await reveal(open, 'cancelled');
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Paired Android workloads at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('match paused and empty Android machines by address and cancel a bundled install', async ({ page, hub, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const calls = await pair(page);
      await inventory(page, phone);
      await review(page, phone);
      expect(calls.filter(call => call.key === 'first').length).toBeGreaterThanOrEqual(2);
      expect(calls.filter(call => call.key === 'second').length).toBeGreaterThanOrEqual(3);
      expect(calls.every(call => ['first', 'second'].includes(call.key) && call.action === 'status')).toBe(true);
      for (const operation of ['AndroidJobs', 'CatalogueInstallEntry', 'HostingQueueApply']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
