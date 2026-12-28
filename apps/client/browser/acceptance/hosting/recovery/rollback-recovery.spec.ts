import { checkAlertContrast } from './alert-contrast';
import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const applicationId = '0190a000-0000-7000-8006-000000000084';
const deviceId = '0190a000-0000-7000-8002-000000000084';
const apply = { id: 'apply-updated', applicationId, deviceId, state: 'done', reason: null, health: 'healthy' };
const receipt = { ...apply, id: '0190a000-0000-7000-8004-000000000084', state: 'queued', health: null, dataNotRestored: null };
const refusal = 'Installation verification is busy.';

const otherId = '0190a000-0000-7000-8004-000000000085';

function statusAt(read: number, missing: boolean) {
  if (missing) {
    if (read === 1) return null;
    return { ...receipt, id: read === 2 ? otherId : receipt.id, state: 'done', health: 'healthy', dataNotRestored: true };
  }
  return read === 1 ? { ...receipt, deviceId: 'other', state: 'done' }
    : { ...receipt, state: 'done', health: 'unhealthy', dataNotRestored: true };
}

async function start(page: Page, scenario: 'refusal' | 'foreign' | 'missing' | 'lost' | 'internal' | 'malformed' = 'refusal', held?: Promise<void>) {
  const writes: unknown[] = [];
  const reads: unknown[] = [];
  await onOperations(page, ['HostingApplyTargets'], route => route.fulfill({
    json: { data: { applicationApplyTargets: [{ id: deviceId, name: 'atlas' }] } },
  }));
  await onOperations(page, ['HostingApplyStatus'], route => {
    expect((route.request().postDataJSON() as { variables: unknown }).variables).toEqual({ id: apply.id });
    return route.fulfill({ json: { data: { applicationApply: apply } } });
  });
  await onOperations(page, ['HostingQueueBack'], async route => {
    writes.push((route.request().postDataJSON() as { variables: unknown }).variables);
    await held;
    if (scenario === 'lost') return route.abort('failed');
    if (scenario === 'malformed') return route.fulfill({ json: { data: { queueApplicationBack: null } } });
    if (scenario === 'internal') return route.fulfill({ json: { errors: [{ message: 'Unexpected failure.', extensions: { code: 'INTERNAL' } }] } });
    if (writes.length === 1 && scenario === 'refusal') {
      return route.fulfill({ json: { errors: [{ message: refusal, extensions: { code: 'CONFLICT' } }] } });
    }
    const queueApplicationBack = scenario === 'foreign' ? { ...receipt, applicationId: 'different-application' } : receipt;
    return route.fulfill({ json: { data: { queueApplicationBack } } });
  });
  await onOperations(page, ['HostingBackStatus'], route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const applicationBack = statusAt(reads.length, scenario === 'missing');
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
  if (phone) {
    // Firefox can lose precision subtracting fractional endpoints in Playwright's boundingBox.
    const target = await action.evaluate(el => {
      const box = el.getBoundingClientRect();
      const clear = [box.top + 1, box.bottom - 1].every(y => el.contains(document.elementFromPoint(box.x + box.width / 2, y)));
      return { height: box.height, clear };
    });
    expect(target.height).toBeGreaterThanOrEqual(44);
    expect(target.clear).toBe(true);
  }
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
  const { panel, open, queue, cancel, writes, reads } = await start(page, 'foreign');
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

for (const [width, theme] of [[390, 'light'], [1280, 'dark']] as const) {
  const phone = width < 768;
  test.describe('H91 receipt identity at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('a missing status and a different rollback on the same application keep the original receipt', async ({ page, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const { panel, open, queue, writes, reads } = await start(page, 'missing');
      const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
      await activate(open);
      await activate(queue);
      const alert = panel.getByRole('alert');
      const status = panel.getByRole('status');
      const retry = panel.getByRole('button', { name: 'Read rollback status again' });
      for (const [shot, message] of [
        ['missing', 'The rollback status is unavailable. Read the same receipt again.'],
        ['mismatch', 'The Hub returned a different rollback receipt.'],
      ] as const) {
        await expect(alert).toHaveText(message);
        await checkAlertContrast(alert);
        await expect(status).toHaveText('Last observed. Queued for the device.');
        await expect(panel).toContainText(receipt.id);
        await expect(panel).not.toContainText(otherId);
        await expect(queue).toHaveCount(0);
        await expect(retry).toBeEnabled();
        await capture(panel, retry, shot, phone);
        await activate(retry);
      }
      await expect(status).toContainText('The application is healthy.');
      await expect(status).toContainText('The data in its volumes was not brought back.');
      await expect(alert).toHaveCount(0);
      await expect(panel.getByRole('button')).toHaveCount(0);
      await expect(panel).toContainText(receipt.id);
      await status.evaluate(el => el.scrollIntoView({ block: 'center' }));
      await page.screenshot({ path: info.outputPath('confirmed.png'), scale: 'css', animations: 'disabled' });
      expect(reads).toEqual([{ id: receipt.id }, { id: receipt.id }, { id: receipt.id }]);
      expect(writes).toEqual([{ applicationId }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const [width, scenario] of [[390, 'lost'], [1280, 'internal'], [320, 'malformed']] as const) {
  const phone = width < 768;
  test.describe('H91 unconfirmed rollback at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('a ' + scenario + ' queue response blocks another submission through cancel and reopen', async ({ page, watch }, info) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'light' : 'dark');
      const { panel, open, queue, cancel, writes, reads } = await start(page, scenario);
      const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
      await activate(open);
      await activate(queue);
      const alert = panel.getByRole('alert');
      await expect(alert).toBeVisible({ timeout: 3000 });
      if (!phone) await expect(alert).toBeFocused({ timeout: 2000 });
      await page.screenshot({ path: info.outputPath('outcome.png'), scale: 'css' });
      await expect(queue).toBeDisabled({ timeout: 1500 });
      await expect(alert).toContainText('Check application History');
      await expect(alert).toBeInViewport({ ratio: 1 });
      await checkAlertContrast(alert);
      await expect(panel.getByRole('status')).toHaveCount(0);
      await expect(cancel).toBeEnabled();
      await activate(cancel);
      await expect(open).toBeFocused();
      await activate(open);
      await expect(queue).toBeDisabled();
      await expect(alert).toContainText('Check application History');
      await capture(panel, cancel, 'reopened', phone);
      if (scenario === 'lost') {
        const toast = page.getByText('We can’t reach your hub', { exact: true });
        await expect(toast).toBeVisible();
        const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
        for (const name of ['Close', 'New apply']) {
          const button = dialog.getByRole('button', { name, exact: true });
          await expect.poll(() => button.evaluate(node => {
            const box = node.getBoundingClientRect();
            return [box.top + 2, box.top + box.height / 2, box.bottom - 2].every(y =>
              node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
          }), { timeout: 2000 }).toBe(true);
          await button.tap({ trial: true });
        }
        await expect(toast).toBeVisible();
        await page.screenshot({ path: info.outputPath('clearance.png'), scale: 'css', animations: 'disabled' });
      }
      expect(writes).toEqual([{ applicationId }]);
      expect(reads).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('H91 closing Deploy Compose during queue', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

  for (const scenario of ['internal', 'missing'] as const) {
    test('retain the ' + scenario + ' result across dialog close and a different apply', async ({ page, watch }, info) => {
      let release!: () => void;
      const held = new Promise<void>(resolve => { release = resolve; });
      const { panel, open, queue, writes, reads } = await start(page, scenario, held);
      const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
      const close = dialog.getByRole('button', { name: 'Close', exact: true });
      const launch = page.getByRole('button', { name: 'Deploy Compose' });
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
      try {
        await open.tap();
        await queue.tap();
        await expect.poll(() => writes.length).toBe(1);
        await close.tap();
        await expect(dialog).toHaveCount(0);
        await launch.tap();
        await expect(queue).toHaveAttribute('aria-busy', 'true', { timeout: 2000 });
        await expect(queue).toBeDisabled();
        await expect(dialog).toHaveCSS('opacity', '1');
        await capture('pending');
        if (scenario === 'internal') {
          await close.tap();
          await expect(dialog).toHaveCount(0);
        }
      } finally {
        release();
      }
      if (scenario === 'internal') {
        await expect(dialog).toHaveCount(0);
        await launch.tap();
        await expect(panel.getByRole('alert')).toContainText('Check application History');
        await expect(queue).toBeDisabled();
      } else {
        await expect(panel).toContainText(receipt.id);
        await expect(panel.getByRole('alert')).toContainText('Read the same receipt again');
        await expect(queue).toHaveCount(0);
      }
      await close.tap();
      await expect(dialog).toHaveCount(0);
      await launch.tap();
      await expect(dialog).toHaveCSS('opacity', '1');
      await expect(panel.getByRole('alert')).toContainText(scenario === 'internal' ? 'Check application History' : 'Read the same receipt again');
      await expect(open).toHaveCount(0);
      await capture('retained');
      await switchApply(page, otherId);
      await expect(open).toBeVisible();
      await open.tap();
      await expect(queue).toBeEnabled();
      await switchApply(page, apply.id);
      if (scenario === 'internal') await expect(queue).toBeDisabled();
      else await expect(panel).toContainText(receipt.id);
      await expect(open).toHaveCount(0);
      expect(writes).toEqual([{ applicationId }]);
      expect(reads).toEqual(scenario === 'internal' ? [] : [{ id: receipt.id }]);
      expect(watch.pageErrors).toEqual([]);
    });
  }
});

async function switchApply(page: Page, id: string) {
  await onOperations(page, ['HostingApplyStatus'], route => {
    expect((route.request().postDataJSON() as { variables: unknown }).variables).toEqual({ id });
    return route.fulfill({ json: { data: { applicationApply: { ...apply, id } } } });
  });
  const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
  await dialog.getByRole('button', { name: 'New apply' }).tap();
  await dialog.getByText('Track an apply').tap();
  await dialog.getByRole('textbox', { name: 'Apply ID' }).fill(id);
  await dialog.getByRole('button', { name: 'Check status' }).tap();
  await expect(dialog.getByRole('region', { name: 'Deployment receipt' })).toContainText(id);
}
