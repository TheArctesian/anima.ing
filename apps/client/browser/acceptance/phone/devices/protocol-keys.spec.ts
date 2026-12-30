import type { Locator } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { expect, test } from '../../../test-hub';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../../screens';

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === DEVICE_IDS.gpuBox
          ? { ...device, vnc: { enabled: true, port: 5900, username: null } }
          : device),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function focusedIcon(row: Locator, protocol: string) {
  const button = row.getByRole('button', { name: protocol + ' to gpu-box', exact: true });
  await expect(button).toBeFocused();
  await expect(button).toHaveText('');
  await expect(button).toHaveAttribute('title', protocol);
  await expect(button.locator('svg')).toBeVisible();
  await expect.poll(() => button.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return node.matches(':focus-visible') && style.outlineStyle !== 'none' && ring > 0 &&
      rect.width >= 44 && rect.height >= 44 && rect.top >= ring && rect.left >= ring &&
      rect.right + ring <= innerWidth && nav && rect.bottom + ring <= nav.top &&
      node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2));
  })).toBe(true);
}

for (const [userAgent, width, height, theme, protocol] of [
  [ANDROID, 320, 568, 'dark', 'SSH'],
  [IPHONE, 320, 568, 'light', 'VNC'],
  [IPHONE, 390, 844, 'light', 'VNC'],
] as const) {
  test.describe('Filtered connection actions at ' + width + 'px', () => {
    test.use({ userAgent, viewport: { width, height } });
    test('MOB-015: move between both icons and open only ' + protocol, async ({ page, hub, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      const search = page.getByRole('searchbox', { name: 'Search by name' });
      const row = page.getByRole('list', { name: 'Devices', exact: true }).getByRole('listitem');
      await expect(search).toBeVisible();
      await page.evaluate(async doubled => {
        if (doubled) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      if (userAgent === IPHONE) {
        await page.evaluate(() => document.documentElement.style.setProperty('--safe-block-end', '34px'));
        await expect(page.locator('#main-nav')).toHaveCSS('padding-bottom', '34px');
      }
      await search.tap();
      await page.keyboard.insertText('gpu-box');
      await expect(row).toHaveCount(1);
      await expect(search).toBeFocused();
      await expectPhoneFrame(page);
      await page.keyboard.press('Tab');
      await expect(page.getByRole('button', { name: 'Add device', exact: true })).toBeFocused();
      await page.keyboard.press('Tab');
      await expect(row.getByRole('link', { name: /gpu-box/ })).toBeFocused();
      await page.keyboard.press('Tab');
      await focusedIcon(row, 'SSH');
      await page.keyboard.press('Tab');
      await focusedIcon(row, 'VNC');
      await page.screenshot({ path: info.outputPath('display.png'), scale: 'css', animations: 'disabled' });
      await page.keyboard.press('Shift+Tab');
      await focusedIcon(row, 'SSH');
      await page.screenshot({ path: info.outputPath('terminal.png'), scale: 'css', animations: 'disabled' });
      if (protocol === 'VNC') await page.keyboard.press('Tab');
      await focusedIcon(row, protocol);
      await expect(search).toHaveValue('gpu-box');
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
      await page.keyboard.press('Enter');
      const channel = protocol === 'SSH' ? 'terminal' : 'tunnel';
      await expect.poll(() => hub.recording.where({ channel, operation: 'ticket accepted' }).length).toBe(1);
      await expect(page.getByRole('region', { name: protocol + ' session on gpu-box' })).toBeVisible();
      const starts = hub.recording.where({ operation: 'StartSession' });
      expect(starts).toHaveLength(1);
      expect(starts[0]?.variables).toMatchObject({ input: { deviceId: DEVICE_IDS.gpuBox, protocol } });
      await expectPhoneFrame(page);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
