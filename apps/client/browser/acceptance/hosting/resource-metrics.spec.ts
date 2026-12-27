import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { onOperations } from '../../gallery/steps';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const machine = DEVICE_IDS.gpuBox;
const end = Date.UTC(2026, 11, 7, 12);

function series(kind: string, label: string) {
  const points = Array.from({ length: 168 }, (_, index) => {
    const value = 45 + Math.round(25 * Math.sin(index / 8));
    return { at: new Date(end - (167 - index) * 3_600_000).toISOString(), value, min: value, max: value };
  });
  return { kind, label, gpuIndex: null, points };
}

for (const width of [320, 1280]) {
  test('H67: retry a failed week and reveal additional measurements at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 740 });
    await page.clock.setFixedTime(end);
    await page.addInitScript(narrow => {
      localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
      if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, phone);
    const ranges: string[] = [];
    await onOperations(page, ['DeviceMetrics'], route => {
      const { variables } = route.request().postDataJSON() as { variables: { id: string; range: string } };
      expect(variables.id).toBe(machine);
      ranges.push(variables.range);
      if (ranges.length === 2) return route.fulfill({ json: { errors: [{ message: 'Metrics unavailable', extensions: { code: 'CONFLICT' } }] } });
      const metrics = variables.range === 'WEEK' ? [series('CPU_PERCENT', ''), series('NETWORK_IN_BPS', 'eth0')] : [];
      const device = { id: machine, metricsSource: 'DAEMON', readings: null, storage: { drives: [] }, gpus: [], batteries: [], metrics };
      return route.fulfill({ json: { data: { device } } });
    });
    await page.goto('/hosting/machines/' + machine);
    const panel = page.getByRole('region', { name: 'Resource metrics' });
    await expect(panel).toContainText('No metrics in the last hour.');
    const week = panel.getByRole('radio', { name: '7 days' });
    if (phone) await week.tap();
    else await week.press('Space');
    const retry = panel.getByRole('alert').getByRole('button', { name: 'Try again' });
    await expect(retry).toBeVisible();
    await expect(week).toHaveAttribute('aria-checked', 'true');
    await page.evaluate(() => document.fonts.ready);
    await panel.evaluate(el => el.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: test.info().outputPath('retry.png'), animations: 'disabled', scale: 'css' });
    if (phone) await retry.tap();
    else await retry.press('Enter');
    await expect(panel.getByRole('list', { name: 'The last 7 days' })).toBeVisible();
    await expect(panel).toContainText('60-minute buckets');
    await expect(panel).toContainText('GPU power unavailable');
    await expect(week).toBeFocused();
    const summary = panel.locator('summary');
    const network = panel.getByText('Network eth0', { exact: true });
    await expect(network).toBeHidden();
    if (phone) await summary.tap();
    else await summary.press('Enter');
    await expect(network).toBeVisible();
    await summary.evaluate(el => el.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: test.info().outputPath('week.png'), animations: 'disabled', scale: 'css' });
    expect(await panel.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    if (phone) {
      const height = (await summary.boundingBox())?.height;
      expect(height).toBeGreaterThanOrEqual(44);
      expect(height).toBeLessThan(48);
      expect((await week.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    }
    if (phone) await summary.tap();
    else await summary.press('Enter');
    await expect(network).toBeHidden();
    expect(ranges).toEqual(['HOUR', 'WEEK', 'WEEK']);
    expect(watch.pageErrors).toEqual([]);
  });
}
