import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { checkAlertContrast } from '../../hosting/recovery/alert-contrast';
import { onOperations } from '../../../gallery/steps';

const writes = ['CreateNotificationChannel', 'UpdateNotificationChannel', 'DeleteNotificationChannel', 'SendTestNotification', 'SetNotificationSettings'];

async function exposed(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
}

async function center(control: Locator) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await exposed(control);
}

async function edit(page: Page, name: string, target: string) {
  const row = page.locator('.channels li').filter({ has: page.getByText(name, { exact: true }) });
  const opener = row.getByRole('button', { name: 'Edit ' + name, exact: true });
  await center(opener);
  await expect(row.getByText(target, { exact: true })).toBeVisible();
  await expect(row).not.toContainText('ops@example.net');
  await opener.tap();
  const dialog = page.getByRole('dialog', { name: 'Edit ' + name, exact: true });
  await expect(dialog).toHaveCSS('opacity', '1');
  await expect(dialog.getByLabel('Name', { exact: true })).toHaveValue(name);
  await expect(dialog.getByRole('radio')).toHaveCount(0);
  return dialog;
}

async function problem(field: Locator, message: Locator) {
  await expect(field).toBeFocused();
  await expect(field).toHaveAttribute('aria-invalid', 'true');
  await expect(message).toBeVisible();
  const described = await field.getAttribute('aria-describedby');
  expect(described?.split(' ')).toContain(await message.getAttribute('id'));
  await exposed(field);
  await exposed(message);
}

async function changeMail(dialog: Locator) {
  const security = dialog.getByLabel('Security', { exact: true });
  const port = dialog.getByLabel('Port', { exact: true });
  const password = dialog.getByLabel('Password', { exact: true });
  await expect(dialog.getByLabel('SMTP host')).toHaveValue('mail.example.net');
  await expect(security).toHaveValue('STARTTLS');
  await expect(port).toHaveValue('587');
  await expect(password).toHaveAttribute('type', 'password');
  await expect(password).toHaveValue('');
  await expect(password).toHaveAccessibleDescription('Stored. Empty keeps it. Optional.');
  await security.selectOption('TLS');
  await expect(port).toHaveValue('465');
  await port.fill('2525');
  await security.selectOption('STARTTLS');
  await expect(port).toHaveValue('2525');
  await expect(password).toHaveAccessibleDescription('The stored password cannot be reused for this target.');
  await dialog.getByRole('button', { name: 'Save', exact: true }).tap();
  await problem(password, dialog.getByText('New target: enter again or remove.', { exact: true }));
  await expect(password).toHaveAccessibleDescription('New target: enter again or remove.');
  await expect(dialog.getByLabel('User name', { exact: true })).toHaveAccessibleDescription('Optional.');
  await expect(dialog.getByRole('checkbox', { name: 'Remove stored password' })).not.toBeChecked();
}

async function changeApprise(dialog: Locator) {
  const mode = dialog.getByLabel('Send with', { exact: true });
  const urls = dialog.getByLabel('Apprise URLs', { exact: true });
  const key = dialog.getByLabel('Configuration key', { exact: true });
  await expect(mode).toHaveValue('STATELESS_URLS');
  await expect(urls).toHaveValue('');
  await expect(dialog.getByLabel('Tags', { exact: true })).toHaveValue('ops');
  await mode.selectOption('CONFIG_KEY');
  await expect(urls).toHaveCount(0);
  await expect(key).toHaveAttribute('type', 'password');
  await expect(key).toHaveAttribute('autocomplete', 'new-password');
  await expect(key).toHaveValue('');
  await key.fill('not a valid key');
  await dialog.getByRole('button', { name: 'Save', exact: true }).tap();
  await problem(key, dialog.getByText('Use 1-128 letters, digits, - or _.', { exact: true }));
}

async function invalidDays(page: Page) {
  const days = page.getByLabel('Certificate expiry days', { exact: true });
  const form = page.locator('form').filter({ has: days });
  const save = form.getByRole('button', { name: 'Save changes', exact: true });
  await expect(days).toHaveValue('21, 14, 7');
  await expect(save).toBeDisabled();
  await center(days);
  await days.tap();
  await days.fill('7, 14, 7');
  await center(save);
  await save.tap();
  await expect(days).toBeFocused();
  await expect(days).toHaveValue('7, 14, 7');
  await center(days);
  await problem(days, form.getByText('List the largest first, each once.', { exact: true }));
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Stored phone notifications at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('reject changed mail and Apprise targets and invalid expiry days locally', async ({ page, hub, watch }, info) => {
      let attempts = 0;
      await onOperations(page, writes, async route => {
        attempts++;
        await route.abort();
      });
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await page.goto('/settings#settings-notifications');
      await expect(page.locator('.channels .stack')).toHaveAttribute('aria-busy', 'false');
      await expectPhoneFrame(page);
      await expect(page.locator('.channels .skeleton')).toHaveCount(0);
      const row = page.locator('.channels li[aria-label="ops-email"]');
      await center(row);
      for (const selector of ['.kind', '.mono', '.when', '.reason']) {
        const detail = row.locator(selector);
        await exposed(detail);
        await checkAlertContrast(detail);
      }
      await capture('stored-channels.png');

      const mail = await edit(page, 'ops-email', 'mail.example.net');
      await changeMail(mail);
      await capture('mail-target.png');
      await mail.getByLabel('Port', { exact: true }).fill('587');
      const restored = mail.getByLabel('Password', { exact: true });
      await expect(restored).toHaveAttribute('aria-invalid', 'false');
      await expect(restored).toHaveAccessibleDescription('Stored. Empty keeps it. Optional.');
      await mail.getByRole('button', { name: 'Cancel', exact: true }).tap();
      await expect(mail).toHaveCount(0);

      const apprise = await edit(page, 'apprise-bridge', 'https://apprise.example.net');
      await changeApprise(apprise);
      await capture('configuration-key.png');
      await apprise.getByRole('button', { name: 'Cancel', exact: true }).tap();
      await expect(apprise).toHaveCount(0);
      await edit(page, 'apprise-bridge', 'https://apprise.example.net');
      await expect(apprise.getByLabel('Send with', { exact: true })).toHaveValue('STATELESS_URLS');
      await apprise.getByLabel('Send with', { exact: true }).selectOption('CONFIG_KEY');
      await expect(apprise.getByLabel('Configuration key', { exact: true })).toHaveValue('');
      await apprise.getByRole('button', { name: 'Cancel', exact: true }).tap();
      await expect(apprise).toHaveCount(0);

      await invalidDays(page);
      await capture('expiry-order.png');
      expect(attempts).toBe(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
