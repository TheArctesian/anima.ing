import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent: IPHONE });
const message = 'Check the cart.\nReview the discount.\nKeep the receipt.\nShow the total.\nConfirm the tax.';

for (const [width, height, scale] of [[320, 640, 200], [375, 667, 200], [390, 844, 100]] as const) {
  checkDraft(width, height, scale);
}

function checkDraft(width: number, height: number, scale: number) {
  test('keep Send above navigation with a long draft at ' + width + 'px and ' + scale + '% text', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.goto('/code?thread=attention');
    const draft = page.getByRole('textbox', { name: 'Follow-up' });
    await expect(draft).toBeVisible();
    await page.evaluate(async value => {
      document.documentElement.style.fontSize = String(value) + '%';
      await document.fonts.ready;
    }, scale);
    await expectPhoneFrame(page);
    await draft.fill(message);
    const send = page.getByRole('button', { name: 'Send follow-up' });
    const nav = page.getByRole('navigation', { name: 'Main' });
    await expect(send).toBeEnabled();
    await page.screenshot({ path: info.outputPath('draft.png'), animations: 'disabled', scale: 'css' });
    const barTop = await nav.evaluate(node => node.getBoundingClientRect().top);
    expect(await send.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(barTop);
    await expect(send).toBeInViewport({ ratio: 1 });
    await send.tap({ trial: true });
    await expect(draft).toHaveValue(message);
    await draft.fill('Ready');
    await expect(send).toBeInViewport({ ratio: 1 });
    await send.tap({ trial: true });
    await expect(draft).toHaveValue('Ready');
    expect(watch.pageErrors).toEqual([]);
  });
}

test.describe('Android', () => {
  test.use({ userAgent: ANDROID });
  checkDraft(360, 800, 100);
});
