import { expect, test } from '../../../test-hub';
import { standInShell } from '../../../design/shell';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';

for (const [name, platform, chrome] of [
  ['Windows', 'Windows NT 10.0; Win64; x64', 'frameless'],
  ['macOS', 'Macintosh; Intel Mac OS X 10_15_7', 'overlay'],
  ['Android', 'Linux; Android 16; Pixel 9', 'phone'],
] as const) {
  test.describe(name + ' sign-in', () => {
    test.use({
      reducedMotion: 'reduce', hasTouch: chrome === 'phone', viewport: { width: 360, height: 800 },
      userAgent: 'Mozilla/5.0 (' + platform + ') AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
    });
    test('keep the signed-out header appropriate to the device', async ({ page, watch }, info) => {
      await page.addInitScript(standInShell, { origin: HUB_ORIGIN, port: 1234, linkKey: 'synthetic' });
      await page.goto('/sign-in');
      await expect(page.locator('.bare > main')).toBeVisible();
      const frame = page.getByRole('group', { name: 'Window', exact: true });
      if (chrome === 'phone') {
        await expectPhoneFrame(page);
      } else {
        await expect(page.locator('html')).toHaveAttribute('data-titlebar', chrome);
        if (chrome === 'frameless') {
          await expect(frame.getByRole('button')).toHaveCount(3);
          await expect(frame.getByRole('button', { name: 'Close window' })).toBeInViewport();
        } else {
          await expect(frame).toHaveCount(0);
          await expect(page.locator('.bare .drag[data-tauri-drag-region]')).toBeVisible();
        }
      }
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: info.outputPath('signed-out.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
