import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent: IPHONE, viewport: { width: 402, height: 874 } });

// Simulate a delayed browser scroll reset after the keyboard has settled.
async function resetAfterResize(draft: Locator) {
  await draft.evaluate(async field => {
    for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame);
    field.scrollTop = 0;
  });
}

async function checkManualScroll(draft: Locator) {
  // A deliberate scroll takes precedence over automatic caret recovery.
  await draft.evaluate(async field => {
    field.dispatchEvent(new WheelEvent('wheel', { deltaY: -120 }));
    field.scrollTop = 0;
    await new Promise(requestAnimationFrame);
    await new Promise(requestAnimationFrame);
  });
  expect(await draft.evaluate(field => field.scrollTop)).toBe(0);
}

function keyboard(open: boolean) {
  const area = window.visualViewport;
  if (!area) throw new Error('Missing visual viewport');
  Object.defineProperty(area, 'height', { configurable: true, value: open ? 478 : 874 });
  area.dispatchEvent(new Event('resize'));
}

test('Keep the final draft line and Send above the reopened keyboard at double text', async ({ page, context, watch }, info) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.addInitScript(() => {
    const open = IDBFactory.prototype.open;
    IDBFactory.prototype.open = function (name, version) {
      if (name === 'anima-phone-drafts') throw new DOMException('Storage unavailable', 'QuotaExceededError');
      return open.call(this, name, version);
    };
  });
  await page.goto('/code?thread=attention');
  const draft = page.getByRole('textbox', { name: 'Follow-up' });
  await expect(draft).toBeVisible();
  await page.evaluate(async () => {
    const root = document.documentElement;
    root.style.fontSize = '200%';
    root.style.setProperty('--safe-block-start', '62px');
    root.style.setProperty('--safe-block-end', '34px');
    await document.fonts.ready;
  });
  const send = page.getByRole('button', { name: 'Send follow-up' });
  const message = 'Review the cart.\nCheck the total.\nOne more line.\nKeep the draft.\nEnd.';
  await draft.focus();
  await page.evaluate(keyboard, true);
  await draft.fill(message);
  await expect(page.getByRole('status').filter({ hasText: 'Draft recovery is unavailable' })).toBeVisible();
  await expectPhoneFrame(page);
  for (const stage of ['typed', 'reopened']) {
    await expect(draft).toBeFocused();
    await expect(draft).toHaveValue(message);
    if (stage === 'reopened') await resetAfterResize(draft);
    await expect(send).toBeEnabled();
    await expect.poll(() => draft.evaluate(field => {
      if (!(field instanceof HTMLTextAreaElement)) return false;
      return field.selectionStart === field.value.length && field.scrollHeight - field.clientHeight - field.scrollTop < 2;
    })).toBe(true);
    await expect.poll(() => send.evaluate(node => {
      const { top, bottom, left, width } = node.getBoundingClientRect();
      return bottom <= 478 - 34 && [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint(left + width / 2, y)));
    })).toBe(true);
    await page.screenshot({ path: info.outputPath(stage + '.png'), scale: 'css' });
    if (stage === 'reopened') await checkManualScroll(draft);
    await send.tap({ trial: true });
    await draft.blur();
    await page.evaluate(keyboard, false);
    const bar = page.getByRole('navigation', { name: 'Main' });
    await expect(bar).toBeVisible();
    expect(await send.evaluate(el => el.getBoundingClientRect().bottom)).toBeLessThanOrEqual(
      await bar.evaluate(el => el.getBoundingClientRect().top));
    if (stage === 'typed') {
      await draft.focus();
      await page.evaluate(keyboard, true);
    }
  }
  expect(watch.pageErrors).toEqual([]);
});
