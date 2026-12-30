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

async function delayedRemoval(page: Page, outcome: 'stopped' | 'orphan') {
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
    const applicationRemove = outcome === 'orphan'
      ? { ...receipt, state: 'failed', reason: 'orphan' }
      : { ...receipt, state: 'stopped' };
    await route.fulfill({ json: { data: { applicationRemove } } });
  });
  return { requests, reads, release };
}

async function captureFocus(target: Locator, name: string) {
  await expect(target).toBeFocused();
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect(target).not.toHaveCSS('outline-width', '0px');
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name), scale: 'css', animations: 'disabled' });
}

async function submitRemoval(page: Page, theme: 'light' | 'dark') {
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
  return { dialog, status, close, opener };
}

async function checkOutcome(
  review: Awaited<ReturnType<typeof submitRemoval>>,
  fixture: Awaited<ReturnType<typeof delayedRemoval>>,
  capture: string,
) {
  const { dialog, status, close, opener } = review;
  await expect(status).toBeInViewport({ ratio: 1 });
  await expect(dialog).toContainText(id);
  await expect(dialog).toContainText(deviceId);
  await expect(dialog).not.toContainText(/Retention requested|volume count|Removed \d/i);
  await expect(dialog.getByRole('alert')).toHaveCount(0);
  await expect(dialog.getByRole('button')).toHaveCount(1);
  await captureFocus(close, capture);
  await close.page().keyboard.press('Enter');
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();
  expect(fixture.requests).toEqual([{ input }]);
  expect(fixture.reads).toEqual([{ id }, { id }]);
}

async function checkRetryHandoff(page: Page, theme: 'light' | 'dark') {
  const fixture = await delayedRemoval(page, 'stopped');
  const review = await submitRemoval(page, theme);
  const { dialog, status } = review;
  try {
    await dialog.getByRole('button', { name: 'Check again' }).press('Enter');
    await expect.poll(() => fixture.reads.length).toBe(2);
    const pending = dialog.getByRole('button', { name: 'Reading receipt' });
    await expect(pending).toBeFocused();
    await expect(pending).toBeDisabled();
  } finally {
    fixture.release();
  }
  await expect(status).toHaveText('The removal stopped. Check the application before you try again.');
  await captureFocus(status, 'retry-outcome.png');
  await page.keyboard.press('Tab');
  await checkOutcome(review, fixture, 'retry-close.png');
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Removal receipt at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });

    test('H88: a delayed stopped receipt preserves keyboard focus on Close', async ({ page, watch }, info) => {
      const fixture = await delayedRemoval(page, 'stopped');
      const review = await submitRemoval(page, theme);
      const { dialog, status, close } = review;
      try {
        const retry = dialog.getByRole('button', { name: 'Check again' });
        const widthBefore = await retry.evaluate(node => node.getBoundingClientRect().width);
        await retry.press('Enter');
        await expect.poll(() => fixture.reads.length).toBe(2);
        const pending = dialog.getByRole('button', { name: 'Reading receipt' });
        await expect(pending).toBeDisabled();
        await expect(dialog.getByRole('alert')).toHaveCount(0);
        await expect(dialog).not.toContainText('Check it again.');
        await expect(pending).toHaveAttribute('aria-busy', 'true');
        await expect(pending).toHaveCSS('opacity', '1');
        const label = pending.getByText('Reading receipt', { exact: true });
        await expect(label).toHaveCSS('opacity', '1');
        await expect(label).toBeInViewport({ ratio: 1 });
        expect(await pending.evaluate(node => node.getBoundingClientRect().width)).toBe(widthBefore);
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Shift+Tab' : 'Shift+Tab');
        await captureFocus(close, 'receipt-pending.png');
      } finally {
        fixture.release();
      }
      await expect(status).toHaveText('The removal stopped. Check the application before you try again.');
      await checkOutcome(review, fixture, 'receipt-stopped.png');
      expect(watch.pageErrors).toEqual([]);
    });

    test('H88: a focused receipt retry hands off to the stopped outcome', async ({ page, watch }) => {
      await checkRetryHandoff(page, theme);
      expect(watch.pageErrors).toEqual([]);
    });

    test('H88: reopening an unreadable receipt resumes the same removal after a machine restart', async ({ page, watch }) => {
      const fixture = await delayedRemoval(page, 'orphan');
      const review = await submitRemoval(page, theme);
      const { dialog, status, close, opener } = review;
      try {
        await expect(dialog).toContainText(id);
        await close.press('Escape');
        await expect(dialog).toHaveCount(0);
        await expect(opener).toBeFocused();
        await page.keyboard.press('Enter');
        await expect(dialog).toHaveCSS('opacity', '1');
        await expect(status).toHaveText('Queued for the machine.');
        await expect(dialog).toContainText(id);
        await expect(dialog.getByRole('button')).toHaveCount(1);
        await expect(dialog.getByRole('alert')).toHaveCount(0);
        await expect.poll(() => fixture.reads.length).toBe(2);
        await captureFocus(close, 'resumed-receipt.png');
      } finally {
        fixture.release();
      }
      await expect(status).toHaveText('The machine could not confirm the removal. Check the application before you try again.');
      await checkOutcome(review, fixture, 'orphan-receipt.png');
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
