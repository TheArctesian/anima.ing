import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';

const devices = [
  ['iPhone', 390, 'light', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148'],
  ['Android', 360, 'dark', 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36'],
] as const;
for (const [device, width, theme, userAgent] of devices) {
  test.describe(device + ' Code', () => {
    test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent, viewport: { width, height: 844 } });
    test('show the whole mobile Code toolbar without desktop window controls', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code?thread=attention');
      const messages = page.getByRole('list', { name: 'Recent messages' });
      await expect(messages).toBeVisible();
      await expect(page.getByRole('textbox', { name: 'Follow-up' })).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      const toolbar = page.getByRole('navigation', { name: 'Code thread' });
      await expect(toolbar).toBeInViewport({ ratio: 1 });
      await expect(toolbar.getByRole('link', { name: 'New thread' })).toBeInViewport({ ratio: 1 });
      expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBeLessThanOrEqual(844);
      await page.screenshot({ path: info.outputPath('mobile.png'), scale: 'css', animations: 'disabled' });
      await page.setViewportSize({ width: 844, height: width });
      await expectPhoneFrame(page);
      const history = toolbar.getByRole('button', { name: 'History', exact: true });
      await expect(history).toBeInViewport({ ratio: 1 });
      const rail = page.getByRole('navigation', { name: 'Main', exact: true });
      const settings = rail.getByRole('link', { name: 'Settings', exact: true });
      await expect(rail).toHaveCSS('overflow-y', 'auto');
      await rail.evaluate(node => { node.scrollTop = node.scrollHeight; });
      await expect(settings).toBeInViewport({ ratio: 1 });
      const box = await settings.boundingBox();
      expect(box?.width).toBeGreaterThanOrEqual(44);
      expect(box?.height).toBeGreaterThanOrEqual(44);
      await settings.tap({ trial: true });
      await page.screenshot({ path: info.outputPath('landscape-rail.png'), scale: 'css', animations: 'disabled' });
      await history.tap();
      const drawer = page.getByRole('dialog', { name: 'History' });
      await expect(drawer).toBeVisible();
      await expect(drawer).toHaveCSS('opacity', '1');
      await expect(drawer.getByRole('link', { name: /Review checkout changes/ })).toBeVisible();
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('landscape-history.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const [name, platform, chrome] of [
  ['Windows', 'Windows NT 10.0; Win64; x64', 'frameless'],
  ['macOS', 'Macintosh; Intel Mac OS X 10_15_7', 'overlay'],
] as const) {
  test.describe(name + ' Code at phone width', () => {
    test.use({
      signedIn: true, reducedMotion: 'reduce', viewport: { width: 360, height: 800 },
      userAgent: 'Mozilla/5.0 (' + platform + ') AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
    });
    test('retain desktop title bar behaviour', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await page.goto('/code?new');
      await expect(page.getByRole('group', { name: 'Code and Chat modes' })).toBeVisible();
      await expect(page.locator('html')).toHaveAttribute('data-titlebar', chrome);
      const frame = page.getByRole('group', { name: 'Window', exact: true });
      if (chrome === 'frameless') {
        await expect(frame.getByRole('button')).toHaveCount(3);
        await expect(frame.getByRole('button', { name: 'Close window' })).toBeInViewport();
      } else {
        await expect(frame).toHaveCount(0);
        await expect(page.locator('.drag[data-tauri-drag-region]')).toBeVisible();
      }
      await page.screenshot({ path: info.outputPath('desktop.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
