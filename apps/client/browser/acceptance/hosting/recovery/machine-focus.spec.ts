import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { onOperations } from '../../../gallery/steps';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const success of [true, false]) {
  test('preserve the phone section picker focus after a delayed ' + (success ? 'success' : 'failure'), async ({ page, watch }, info) => {
    await page.setViewportSize({ width: 390, height: 844 });
    let calls = 0;
    let release!: () => void;
    const held = new Promise<void>(resolve => { release = resolve; });
    await onOperations(page, ['HostingMachines'], async route => {
      const { variables } = route.request().postDataJSON() as { variables: { diagnose?: boolean } };
      if (!variables.diagnose) return route.fallback();
      if (++calls === 2) {
        await held;
        if (success) return route.fallback();
      }
      return route.fulfill({ json: { errors: [{ message: 'Machine lookup failed.', extensions: { code: 'CONFLICT' } }] } });
    });
    await page.goto('/hosting/machines/' + DEVICE_IDS.gpuBox);
    const retry = page.getByRole('alert').getByRole('button', { name: 'Try again' });
    const picker = page.getByRole('combobox', { name: 'Hosting section' });
    try {
      await retry.press('Enter');
      await expect(page.getByRole('status', { name: 'Loading the machine' })).toBeVisible();
      await expect.poll(() => calls).toBe(2);
      await picker.focus();
      await expect(picker).toBeFocused();
    } finally {
      release();
    }
    await expect(success ? page.getByRole('heading', { name: 'gpu-box', exact: true }) : retry).toBeVisible();
    await expect(picker).toBeFocused();
    await page.screenshot({ path: info.outputPath('settled.png'), scale: 'css' });
    expect(calls).toBe(2);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('Android inspection identifies process CPU and omits Docker destinations', async ({ page, watch }, info) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const id = DEVICE_IDS.gpuBox;
  await onOperations(page, ['HostingMachines'], async route => {
    const node = { id, name: 'lab-phone', os: 'ANDROID', host: 'phone.invalid', status: 'UP', metricsSource: 'DAEMON',
      readings: null, ssh: { enabled: false, credentialStored: false, acceptedHostKey: false } };
    return route.fulfill({ json: { data: { devices: { edges: [{ node }], pageInfo: { hasNextPage: false, endCursor: null } } } } });
  });
  await onOperations(page, ['DeviceMetrics'], async route => {
    const device = { id, metricsSource: 'DAEMON', readings: null, storage: { drives: [] }, gpus: [], batteries: [], metrics: [] };
    return route.fulfill({ json: { data: { device } } });
  });
  await page.goto('/hosting/machines');
  await page.getByRole('button', { name: 'Inspect lab-phone' }).press('Enter');
  const panel = page.getByRole('complementary', { name: 'lab-phone' });
  await expect(panel.getByRole('heading', { name: 'Anima process CPU' })).toBeVisible();
  await expect(panel.getByText('On-device workloads', { exact: true })).toBeVisible();
  await expect(panel.getByText('No CPU samples in the last hour.')).toBeVisible();
  await expect(panel.getByRole('link', { name: /Open storage|Volumes|Models/u })).toHaveCount(0);
  await page.screenshot({ path: info.outputPath('android.png'), scale: 'css' });
  expect(watch.pageErrors).toEqual([]);
});
