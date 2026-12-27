import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { onOperations } from '../steps';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h67/', import.meta.url));
const MACHINE = '0190a000-0000-7000-8012-000000000004';
const GPU = { index: 0, name: 'RTX 4090', vendor: 'NVIDIA', hasVram: true };

function deviceMetrics(range: string, last: number) {
  const minute = range === 'WEEK' ? 60 : range === 'DAY' ? 10 : 1;
  const buckets = range === 'WEEK' ? 168 : range === 'DAY' ? 144 : 60;
  const points = (values: readonly number[]) => Array.from({ length: buckets }, (_, index) => {
    if (index >= 14 && index <= 17) return [];
    const value = values.at((index - buckets) % values.length) ?? 0;
    return [{ at: new Date(last - minute * (buckets - 1 - index) * 60_000).toISOString(), value, min: value, max: value }];
  }).flat();
  return { id: MACHINE, metricsSource: 'DAEMON', readings: null, storage: { drives: [] }, gpus: [GPU], batteries: [], metrics: [
    { kind: 'CPU_PERCENT', label: '', gpuIndex: null, points: points([16, 23, 28, 19, 42, 37, 28, 49, 37, 23]) },
    { kind: 'MEMORY_PERCENT', label: '', gpuIndex: null, points: points([32, 34, 33, 36, 41, 41, 41, 46, 44, 39]) },
    { kind: 'VRAM_PERCENT', label: GPU.name, gpuIndex: 0, points: points([60, 40, 45, 67, 61, 56, 78, 84, 80, 82]) },
    { kind: 'NETWORK_IN_BPS', label: 'eth0', gpuIndex: null, points: points([4_200, 5_100, 8_500, 7_450, 5_100]) },
    { kind: 'GPU_POWER_W', label: GPU.name, gpuIndex: 0, points: points([150, 168, 192, 171, 146]) },
  ] };
}

for (const chosen of MODES.filter((mode) => [430, 1280].includes(mode.width))) {
  test.describe(`resource-metrics-${chosen.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: chosen.width, height: HEIGHT }, colorScheme: chosen.theme, reducedMotion: 'reduce' });
    test.beforeAll(() => mkdirSync(FOLDER, { recursive: true }));

    test('H67 selects a period and reveals series for the same machine', async ({ page }, info) => {
      // Put the final 6-hour tick one minute from the end of the day in the viewer's time zone.
      let now = await page.evaluate(() => new Date(2026, 10, 12, 12, 1).getTime());
      await page.clock.setFixedTime(now);
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(chosen));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      await onOperations(page, ['HostingMachines'], (route) => route.fulfill({ json: {
        data: { devices: { edges: [{ node: {
          id: MACHINE, name: 'gpu-box', status: 'UP', metricsSource: 'DAEMON', metricsStale: false, readings: null, ssh: { enabled: true },
        } }], pageInfo: { hasNextPage: false, endCursor: null } } },
      } }));
      const ranges: string[] = [];
      await onOperations(page, ['DeviceMetrics'], (route) => {
        const { variables } = route.request().postDataJSON() as { variables: { id: string; range: string } };
        expect(variables.id).toBe(MACHINE);
        ranges.push(variables.range);
        return route.fulfill({ json: { data: { device: deviceMetrics(variables.range, now) } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/machines/${MACHINE}`);
      const panel = page.getByRole('region', { name: 'Resource metrics' });
      await expect(panel.getByRole('list', { name: 'The last hour' })).toBeVisible();
      await panel.getByRole('radio', { name: '1 hour' }).press('ArrowRight');
      await expect(panel.getByRole('radio', { name: '24 hours' })).toHaveAttribute('aria-checked', 'true');
      await expect(panel.getByText('10-minute buckets')).toBeVisible();
      await expect(panel.getByRole('list', { name: 'The last 24 hours' })).toBeVisible();
      await expect(panel.getByText('Disk usage unavailable')).toBeVisible();
      await expect(panel.getByText('GPU power unavailable')).toHaveCount(0);
      await panel.locator('summary').press('Enter');
      await expect(panel.getByText('Network eth0', { exact: true })).toBeVisible();
      await expect(panel.getByText('146 W', { exact: true })).toBeVisible();
      expect(ranges).toEqual(['HOUR', 'DAY']);
      await page.evaluate(() => document.fonts.ready);
      await checkAxes(panel, 'last', '12:00');
      await panel.getByRole('radio', { name: '24 hours' }).scrollIntoViewIfNeeded();
      await page.screenshot({ path: `${FOLDER}${chosen.folder}.png`, animations: 'disabled' });
      // A local midnight one minute from the start or end exercises the wider date labels.
      const start = chosen.theme === 'dark';
      now = await page.evaluate(left => new Date(2026, 10, 19, left ? 23 : 0, left ? 59 : 1).getTime(), start);
      await page.clock.setFixedTime(now);
      await panel.getByRole('radio', { name: '7 days' }).click();
      await expect(panel.getByRole('list', { name: 'The last 7 days' })).toBeVisible();
      expect(ranges.at(-1)).toBe('WEEK');
      await panel.locator('summary').press('Enter');
      await expect(panel.getByText('Network eth0', { exact: true })).toBeVisible();
      await panel.getByRole('radio', { name: '7 days' }).scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('week.png'), animations: 'disabled' });
      await checkAxes(panel, start ? 'first' : 'last', start ? 'Fri 13' : 'Thu 19');
    });
  });
}

async function checkAxes(panel: Locator, edge: 'first' | 'last', text: string): Promise<void> {
  expect(await panel.evaluate((element) => element.scrollWidth - element.clientWidth)).toBe(0);
  const plots = panel.locator('svg.lines:visible');
  await expect(plots).toHaveCount(5);
  for (const plot of await plots.all()) await expect(plot.locator('polyline, path.line')).toHaveCount(2);
  const axes = panel.locator('.times:visible');
  expect(await axes.count()).toBeGreaterThan(0);
  for (const axis of await axes.all()) {
    const labels = await axis.evaluate(node => {
      const box = node.getBoundingClientRect();
      const range = document.createRange();
      return [...node.querySelectorAll('span')].map(span => {
        range.selectNodeContents(span);
        const rect = range.getBoundingClientRect();
        return { text: span.textContent, left: rect.left - box.left, right: rect.right - box.left, width: box.width };
      });
    });
    expect(labels.at(edge === 'first' ? 0 : -1)?.text).toBe(text);
    expect(labels.every(label => label.left >= -0.5), JSON.stringify(labels)).toBe(true);
    expect(labels.every(label => label.right <= label.width + 0.5)).toBe(true);
    expect(labels.every((label, index) => index === 0 || label.left >= (labels[index - 1]?.right ?? 0)), JSON.stringify(labels)).toBe(true);
  }
}
