import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

const portrait = { width: 375, height: 667 };
const message = 'Review the cart.\nCheck the tax rate.\nKeep the receipt.\nReport the total.\nDone.';
test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent: IPHONE, viewport: portrait });

function keyboard(open: boolean) {
  const area = window.visualViewport;
  if (!area) throw new Error('Missing visual viewport');
  const viewport = { offsetTop: open ? 12 : 0, height: open ? 168 : innerHeight };
  Object.defineProperties(area, {
    offsetTop: { configurable: true, value: viewport.offsetTop },
    height: { configurable: true, value: viewport.height },
  });
  area.dispatchEvent(new Event('resize'));
}

async function position(input: Locator) {
  return input.evaluate((field: HTMLTextAreaElement) => {
    const area = window.visualViewport;
    if (!area) throw new Error('Missing visual viewport');
    const { top, bottom } = field.getBoundingClientRect();
    const send = field.form?.querySelector('button[type="submit"]')?.getBoundingClientRect();
    const style = getComputedStyle(field);
    // Gecko reveals the glyphs but leaves the trailing half-leading below the field.
    const trailing = parseFloat(style.paddingBottom) + (parseFloat(style.lineHeight) - parseFloat(style.fontSize)) / 2;
    return {
      start: field.selectionStart, end: field.selectionEnd,
      finalLine: field.scrollHeight - field.clientHeight - field.scrollTop <= trailing + 1,
      visible: top >= area.offsetTop && bottom <= area.offsetTop + area.height &&
        send !== undefined && send.bottom <= area.offsetTop + area.height &&
        document.elementFromPoint(send.x + send.width / 2, send.bottom - 2)?.closest('button')?.type === 'submit',
    };
  });
}

test('Edit a phone draft in landscape at 844px and 100% text', async ({ page, context, watch }, info) => {
  const width = 844;
  const height = 390;
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.goto('/code?thread=attention');
  const input = page.getByRole('textbox', { name: 'Follow-up' });
  const send = page.getByRole('button', { name: 'Send follow-up' });
  await expect(input).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '100%';
    await document.fonts.ready;
  });
  await input.fill(message);
  await input.press('ArrowLeft');
  await page.addStyleTag({ content: `
    @media (orientation: landscape) {
      :root { --safe-inline-start: 44px; --safe-inline-end: 44px; --safe-block-end: 20px; }
    }` });
  await page.setViewportSize({ width, height });
  await expect.poll(() => page.evaluate(() => document.documentElement.style.getPropertyValue('--visual-block-size'))).toBe(String(height) + 'px');
  await expectPhoneFrame(page);
  await page.evaluate(keyboard, true);
  await expect(page.locator('html')).toHaveAttribute('data-keyboard', '');
  await expect(input).toBeFocused();
  await page.keyboard.type('!');
  await expect(input).toHaveValue(message.slice(0, -1) + '!.');
  await expect.poll(() => position(input), { timeout: 2000 }).toEqual({ start: message.length, end: message.length, visible: true, finalLine: true });
  await page.screenshot({ path: info.outputPath('landscape-keyboard.png'), scale: 'css', animations: 'disabled' });
  const bounds = await send.boundingBox();
  expect(bounds && bounds.x + bounds.width).toBeLessThanOrEqual(width - 44);
  expect(bounds?.height).toBeGreaterThanOrEqual(44);
  await send.tap({ trial: true });
  await page.evaluate(keyboard, false);
  await expect(send).toBeInViewport({ ratio: 1, timeout: 1500 });
  await expect.poll(() => send.evaluate(el => {
    const nav = document.getElementById('main-nav');
    const limit = nav && getComputedStyle(nav).position === 'fixed' && nav.offsetWidth === innerWidth
      ? nav.getBoundingClientRect().top : innerHeight - 20;
    return el.getBoundingClientRect().bottom <= limit;
  }), { timeout: 1500 }).toBe(true);
  await send.tap({ trial: true, timeout: 1500 });
  await expect(page.locator('html')).not.toHaveAttribute('data-keyboard', '');
  await expect(input).toBeFocused();
  await expect.poll(() => position(input)).toEqual({ start: message.length, end: message.length, visible: true, finalLine: true });
  await page.screenshot({ path: info.outputPath('landscape.png'), scale: 'css', animations: 'disabled' });
  await expect(input).toHaveValue(message.slice(0, -1) + '!.');
  // Dismissal must not pin the draft when the reader deliberately scrolls back.
  await input.evaluate(async field => {
    field.dispatchEvent(new WheelEvent('wheel', { deltaY: -120 }));
    field.scrollTop = 0;
    await new Promise(requestAnimationFrame);
    await new Promise(requestAnimationFrame);
  });
  expect(await input.evaluate(field => field.scrollTop)).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});
