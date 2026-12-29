import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';

test.use({
  signedIn: true, reducedMotion: 'reduce', hasTouch: true,
  userAgent: ANDROID, viewport: { width: 320, height: 740 },
});

async function position(control: Locator) {
  return control.evaluate(async node => {
    await document.fonts.ready;
    await new Promise(requestAnimationFrame);
    const box = node.getBoundingClientRect();
    return [Math.round(box.left + scrollX), Math.round(box.top + scrollY)];
  });
}

async function reachable(control: Locator) {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = Math.max(0, parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset));
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return {
      fits: nav && box.left >= ring && box.top >= ring && box.right + ring <= innerWidth && box.bottom + ring <= nav.top,
      hit: node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2)),
      touch: Math.min(box.width, box.height) >= 44,
    };
  })).toEqual({ fits: true, hit: true, touch: true });
}

test('R-096: phone Channels stay in place and keep focus when the list arrives at double text', async ({ page, watch }, info) => {
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  let requested = false;
  await onOperations(page, ['NotificationChannels'], async route => {
    requested = true;
    await pending;
    await route.fallback();
  });
  const channels = page.getByRole('heading', { name: 'Channels', exact: true });
  const add = page.getByRole('button', { name: 'Add channel', exact: true });
  const list = page.locator('.channels .stack[aria-busy]');
  const expiry = page.getByText('Expiry and default template', { exact: true });
  const send = page.getByRole('button', { name: /^Send test through / }).first();
  let before: number[][];
  try {
    await page.goto('/settings#settings-notifications');
    await expect.poll(() => requested).toBe(true);
    await expect(channels).toBeVisible();
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '200%';
      document.body.getBoundingClientRect();
      await document.fonts.ready;
    });
    await expect(list).toHaveAttribute('aria-busy', 'true');
    await expect(expiry).toHaveCount(1);
    await expect(expiry).toBeHidden();
    await expect(send).toBeHidden();
    await add.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await add.focus();
    before = [await position(channels), await position(add)];
    await page.screenshot({ path: info.outputPath('pending.png'), scale: 'css' });
    await expect(channels).toBeInViewport({ ratio: 1 });
    await reachable(add);
  } finally {
    release();
  }
  await expect(list).toHaveAttribute('aria-busy', 'false');
  await expect(expiry).toBeVisible();
  await expect(send).toBeEnabled();
  await page.screenshot({ path: info.outputPath('loaded.png'), scale: 'css' });
  expect([await position(channels), await position(add)]).toEqual(before);
  await reachable(add);
  const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await page.keyboard.press(tab);
  await expect(send).toBeFocused();
  await page.screenshot({ path: info.outputPath('focused.png'), scale: 'css' });
  await expect(send).toHaveCSS('outline-style', 'solid');
  await reachable(send);
  await expectPhoneFrame(page);
  expect(watch.pageErrors).toEqual([]);
});
