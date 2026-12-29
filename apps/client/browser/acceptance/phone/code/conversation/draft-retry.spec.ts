import { expect, test } from '../../../../test-hub';
import { onOperations } from '../../../../gallery/steps';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent: IPHONE, viewport: { width: 402, height: 874 } });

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
  await expect(retry).toBeInViewport({ ratio: 1 });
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
