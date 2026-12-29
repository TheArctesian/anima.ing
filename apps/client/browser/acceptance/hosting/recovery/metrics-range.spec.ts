import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const machine = DEVICE_IDS.gpuBox;
const end = Date.UTC(2026, 11, 7, 12);
interface Query { query: string; variables: { id: string; range: string } }

function processor(range: string) {
  const value = range === 'DAY' ? 97 : 23;
  const interval = range === 'DAY' ? 600_000 : 3_600_000;
  const points = [2, 1, 0].map(step => ({
    at: new Date(end - step * interval).toISOString(), value, min: value, max: value,
  }));
  return { kind: 'CPU_PERCENT', label: '', gpuIndex: null, points };
}

async function installMetrics(page: Page) {
  const ranges: string[] = [];
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['DeviceMetrics'], async route => {
    const { variables: { id, range } } = route.request().postDataJSON() as Query;
    if (id !== machine) return route.fallback();
    const firstDay = range === 'DAY' && !ranges.includes('DAY');
    ranges.push(range);
    if (firstDay) {
      return route.fulfill({ json: { errors: [{ message: 'Metrics unavailable', extensions: { code: 'CONFLICT' } }] } });
    }
    if (range === 'DAY') await pending;
    const metrics = range === 'HOUR' ? [] : [processor(range)];
    const device = { id, metricsSource: 'DAEMON', readings: null, storage: { drives: [] }, gpus: [], batteries: [], metrics };
    await route.fulfill({ json: { data: { device } } });
  });
  return { ranges, release };
}

async function capture(control: Locator, name: string) {
  await expect(control).toBeFocused();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect(control).not.toHaveCSS('outline-width', '0px');
  expect(await control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return [0.1, 0.9].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height * y)));
  })).toBe(true);
  await control.page().screenshot({ path: test.info().outputPath(name), scale: 'css', animations: 'disabled' });
}

async function releaseDay(page: Page, release: () => void) {
  const late = page.waitForResponse(response => {
    if (!response.url().endsWith('/graphql')) return false;
    const { query, variables } = response.request().postDataJSON() as Query;
    return query.includes('DeviceMetrics') && variables.id === machine && variables.range === 'DAY';
  });
  release();
  expect(await (await late).finished()).toBeNull();
  await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
}

for (const [width, theme] of [[1280, 'light'], [390, 'dark']] as const) {
  test.describe('Machine metrics at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });

    test('H67: a late day retry cannot replace the week selected by keyboard', async ({ page, watch }, info) => {
      await page.clock.setFixedTime(end);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const { ranges, release } = await installMetrics(page);
      await page.goto('/hosting/machines/' + machine);
      const panel = page.getByRole('region', { name: 'Resource metrics' });
      await expect(panel).toContainText('No metrics in the last hour.');
      await page.evaluate(() => document.fonts.ready);
      await panel.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await panel.getByRole('radio', { name: '1 hour', exact: true }).press('ArrowRight');
      const day = panel.getByRole('radio', { name: '24 hours' });
      const week = panel.getByRole('radio', { name: '7 days' });
      const retry = panel.getByRole('alert').getByRole('button', { name: 'Try again' });
      await expect(retry).toBeVisible();
      await expect(day).toHaveAttribute('aria-checked', 'true');
      await expect(day).toBeFocused();
      await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
      await capture(retry, 'day-failure.png');
      const chart = panel.getByRole('list', { name: 'The last 7 days' });
      try {
        await page.keyboard.press('Enter');
        await expect.poll(() => ranges).toEqual(['HOUR', 'DAY', 'DAY']);
        await expect(retry).toHaveCount(0);
        await expect(day).toBeFocused();
        await page.keyboard.press('ArrowRight');
        await expect(week).toBeFocused();
        await expect(chart.locator('b')).toContainText('23');
        await releaseDay(page, release);
      } finally {
        release();
      }
      await expect(week).toHaveAttribute('aria-checked', 'true');
      await expect(day).toHaveAttribute('aria-checked', 'false');
      await expect(panel).toContainText('60-minute buckets');
      await expect(chart.locator('b')).toContainText('23');
      await expect(chart.locator('b')).not.toContainText('97');
      await expect(chart.locator('.peak')).toContainText(/Peak in the last 7 days · 23\s*%/);
      await expect(panel.getByRole('alert')).toHaveCount(0);
      await capture(week, 'week-after-retry.png');
      expect(ranges).toEqual(['HOUR', 'DAY', 'DAY', 'WEEK']);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
