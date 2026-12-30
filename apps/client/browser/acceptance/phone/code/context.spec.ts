import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function holdComputer(page: Page) {
  let resume!: () => void;
  const first = new Promise<void>(resolve => { resume = resolve; });
  let finish!: () => void;
  const second = new Promise<void>(resolve => { finish = resolve; });
  let calls = 0;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('PhoneThreadComputer')) return route.fallback();
    calls++;
    if (calls === 1) {
      await first;
      return route.fallback();
    }
    await second;
    return route.fulfill({ json: { data: { agentThread: null, device: null } } });
  });
  return { resume, finish, count: () => calls };
}

async function watchCount(page: Page) {
  let count = 2;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('PhoneCodeAttention')) return route.fallback();
    const nodes = Array.from({ length: count }, (_, i) => ({ id: String(i) }));
    return route.fulfill({ json: { data: { agentThreads: { nodes } } } });
  });
  return async (next: number) => {
    count = next;
    await page.evaluate(() => window.dispatchEvent(new Event('online')));
  };
}

for (const width of [320, 390, 600]) {
  test.describe(String(width) + 'px', () => {
    test.beforeEach(async ({ page, context }) => {
      await page.setViewportSize({ width, height: width === 320 ? 700 : 844 });
      await context.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.goto('/code?thread=attention');
      await expect(page.getByRole('button', { name: 'History', exact: true })).toBeVisible();
      await page.evaluate(async size => {
        document.documentElement.style.fontSize = size;
        await document.fonts.ready;
      }, width === 320 ? '200%' : '100%');
    });

    test('DS-14: recheck the computer before opening a phone session', async ({ page, watch }, info) => {
      const details = page.locator('details.context summary');
      const held = await holdComputer(page);
      await page.screenshot({ path: info.outputPath('header.png'), animations: 'disabled' });
      await details.tap({ timeout: 8000 });
      await expect(page.getByText('Checking sessions…')).toBeVisible();
      held.resume();
      const buttons = ['SSH terminal', 'View RDP', 'Control RDP', 'View VNC', 'Control VNC']
        .map(name => page.getByRole('button', { name, exact: true }));
      for (const control of buttons) {
        await expect(control).toBeEnabled();
        expect(await control.evaluate(el => el.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      }
      const title = page.getByRole('heading', { level: 1 });
      const lines = await title.evaluate(el => el.clientHeight / Number.parseFloat(getComputedStyle(el).lineHeight));
      expect(lines).toBeLessThanOrEqual(4.1);
      await page.screenshot({ path: info.outputPath('protocols.png'), animations: 'disabled' });
      await page.getByRole('button', { name: 'View VNC' }).tap();
      for (const control of buttons) await expect(control).toBeDisabled();
      held.finish();
      await expect(page.getByRole('alert').filter({ hasText: 'Could not verify this session' })).toBeVisible();
      await details.press('Enter');
      await expect(page.locator('details.context .ways')).toHaveCount(0);
      await details.press('Enter');
      await expect(page.getByText('Computer unavailable')).toBeVisible();
      await expect(page.locator('details.context .ways')).toHaveCount(0);
      expect(held.count()).toBe(3);
      expect(watch.pageErrors).toEqual([]);
    });

    test('DS-14: phone Code count follows live changes and clears', async ({ page, watch }, info) => {
      const nav = page.getByRole('navigation', { name: 'Main' });
      const code = nav.getByRole('link', { name: /^Code/ });
      await expect(code).toHaveAccessibleName('Code 1 thread needs you');
      const changeCount = await watchCount(page);
      for (const [next, name] of [[2, 'Code 2 threads need you'], [10, 'Code 10 or more threads need you'], [0, 'Code']] as const) {
        await changeCount(next);
        await expect(code).toHaveAccessibleName(name);
        if (next === 10) {
          await expect(code.locator('.thread-count')).toHaveText('9+');
          await code.focus();
          await nav.screenshot({ path: info.outputPath('badge.png'), animations: 'disabled' });
        }
      }
      await expect(code.locator('.thread-count')).toHaveCount(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
