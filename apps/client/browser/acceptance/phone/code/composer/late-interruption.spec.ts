import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

const operation = 'MobileThreadEntries';
const reason = 'Connection interrupted.';
const message = 'Review the cart.\nCheck the total.\nKeep this draft.\nEnd.';
const keyboardTop = 478;
const topInset = 62;
const bottomInset = 34;
const viewport = { width: 402, height: 874 };
test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent: IPHONE, viewport });

async function prepare(page: Page) {
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  await page.addInitScript(() => {
    const open = IDBFactory.prototype.open;
    IDBFactory.prototype.open = function (name, version) {
      if (name === 'anima-phone-drafts') throw new DOMException('Storage unavailable', 'QuotaExceededError');
      return open.call(this, name, version);
    };
  });
  await page.goto('/code?thread=attention');
  await page.getByRole('textbox', { name: 'Follow-up' }).waitFor();
  await page.evaluate(async ({ top, bottom }) => {
    const root = document.documentElement;
    root.style.fontSize = '200%';
    root.style.setProperty('--safe-block-start', String(top) + 'px');
    root.style.setProperty('--safe-block-end', String(bottom) + 'px');
    await document.fonts.ready;
  }, { top: topInset, bottom: bottomInset });
}

function keyboardHeight(height: number) {
  const area = window.visualViewport;
  if (!area) throw new Error('Missing visual viewport');
  Object.defineProperty(area, 'height', { configurable: true, value: height });
  area.dispatchEvent(new Event('resize'));
}

async function reachable(control: Locator, limit: number) {
  await expect.poll(() => control.evaluate((el, edge) => {
    const { left, width, top, bottom } = el.getBoundingClientRect();
    return bottom <= edge && [top + 2, bottom - 2].every(y => el.contains(document.elementFromPoint(left + width / 2, y)));
  }, limit)).toBe(true);
}

async function checkTyping(draft: Locator, send: Locator) {
  await expect(draft).toBeFocused();
  await expect(draft).toHaveValue(message);
  await expect.poll(() => draft.evaluate(el => el instanceof HTMLTextAreaElement &&
    el.selectionStart === el.value.length && el.scrollHeight - el.scrollTop - el.clientHeight < 2)).toBe(true);
  await expect(send).toBeEnabled();
  await reachable(draft, keyboardTop - bottomInset);
  await reachable(send, keyboardTop - bottomInset);
}

async function capture(page: Page, stage: string) {
  await page.evaluate(async () => {
    for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame);
  });
  await page.screenshot({ path: test.info().outputPath(stage + '.png'), scale: 'css' });
}

test('MOB-010 Keep typing when a live thread stops after the keyboard settles with a draft warning', async ({ page, hub, watch }) => {
  await prepare(page);
  const draft = page.getByRole('textbox', { name: 'Follow-up' });
  const send = page.getByRole('button', { name: 'Send follow-up' });
  const warning = page.getByRole('status').filter({ hasText: 'Draft recovery is unavailable' });
  const error = page.getByRole('status').filter({ hasText: reason });
  const reconnect = page.getByRole('button', { name: 'Reconnect', exact: true });
  const subscriptions = () => hub.recording.where({ channel: 'graphql-socket', operation }).length;
  await draft.focus();
  await page.evaluate(keyboardHeight, keyboardTop);
  await draft.fill(message);
  await expect(warning).toBeVisible();
  await expect.poll(subscriptions).toBe(1);
  await checkTyping(draft, send);
  await capture(page, 'settled');

  // Let the error move the composer without resizing the viewport or scrolling it into view.
  expect(hub.endSubscription(operation, reason)).toBe(1);
  await expect(error).toBeVisible();
  await capture(page, 'interrupted');
  await expect(warning).toBeInViewport({ ratio: 1 });
  expect(await warning.evaluate(el => el.getBoundingClientRect().top)).toBeGreaterThanOrEqual(topInset);
  await reachable(warning, await error.evaluate(el => el.getBoundingClientRect().top));
  await checkTyping(draft, send);
  await draft.blur();
  await page.evaluate(keyboardHeight, viewport.height);
  const bar = page.getByRole('navigation', { name: 'Main' });
  await expect(bar).toBeVisible();
  const limit = await bar.evaluate(el => el.getBoundingClientRect().top);
  await capture(page, 'closed');
  await reachable(send, limit);
  await warning.scrollIntoViewIfNeeded();
  await expect(warning).toBeInViewport({ ratio: 1 });
  await reconnect.scrollIntoViewIfNeeded();
  await reachable(reconnect, limit);
  await reconnect.tap();
  await expect.poll(subscriptions).toBe(2);
  await expect(error).toHaveCount(0);
  await expect(reconnect).toHaveCount(0);
  await expect(warning).toHaveCount(1);
  await expect(draft).toHaveValue(message);
  await draft.focus();
  await page.evaluate(keyboardHeight, keyboardTop);
  await checkTyping(draft, send);
  await capture(page, 'reopened');
  await expectPhoneFrame(page);
  expect(watch.pageErrors).toEqual([]);
});
