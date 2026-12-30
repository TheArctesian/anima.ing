import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';

const writes = ['CreateNotificationChannel', 'UpdateNotificationChannel', 'DeleteNotificationChannel', 'SendTestNotification', 'SetNotificationSettings'];

async function reachable(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return {
      fits: box.left >= 0 && box.right <= innerWidth,
      top: node.contains(document.elementFromPoint(x, box.top + 2)),
      bottom: node.contains(document.elementFromPoint(x, box.bottom - 2)),
    };
  })).toEqual({ fits: true, top: true, bottom: true });
}

async function touchTargets(dialog: Locator) {
  await expect(dialog).toHaveCSS('opacity', '1');
  const surface = dialog.locator('.glass-layer[data-solid]');
  await expect(surface).toHaveCSS('background-image', 'none');
  await expect(surface).toHaveCSS('opacity', '1');
  expect(await surface.evaluate(node => {
    const probe = document.createElement('span');
    probe.style.backgroundColor = 'var(--surface-overlay)';
    node.append(probe);
    const expected = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return getComputedStyle(node).backgroundColor === expected;
  })).toBe(true);
  for (const name of ['Cancel', 'Save']) await reachable(dialog.getByRole('button', { name, exact: true }));
  const sizes = await dialog.evaluate(root => {
    const nodes = Array.from(root.querySelectorAll('button, input, select, textarea'));
    const undersized = nodes.flatMap(node => {
      const target = node.matches('[type="radio"], [type="checkbox"]') ? node.closest('label') : node;
      const box = target?.getBoundingClientRect();
      return box && box.width >= 44 && box.height >= 44 ? [] : [node.id || node.tagName];
    });
    return { count: nodes.length, undersized };
  });
  expect(sizes.count).toBeGreaterThan(0);
  expect(sizes.undersized).toEqual([]);
}

async function invalidField(dialog: Locator, field: Locator, reason: string) {
  const save = dialog.getByRole('button', { name: 'Save', exact: true });
  await reachable(save);
  await save.tap();
  await expect(field).toBeFocused();
  await expect(field).toHaveAttribute('aria-invalid', 'true');
  const description = await field.getAttribute('aria-describedby');
  const problem = dialog.getByText(reason, { exact: true });
  expect(description?.split(' ')).toContain(await problem.getAttribute('id'));
  await reachable(field);
  await reachable(dialog.getByText(reason, { exact: true }));
}

async function webhook(dialog: Locator) {
  await expect(dialog.getByRole('radio', { name: 'Webhook' })).toBeChecked();
  await dialog.getByLabel('Name', { exact: true }).fill('Phone alerts');
  const url = dialog.getByLabel('Webhook URL');
  await expect(url).toHaveValue('');
  const method = dialog.getByLabel('Method');
  await expect(method).toHaveValue('POST');
  await method.selectOption('PUT');
  await expect(method).toHaveValue('PUT');
  await invalidField(dialog, url, 'Enter the webhook URL.');
}

async function ntfy(dialog: Locator) {
  const kind = dialog.getByRole('radio', { name: 'ntfy' });
  await kind.tap();
  await expect(kind).toBeChecked();
  await expect(dialog.getByLabel('Webhook URL')).toHaveCount(0);
  await expect(dialog.getByLabel('Name', { exact: true })).toHaveValue('Phone alerts');
  await expect(dialog.getByLabel('Server', { exact: true })).toHaveValue('https://ntfy.sh');
  const priority = dialog.getByLabel('Priority', { exact: true });
  await priority.selectOption({ label: '4 (high)' });
  await expect(priority.locator('option:checked')).toHaveText('4 (high)');
  const topic = dialog.getByLabel('Topic', { exact: true });
  await topic.fill('invalid topic');
  await invalidField(dialog, topic, 'Use 1 to 64 letters, digits, - or _.');
}

async function customize(dialog: Locator) {
  const token = dialog.getByLabel('Access token', { exact: true });
  await expect(token).toHaveAttribute('type', 'password');
  await expect(token).toHaveAttribute('autocomplete', 'new-password');
  expect(await token.getAttribute('name')).toBeNull();
  await token.fill('synthetic-only');
  await expect(token).toHaveValue('synthetic-only');
  const title = dialog.getByLabel('Title', { exact: true });
  const body = dialog.getByLabel('Body', { exact: true });
  await expect(title).toBeDisabled();
  await expect(body).toBeDisabled();
  await dialog.getByRole('checkbox', { name: 'Own template' }).tap();
  await title.fill('Phone test');
  await body.fill('Check the dashboard');
  await expect(title).toHaveValue('Phone test');
  await expect(body).toHaveValue('Check the dashboard');
  await body.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await reachable(body);
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone notification editor at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('validate channel kinds and discard an unsaved template and token', async ({ page, hub, watch }, info) => {
      let attempts = 0;
      await onOperations(page, writes, async route => {
        attempts++;
        await route.abort();
      });
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await page.goto('/settings#settings-notifications');
      const add = page.getByRole('button', { name: 'Add channel', exact: true });
      const dialog = page.getByRole('dialog', { name: 'Add channel', exact: true });
      const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });
      await expect(page.locator('.channels .stack')).toHaveAttribute('aria-busy', 'false');
      await expect(page.locator('.channels .skeleton')).toHaveCount(0);
      await expectPhoneFrame(page);
      await add.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await add.tap();
      await expect(dialog).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await webhook(dialog);
      await capture('webhook-required.png');
      await touchTargets(dialog);
      await ntfy(dialog);
      await capture('topic-invalid.png');
      await customize(dialog);
      await touchTargets(dialog);
      await reachable(cancel);
      await capture('custom-template.png');
      await cancel.tap();
      await expect(dialog).toHaveCount(0);
      await add.tap();
      await expect(dialog.getByLabel('Name', { exact: true })).toHaveValue('');
      await expect(dialog.getByLabel('Method')).toHaveValue('POST');
      await dialog.getByRole('radio', { name: 'ntfy' }).tap();
      await expect(dialog.getByLabel('Access token', { exact: true })).toHaveValue('');
      await expect(dialog.getByLabel('Topic', { exact: true })).toHaveValue('');
      await expect(dialog.getByRole('checkbox', { name: 'Own template' })).not.toBeChecked();
      await expect(dialog.getByLabel('Title', { exact: true })).not.toHaveValue('Phone test');
      await expect(dialog.getByLabel('Body', { exact: true })).not.toHaveValue('Check the dashboard');
      await cancel.tap();
      await expect(dialog).toHaveCount(0);
      expect(attempts).toBe(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
