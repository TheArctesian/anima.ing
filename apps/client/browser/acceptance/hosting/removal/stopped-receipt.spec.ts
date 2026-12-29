import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { readings } from '../fixtures/readings';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const applicationId = '0190a000-0000-7000-8002-0000000000a1';
const deviceId = DEVICE_IDS.gpuBox;
const input = { applicationId, volumes: true, images: false };
const id = '0190a000-0000-7000-8500-000000000088';

async function stoppedRemoval(page: Page) {
  await readings(page, 'current');
  const containers = ['web', 'db'].map((name, index) => ({
    id: (index ? 'b' : 'a').repeat(64), name: 'mosaic-' + name,
    managedApplicationId: applicationId, image: 'example.invalid/web:1',
  }));
  const receipt = { ...input, id, deviceId, reason: null, removed: null };
  let release!: () => void;
  const delayed = new Promise<void>(resolve => { release = resolve; });
  const requests: unknown[] = [];
  const reads: unknown[] = [];
  await onOperations(page, ['HostingRemovalMembers'], route => route.fulfill({ json: { data: { containers } } }));
  await onOperations(page, ['HostingRemovalRoutes'], route => route.fulfill({ json: { data: { applicationRoutes: [] } } }));
  await onOperations(page, ['HostingQueueRemoval'], route => {
    requests.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { queueApplicationRemove: { ...receipt, state: 'queued' } } } });
  });
  await onOperations(page, ['HostingRemovalStatus'], async route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (reads.length === 1) return route.fulfill({ json: { data: { applicationRemove: null } } });
    await delayed;
    await route.fulfill({ json: { data: { applicationRemove: { ...receipt, state: 'stopped' } } } });
  });
  return { requests, reads, release };
}

async function captureClose(close: Locator, name: string) {
  await expect(close).toBeFocused();
  await expect(close).toHaveCSS('outline-style', 'solid');
  await expect(close).not.toHaveCSS('outline-width', '0px');
  await expect(close).toBeInViewport({ ratio: 1 });
  expect(await close.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await close.page().screenshot({ path: test.info().outputPath(name), scale: 'css', animations: 'disabled' });
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Removal receipt at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });

    test('H88: a delayed stopped receipt preserves keyboard focus on Close', async ({ page, watch }, info) => {
      const fixture = await stoppedRemoval(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting');
      await page.getByRole('button', { name: 'mosaic on atlas', exact: true }).press('Enter');
      const details = page.getByRole('table', { name: 'Details for mosaic on atlas' });
      const opener = details.getByRole('button', { name: 'Remove mosaic' });
      await opener.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
      await expect(dialog).toContainText('None returned for this application and machine.');
      const volumes = dialog.getByRole('checkbox', { name: /Also delete/ });
      await expect(volumes).not.toBeChecked();
      await volumes.press('Space');
      const submit = dialog.getByRole('button', { name: 'Remove mosaic' });
      await expect(submit).toBeDisabled();
      await dialog.getByRole('textbox').fill('mosaic');
      await submit.press('Enter');
      const status = dialog.getByRole('status');
      await expect(dialog.getByRole('alert')).toContainText('latest state of this receipt is unavailable');
      await expect(status).toHaveText('Queued for the machine.');
      const close = dialog.getByRole('button', { name: 'Close', exact: true });
      try {
        await dialog.getByRole('button', { name: 'Check again' }).press('Enter');
        await expect.poll(() => fixture.reads.length).toBe(2);
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Shift+Tab' : 'Shift+Tab');
        await captureClose(close, 'receipt-pending.png');
      } finally {
        fixture.release();
      }
      await expect(status).toHaveText('The removal stopped. Check the application before you try again.');
      await expect(status).toBeInViewport({ ratio: 1 });
      await expect(dialog).toContainText(id);
      await expect(dialog).toContainText(deviceId);
      await expect(dialog).not.toContainText(/Retention requested|volume count|Removed \d/i);
      await expect(dialog.getByRole('alert')).toHaveCount(0);
      await expect(dialog.getByRole('button')).toHaveCount(1);
      await captureClose(close, 'receipt-stopped.png');
      await page.keyboard.press('Enter');
      await expect(dialog).toHaveCount(0);
      await expect(opener).toBeFocused();
      expect(fixture.requests).toEqual([{ input }]);
      expect(fixture.reads).toEqual([{ id }, { id }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
