import type { Locator, Page } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

const relay = {
  relay: { name: 'Public', kind: 'SHARED', nodes: ['east.example.test'] },
  next: { name: 'Workshop', kind: 'OWN', nodes: ['west.example.test'] },
  moveStartedAt: null,
};
const devices = [
  { name: 'Laptop', path: 'DIRECT', relay: null, sentBytes: 512, receivedBytes: 256 },
  { name: 'Tablet', path: 'RELAYED', relay: 'East', sentBytes: 1024, receivedBytes: 2048 },
  { name: 'Spare', path: 'NONE', relay: null, sentBytes: null, receivedBytes: null },
].map((device, i) => ({
  ...device, address: '192.0.2.' + String(i + 1), fingerprint: 'sample-' + device.name,
  key: 'test-' + device.name, streams: 0, lastPresent: null, lastHandshake: null, expiresAt: null,
}));

async function setup(page: Page) {
  const calls = { reads: 0, writes: 0 };
  await onOperations(page, ['LinkDevices'], route => route.fulfill({ json: { data: { linkDevices: devices } } }));
  await onOperations(page, ['LinkRelay'], route => {
    calls.reads++;
    const failure = { message: 'Relay details unavailable.', extensions: { code: 'INTERNAL' } };
    return route.fulfill({ json: calls.reads === 1 ? { data: null, errors: [failure] } : { data: { linkRelay: relay } } });
  });
  await onOperations(page, ['RevokeLinkDevice', 'CreateLinkInvite'], route => {
    calls.writes++;
    return route.abort();
  });
  await page.goto('/settings#settings-link-devices');
  await page.evaluate(async () => { await document.fonts.ready; });
  return calls;
}

async function capture(page: Page, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    const nav = document.getElementById('main-nav');
    return box.bottom <= (nav?.getBoundingClientRect().top ?? innerHeight) &&
      node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await expectPhoneFrame(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function checkRelay(page: Page, section: Locator) {
  const error = section.getByRole('alert');
  await expect(error).toHaveText("Can't load the link's relay.");
  const retry = section.getByRole('button', { name: 'Retry', exact: true });
  await capture(page, retry, 'relay-error');
  await retry.tap();
  await expect(error).toHaveCount(0);
  const rows = section.locator('[data-relay]');
  await expect(rows.getByText('Shared public relay', { exact: true })).toBeVisible();
  await expect(rows.getByText('east.example.test')).toBeVisible();
  await expect(rows.getByText('west.example.test')).toBeVisible();
  await expect(rows.getByText('Announced by the operator.', { exact: false })).toBeVisible();
  await expect(rows.getByRole('button')).toHaveCount(0);
  await capture(page, rows.getByText('1 direct, 1 relayed'), 'relay-paths');
}

async function inspectDevices(page: Page, section: Locator) {
  const laptop = section.getByRole('listitem', { name: 'Laptop', exact: true });
  await laptop.locator('summary').tap();
  await expect(laptop.locator('dd')).toHaveText(['sample-Laptop', 'Direct', '512 B sent, 256 B received', 'No expiry']);
  await laptop.locator('summary').tap();
  await expect(laptop.locator('dl')).toBeHidden();
  const spare = section.getByRole('listitem', { name: 'Spare', exact: true });
  await spare.locator('summary').tap();
  await expect(spare.locator('dd')).toHaveText(['sample-Spare', 'Not yet connected', 'No expiry']);
  await expect(spare.getByText('Traffic')).toHaveCount(0);
  await capture(page, spare.locator('summary'), 'not-connected');
  await spare.locator('summary').tap();

  const tablet = section.getByRole('listitem', { name: 'Tablet', exact: true });
  const summary = tablet.locator('summary');
  await summary.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await summary.press('Enter');
  await expect(tablet.locator('dd')).toHaveText(['sample-Tablet', 'Relayed through East', '1.0 KiB sent, 2.0 KiB received', 'No expiry']);
  const revoke = tablet.getByRole('button', { name: 'Revoke Tablet' });
  const option = test.info().project.name === 'webkit' && process.platform === 'darwin';
  await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
  await expect(revoke).toBeFocused();
  await capture(page, revoke, 'relayed');
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Revoke Tablet?' });
  await expect(dialog).toHaveAccessibleDescription('Its link and open sessions end now. Rejoining needs a new invite.');
  await expect(dialog.locator('.material-overlay')).toHaveAttribute('data-solid', 'true');
  const cancel = dialog.getByRole('button', { name: 'Cancel' });
  await expect(cancel).toBeFocused();
  await expect(dialog.getByRole('button', { name: 'Revoke Tablet' })).toBeInViewport({ ratio: 1 });
  await capture(page, cancel, 'cancel-revoke');
  await cancel.tap();
  await expect(dialog).toBeHidden();
  await expect(revoke).toBeFocused();
  await expect(tablet.locator('dl')).toBeVisible();
}

for (const [width, userAgent, theme] of [[320, ANDROID, 'dark'], [390, IPHONE, 'light']] as const) {
  test.describe('Devices on the link at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, userAgent, viewport: { width, height: 800 }, reducedMotion: 'reduce', hasTouch: true });
    test('HMD-087 LNK-006: recover relay details and cancel revocation without losing the device', async ({ page, hub, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const calls = await setup(page);
      const section = page.getByRole('region', { name: 'Devices on the link', exact: true });
      await checkRelay(page, section);
      await inspectDevices(page, section);
      expect(calls).toEqual({ reads: 2, writes: 0 });
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
