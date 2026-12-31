import type { Locator, TestInfo } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { onOperations } from '../../../../gallery/steps';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

async function checkRetryLabel(retry: Locator, missing: Locator) {
  const noticeSize = await missing.evaluate(el => parseFloat(getComputedStyle(el).fontSize));
  const label = await retry.evaluate(el => {
    const box = el.getBoundingClientRect();
    const text = document.createRange();
    text.selectNodeContents(el);
    const bounds = text.getBoundingClientRect();
    return {
      size: parseFloat(getComputedStyle(el).fontSize),
      height: box.height,
      reachable: el.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2)),
      fits: bounds.left >= box.left && bounds.right <= box.right && bounds.top >= box.top && bounds.bottom <= box.bottom,
    };
  });
  expect(label.size).toBeGreaterThanOrEqual(noticeSize);
  expect(label.height).toBeGreaterThanOrEqual(44);
  expect(label.reachable).toBe(true);
  expect(label.fits).toBe(true);
}

async function aboveNavigation(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = Math.max(0, parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth));
    return {
      clear: nav && box.bottom + ring <= nav.top && box.top >= ring && box.left >= ring && box.right + ring <= innerWidth,
      touch: Math.min(box.width, box.height) >= 44,
      hit: [box.top + 2, box.top + box.height / 2, box.bottom - 2].every(y =>
        node.contains(document.elementFromPoint(box.left + box.width / 2, y))),
    };
  })).toEqual({ clear: true, touch: true, hit: true });
}

async function checkSendRing(send: Locator) {
  await expect(send).toHaveCSS('outline-style', 'solid');
  await expect(send).toHaveCSS('outline-width', '2px');
  await expect(send).toHaveCSS('outline-offset', '1px');
  const ring = await send.evaluate(node => {
    const style = getComputedStyle(node);
    const composer = node.closest('form');
    const thread = node.closest('.conversation');
    if (!composer || !thread) throw new Error('Missing phone composer or thread');
    const box = node.getBoundingClientRect();
    const extent = parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth);
    const fits = [composer, thread].every(parent => {
      const bounds = parent.getBoundingClientRect();
      return box.left - extent >= bounds.left && box.right + extent <= bounds.right
        && box.top - extent >= bounds.top && box.bottom + extent <= bounds.bottom;
    });
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.color = 'var(--focus-ring)';
    node.append(probe);
    const expected = getComputedStyle(probe).color;
    probe.remove();
    return { fits, color: style.outlineColor, expected };
  });
  expect(ring.color).toBe(ring.expected);
  expect(ring.fits).toBe(true);
}

async function reachSend(warning: Locator, info: TestInfo) {
  const page = warning.page();
  const input = page.getByRole('textbox', { name: 'Follow-up' });
  const attach = page.getByRole('button', { name: 'Add attachment', exact: true });
  const send = page.getByRole('button', { name: 'Send follow-up', exact: true });
  await input.evaluate(node => node.closest('form')?.scrollIntoView({ block: 'nearest', behavior: 'instant' }));
  await aboveNavigation(input);
  await input.tap();
  await expect(input).toBeFocused();
  await page.keyboard.insertText('Review');
  await expect(send).toBeEnabled();
  const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await page.keyboard.press(tab);
  await expect(attach).toBeFocused();
  await page.keyboard.press(tab);
  await expect(send).toBeFocused();
  await page.screenshot({ path: info.outputPath('send-focused.png'), scale: 'css' });
  expect(await send.evaluate(node => node.matches(':focus-visible'))).toBe(true);
  await checkSendRing(send);
  for (const control of [input, attach, send]) await aboveNavigation(control);
  await expect(input).toHaveValue('Review');
  await expect(warning).toBeInViewport({ ratio: 1 });
}

for (const [width, height, userAgent] of [[402, 874, IPHONE], [320, 568, ANDROID]] as const) {
  test.describe('Thread recovery at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('Keep the draft recovery warning when a missing thread is retried', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(() => {
        const open = IDBFactory.prototype.open;
        IDBFactory.prototype.open = function (name, version) {
          if (name === 'anima-phone-drafts') throw new DOMException('Storage unavailable', 'QuotaExceededError');
          return open.call(this, name, version);
        };
      });
      let submissions = 0;
      await onOperations(page, ['MobileRemotePrompt'], async route => {
        submissions++;
        await route.abort();
      });
      let reads = 0;
      await onOperations(page, ['MobileThreadSnapshot'], async route => {
        if (++reads === 1) return route.fulfill({ json: { data: { agentThread: null } } });
        return route.fallback();
      });
      await page.goto('/code?thread=attention');
      await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      const status = page.getByRole('status');
      const warning = status.filter({ hasText: 'Draft recovery is unavailable. Keep Code open until you send.' });
      const missing = status.filter({ hasText: 'This thread is no longer on the hub.' });
      const retry = page.getByRole('button', { name: 'Try again', exact: true });
      await expect(missing).toBeVisible();
      await page.screenshot({ path: info.outputPath('missing.png'), scale: 'css' });
      await expect(warning).toBeInViewport({ ratio: 1 });
      if (width === 320) {
        await retry.evaluate(el => el.scrollIntoView({ block: 'nearest' }));
        await page.screenshot({ path: info.outputPath('retry.png'), scale: 'css' });
      }
      await expect(retry).toBeInViewport({ ratio: 1 });
      await checkRetryLabel(retry, missing);
      await retry.tap();
      await expect(page.getByRole('textbox', { name: 'Follow-up' })).toBeVisible();
      await expect(missing).toHaveCount(0);
      await expect(warning).toHaveCount(1);
      await expect(warning).toBeInViewport({ ratio: 1 });
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('retried.png'), scale: 'css' });
      if (width === 320) await reachSend(warning, info);
      expect(submissions).toBe(0);
      expect(reads).toBe(2);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
