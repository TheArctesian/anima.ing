import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expectClearReturn, expectRestoredEnd } from './scroll-return';

const reply = Array.from({ length: 28 }, (_, index) => `Step ${String(index + 1)}. Check the latest reading before changing the alert threshold.`).join('\n\n');
const plainChat = { model: 'local-model', prompt: 'How should I review my alerts?', reply };

for (const theme of ['dark', 'light']) {
  for (const touch of [false, true]) {
    const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
    test.describe(`DS-10: Chat in ${theme} at ${String(viewport.width)}px`, () => {
      test.use({ viewport, hasTouch: touch, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });

      test('return to the newest reply and inspect its usage', async ({ page, context, browserName }, info) => {
        await installDesktopShell(context, { ...EVERY_STATE, plainChat });
        await (await installSyntheticHub(context)).signIn();
        await page.addInitScript((choice) => localStorage.setItem('anima.theme', choice), theme);
        await page.goto(`${HUB_ORIGIN}/code`);
        await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
        const composer = page.getByRole('form', { name: 'Chat composer' });
        await expect(composer.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
        const message = composer.getByRole('textbox', { name: 'Message' });
        await message.fill(plainChat.prompt);
        await page.keyboard.press('Enter');
        const answer = page.getByRole('article', { name: 'Reply from local-model' });
        const summary = answer.locator('summary');
        const end = page.getByRole('button', { name: 'Scroll to end' });
        const scroller = page.locator('.chat .scroller');
        const remaining = () => scroller.evaluate((node) => node.scrollHeight - node.scrollTop - node.clientHeight);
        await expect(summary).toBeInViewport({ ratio: 1 });
        await expect.poll(remaining).toBeLessThanOrEqual(1);
        await expect(end).toBeHidden();

        await expect(scroller.locator('.exchange')).toHaveCSS('translate', 'none');
        await expect(scroller.locator('.bubble')).toHaveCSS('translate', 'none');
        await expect(answer.locator('.facts')).toHaveCSS('opacity', '1');
        // The prompt has finished rising. Its animation must not have scrolled the reply away.
        expect(await remaining()).toBeLessThanOrEqual(1);
        await expect(end).toBeHidden();
        await message.focus();
        await scroller.evaluate((node) => node.scrollTo(0, 0));
        await expect(end).toBeInViewport({ ratio: 1 });
        await expect(summary).not.toBeInViewport();
        await expect(end).toHaveCSS('opacity', '1');
        await expectClearReturn(scroller, end, touch);
        if (!touch) {
          // macOS WebKit uses Option+Tab to include buttons in the keyboard sequence.
          const allControls = browserName === 'webkit' && process.platform === 'darwin';
          await page.keyboard.press(allControls ? 'Alt+Shift+Tab' : 'Shift+Tab');
          await expect(end).toBeFocused();
          await expect(end).toHaveCSS('outline-style', 'solid');
        }
        await page.screenshot({ path: info.outputPath('chat-return.png'), animations: 'disabled' });
        if (touch) await end.tap();
        else await page.keyboard.press('Enter');
        await expect(end).toBeHidden();
        await expectRestoredEnd(scroller, touch);
        await expect.poll(remaining).toBeLessThanOrEqual(1);
        await expect(summary).toBeInViewport({ ratio: 1 });

        const usage = answer.getByText(/output tokens/);
        await expect(usage).toBeHidden();
        if (touch) await summary.tap();
        else await summary.press('Enter');
        await expect(usage).toBeInViewport({ ratio: 1 });
        await expect(answer.locator('details .region')).toHaveCSS('opacity', '1');
        await expect.poll(remaining).toBeLessThanOrEqual(1);
        await page.screenshot({ path: info.outputPath('chat-usage.png'), animations: 'disabled' });
        if (touch) await summary.tap();
        else await summary.press('Space');
        await expect(usage).toBeHidden();
        await expect(end).toBeHidden();
      });
    });
  }
}
