import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const deviceId = DEVICE_IDS.gpuBox;
const first = '0190a000-0000-7000-8002-000000000013';
const replacement = '0190a000-0000-7000-8002-000000000014';
const cursor = 'older-installs';

async function historyPages(page: Page) {
  const reads: unknown[] = [];
  await onOperations(page, ['HostingApplyRecoveryPage'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { input: unknown } };
    reads.push(variables.input);
    if (reads.length === 3) {
      return route.fulfill({ json: { errors: [{ message: 'History unavailable', extensions: { code: 'INTERNAL' } }] } });
    }
    const row = {
      deviceId, applicationId: '0190a000-0000-7000-8002-000000000015', queuedAt: '2026-12-11T15:00:00Z',
      operationId: reads.length === 2 ? first : replacement, requestId: null, source: 'DIRECT',
      state: 'DONE', failure: null, observedHealth: 'HEALTHY',
    };
    const rows = reads.length === 1 ? [] : [row];
    const nextCursor = reads.length === 2 ? cursor : null;
    return route.fulfill({ json: { data: { hostingApplyRecovery: { rows, nextCursor } } } });
  });
  return reads;
}

for (const [width, theme] of [[1280, 'light'], [390, 'dark']] as const) {
  test.describe('Recover installs at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ signedIn: true, hasTouch: phone, viewport: { width, height: 844 }, reducedMotion: 'reduce' });

    test('H77 keeps the first page after older installs fail and restarts with the same filters', async ({ page, watch }, info) => {
      const reads = await historyPages(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting/install-history?device=' + deviceId);
      const history = page.getByRole('region', { name: 'Recover installs' });
      const source = history.getByRole('combobox', { name: 'Source' });
      const refresh = history.getByRole('button', { name: 'Refresh results' });
      const older = history.getByRole('button', { name: 'Load older installs' });
      const rows = history.getByRole('list', { name: 'Recovered installs' });
      await expect(history.getByText('No installs match these filters.')).toBeVisible();
      await source.selectOption({ label: 'Direct submission' });
      if (phone) await refresh.tap();
      else await refresh.press('Enter');
      await expect(rows.getByText(first, { exact: true })).toBeVisible();
      if (phone) await older.tap();
      else await older.press('Enter');

      const error = history.getByRole('status').filter({ hasText: 'Could not read install history' });
      await expect(error).toContainText('Refresh the results to start again.');
      await expect(older).toHaveCount(0);
      await expect(rows.getByText(first, { exact: true })).toBeVisible();
      await expect(source).toHaveValue('DIRECT');
      await expect(error).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('history-failure.png'), scale: 'css' });
      if (phone) {
        const nav = page.getByRole('navigation', { name: 'Main', exact: true });
        const top = await nav.evaluate(node => node.getBoundingClientRect().top);
        expect(await error.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(top);
        await refresh.tap();
      } else {
        await expect(refresh).toBeFocused();
        await expect(refresh).toBeInViewport({ ratio: 1 });
        await page.keyboard.press('Enter');
      }

      await expect(rows.getByText(replacement, { exact: true })).toBeVisible();
      await expect(rows.getByRole('listitem')).toHaveCount(1);
      await expect(rows.getByText(first, { exact: true })).toHaveCount(0);
      await expect(error).toHaveCount(0);
      await expect(older).toHaveCount(0);
      await expect(source).toHaveValue('DIRECT');
      const filter = { deviceId, applicationId: null, source: 'DIRECT', state: null, after: null };
      expect(reads).toEqual([{ deviceId, applicationId: null, after: null }, filter, { ...filter, after: cursor }, filter]);
      await page.screenshot({ path: info.outputPath('history-recovered.png'), scale: 'css' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
