import type { Locator } from '@playwright/test';
import { standInShell } from '../../design/shell';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { BEARER_TOKEN } from '../../synthetic/access';
import { installSyntheticHub, type SyntheticHub } from '../../synthetic/synthetic-hub';
import { instruction } from '../../synthetic/tunnels';
import { expect, test as base } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const test = base.extend<{ remote: { hub: SyntheticHub; keys: string[] } }>({
  remote: async ({ context }, use) => {
    const keys: string[] = [];
    const hub = await installSyntheticHub(context, {
      monitors: ['10', '21'],
      onRemoteKey: frame => keys.push(frame),
      // Alt+Tab switches windows on the remote Windows desktop, irrespective of the phone OS.
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === DEVICE_IDS.winLegacy && device.os === 'WINDOWS'
          ? { ...device, vnc: { enabled: true, port: 5900, username: null } }
          : device),
      }),
    });
    await hub.signIn();
    await use({ hub, keys });
  },
  hub: async ({ remote }, use) => { await use(remote.hub); },
});

// Hit the visible item without Playwright scrolling an obscured menu into position.
async function tapVisible(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  const point = await control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.x + box.width / 2;
    const y = box.y + box.height / 2;
    return { x, y, size: Math.min(box.width, box.height), hit: node.contains(document.elementFromPoint(x, y)) };
  });
  expect(point.size).toBeGreaterThanOrEqual(44);
  expect(point.hit).toBe(true);
  await control.page().touchscreen.tap(point.x, point.y);
}

for (const [device, userAgent, width, height, theme] of [
  ['Android', ANDROID, 320, 568, 'dark'],
  ['iPhone', IPHONE, 390, 844, 'light'],
] as const) {
  test.describe(device + ' VNC shortcut', () => {
    test.use({ userAgent, viewport: { width, height }, hasTouch: true, reducedMotion: 'reduce' });

    test('RA-006 MOB-021: tap Alt+Tab once and release the modifier before typing', async ({ page, remote, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      const open = page.getByRole('button', { name: 'VNC to win-legacy' });
      await expect(open).toBeVisible();
      await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
      await open.tap();
      const session = page.getByRole('region', { name: 'VNC session on win-legacy' });
      const keys = session.getByRole('button', { name: 'Keys', exact: true });
      const menu = session.getByRole('menu', { name: 'Keys' });
      const field = session.getByRole('textbox', { name: 'Type on remote computer' });
      await expect(keys).toBeEnabled();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      await tapVisible(keys);
      await expect(menu.getByRole('menuitem').first()).toBeFocused();
      const shortcut = menu.getByRole('menuitem').filter({ hasText: 'Switch windows' });
      await expect(shortcut.locator('kbd')).toHaveText(['Alt', 'Tab']);
      await expect(menu).toBeInViewport({ ratio: 0.99 });
      await page.screenshot({ path: info.outputPath('shortcut.png'), scale: 'css', animations: 'disabled' });
      expect(remote.keys).toEqual([]);
      await tapVisible(shortcut);
      await expect(menu).toHaveCount(0);
      await expect(session.getByRole('application', { name: 'Remote display of win-legacy' })).toBeFocused();
      const chord = [
        instruction('key', 0xffe9, 1), instruction('key', 0xff09, 1),
        instruction('key', 0xff09, 0), instruction('key', 0xffe9, 0),
      ];
      await expect.poll(() => remote.keys).toEqual(chord);
      await tapVisible(field);
      await expect(field).toBeFocused();
      await expect(field).toHaveAttribute('placeholder', 'Typing');
      await page.keyboard.insertText('a');
      await expect.poll(() => remote.keys).toEqual([...chord, instruction('key', 97, 1), instruction('key', 97, 0)]);
      await expect(field).toHaveValue('');
      await page.screenshot({ path: info.outputPath('resumed.png'), scale: 'css', animations: 'disabled' });
      const starts = remote.hub.recording.where({ operation: 'StartSession' });
      expect(starts).toHaveLength(1);
      expect(starts[0]?.variables).toMatchObject({ input: { deviceId: DEVICE_IDS.winLegacy, protocol: 'VNC' } });
      expect(remote.hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
