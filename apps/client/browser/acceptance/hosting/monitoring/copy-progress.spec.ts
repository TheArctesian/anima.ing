import type { Locator, Page } from '@playwright/test';
import { copy, GIB } from '../../../../src/lib/model-copies/fixtures/copies';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const progress = { bytes: 2 * GIB, totalBytes: 5 * GIB, bytesPerSecond: 10485760, secondsLeft: 300 };
const active = copy({ id: 'copy-pop-qwen', state: 'DOWNLOADING', progress });
const failed = copy({ id: active.id, state: 'FAILED', reason: 'checksum' });
const peer = copy({ id: 'copy-peer-qwen', place: { id: 'm-nas', kind: 'MACHINE', name: 'nas' } });
const issue = 'A file did not match its SHA-256 value.';

async function inventory(page: Page) {
  let stopped = false;
  let reads = 0;
  await onOperations(page, ['HostingFoundModels'], route => route.fulfill({ json: { data: { foundModels: [] } } }));
  await onOperations(page, ['HostingModelCopies'], route => {
    reads++;
    const modelCopies = [stopped ? failed : active, peer];
    return route.fulfill({ json: { data: { modelCopies } } });
  });
  return {
    stop() { stopped = true; },
    reads: () => reads,
  };
}

async function capture(target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { top, bottom, left, width } = node.getBoundingClientRect();
    const nav = document.getElementById('main-nav')?.getBoundingClientRect();
    const limit = nav && nav.width > nav.height ? nav.top : innerHeight;
    return node.scrollWidth <= node.clientWidth + 1 && bottom <= limit && top >= 0 && left >= 0 && left + width <= innerWidth;
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

for (const [width, theme] of [[390, 'dark'], [1440, 'light']] as const) {
  test.describe('Model download observation at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 900 }, hasTouch: phone });

    test('PULL-007: keep the selected machine while a download fails with a checksum issue', async ({ page, hub, watch }) => {
      const feed = await inventory(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting/models');
      await expect(page.locator('[data-section="hosting-models"]')).toHaveCount(1);
      const details = (machine: string) => page.getByRole('button', { name: 'Details for ' + active.address + ' on ' + machine, exact: true });
      const opener = details(active.place.name);
      const row = page.locator('tr').filter({ has: opener });
      const other = page.locator('tr').filter({ has: details(peer.place.name) });
      const bar = row.getByRole('progressbar', { name: 'Download of ' + active.address });
      await expect(bar).toHaveJSProperty('value', 40);
      await expect(row.getByText('Downloading', { exact: true })).toBeVisible();
      await expect(other.getByText('Downloaded', { exact: true })).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await capture(row, 'downloading');
      if (phone) await opener.tap();
      else await opener.press('Enter');

      const detail = page.getByRole('region', { name: active.address + ' on ' + active.place.name, exact: true });
      const identity = detail.getByText(active.id, { exact: true });
      await expect(identity).toBeVisible();
      await expect(detail).toContainText(active.repository);
      await expect(detail).toContainText('2.0 GiB of 5.0 GiB');
      await capture(detail, 'transfer');
      const initial = feed.reads();
      feed.stop();
      // Leave the inspector open and let CopiesPage issue its own quiet refresh.
      await expect(detail.getByText('Failed', { exact: true })).toBeVisible();
      expect(feed.reads()).toBeGreaterThan(initial);
      await expect(identity).toBeVisible();
      await expect(detail).not.toContainText(peer.id);
      await expect(detail).not.toContainText('Transferred');
      await expect(detail).toContainText(issue);
      await capture(detail, 'failed-detail');
      if (phone) await page.getByRole('dialog').getByRole('button', { name: 'Close', exact: true }).tap();
      else await page.getByRole('button', { name: 'Close inspector', exact: true }).press('Enter');
      await expect(detail).toHaveCount(0);
      await expect(opener).toBeFocused();
      await expect(opener).toHaveAttribute('aria-expanded', 'false');
      await expect(bar).toHaveCount(0);
      await expect(row.getByText('Failed', { exact: true })).toBeVisible();
      await expect(row.getByText(issue, { exact: true })).toBeVisible();
      await expect(other.getByText('Downloaded', { exact: true })).toBeVisible();
      await expect(other).not.toContainText(issue);
      await capture(row, 'failed-row');
      for (const operation of ['HostingPullModel', 'HostingRemoveModelCopy', 'HostingKeepModelCopy', 'HostingValidateModelCopy']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
