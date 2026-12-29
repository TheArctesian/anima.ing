import type { Locator, Page } from '@playwright/test';
import { POOL_ANSWER, withHub } from '../../../../src/lib/hosted/usage/usage.fixture';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148';
const ANDROID = 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Mobile Safari/537.36';
const free = withHub({ plan: 'free', month_price: { running: 0, asleep: 0 } });
const usage = { ...free, budget: { ...POOL_ANSWER.budget, state: 'no_budget' } };

async function installStore(page: Page, theme: string): Promise<void> {
  await page.addInitScript(({ origin, token, theme, usage }) => {
    localStorage.setItem('anima.hubAddress', origin);
    localStorage.setItem('anima.hostedHub', origin);
    localStorage.setItem('anima.theme', theme);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: async (name: string) => {
        if (name === 'access_token_read') return token;
        if (name === 'link_status') return { joined: false };
        if (name === 'cloud_hub_usage') return usage;
        if (!name.startsWith('cloud_apple_')) return null;
        sessionStorage.setItem('calls', (sessionStorage.getItem('calls') ?? '') + name.slice('cloud_apple_'.length) + ' ');
        if (name === 'cloud_apple_restore') return 'other_account';
        if (name !== 'cloud_apple_solo') throw new Error('Unexpected purchase command');
        if (sessionStorage.getItem('calls')?.includes('restore')) {
          await new Promise<void>(resolve => window.addEventListener('finish-read', () => resolve(), { once: true }));
        }
        return { state: 'offer', price: '¤1.00', period: 'month' };
      },
    });
  }, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme, usage });
}

async function activateRestore(restore: Locator, doubled: boolean, browser: string) {
  await expect(restore).toBeEnabled();
  // Let the billing deep link and enlarged layout settle before moving focus.
  await restore.evaluate(async (node, enlarged) => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    node.getBoundingClientRect();
    await document.fonts.ready;
    await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
  }, doubled);
  const page = restore.page();
  const tab = browser === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await page.getByRole('button', { name: 'Subscribe', exact: true }).press(tab);
  await expect(restore).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(restore).toBeFocused();
}

for (const [width, theme, userAgent, narrow = false] of [
  [320, 'dark', IPHONE], [390, 'light', IPHONE], [360, 'dark', ANDROID], [320, 'dark', IPHONE, true],
] as const) {
  test.describe(`M5-10 hosted billing at ${width}px${narrow ? ' after a resize' : ''}`, () => {
    test.use({ userAgent, hasTouch: true, viewport: { width: narrow ? 350 : width, height: 740 } });
    test(userAgent === IPHONE ? 'Keep Restore locked until account refresh and report wrong account' : 'Keep Apple actions off Android',
      async ({ page, watch }, info) => {
        await installStore(page, theme);
        await page.goto('/settings#settings-billing');
        const calls = () => page.evaluate(() => sessionStorage.getItem('calls')?.trim() ?? null);
        const plan = page.getByText('Free', { exact: true });
        const subscribe = page.getByRole('button', { name: 'Subscribe', exact: true });
        const restore = page.getByRole('button', { name: 'Restore purchases' });
        const account = page.getByRole('link', { name: 'Open account' });
        await expect(plan).toBeVisible();
        if (userAgent === ANDROID) {
          await expect(account).toBeVisible();
          await expect(subscribe).toHaveCount(0);
          await expect(restore).toHaveCount(0);
          expect(await calls()).toBeNull();
        } else {
          await expect(account).toHaveCount(0);
          await expect(restore).toBeVisible();
          await activateRestore(restore, width === 320, info.project.name);
          await expect.poll(calls).toBe('solo restore solo');
          await page.screenshot({ path: info.outputPath('pending.png'), animations: 'disabled', scale: 'css' });
          await page.keyboard.press('Enter');
          expect(await calls()).toBe('solo restore solo');
          await expect(restore).toBeDisabled();
          await expect(subscribe).toBeDisabled();
          // Exercise a layout change after the result appears but before the offer refresh finishes.
          if (narrow) await page.setViewportSize({ width, height: 740 });
          await page.evaluate(() => window.dispatchEvent(new Event('finish-read')));
          await expect(restore).toBeEnabled();
          await expect(restore).toBeFocused();
          await expect(subscribe).toBeEnabled();
          await expect(plan).toBeVisible();
          const alert = page.getByRole('alert').filter({ hasText: 'That subscription belongs to another Anima.ing account.' });
          await expect(alert).toBeVisible();
          await page.screenshot({ path: info.outputPath('wrong-account.png'), animations: 'disabled', scale: 'css' });
          const bottom = await restore.evaluate(node => node.getBoundingClientRect().bottom);
          const bar = await page.locator('#main-nav').evaluate(node => node.getBoundingClientRect().top);
          const box = await alert.evaluate(node => {
            const { top, bottom } = node.getBoundingClientRect();
            return { top, bottom };
          });
          expect(box.top).toBeGreaterThanOrEqual(bottom);
          expect(box.bottom).toBeLessThanOrEqual(bar);
        }
        expect(watch.pageErrors).toEqual([]);
      });
  });
}

test.describe('M5-10 leaving a pending restore', () => {
  test.use({ userAgent: IPHONE, hasTouch: true, viewport: { width: 320, height: 740 } });
  test('Keep the reader at the terms when the offer refresh finishes', async ({ page, watch }, info) => {
    await installStore(page, 'dark');
    await page.goto('/settings#settings-billing');
    const restore = page.getByRole('button', { name: 'Restore purchases' });
    await expect(restore).toBeVisible();
    await activateRestore(restore, true, info.project.name);
    await expect.poll(() => page.evaluate(() => sessionStorage.getItem('calls')?.trim())).toBe('solo restore solo');
    const terms = page.getByRole('link', { name: 'Terms', exact: true });
    await terms.focus();
    await terms.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await expect(terms).toBeInViewport({ ratio: 0.99 });
    const top = await terms.evaluate(el => el.getBoundingClientRect().top);
    await page.evaluate(() => window.dispatchEvent(new Event('finish-read')));
    await expect(restore).toBeEnabled();
    await expect(terms).toBeFocused();
    expect(await terms.evaluate(el => el.getBoundingClientRect().top)).toBeCloseTo(top, 0);
    expect(watch.pageErrors).toEqual([]);
  });
});
