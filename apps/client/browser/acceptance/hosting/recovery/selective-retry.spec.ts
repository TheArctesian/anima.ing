import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { readings } from '../fixtures/readings';

test.use({ signedIn: true, viewport: { width: 1280, height: 800 } });

async function outdatedHub(page: Page) {
  await readings(page, 'current');
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  const calls = { machines: 0, healthy: 0, inventory: 0, routes: 0 };
  await page.route('**/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { deviceId: string } };
    const unavailable = (field: string) => route.fulfill({ json: { errors: [{ message: 'Unknown field "' + field + '" on type "Query".' }] } });
    if (query.includes('query HostingMachines')) {
      calls.machines++;
      const edges = [DEVICE_IDS.gpuBox, DEVICE_IDS.macMini].map(id => ({
        node: { id, name: 'atlas', status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } },
      }));
      return route.fulfill({ json: { data: { devices: { edges, pageInfo: { endCursor: null, hasNextPage: false } } } } });
    }
    if (query.includes('query Containers(')) {
      if (variables.deviceId === DEVICE_IDS.gpuBox) {
        calls.healthy++;
        return route.fallback();
      }
      calls.inventory++;
      if (calls.inventory === 1) return unavailable('containers');
      await pending;
      return route.fulfill({ json: { data: { containers: [] } } });
    }
    if (query.includes('query ApplicationRoutes')) {
      calls.routes++;
      if (calls.routes === 2) await pending;
      if (calls.routes < 3) return unavailable('applicationRoutes');
    }
    return route.fallback();
  });
  return { calls, release };
}

for (const theme of ['dark', 'light']) {
  test('DS-08: retry only missing Hub data after partial recovery in ' + theme, async ({ page, watch }, info) => {
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const { calls, release } = await outdatedHub(page);
    await page.goto('/hosting');
    const overview = page.getByRole('region', { name: 'Overview', exact: true });
    const notice = overview.locator('details').filter({ hasText: 'Update the Hub' });
    const summary = notice.locator('summary');
    const retry = notice.getByRole('button', { name: 'Try again' });
    const totals = overview.getByRole('link');
    await expect(summary).toContainText('Hub update required for 1 machine');
    await summary.press('Enter');
    await expect(notice.locator('code')).toHaveText(DEVICE_IDS.macMini);
    await expect(notice.getByText('Application routes', { exact: true })).toBeVisible();
    await expect(totals.nth(1)).toContainText('Partial');
    await page.screenshot({ path: info.outputPath('both.png'), animations: 'disabled' });
    const left = () => retry.evaluate(button => button.getBoundingClientRect().left);
    const start = await left();
    try {
      await retry.press('Enter');
      await expect(summary).toContainText('Checking the Hub');
      await expect(retry).toBeDisabled();
      await page.keyboard.press('Enter');
      await expect.poll(() => ({ ...calls })).toEqual({ machines: 1, healthy: 1, inventory: 2, routes: 2 });
      await page.screenshot({ path: info.outputPath('busy.png'), animations: 'disabled' });
    } finally {
      release();
    }
    await expect(retry).toBeEnabled();
    await expect(retry).toBeFocused();
    await expect(notice.getByRole('listitem')).toHaveText(['Application routes']);
    await expect(totals.nth(1)).not.toContainText('Partial');
    await page.screenshot({ path: info.outputPath('partial.png'), animations: 'disabled' });
    expect.soft(Math.abs(await left() - start)).toBeLessThan(1);
    await page.keyboard.press('Enter');
    await expect(notice).toHaveCount(0);
    await expect(totals.nth(2)).not.toContainText(/Reading|Not read/);
    expect(calls).toEqual({ machines: 1, healthy: 1, inventory: 2, routes: 3 });
    await page.screenshot({ path: info.outputPath('ready.png'), animations: 'disabled' });
    await expect(totals.nth(2)).toBeFocused({ timeout: 2000 });
    expect(watch.pageErrors).toEqual([]);
  });
}
