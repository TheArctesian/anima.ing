import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === DEVICE_IDS.gpuBox || row.name === 'nas'
          ? { ...row, ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } } }
          : row),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

for (const [width, theme] of [[1280, 'dark'], [1440, 'light']] as const) {
  test(`H104: retry one machine without closing other storage reports at ${width}px ${theme}`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 900 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    let reads = 0;
    let siblings = 0;
    let resume!: () => void;
    const held = new Promise<void>(resolve => { resume = resolve; });
    await onOperations(page, ['ContainerStorage'], async route => {
      const { variables } = route.request().postDataJSON() as { variables: { deviceId: string } };
      if (variables.deviceId !== DEVICE_IDS.gpuBox) {
        siblings++;
        return route.fallback();
      }
      reads++;
      if (reads === 1) return route.fulfill({ json: { errors: [{ message: 'Storage unavailable.', extensions: { code: 'CONFLICT' } }] } });
      await held;
      return route.fallback();
    });
    await page.goto('/hosting/storage');
    const group = (name: string) => page.locator('tr.group').filter({ has: page.getByRole('link', { name, exact: true }) });
    const gpu = group('gpu-box');
    const sibling = group('nas');
    await expect(gpu).toContainText('Storage unavailable.');
    await expect(gpu.getByText('Review cleanup')).toHaveCount(0);
    await expect(sibling.getByText('Docker disk usage')).toBeVisible();
    await sibling.getByText('Docker disk usage').press('Enter');
    await sibling.getByText('Image layers', { exact: true }).press('Enter');
    const shared = sibling.getByText('Shared 120MB');
    await expect(shared).toBeVisible();
    await expect(page.getByText('Reading…', { exact: true })).toHaveCount(0);
    const before = siblings;
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
    await gpu.scrollIntoViewIfNeeded();
    await capture('failed');
    const retry = gpu.getByRole('button', { name: 'Retry storage on gpu-box' });
    try {
      await retry.press('Enter');
      await expect(gpu).toContainText('Reading…');
      await expect(gpu.getByRole('link', { name: 'gpu-box' })).toBeFocused();
      await expect(shared).toBeVisible();
      await expect(retry).toHaveCount(0);
    } finally {
      resume();
    }
    await expect(gpu).not.toContainText('Storage unavailable.');
    await expect(gpu.getByRole('button', { name: 'Review cleanup on gpu-box' })).toBeVisible();
    await gpu.getByText('Docker disk usage').press('Enter');
    await expect(gpu.locator('details').getByText('921.6MB', { exact: true })).toBeVisible();
    await expect(shared).toBeVisible();
    await capture('recovered');
    expect(reads).toBe(2);
    expect(siblings).toBe(before);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('H149: clearing an empty storage search returns keyboard focus without reloading reports', async ({ page, watch }, info) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(() => localStorage.setItem('anima.theme', 'dark'));
  const reports: string[] = [];
  await onOperations(page, ['ContainerStorage'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { deviceId: string } };
    reports.push(variables.deviceId);
    if (variables.deviceId !== DEVICE_IDS.gpuBox) return route.fallback();
    return route.fulfill({ json: { errors: [{ message: 'Storage unavailable.', extensions: { code: 'CONFLICT' } }] } });
  });
  await page.goto('/hosting/storage');
  const retry = page.getByRole('button', { name: 'Retry storage on gpu-box' });
  await expect(retry).toBeVisible();
  await expect(page.getByText('Reading…', { exact: true })).toHaveCount(0);
  const before = reports.slice();
  const search = page.getByRole('searchbox', { name: 'Find a resource' });
  await search.fill('does-not-match-any-resource');
  const clear = page.getByRole('button', { name: 'Clear filters' });
  await expect(clear).toBeVisible();
  await expect(retry).toHaveCount(0);
  const machine = page.getByRole('combobox', { name: 'Machine', exact: true });
  for (const control of [machine, page.getByRole('combobox', { name: 'Sort', exact: true }), page.getByRole('button', { name: 'Refresh', exact: true }), clear]) {
    await page.keyboard.press('Tab');
    await expect(control).toBeFocused();
  }
  await page.keyboard.press('Enter');
  await expect(search).toHaveValue('');
  await expect(clear).toHaveCount(0);
  await expect(retry).toBeVisible();
  await page.screenshot({ path: info.outputPath('reset.png'), scale: 'css', animations: 'disabled' });
  await expect(search).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(machine).toBeFocused();
  await search.fill('still-no-matching-resource');
  await clear.click();
  await expect(search).toHaveValue('');
  await expect(search).not.toBeFocused();
  await expect(retry).toBeVisible();
  expect(reports).toEqual(before);
  expect(watch.pageErrors).toEqual([]);
});
