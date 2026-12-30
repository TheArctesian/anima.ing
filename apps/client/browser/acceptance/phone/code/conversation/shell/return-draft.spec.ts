import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../../test-hub';
import { installCodeAnswers } from '../../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../../gallery/threads/scenario';

async function reachable(action: Locator) {
  await expect(action).toBeInViewport({ ratio: 1 });
  await expect.poll(() => action.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return box.width >= 44 && box.height >= 44 &&
      [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
}

const draft = 'Review the cart before release.';
for (const [device, userAgent, width, theme] of [['Android', ANDROID, 360, 'dark'], ['iPhone', IPHONE, 390, 'light']] as const) {
  test.describe(device + ' conversation return', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height: 844 } });
    test('DS-10: return to a phone draft after rotating in Settings without desktop controls', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code?thread=attention');
      const toolbar = page.getByRole('navigation', { name: 'Code thread', exact: true });
      const input = page.getByRole('textbox', { name: 'Follow-up', exact: true });
      const send = page.getByRole('button', { name: 'Send follow-up', exact: true });
      const main = page.getByRole('navigation', { name: 'Main', exact: true });
      const settings = main.getByRole('link', { name: 'Settings', exact: true });
      const capture = async (name: string) => {
        await expectPhoneFrame(page);
        await expect(page.getByRole('button', { name: 'Chat mode', exact: true })).toHaveCount(0);
        await expect(input).toHaveValue(draft);
        await expect(send).toBeEnabled();
        await page.evaluate(() => document.fonts.ready);
        await reachable(toolbar.getByRole('button', { name: 'History', exact: true }));
        await reachable(toolbar.getByRole('link', { name: 'New thread', exact: true }));
        await reachable(send);
        await page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
      };
      await input.fill(draft);
      await capture('draft');
      await settings.tap();
      await expect(settings).toHaveAttribute('aria-current', 'page');
      await expect(input).toBeHidden();
      await page.setViewportSize({ width: 844, height: width });
      await expect(main).toHaveCSS('overflow-y', 'auto');
      await expectPhoneFrame(page);
      await page.goBack();
      await expect(page).toHaveURL(/\/code\?thread=attention$/);
      await capture('returned');
      await input.tap();
      await expect(input).toBeFocused();
      await page.keyboard.press('End');
      await page.keyboard.insertText(' Thanks.');
      await expect(input).toHaveValue(draft + ' Thanks.');
      await expectPhoneFrame(page);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
