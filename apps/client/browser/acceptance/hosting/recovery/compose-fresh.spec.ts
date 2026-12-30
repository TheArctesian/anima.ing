import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });
const deviceId = '0190a000-0000-7000-8002-000000000085';
const applicationId = '0190a000-0000-7000-8006-000000000085';
const id = '0190a000-0000-7000-8008-000000000085';
const composeFile = 'services:\n  api:\n    image: example.invalid/api:1';
const environmentFile = 'EXAMPLE=synthetic-delivery-marker';
const failure = 'The device did not receive both files. Submit a fresh apply with the Compose file and any environment file.';

async function delivery(page: Page) {
  const queued: unknown[] = [];
  const reads: unknown[] = [];
  const receipt = { id, applicationId, deviceId, state: 'queued', reason: null, health: null };
  let release!: () => void;
  const observing = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['HostingApplyTargets'], route => route.fulfill({
    json: { data: { applicationApplyTargets: [{ id: '0190a000-0000-7000-8002-000000000086', name: 'birch' }, { id: deviceId, name: 'atlas' }] } },
  }));
  await onOperations(page, ['HostingQueueApply'], route => {
    queued.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { queueApplicationApply: receipt } } });
  });
  await onOperations(page, ['HostingApplyStatus'], async route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    await observing;
    const applicationApply = { ...receipt, state: 'failed', reason: 'secret_failed' };
    return route.fulfill({ json: { data: { applicationApply } } });
  });
  return { queued, reads, release };
}

async function capture(target: Locator, name: string) {
  await expect(target).toBeVisible();
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth + 1 && [box.top + 2, box.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function activate(control: Locator, phone: boolean) {
  if (phone) return control.tap();
  const page = control.page();
  await expect(control).toBeVisible();
  // Modal traps Tab itself. Outside it, macOS WebKit uses Option-Tab for buttons.
  const inside = await control.evaluate(node => node.closest('[role="dialog"]') !== null);
  const option = !inside && process.platform === 'darwin' && test.info().project.name === 'webkit';
  for (let step = 0; step < (inside ? 18 : 48); step++) {
    if (await control.evaluate(node => node === document.activeElement)) break;
    await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
  }
  await expect(control).toBeFocused();
  await page.keyboard.press('Enter');
}

async function keyboardRing(target: Locator) {
  await expect(target).toBeFocused();
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect.poll(() => target.evaluate(node => {
    const style = getComputedStyle(node);
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.color = 'var(--focus-ring)';
    probe.style.backgroundColor = 'transparent';
    node.append(probe);
    const { color, backgroundColor } = getComputedStyle(probe);
    probe.remove();
    return parseFloat(style.outlineWidth) >= 2 && style.outlineColor === color && color !== backgroundColor;
  })).toBe(true);
}

async function reviewUpdate(dialog: Locator, phone: boolean) {
  await dialog.getByRole('combobox', { name: 'Target device' }).selectOption(deviceId);
  await dialog.getByRole('textbox', { name: 'Compose file' }).fill(composeFile);
  await dialog.getByRole('radio', { name: 'Environment file' }).click();
  await dialog.getByRole('textbox', { name: 'Variables' }).fill(environmentFile);
  await activate(dialog.getByText('Update an existing application', { exact: true }), phone);
  await dialog.getByRole('textbox', { name: 'Application ID' }).fill(applicationId);
  await dialog.getByRole('checkbox', { name: 'Pull images again' }).uncheck();
  await dialog.getByRole('checkbox', { name: 'Keep the previous version' }).uncheck();
  await activate(dialog.getByRole('button', { name: 'Review deployment' }), phone);
  const review = dialog.getByRole('region', { name: 'Review deployment' });
  await expect(review.getByRole('heading')).toBeFocused();
  for (const text of ['atlas', deviceId, applicationId, 'Requested application ID', 'Reuse recorded image digests', 'Discard', 'Attached']) {
    await expect(review.getByText(text, { exact: true })).toBeVisible();
  }
  await expect(dialog).not.toContainText(environmentFile);
  await expect(dialog.locator('textarea')).toHaveCount(0);
  await dialog.page().evaluate(() => document.fonts.ready);
  if (!phone) await keyboardRing(review.getByRole('heading'));
  await capture(review.getByRole('heading'), 'review-target');
}

async function checkIdentity(dialog: Locator, application: Locator) {
  // A single-line UUID can scroll inside its input. The field and its label must still fit.
  const field = dialog.locator('label').filter({ hasText: 'Application ID' });
  await expect(field).toHaveCount(1);
  for (const end of [false, true]) {
    await application.selectText();
    await application.press(end ? 'ArrowRight' : 'ArrowLeft');
    await expect(application).toBeFocused();
    await expect(application).toHaveValue(applicationId);
    const index = end ? applicationId.length : 0;
    await expect.poll(() => application.evaluate((node: HTMLInputElement) =>
      [node.selectionStart, node.selectionEnd])).toEqual([index, index]);
    await expect.poll(() => application.evaluate((node, atEnd) => {
      const gap = atEnd ? node.scrollWidth - node.clientWidth - node.scrollLeft : node.scrollLeft;
      return gap <= (atEnd ? parseFloat(getComputedStyle(node).paddingRight) : 0) + 1;
    }, end)).toBe(true);
    await capture(field, end ? 'application-id-end' : 'fresh-options');
    await expect(application).toBeInViewport({ ratio: 1 });
    expect(await application.evaluate(node => {
      const box = node.getBoundingClientRect();
      return [box.top + 2, box.bottom - 2].every(y =>
        node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
    })).toBe(true);
  }
}

async function retryDraft(dialog: Locator, phone: boolean) {
  const fresh = dialog.getByRole('button', { name: 'Prepare fresh apply' });
  if (phone) expect(await fresh.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  await activate(fresh, phone);
  await expect(dialog.getByRole('region', { name: 'Deployment receipt' })).toHaveCount(0);
  const device = dialog.getByRole('combobox', { name: 'Target device' });
  await expect(device).toHaveValue(deviceId);
  await expect(device.locator('option:checked')).toHaveText('atlas');
  await expect(dialog.getByRole('textbox', { name: 'Compose file' })).toHaveValue('');
  const application = dialog.getByRole('textbox', { name: 'Application ID' });
  await expect(application).toHaveValue(applicationId);
  await expect(dialog.getByRole('checkbox', { name: 'Pull images again' })).toBeChecked();
  await expect(dialog.getByRole('checkbox', { name: 'Keep the previous version' })).toBeChecked();
  await expect(dialog.getByRole('button', { name: 'Review deployment' })).toBeDisabled();
  if (phone) await checkIdentity(dialog, application);
  else await capture(application, 'fresh-options');
  await dialog.getByRole('radio', { name: 'Environment file' }).click();
  const variables = dialog.getByRole('textbox', { name: 'Variables' });
  await expect(variables).toHaveValue('');
  await capture(variables, 'cleared-environment');
  await activate(dialog.getByRole('button', { name: 'Close', exact: true }), phone);
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Compose delivery at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('preserve only the reviewed target after file delivery fails, then cancel without resubmitting', async ({ page, hub, watch }) => {
      const feed = await delivery(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting');
      const open = page.getByRole('button', { name: 'Deploy Compose' });
      const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
      await activate(open, phone);
      await reviewUpdate(dialog, phone);
      expect(feed.queued).toEqual([]);
      const receipt = dialog.getByRole('region', { name: 'Deployment receipt' });
      const message = receipt.getByRole('status');
      try {
        await activate(dialog.getByRole('button', { name: 'Queue apply' }), phone);
        await expect(message).toHaveText('Queued for the device.');
        await expect(message).toBeFocused();
        await expect(receipt.getByText('atlas', { exact: true })).toBeVisible();
        await expect(receipt.getByText(id, { exact: true })).toBeVisible();
        await expect(dialog.getByRole('button', { name: 'Queue apply' })).toHaveCount(0);
        if (!phone) await keyboardRing(message);
        await capture(message, 'queued');
        const summary = receipt.getByText('Application and device IDs');
        if (phone) await summary.tap();
        else {
          await page.keyboard.press('Tab');
          await keyboardRing(summary);
          await page.keyboard.press('Enter');
        }
        for (const value of [applicationId, deviceId]) await expect(receipt.getByText(value, { exact: true })).toBeVisible();
      } finally {
        feed.release();
      }
      await expect(message).toHaveText(failure);
      await expect(receipt.getByText(id, { exact: true })).toBeVisible();
      await expect(receipt.getByText(applicationId, { exact: true })).toBeVisible();
      await expect(receipt.getByText(deviceId, { exact: true })).toBeVisible();
      await expect(dialog).not.toContainText(environmentFile);
      await expect(dialog.getByRole('button', { name: 'Go back to earlier images' })).toHaveCount(0);
      if (!phone) await keyboardRing(receipt.getByText('Application and device IDs'));
      await capture(receipt, 'delivery-failed');
      await retryDraft(dialog, phone);
      await expect(dialog).toHaveCount(0);
      await expect(open).toBeFocused();
      expect(feed.queued).toEqual([{ input: { deviceId, applicationId, composeFile, environmentFile, pull: false, keepPrevious: false } }]);
      // The inventory and the open dialog can both observe the same apply.
      expect(feed.reads.length).toBeGreaterThan(0);
      expect(feed.reads).toEqual(feed.reads.map(() => ({ id })));
      expect(hub.recording.where({ operation: 'HostingQueueApplyFromRepository' })).toHaveLength(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
