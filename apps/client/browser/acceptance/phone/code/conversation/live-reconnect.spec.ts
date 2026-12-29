import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

const operation = 'MobileThreadEntries';
const reason = 'Connection interrupted.';
const draft = 'Check the total.';
const reply = 'The total is correct.';

async function checkReconnect(reconnect: Locator, notice: Locator) {
  await expect(reconnect).toBeInViewport({ ratio: 1 });
  const size = await notice.evaluate(el => parseFloat(getComputedStyle(el).fontSize));
  const target = await reconnect.evaluate(el => {
    const box = el.getBoundingClientRect();
    return {
      font: parseFloat(getComputedStyle(el).fontSize),
      height: box.height,
      visible: [box.top + 1, box.bottom - 1].every(y => el.contains(document.elementFromPoint(box.left + box.width / 2, y))),
      fits: el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight,
    };
  });
  expect(target.font).toBeGreaterThanOrEqual(size);
  expect(target.height).toBeGreaterThanOrEqual(44);
  expect(target.visible).toBe(true);
  expect(target.fits).toBe(true);
}

async function checkComposer(page: Page) {
  const input = page.getByRole('textbox', { name: 'Follow-up' });
  const send = page.getByRole('button', { name: 'Send follow-up' });
  for (const control of [input, send]) {
    await expect(control).toBeInViewport({ ratio: 1 });
    const reachable = await control.evaluate(el => {
      const box = el.getBoundingClientRect();
      return [box.top + 2, box.bottom - 2].every(y => el.contains(document.elementFromPoint(box.left + box.width / 2, y)));
    });
    expect(reachable).toBe(true);
  }
}

for (const [width, height, userAgent] of [[320, 568, ANDROID], [402, 874, IPHONE]] as const) {
  test.describe('Live thread at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, userAgent, reducedMotion: 'reduce', viewport: { width, height } });

    test('MOB-010 Reconnect at double text and keep the draft through the next message', async ({ page, context, hub, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.goto('/code?thread=attention');
      await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      const input = page.getByRole('textbox', { name: 'Follow-up' });
      const subscriptions = () => hub.recording.where({ channel: 'graphql-socket', operation }).length;
      await input.fill(draft);
      await expect.poll(subscriptions).toBe(1);
      expect(hub.endSubscription(operation, reason)).toBe(1);

      const notice = page.getByRole('status').filter({ hasText: reason });
      const reconnect = page.getByRole('button', { name: 'Reconnect', exact: true });
      await expect(notice).toBeInViewport({ ratio: 1 });
      await expect(input).toHaveValue(draft);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('interrupted.png'), scale: 'css', animations: 'disabled' });
      await checkReconnect(reconnect, notice);

      await input.evaluate(el => el.closest('form')?.scrollIntoView({ block: 'nearest' }));
      await checkComposer(page);
      await input.tap();
      await expect(input).toBeFocused();
      await expect(input).toHaveValue(draft);
      await page.screenshot({ path: info.outputPath('draft.png'), scale: 'css', animations: 'disabled' });
      await expect(reconnect).toBeInViewport({ ratio: 1 });
      await reconnect.tap();
      await expect.poll(subscriptions).toBe(2);
      await expect(notice).toHaveCount(0);
      await expect(reconnect).toHaveCount(0);
      const agentThreadEntries = {
        sequence: String(Number(THREAD.lastSequence) + 1),
        content: { change: 'said', event: { kind: 'message', text: reply } },
      };
      expect(hub.push(operation, { agentThreadEntries })).toBe(1);
      const messages = page.getByRole('list', { name: 'Recent messages' });
      await expect(messages.getByText(reply, { exact: true })).toBeVisible();
      await checkComposer(page);
      await expect(input).toHaveValue(draft);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('resumed.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
