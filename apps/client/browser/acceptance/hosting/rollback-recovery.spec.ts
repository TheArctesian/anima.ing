import { checkAlertContrast } from './recovery/alert-contrast';
import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const applicationId = '0190a000-0000-7000-8006-000000000084';
const deviceId = '0190a000-0000-7000-8002-000000000084';
const apply = { id: 'apply-updated', applicationId, deviceId, state: 'done', reason: null, health: 'healthy' };
const receipt = { ...apply, id: '0190a000-0000-7000-8004-000000000084', state: 'queued', health: null, dataNotRestored: null };
const refusal = 'Installation verification is busy.';

async function start(page: Page, foreign = false) {
  const writes: unknown[] = [];
  const reads: unknown[] = [];
  await onOperations(page, ['HostingApplyTargets'], route => route.fulfill({
    json: { data: { applicationApplyTargets: [{ id: deviceId, name: 'atlas' }] } },
  }));
  await onOperations(page, ['HostingApplyStatus'], route => {
    expect((route.request().postDataJSON() as { variables: unknown }).variables).toEqual({ id: apply.id });
    return route.fulfill({ json: { data: { applicationApply: apply } } });
  });
  await onOperations(page, ['HostingQueueBack'], route => {
    writes.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (writes.length === 1 && !foreign) {
      return route.fulfill({ json: { errors: [{ message: refusal, extensions: { code: 'CONFLICT' } }] } });
    }
    const queueApplicationBack = foreign ? { ...receipt, applicationId: 'different-application' } : receipt;
    return route.fulfill({ json: { data: { queueApplicationBack } } });
  });
  await onOperations(page, ['HostingBackStatus'], route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const applicationBack = reads.length === 1 ? { ...receipt, deviceId: 'other', state: 'done' }
      : { ...receipt, state: 'done', health: 'unhealthy', dataNotRestored: true };
    return route.fulfill({ json: { data: { applicationBack } } });
  });
  await page.goto('/hosting');
  await page.getByRole('button', { name: 'Deploy Compose' }).click();
  const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
  await dialog.getByText('Track an apply').click();
  await dialog.getByRole('textbox', { name: 'Apply ID' }).fill(apply.id);
  await dialog.getByRole('button', { name: 'Check status' }).click();
  const panel = dialog.getByRole('region', { name: 'Earlier images' });
  const open = panel.getByRole('button', { name: 'Go back to earlier images' });
  await expect(open).toBeVisible();
  return { panel, open, writes, reads, cancel: panel.getByRole('button', { name: 'Cancel rollback' }),
    queue: panel.getByRole('button', { name: 'Queue image rollback' }) };
}

async function capture(panel: Locator, action: Locator, file: string, phone: boolean) {
  await action.evaluate(el => el.scrollIntoView({ block: 'center' }));
  await panel.page().screenshot({ path: test.info().outputPath(file + '.png'), animations: 'disabled', scale: 'css' });
  expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  await expect(action).toBeInViewport({ ratio: 1 });
  if (phone) expect((await action.boundingBox())?.height).toBeGreaterThanOrEqual(44);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [800, 'light'], [1280, 'dark'], [1280, 'light']] as const) {
  const phone = width < 768;
  test.describe('H91 rollback at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('cancel, retry a refusal, reject a foreign status and recover an unhealthy result', async ({ page }) => {
      await page.addInitScript(mode => localStorage.setItem('anima.theme', mode), theme);
      const { panel, open, queue, cancel, writes, reads } = await start(page);
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
      await capture(panel, open, 'idle', phone);
      if (width === 320) {
        for (const name of ['Close', 'New apply']) {
          const action = page.getByRole('dialog').getByRole('button', { name, exact: true });
          expect(await action.evaluate(el => el.scrollWidth <= el.clientWidth && el.clientHeight >= 44)).toBe(true);
        }
      }
      await activate(open);
      await expect(panel.getByRole('heading')).toBeFocused();
      await expect(panel).toContainText('Volumes keep their current data');
      await expect(panel).toContainText(applicationId);
      await expect(panel).toContainText(deviceId);
      await capture(panel, cancel, 'review', phone);
      await activate(cancel);
      await expect(open).toBeFocused();
      expect(writes).toEqual([]);
      await activate(open);
      await activate(queue);
      const alert = panel.getByRole('alert');
      await expect(alert).toHaveText(refusal);
      await checkAlertContrast(alert);
      await capture(panel, queue, 'refused', phone);
      await activate(queue);
      await expect(panel).toContainText(receipt.id);
      await expect(panel.getByRole('button', { name: 'Queue image rollback' })).toHaveCount(0);
      await expect(alert).toContainText('different rollback receipt');
      await expect(panel.getByRole('status')).toContainText('Last observed. Queued for the device.');
      const retry = panel.getByRole('button', { name: 'Read rollback status again' });
      await capture(panel, retry, 'foreign', phone);
      await activate(retry);
      await expect(alert).toHaveCount(0);
      await expect(panel.getByRole('status')).toContainText('unhealthy service');
      await expect(panel).toContainText('The data in its volumes was not brought back.');
      await expect(panel.getByRole('button')).toHaveCount(0);
      expect(writes).toEqual([{ applicationId }, { applicationId }]);
      expect(reads).toEqual([{ id: receipt.id }, { id: receipt.id }]);
    });
  });
}

test('H91 an uncertain queue receipt cannot be resubmitted by cancelling and reopening review', async ({ page }) => {
  const { panel, open, queue, cancel, writes, reads } = await start(page, true);
  await open.press('Enter');
  await queue.press('Enter');
  await expect(panel.getByRole('alert')).toContainText('different rollback receipt');
  await expect(cancel).toBeEnabled();
  await expect(queue).toBeDisabled();
  await cancel.press('Enter');
  await expect(open).toBeFocused();
  await open.press('Enter');
  await expect(queue).toBeDisabled();
  expect(writes).toEqual([{ applicationId }]);
  expect(reads).toEqual([]);
});
