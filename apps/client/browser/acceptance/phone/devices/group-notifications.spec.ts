import type { Locator } from '@playwright/test';
import { contrastRatio } from '../../../../../../design/src/contrast';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

async function exposed(target: Locator) {
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const rect = node.getBoundingClientRect();
    for (let parent: Element | null = node; parent; parent = parent.parentElement) {
      if (getComputedStyle(parent).opacity !== '1') return false;
    }
    return [0.15, 0.85].every(y => node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height * y)));
  })).toBe(true);
}

async function centre(target: Locator) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await exposed(target);
}

async function tapRow(checkbox: Locator) {
  const row = checkbox.locator('xpath=ancestor::label[1]');
  await centre(row);
  await exposed(checkbox);
  expect(await row.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  // A tap in the row padding should toggle the setting without hitting the small checkbox.
  await row.tap({ position: { x: 6, y: 6 } });
}

async function capture(dialog: Locator, name: string) {
  await exposed(dialog.getByRole('button', { name: 'Cancel' }));
  await exposed(dialog.getByRole('button', { name: 'Add check' }));
  expect(await dialog.locator('form').evaluate(form => form.scrollWidth - form.clientWidth)).toBeLessThanOrEqual(1);
  await dialog.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function chooseMembers(dialog: Locator) {
  const type = dialog.getByLabel('Type', { exact: true });
  const version = dialog.getByLabel('IP version', { exact: true });
  const group = dialog.getByRole('group', { name: 'Checks in this group' });
  const container = group.getByRole('checkbox', { name: 'Container ollama' });
  const ssh = group.getByRole('checkbox', { name: 'sshd unit' });
  await dialog.getByLabel('Name', { exact: true }).fill('Service readiness');
  await expect(version).toHaveValue('V4');
  await version.selectOption({ label: 'IPv6' });
  await type.selectOption({ label: 'Group of checks' });
  await expect(version).toHaveCount(0);
  await expect(group.getByRole('checkbox')).toHaveCount(2);
  await expect(container).not.toBeChecked();
  await tapRow(container);
  await tapRow(ssh);
  await type.selectOption('ICMP');
  await expect(group).toHaveCount(0);
  await expect(version).toHaveValue('V6');
  await capture(dialog, 'ping-retained');
  await type.selectOption('GROUP');
  await expect(container).toBeChecked();
  await expect(ssh).toBeChecked();
  await expect(dialog.getByLabel('Name', { exact: true })).toHaveValue('Service readiness');
  await centre(group);
  await capture(dialog, 'group-retained');
}

async function setInversion(dialog: Locator) {
  const advanced = dialog.getByRole('button', { name: 'Advanced settings' });
  await advanced.tap();
  const invert = dialog.getByRole('checkbox', { name: 'Invert' });
  await expect(invert).toHaveAccessibleDescription('A failed test is Up. For a port that must stay closed.');
  await expect(invert).not.toBeChecked();
  await tapRow(invert);
  await expect(invert).toBeChecked();
  await capture(dialog, 'inverted');
}

async function rejectResend(dialog: Locator) {
  const channels = dialog.getByRole('group', { name: 'Notifications' });
  const phone = channels.getByRole('checkbox', { name: /phone-ntfy/ });
  const webhook = channels.getByRole('checkbox', { name: /ops-webhook/ });
  const resend = channels.getByLabel('Resend every (Down beats)');
  await expect(phone).toBeChecked();
  await expect(webhook).not.toBeChecked();
  await tapRow(webhook);
  await tapRow(phone);
  await expect(resend).toHaveValue('0');
  await centre(resend);
  expect(await resend.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  await resend.tap();
  await resend.fill('1.5');
  await dialog.getByRole('button', { name: 'Add check' }).tap();
  await expect(resend).toBeFocused();
  await expect(resend).toHaveAttribute('aria-invalid', 'true');
  await expect(resend).toHaveAccessibleDescription('0 means never resend. Whole number, 0 or more.');
  await expect(phone).not.toBeChecked();
  await expect(webhook).toBeChecked();
  await expect(dialog.getByRole('checkbox', { name: 'Invert' })).toBeChecked();
  await expect(dialog.getByRole('group', { name: 'Checks in this group' }).getByRole('checkbox', { checked: true })).toHaveCount(2);
  const error = channels.getByRole('status');
  await expect(error).toHaveText('Whole number, 0 or more.');
  await exposed(resend);
  await exposed(error);
  await capture(dialog, 'resend-invalid');
  const ink = await error.evaluate(node => getComputedStyle(node).color);
  const surface = await dialog.locator('.glass-layer[data-solid]').evaluate(node => getComputedStyle(node).backgroundColor);
  expect.soft(contrastRatio(hex(ink), hex(surface))).toBeGreaterThanOrEqual(4.5);
}

function hex(value: string) {
  const rgb = /^rgb\((\d+), (\d+), (\d+)\)$/.exec(value);
  if (!rgb) throw new Error('Expected opaque RGB, got ' + value);
  return '#' + rgb.slice(1).map(component => Number(component).toString(16).padStart(2, '0')).join('');
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone group notifications at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('retain members across type changes and reject fractional Down beats without saving', async ({ page, hub, watch }) => {
      const checkDefaults = { intervalSeconds: 120, retries: 5, retryIntervalSeconds: 45, degradedThresholdMs: 2500 };
      await onOperations(page, ['CheckDefaults'], route => route.fulfill({ json: { data: { checkDefaults } } }));
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices/' + DEVICE_IDS.gpuBox + '?tab=checks');
      const panel = page.locator('#device-panel-checks');
      await expect(panel.getByRole('button', { name: 'sshd unit', exact: true })).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      const add = panel.getByRole('button', { name: 'Add check' });
      await add.tap();
      const dialog = page.getByRole('dialog', { name: 'Add check' });
      await expect(dialog).toHaveCSS('opacity', '1');
      await chooseMembers(dialog);
      await setInversion(dialog);
      await rejectResend(dialog);
      await dialog.getByRole('button', { name: 'Cancel' }).tap();
      await expect(dialog).toBeHidden();
      await expect(panel.getByText('Service readiness')).toHaveCount(0);
      await add.tap();
      await expect(dialog.getByLabel('Resend every (Down beats)')).toHaveValue('0');
      await expect(dialog.getByRole('checkbox', { name: /phone-ntfy/ })).toBeChecked();
      await expect(dialog.getByRole('checkbox', { name: /ops-webhook/ })).not.toBeChecked();
      await page.keyboard.press('Escape');
      await expect(dialog).toBeHidden();
      for (const operation of ['CreateCheck', 'UpdateCheck', 'SetCheckNotifications']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
