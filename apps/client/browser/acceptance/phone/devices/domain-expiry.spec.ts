import type { Locator } from '@playwright/test';
import { contrastRatio } from '../../../../../../design/src/contrast';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

async function reachable(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    // Transparent ancestors still pass viewport and hit testing.
    for (let at: Element | null = node; at; at = at.parentElement) {
      if (getComputedStyle(at).opacity !== '1') return false;
    }
    const box = node.getBoundingClientRect();
    return [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width * x, box.top + box.height * y))));
  })).toBe(true);
}

async function reveal(control: Locator) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await reachable(control);
}

function opaqueHex(colour: string) {
  const channels = /^rgb\((\d+), (\d+), (\d+)\)$/.exec(colour);
  if (!channels) throw new Error('Expected an opaque RGB colour, got ' + colour);
  return '#' + channels.slice(1).map(value => Number(value).toString(16).padStart(2, '0')).join('');
}

async function readableError(dialog: Locator, message: string) {
  const error = dialog.getByText(message, { exact: true });
  await reachable(error);
  // The modal paints its solid background on a sibling of the scrollable body.
  const layer = dialog.locator('.glass-layer[data-solid]');
  const ink = await error.evaluate(node => getComputedStyle(node).color);
  const surface = await layer.evaluate(node => getComputedStyle(node).backgroundColor);
  expect(contrastRatio(opaqueHex(ink), opaqueHex(surface))).toBeGreaterThanOrEqual(4.5);
}

async function capture(dialog: Locator, name: string) {
  const advanced = dialog.getByRole('button', { name: 'Advanced settings' });
  await expect(advanced).toHaveAttribute('aria-expanded', 'true');
  await expect.poll(() => advanced.evaluate(button => {
    const region = document.getElementById(button.getAttribute('aria-controls') ?? '');
    return region && !region.hidden && !region.inert && getComputedStyle(region).opacity === '1';
  })).toBe(true);
  for (const label of ['Cancel', 'Add check']) {
    const button = dialog.getByRole('button', { name: label, exact: true });
    await reachable(button);
    expect(await button.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  }
  expect(await dialog.locator('form').evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
  await dialog.page().screenshot({ path: test.info().outputPath(name), animations: 'disabled', scale: 'css' });
}

async function proposeExpiry(dialog: Locator) {
  const name = dialog.getByRole('textbox', { name: 'Name', exact: true });
  const type = dialog.getByRole('combobox', { name: 'Type', exact: true });
  const advanced = dialog.getByRole('button', { name: 'Advanced settings' });
  const interval = dialog.getByLabel('Interval (seconds)', { exact: true });
  const retries = dialog.getByLabel('Retries before Down', { exact: true });
  await expect(name).toHaveValue('');
  await expect(type).toHaveValue('ICMP');
  await name.tap();
  await name.fill('Registration');
  await advanced.tap();
  await expect(interval).toHaveValue('120');
  await expect(retries).toHaveValue('5');
  await type.selectOption({ label: 'Domain expiry' });
  await expect(interval).toHaveValue('43200');
  await expect(retries).toHaveCount(0);
  await expect(dialog.getByLabel('Retry interval (seconds)')).toHaveCount(0);
  await expect(dialog.getByLabel('Warn days')).toHaveValue('30');
  await expect(dialog.getByLabel('Timeout (ms)')).toHaveValue('10000');
  const domain = dialog.getByLabel('Domain', { exact: true });
  await reveal(domain);
  await domain.tap();
  await domain.fill('192.0.2.1');
  await expect(dialog.getByText('Days left: not known yet')).toBeVisible();
  await capture(dialog, 'domain-draft.png');
  await reveal(interval);
  await interval.tap();
  await interval.fill('3599');
  await reveal(advanced);
  await advanced.tap();
  await expect(advanced).toHaveAttribute('aria-expanded', 'false');
  // Disclosure keeps the draft mounted inside a hidden region after the fade.
  await expect(interval).toBeHidden();
  await expect(interval).toHaveValue('3599');
  await expect(dialog.getByRole('textbox', { name: 'Interval (seconds)', exact: true })).toHaveCount(0);
}

async function rejectAndCorrect(dialog: Locator) {
  const submit = dialog.getByRole('button', { name: 'Add check' });
  const domain = dialog.getByLabel('Domain', { exact: true });
  const interval = dialog.getByLabel('Interval (seconds)', { exact: true });
  await reachable(submit);
  await submit.tap();
  await expect(dialog.getByRole('button', { name: 'Advanced settings' })).toHaveAttribute('aria-expanded', 'true');
  await expect(dialog.getByRole('textbox', { name: 'Interval (seconds)', exact: true })).toBeVisible();
  const reason = 'Enter a domain name such as example.net, not an address.';
  await expect(domain).toHaveAttribute('aria-invalid', 'true');
  await expect(domain).toHaveAccessibleDescription(/^Enter a domain name/);
  await reveal(domain);
  await readableError(dialog, reason);
  await capture(dialog, 'domain-invalid.png');
  await domain.tap();
  await domain.fill('example.net');
  await submit.tap();
  await expect(domain).not.toHaveAttribute('aria-invalid', 'true');
  await expect(dialog.getByText(reason)).toHaveCount(0);
  await expect(interval).toHaveValue('3599');
  await expect(interval).toHaveAttribute('aria-invalid', 'true');
  const hourly = 'Domain expiry runs at most hourly: enter 3600 seconds or more.';
  await expect(interval).toHaveAccessibleDescription(hourly);
  await reveal(interval);
  await readableError(dialog, hourly);
  await capture(dialog, 'interval-invalid.png');
  await interval.tap();
  await interval.fill('3600');
  await expect(domain).toHaveValue('example.net');
  await expect(dialog.getByLabel('Name', { exact: true })).toHaveValue('Registration');
  await dialog.getByRole('button', { name: 'Cancel' }).tap();
  await expect(dialog).toBeHidden();
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone domain expiry at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('reopen a hidden hourly limit error and discard the corrected check', async ({ page, hub, watch }) => {
      const checkDefaults = { intervalSeconds: 120, retries: 5, retryIntervalSeconds: 45, degradedThresholdMs: 2500 };
      await onOperations(page, ['CheckDefaults'], async route => {
        await route.fulfill({ contentType: 'application/graphql-response+json', json: { data: { checkDefaults } } });
      });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices/' + DEVICE_IDS.gpuBox + '?tab=checks');
      const panel = page.locator('#device-panel-checks');
      const add = panel.getByRole('button', { name: 'Add check', exact: true });
      await expect(panel.getByRole('button', { name: 'Container ollama', exact: true })).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      await reveal(add);
      await add.tap();
      const dialog = page.getByRole('dialog', { name: 'Add check' });
      await expect(dialog).toHaveCSS('opacity', '1');
      await proposeExpiry(dialog);
      await rejectAndCorrect(dialog);
      await expect(panel.getByText('Registration', { exact: true })).toHaveCount(0);
      await add.tap();
      await expect(dialog.getByLabel('Name', { exact: true })).toHaveValue('');
      await expect(dialog.getByLabel('Type', { exact: true })).toHaveValue('ICMP');
      await expect(dialog.getByLabel('Domain', { exact: true })).toHaveCount(0);
      await expect(dialog.getByRole('button', { name: 'Advanced settings' })).toHaveAttribute('aria-expanded', 'false');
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
