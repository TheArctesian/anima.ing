import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';

const devices = [
  ['iPhone', 390, 'light', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148'],
  ['Android', 360, 'dark', 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36'],
] as const;

for (const [device, width, theme, userAgent] of devices) {
  test.describe(device + ' Code', () => {
    test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent, viewport: { width, height: 844 } });
    rotation(width, theme);
  });
}

function rotation(width: number, theme: string) {
  for (const scale of ['100%', '200%']) {
    test('return to a draft after browsing the end of History across rotation at ' + scale, async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code?thread=attention');
      const draft = page.getByRole('textbox', { name: 'Follow-up' });
      const history = page.getByRole('navigation', { name: 'Code thread' }).getByRole('button', { name: 'History', exact: true });
      const sheet = page.getByRole('dialog', { name: 'History' });
      await page.evaluate(value => { document.documentElement.style.fontSize = value; }, scale);
      await page.evaluate(() => document.fonts.ready);
      await draft.fill('Keep this draft while I check the other threads');
      await history.tap();
      await expect(sheet).toBeVisible();
      await page.setViewportSize({ width: 844, height: width });
      await expectPhoneFrame(page);
      const last = sheet.getByRole('list', { name: 'Bots' }).getByRole('button').last();
      await last.scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('history-bot.png'), animations: 'disabled', scale: 'css' });
      await expect(last).toBeInViewport({ ratio: 0.99 });
      await last.tap({ trial: true });
      const working = sheet.getByRole('button', { name: /^Working/ });
      await working.tap();
      await expect(working).toHaveAttribute('aria-expanded', 'true');
      const settled = sheet.getByRole('button', { name: /^Settled/ });
      await settled.scrollIntoViewIfNeeded();
      await expect(settled).toBeInViewport({ ratio: 0.99 });
      await settled.tap();
      await expect(settled).toHaveAttribute('aria-expanded', 'true');
      await expect(sheet.getByRole('list', { name: 'Settled' }).getByRole('listitem')).toHaveCount(0);
      const close = sheet.getByRole('button', { name: 'Close', exact: true });
      await expect(close).toBeInViewport({ ratio: 0.99, timeout: 2000 });
      expect(await close.evaluate(node => Math.min(node.clientWidth, node.clientHeight))).toBeGreaterThanOrEqual(44);
      await page.screenshot({ path: info.outputPath('history-end.png'), animations: 'disabled', scale: 'css' });
      await close.tap();
      await expect(sheet).toHaveCount(0);
      await expect(history).toBeFocused();
      await expect(draft).toHaveValue('Keep this draft while I check the other threads');
      await history.press('Enter');
      await expect(sheet).toBeVisible();
      await page.setViewportSize({ width, height: 844 });
      await expectPhoneFrame(page);
      await page.keyboard.press('Escape');
      await expect(sheet).toHaveCount(0);
      await expect(history).toBeFocused();
      await expect(history).toBeInViewport({ ratio: 0.99 });
      await expect(draft).toHaveValue('Keep this draft while I check the other threads');
      await expect(page).toHaveURL(/\/code\?thread=attention$/);
      await page.screenshot({ path: info.outputPath('history-return.png'), animations: 'disabled', scale: 'css' });
      expect(watch.pageErrors).toEqual([]);
    });
  }
}
