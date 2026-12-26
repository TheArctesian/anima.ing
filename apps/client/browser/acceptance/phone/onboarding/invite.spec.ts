import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

test.use({
  userAgent: 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36',
  viewport: { width: 320, height: 480 }, hasTouch: true, reducedMotion: 'reduce',
});

async function firstRun(page: Page, theme: 'dark' | 'light') {
  await page.addInitScript(choice => {
    localStorage.removeItem('anima.hubAddress');
    localStorage.setItem('anima.theme', choice);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: (name: string) => {
        if (name === 'phone_name_read') return Promise.resolve('Test phone');
        if (name === 'link_status') return Promise.resolve({ joined: false });
        if (name === 'link_join') return Promise.reject({ code: 'bad-invite' });
        return Promise.resolve(null);
      },
    });
  }, theme);
  await page.route('https://releases.anima.ing/**', route => route.abort());
  await page.goto('/welcome');
  await expect(page.getByRole('heading', { name: 'Sign in to Anima.ing' })).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.setProperty('--android-top', '29px');
    document.documentElement.style.setProperty('--android-bottom', '48px');
    await document.fonts.ready;
  });
}

async function capture(page: Page, name: string) {
  const compact = page.locator('a:visible, button:visible, input:visible, textarea:visible');
  const misses = await compact.evaluateAll(nodes => nodes.flatMap(node => {
    const { width, height, top, bottom } = node.getBoundingClientRect();
    if (width >= 44 && height >= 44 && top >= 29 && bottom <= innerHeight - 48) return [];
    return [{ control: node.textContent || node.id, width, height, top, bottom }];
  }));
  expect(misses).toEqual([]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

test('MOB-033: invite validation and Back stay usable in a short viewport', async ({ page, watch }) => {
  await firstRun(page, 'dark');
  await page.getByRole('link', { name: 'Continue with an invite' }).tap();
  const field = page.getByRole('textbox', { name: 'Invite' });
  await expect(field).not.toBeFocused();
  await expect(field).toHaveAttribute('spellcheck', 'false');
  await page.getByRole('button', { name: 'Join hub' }).tap();
  await expect(field).toHaveAttribute('aria-invalid', 'true');
  await expect(field).toHaveAccessibleDescription(/Paste the invite from the hub/);
  await expect(field).toBeFocused();
  await capture(page, 'empty');
  for (const height of [481, 540, 672, 673, 844, 480]) {
    await page.setViewportSize({ width: 320, height });
    await capture(page, 'invite-' + String(height));
  }
  await field.fill('corrected');
  await expect(field).not.toHaveAttribute('aria-invalid', 'true');
  await expect(page.getByText('Paste the invite from the hub.', { exact: true })).toHaveCount(0);
  await page.getByRole('link', { name: 'Back' }).tap();
  await expect(page.getByRole('heading', { name: 'Sign in to Anima.ing' })).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});
