import type { Page } from '@playwright/test';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({
  userAgent: 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36',
  hasTouch: true,
});

async function installAndroidSignOut(page: Page, theme: string): Promise<void> {
  await page.addInitScript(({ origin, token, theme }) => {
    if (location.pathname === '/settings') localStorage.setItem('anima.hubAddress', origin);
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
        if (name === 'access_token_clear' || name === 'cloud_sign_out') {
          const count = Number(sessionStorage.getItem(name)) + 1;
          sessionStorage.setItem(name, String(count));
          if (name === 'cloud_sign_out' && count === 1) throw new Error('Key store unavailable');
        }
        return null;
      },
    });
  }, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme });
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [600, 'dark']] as const) {
  test(`DS-14 MOB-010: Phone Leave hub preserves the address through cancellation and a failed cleanup at ${width}px`, async ({ page, watch }) => {
    await page.setViewportSize({ width, height: width === 600 ? 844 : 640 });
    await page.emulateMedia({ reducedMotion: theme === 'dark' ? 'reduce' : 'no-preference' });
    await installAndroidSignOut(page, theme);

    const state = () => page.evaluate(() => [
      localStorage.getItem('anima.hubAddress'),
      Number(sessionStorage.getItem('access_token_clear')),
      Number(sessionStorage.getItem('cloud_sign_out')),
    ]);
    await page.goto('/settings#settings-leave');
    const leave = page.getByRole('button', { name: 'Leave hub' });
    const dialog = page.getByRole('dialog', { name: 'Leave this hub?' });
    const cancel = dialog.getByRole('button', { name: 'Cancel' });
    const confirm = dialog.getByRole('button', { name: 'Leave hub' });
    await expect(leave).toBeVisible();
    await page.evaluate(async doubled => {
      if (doubled) document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    }, width === 600);
    await page.screenshot({ path: test.info().outputPath('idle.png'), animations: 'disabled', scale: 'css' });
    expect(await leave.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    await leave.tap();
    await expect(cancel).toBeFocused();
    await expect(dialog).toHaveAccessibleDescription('This phone signs out and forgets the hub.');
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(leave).toBeFocused();
    await leave.tap();
    await cancel.tap();
    await expect(dialog).toBeHidden();
    expect(await state()).toEqual([HUB_ORIGIN, 0, 0]);

    await leave.tap();
    await confirm.tap();
    await expect(dialog.getByRole('alert')).toContainText('The key store kept the Anima.ing account session');
    expect(await state()).toEqual([HUB_ORIGIN, 1, 1]);
    for (const action of [confirm, cancel]) {
      await expect(action).toBeInViewport({ ratio: 1 });
      // The entrance scales the dialog. Measure the actual target after it reaches full size.
      await expect.poll(() => action.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    }
    await page.screenshot({ path: test.info().outputPath('retry.png'), animations: 'disabled', scale: 'css' });
    await confirm.tap();
    await expect(page).toHaveURL('/welcome');
    await expect(page.getByRole('heading', { name: 'Sign in to Anima.ing' })).toBeVisible();
    expect(await state()).toEqual([null, 2, 2]);
    expect(watch.pageErrors).toEqual([]);
  });
}
