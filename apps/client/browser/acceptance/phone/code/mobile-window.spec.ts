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
      await history.tap();
      await expect(page.getByRole('dialog', { name: 'History' })).toBeVisible();
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('landscape-history.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
