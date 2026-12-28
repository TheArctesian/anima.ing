import { getOperationAST, parse } from 'graphql';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true, hasTouch: true, viewport: { width: 390, height: 844 } });

function heldResponse() {
  let resolve!: () => void;
  const promise = new Promise<void>(release => { resolve = release; });
  return { promise, resolve };
}

for (const keyboard of [true, false]) {
  test('HSE-015: failed fleet refresh keeps filters with ' + (keyboard ? 'keyboard' : 'touch'), async ({ page, watch }) => {
    await page.goto('/hosting/storage');
    const report = page.getByRole('group', { name: 'Storage by size on gpu-box' });
    await expect(report).toBeVisible();
    const search = page.getByRole('searchbox', { name: 'Find a resource' });
    await search.fill('ollama');
    await expect(report).toBeVisible();
    const wait = heldResponse();
    let attempts = 0;
    await page.route(HUB_ORIGIN + '/graphql', async route => {
      const wire = route.request().postDataJSON() as { query: string };
      if (getOperationAST(parse(wire.query))?.name?.value !== 'HostingMachines') return route.fallback();
      if (++attempts === 1) return route.fulfill({ json: { errors: [{ message: 'Machine reports unavailable.', extensions: { code: 'CONFLICT' } }] } });
      await wait.promise;
      return route.fallback();
    });
    await page.getByRole('button', { name: 'Refresh', exact: true }).press('Enter');
    const retry = page.getByRole('alert').getByRole('button', { name: 'Try again' });
    await expect(retry).toBeVisible();
    if (keyboard) await retry.press('Enter');
    else await retry.tap();
    try {
      await expect.poll(() => attempts).toBe(2);
      await page.screenshot({ path: test.info().outputPath('pending.png'), scale: 'css' });
      await expect(page.getByRole('status', { name: 'Reading storage reports' })).toBeVisible();
      await expect(report).toHaveCount(0);
      await expect(page.getByRole('button', { name: /Review cleanup/ })).toHaveCount(0);
    } finally {
      wait.resolve();
    }
    await expect(report).toBeVisible();
    await expect(search).toHaveValue('ollama');
    if (keyboard) await expect(search).toBeFocused();
    else await expect(search).not.toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}

test('HSE-015: inspect a healthy resource when one report fails and refresh both machines', async ({ page, watch }) => {
  let unavailable = true;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string; variables: { deviceId?: string } };
    if (!unavailable && wire.variables?.deviceId !== DEVICE_IDS.gpuBox && getOperationAST(parse(wire.query))?.name?.value === 'ContainerStorage') {
      return route.fulfill({ json: { data: { containerStorage: { volumes: [], images: [], usage: [] } } } });
    }
    return route.fallback();
  });
  await page.goto('/hosting/storage');
  const problem = page.getByText(/Docker was not read:/);
  await expect(problem).toBeVisible();
  const search = page.getByRole('searchbox', { name: 'Find a resource' });
  await search.fill('ollama');
  const warning = page.getByText('Machine reports unavailable across the fleet · 1');
  await expect(warning).toBeVisible();
  const tile = page.getByRole('button', { name: /^Inspect ollama-data / });
  await tile.tap();
  const dialog = page.getByRole('dialog', { name: 'ollama-data' });
  await dialog.getByRole('button', { name: 'Close', exact: true }).tap();
  await expect(tile).toBeFocused();
  unavailable = false;
  await search.clear();
  await page.getByRole('button', { name: 'Refresh', exact: true }).tap();
  await expect(problem).toHaveCount(0);
  await expect(page.getByRole('rowheader', { name: /build-box.*No volumes/ })).toBeVisible();
  await expect(tile).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test('HSE-015: repeat failure focuses retry and a later response respects focus outside Storage', async ({ page, watch }) => {
  await page.goto('/hosting/storage');
  await expect(page.getByRole('group', { name: 'Storage by size on gpu-box' })).toBeVisible();
  const wait = heldResponse();
  let attempts = 0;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string };
    if (getOperationAST(parse(wire.query))?.name?.value !== 'HostingMachines') return route.fallback();
    if (++attempts <= 2) return route.fulfill({ json: { errors: [{ message: 'Machine reports unavailable.', extensions: { code: 'CONFLICT' } }] } });
    await wait.promise;
    return route.fallback();
  });
  await page.getByRole('button', { name: 'Refresh', exact: true }).press('Enter');
  const retry = page.getByRole('alert').getByRole('button', { name: 'Try again' });
  await retry.press('Enter');
  await expect.poll(() => attempts).toBe(2);
  await expect(retry).toBeFocused();
  await retry.press('Enter');
  const main = page.getByRole('navigation', { name: 'Main' });
  const devices = main.getByRole('link', { name: 'Devices' });
  try {
    await expect(page.getByRole('status', { name: 'Reading storage reports' })).toBeVisible();
    await devices.focus();
    await expect(devices).toBeFocused();
  } finally {
    wait.resolve();
  }
  await expect(page.getByRole('group', { name: 'Storage by size on gpu-box' })).toBeVisible();
  await expect(devices).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});
