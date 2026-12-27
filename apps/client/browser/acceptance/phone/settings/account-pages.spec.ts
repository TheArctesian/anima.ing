import type { Locator, Page } from '@playwright/test';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

async function readable(page: Page, message: Locator): Promise<void> {
  const top = await page.locator('#main-nav').evaluate(node => node.getBoundingClientRect().top);
  expect(await message.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  expect(await message.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(top);
}

async function installAccountShell(page: Page, theme: string, hosted: boolean) {
  await page.addInitScript(({ origin, token, theme, hosted }) => {
    localStorage.setItem('anima.hubAddress', origin);
    if (hosted) localStorage.setItem('anima.hostedHub', origin);
    localStorage.setItem('anima.theme', theme);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: async (name: string, args: { url?: string } = {}) => {
        if (name === 'access_token_read') return token;
        if (name === 'link_status') return { joined: false };
        if (name === 'system_browser_open') {
          sessionStorage.setItem('requested', args.url ?? '');
          if (args.url?.endsWith('/privacy')) throw new Error('Browser unavailable');
        }
        if (name === 'cloud_account_delete_page') {
          const count = Number(sessionStorage.getItem('opened')) + 1;
          sessionStorage.setItem('opened', String(count));
          if (count === 1) throw new Error('Page unavailable');
          await new Promise<void>(resolve => window.addEventListener('dismiss-page', () => resolve(), { once: true }));
        }
        if (name === 'cloud_sign_out' || name === 'access_token_clear') sessionStorage.setItem('signedOut', 'yes');
        return null;
      },
    });
  }, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme, hosted });
}

test.use({
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
  hasTouch: true,
});

for (const [width, theme, hosted] of [[320, 'dark', true], [390, 'light', true], [360, 'light', false]] as const) {
  test(`M3-11: phone account page recovery at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 720 });
    await installAccountShell(page, theme, hosted);
    await page.goto('/settings#settings-account');
    const open = page.getByRole('button', { name: 'Delete account' });
    const privacy = page.getByRole('button', { name: 'Open Privacy policy' });
    const support = page.getByRole('button', { name: 'Open Support' });
    await expect(privacy).toBeVisible();
    await page.evaluate(async doubled => {
      if (doubled) document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    }, width === 320);
    await privacy.tap();
    const warning = page.getByText('The browser did not open. Visit https://www.anima.ing/privacy');
    await expect(warning).toBeVisible();
    await page.screenshot({ path: info.outputPath('privacy.png'), animations: 'disabled' });
    await readable(page, warning);
    for (const button of [privacy, support]) {
      expect(await button.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    }
    await support.tap();
    await expect(warning).toBeHidden();
    expect(await page.evaluate(() => sessionStorage.getItem('requested'))).toBe('https://www.anima.ing/support');
    if (hosted) {
      await open.focus();
      await page.keyboard.press('Enter');
      const problem = page.getByText('The account page did not open. Try again.');
      await expect(problem).toBeVisible();
      await expect(open).toBeFocused();
      await page.screenshot({ path: info.outputPath('retry.png'), animations: 'disabled' });
      await readable(page, problem);
      await page.keyboard.press('Enter');
      await expect(open).toHaveAttribute('aria-busy', 'true');
      await expect(open).toBeDisabled();
      await expect(problem).toBeHidden();
      await page.keyboard.press('Enter');
      await page.evaluate(() => window.dispatchEvent(new Event('dismiss-page')));
      await expect(open).toBeEnabled();
      await expect(open).toBeFocused();
      expect(await page.evaluate(() => sessionStorage.getItem('opened'))).toBe('2');
      await expect(page).toHaveURL(/settings#settings-account$/);
    } else {
      await expect(open).toHaveCount(0);
    }
    expect(await page.evaluate(() => sessionStorage.getItem('signedOut'))).toBeNull();
    expect(watch.pageErrors).toEqual([]);
  });
}
