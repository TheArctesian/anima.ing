import type { Locator, Page } from '@playwright/test';
import { copy, GIB } from '../../../../src/lib/model-copies/fixtures/copies';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { checkAlertContrast } from '../recovery/alert-contrast';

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

async function ring(control: Locator) {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.outline = 'var(--border-focus) solid var(--focus-ring)';
    node.append(probe);
    const expected = getComputedStyle(probe);
    const actual = getComputedStyle(node);
    const visible = node.matches(':focus-visible') && actual.outlineStyle === 'solid' &&
      parseFloat(actual.outlineWidth) > 0 && actual.outlineWidth === expected.outlineWidth &&
      actual.outlineColor === expected.outlineColor;
    probe.remove();
    return visible;
  })).toBe(true);
}

async function tabTo(control: Locator) {
  const tab = process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab';
  for (let step = 0; step < 6; step++) {
    await control.page().keyboard.press(tab);
    if (await control.evaluate(node => document.activeElement === node)) break;
  }
  await ring(control);
}

async function openCopy(opener: Locator, other: Locator, phone: boolean) {
  if (phone) return opener.tap();
  // Start one row earlier so Firefox sees a keyboard transition before activation.
  await other.getByRole('button', { name: /^Details for / }).focus();
  await tabTo(opener);
  await opener.page().keyboard.press('Enter');
}

async function closeCopy(page: Page, phone: boolean) {
  if (phone) return page.getByRole('dialog').getByRole('button', { name: 'Close', exact: true }).tap();
  await tabTo(page.getByRole('button', { name: 'Close inspector', exact: true }));
  await page.keyboard.press('Enter');
}

async function checkDetail(detail: Locator) {
  await expect(detail).toHaveRole('region');
  await expect(detail).toHaveAccessibleName(active.address + ' on ' + active.place.name);
}

async function checkReason(row: Locator, selected: boolean) {
  await expect(row).toHaveClass(/\bwash\b/);
  if (selected) await expect(row).toHaveClass(/\bchosen\b/);
  else await expect(row).not.toHaveClass(/\bchosen\b/);
  const reason = row.getByText(issue, { exact: true });
  await expect(reason).toBeVisible();
  await checkAlertContrast(reason);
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
      await openCopy(opener, other, phone);

      const detail = page.locator('section[id$="-copy-details-overview"]');
      const identity = detail.getByText(active.id, { exact: true });
      await checkDetail(detail);
      await expect(identity).toBeVisible();
      await expect(detail).toContainText(active.repository);
      await expect(detail).toContainText('2.0 GiB of 5.0 GiB');
      if (!phone) await ring(opener);
      await capture(detail, 'transfer');
      const initial = feed.reads();
      feed.stop();
      // Leave the inspector open and let CopiesPage issue its own quiet refresh.
      await expect(detail.getByText('Failed', { exact: true })).toBeVisible();
      expect(feed.reads()).toBeGreaterThan(initial);
      await checkDetail(detail);
      await expect(identity).toBeVisible();
      await expect(detail).not.toContainText(peer.id);
      await expect(detail).not.toContainText('Transferred');
      await expect(detail).toContainText(issue);
      if (!phone) await ring(opener);
      // On phones the modal covers the selected row until the inspector closes.
      if (!phone) await checkReason(row, true);
      await capture(detail, 'failed-detail');
      await closeCopy(page, phone);
      await expect(detail).toHaveCount(0);
      await expect(opener).toBeFocused();
      await expect(opener).toHaveAttribute('aria-expanded', 'false');
      await expect(bar).toHaveCount(0);
      await expect(row.getByText('Failed', { exact: true })).toBeVisible();
      await checkReason(row, false);
      await expect(other.getByText('Downloaded', { exact: true })).toBeVisible();
      await expect(other).not.toContainText(issue);
      if (!phone) await ring(opener);
      await capture(row, 'failed-row');
      for (const operation of ['HostingPullModel', 'HostingRemoveModelCopy', 'HostingKeepModelCopy', 'HostingValidateModelCopy']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
