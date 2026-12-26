import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { DEVICE_IDS } from '../../screens';

const operationId = '0190a000-0000-7000-8002-000000000014';
const applicationId = '0190a000-0000-7000-8002-000000000015';
const deviceId = DEVICE_IDS.nas;

for (const width of [320, 1280]) {
  const phone = width === 320;
  test.describe('Install receipt at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: phone, reducedMotion: 'reduce', viewport: { width, height: 844 } });

    test('keep confirmed progress after two failed reads and resume the same operation', async ({ page, watch }) => {
      let reads = 0;
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'dark' : 'light');
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query, variables } = route.request().postDataJSON() as { query: string; variables: { id?: string } };
        if (query.includes('query HostingApplyRecoveryPage')) {
          const row = { operationId, applicationId, deviceId, queuedAt: '2026-12-11T15:00:00Z',
            requestId: null, source: 'DIRECT', state: 'RUNNING', failure: null, observedHealth: null };
          return route.fulfill({ json: { data: { hostingApplyRecovery: { rows: [row], nextCursor: null } } } });
        }
        if (!query.includes('query HostingInstallObservation')) return route.fallback();
        expect(variables.id).toBe(operationId);
        reads++;
        if (reads === 2 || reads === 3) return route.fulfill({ json: { errors: [{ message: 'Synthetic failure' }] } });
        const applicationApply = { id: operationId, applicationId, deviceId,
          state: reads === 1 ? 'running' : 'done', health: reads === 1 ? null : 'healthy' };
        return route.fulfill({ json: { data: { applicationApply } } });
      });
      await page.goto('/hosting/install-history?device=' + deviceId);
      const inspect = page.getByRole('button', { name: 'Inspect operation' });
      if (phone) await inspect.tap();
      else await inspect.press('Enter');
      const progress = page.getByRole('region', { name: 'Install progress' });
      const retry = progress.getByRole('button', { name: 'Retry status read' });
      await expect(progress.getByText('Running', { exact: true })).toBeVisible();
      await expect(retry).toBeVisible();
      if (phone) await retry.tap();
      else await retry.press('Enter');
      await expect.poll(() => reads).toBe(3);
      await expect(retry).toBeEnabled();
      await expect(progress.getByRole('status')).toContainText('Showing the last confirmed state');
      await expect(progress.getByText('Running', { exact: true })).toBeVisible();
      if (!phone) await expect(retry).toBeFocused();
      await expect(retry).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('stale.png'), scale: 'css' });
      if (phone) await retry.tap();
      else await retry.press('Enter');
      await expect(progress.getByText('Completed', { exact: true })).toBeVisible();
      await expect(progress.getByText('Healthy', { exact: true })).toBeVisible();
      await expect(retry).toHaveCount(0);
      expect(reads).toBe(4);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
