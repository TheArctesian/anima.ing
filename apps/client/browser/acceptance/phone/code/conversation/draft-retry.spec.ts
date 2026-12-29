import type { Locator } from '@playwright/test';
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
      expect(reads).toBe(2);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
