import type { Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

const profiles = [
  [320, 800, 'dark', ANDROID, 'touch'],
  [390, 800, 'light', IPHONE, 'touch'],
  [600, 800, 'dark', ANDROID, 'touch'],
  [320, 800, 'dark', ANDROID, '200% text'],
  [844, 390, 'light', IPHONE, 'landscape'],
  [390, 800, 'dark', ANDROID, 'external keyboard'],
  [390, 800, 'light', IPHONE, 'reduced motion'],
] as const;

async function checkPreferences(page: Page, mode: typeof profiles[number][4]) {
  if (mode === '200% text') {
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await expect(page.locator('html')).toHaveCSS('font-size', '32px');
  }
  if (mode === 'reduced motion') {
    expect(await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches)).toBe(true);
  }
}

for (const [width, height, theme, userAgent, mode] of profiles) {
  const suffix = mode === 'touch' ? '' : ' with ' + mode;
  test.describe('Thread recovery at ' + width + 'px' + suffix, () => {
    test.use({ signedIn: true, hasTouch: true, userAgent, viewport: { width, height },
      reducedMotion: mode === 'reduced motion' ? 'reduce' : 'no-preference' });
    test('show loading, recover a missing thread and restore the composer', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      let release!: () => void;
      const pending = new Promise<void>(resolve => { release = resolve; });
      let snapshots = 0;
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (!query.includes('MobileThreadSnapshot') || ++snapshots !== 1) return route.fallback();
        await pending;
        return route.fulfill({ json: { data: { agentThread: null } } });
      });
      const input = page.getByRole('textbox', { name: 'Follow-up' });
      const retry = page.getByRole('button', { name: 'Try again', exact: true });
      const capture = async (name: string) => {
        await expectPhoneFrame(page);
        await expect(page.getByRole('navigation', { name: 'Code thread' })).toBeInViewport({ ratio: 1 });
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
        await page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
      };
      try {
        await page.goto('/code?thread=attention');
        await checkPreferences(page, mode);
        await expect.poll(() => snapshots).toBe(1);
        await expect(page.getByRole('status').filter({ hasText: 'Loading thread…' })).toBeInViewport();
        await expect(input).toHaveCount(0);
        await expect(retry).toHaveCount(0);
        await capture('loading');
      } finally {
        release();
      }
      await expect(page.getByRole('status').filter({ hasText: 'This thread is no longer on the hub.' })).toBeInViewport();
      await expect(input).toHaveCount(0);
      await expect(retry).toBeInViewport({ ratio: 1 });
      if (mode === 'external keyboard') {
        await page.getByRole('link', { name: 'New thread' }).focus();
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
        await expect(retry).toBeFocused();
        await capture('missing');
        await page.keyboard.press('Enter');
      } else {
        expect(await retry.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
        await capture('missing');
        await retry.tap();
      }
      await expect(page.getByRole('list', { name: 'Recent messages' })).toBeVisible();
      await expect(input).toBeInViewport({ ratio: 1 });
      await expect(retry).toHaveCount(0);
      await input.fill('Continue the review');
      await expect(page.getByRole('button', { name: 'Send follow-up' })).toBeEnabled();
      await capture('restored');
      expect(snapshots).toBe(2);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
