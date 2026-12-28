import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { onOperations } from '../../../gallery/steps';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, theme] of [[1280, 'dark'], [1440, 'light']] as const) {
  test(`H145: retry CPU history without losing the machine at ${width}px in ${theme}`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 900 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const id = DEVICE_IDS.gpuBox;
    let reads = 0;
    let resume!: () => void;
    const held = new Promise<void>(resolve => { resume = resolve; });
    await onOperations(page, ['DeviceMetrics'], async route => {
      const { variables } = route.request().postDataJSON() as { variables: { id: string; range: string } };
      expect(variables).toMatchObject({ id, range: 'HOUR' });
      reads++;
      if (reads === 1) return route.fulfill({ json: { errors: [{ message: 'Metrics unavailable', extensions: { code: 'CONFLICT' } }] } });
      if (reads === 2) await held;
      const points = [22, 47].map((value, i) => ({ at: new Date(Date.now() - (2 - i) * 60_000).toISOString(), value, min: value, max: value }));
      const metrics = reads === 2 ? [] : [{ kind: 'CPU_PERCENT', label: '', gpuIndex: null, points }];
      const device = { id, metricsSource: 'DAEMON', readings: null, storage: { drives: [] }, gpus: [], batteries: [], metrics };
      return route.fulfill({ json: { data: { device } } });
    });
    await page.goto('/hosting/machines');
    const open = page.getByRole('button', { name: 'Inspect gpu-box', exact: true });
    await open.press('Enter');
    const panel = page.getByRole('complementary', { name: 'gpu-box' });
    const heading = panel.getByRole('heading', { name: 'CPU history' });
    const storage = panel.getByRole('link', { name: 'Open storage' });
    await expect(storage).toHaveAttribute('href', '/hosting/machines/' + id + '#machine-volumes');
    await expect(heading).toBeVisible();
    await expect.poll(() => reads).toBe(1);
    await expect(panel.getByText('Reading CPU history…')).toHaveCount(0);
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
    await expect(panel.getByRole('alert')).toHaveText('CPU history unavailable');
    await capture('failed');
    const retry = panel.getByRole('button', { name: 'Retry CPU history' });
    try {
      await retry.press('Enter');
      await expect(heading).toBeFocused();
      await expect(panel.getByText('Reading CPU history…')).toBeVisible();
      await expect(open).toHaveAttribute('aria-pressed', 'true');
      await expect(storage).toBeVisible();
    } finally {
      resume();
    }
    await expect(panel.getByText('No CPU samples in the last hour.')).toBeVisible();
    await expect(retry).toHaveCount(0);
    await capture('empty');
    await panel.getByRole('button', { name: 'Close inspector' }).press('Enter');
    await expect(open).toBeFocused();
    await open.press('Enter');
    await expect(panel).toContainText('Last sample');
    await expect(panel).toContainText('47');
    await expect(panel.getByText('No CPU samples in the last hour.')).toHaveCount(0);
    await capture('ready');
    expect(reads).toBe(3);
    expect(watch.pageErrors).toEqual([]);
  });
}
