import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

test.use({
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
  hasTouch: true,
});

async function installJoinBridge(page: Page, theme: string): Promise<void> {
  await page.addInitScript(choice => {
    localStorage.setItem('anima.theme', choice);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    let cleared = false;
    const ready = new Promise<void>(resolve => window.addEventListener('test-link-ready', () => resolve(), { once: true }));
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: async (name: string) => {
        if (name === 'phone_name_read') return 'Test phone';
        if (name === 'link_join') {
          sessionStorage.setItem('joins', String(Number(sessionStorage.getItem('joins')) + 1));
          return { fingerprint: 'nodekey:3f9ac21e', port: 47103 };
        }
        if (name === 'access_token_clear' && !cleared) {
          cleared = true;
          throw new Error('Key store unavailable');
        }
        if (name === 'link_status') {
          if (!cleared) return { joined: false, state: 'down' };
          await ready;
          return { joined: true, state: 'up', path: 'direct' };
        }
        return null;
      },
    });
  }, theme);
}

for (const [width, height, theme] of [[320, 480, 'dark'], [390, 760, 'light'], [375, 812, 'light'], [600, 320, 'dark']] as const) {
  test(`MOB-033: Joining retries the saved link without reusing an invite at ${width}px`, async ({ page, watch }) => {
    await page.setViewportSize({ width, height });
    await page.emulateMedia({ reducedMotion: theme === 'dark' ? 'reduce' : 'no-preference' });
    await installJoinBridge(page, theme);
    await page.goto('/welcome/join');
    const invite = page.getByRole('textbox', { name: 'Invite' });
    await invite.fill('synthetic-invite');
    await page.getByRole('button', { name: 'Join hub' }).tap();
    await expect(invite).toHaveCount(0);
    const error = page.getByRole('alert');
    await expect(error).toContainText('Joined, but the key store kept an old access token.');
    await expect(page.getByRole('heading', { name: 'Joining the hub' })).toBeFocused();
    if (width === 375) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    const rows = page.getByRole('listitem');
    await expect(rows).toHaveText(['Invite read', /Link started.*Key nodekey:3f9ac21e/s, 'Waiting for hub', 'Sign in']);
    expect(await rows.evaluateAll(items => items.every(item => item.getBoundingClientRect().right <= innerWidth && item.scrollWidth <= item.clientWidth))).toBe(true);
    await expect(rows.nth(1)).toHaveClass(/\bfailed\b/);
    expect(await page.evaluate(() => localStorage.getItem('anima.hubAddress'))).toBeNull();
    await error.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
    const retry = page.getByRole('button', { name: 'Retry' });
    await retry.scrollIntoViewIfNeeded();
    await expect(error).toBeInViewport({ ratio: 1 });
    await expect(retry).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('failed.png'), scale: 'css', animations: 'disabled' });
    const bottom = await error.evaluate(node => node.getBoundingClientRect().bottom);
    expect(bottom).toBeLessThanOrEqual(await retry.evaluate(node => node.getBoundingClientRect().top));
    await retry.tap();
    const current = page.locator('li[aria-current="step"]');
    await expect(current).toHaveText('Waiting for hub');
    await expect(page.getByRole('button', { name: 'Cancel' })).toBeVisible();
    await expect(rows.nth(1)).toHaveClass(/\bdone\b/);
    await page.evaluate(() => window.dispatchEvent(new Event('test-link-ready')));
    await expect(current).toHaveText('Sign in');
    await expect(rows.nth(2)).toHaveClass(/\bdone\b/);
    const signIn = page.getByRole('button', { name: 'Sign in' });
    await signIn.scrollIntoViewIfNeeded();
    await expect(signIn).toBeInViewport({ ratio: 1 });
    expect(await current.evaluate(node => node.getBoundingClientRect().bottom))
      .toBeLessThanOrEqual(await signIn.evaluate(node => node.getBoundingClientRect().top));
    await expect(error).toBeEmpty();
    expect(await page.evaluate(() => [sessionStorage.getItem('joins'), localStorage.getItem('anima.hubAddress')]))
      .toEqual(['1', 'http://127.0.0.1:47103']);
    await page.screenshot({ path: test.info().outputPath('ready.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}
