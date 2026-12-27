import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';

const devices = [
  ['iPhone', 390, 'light', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148'],
  ['Android', 360, 'dark', 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36'],
] as const;
const source = 'function greet(name: string) {\n  return `Welcome back, ${name}!`;\n}';
const patch = '@@ -2 +2 @@\n-  return "Hi, " + name;\n+  return `Welcome back, ${name}!`;';
const reply = ['Here’s the updated greeting.', '', '~~~ts', source, '~~~', '', '~~~diff', patch, '~~~'].join('\n');
const thread = {
  ...THREAD, summary: { ...THREAD.summary, title: 'Welcome returning members' },
  entries: [
    { sequence: '1', content: { change: 'prompt', text: 'Make the greeting warmer.' } },
    { sequence: '2', content: { change: 'said', event: { kind: 'message', text: reply } } },
  ], lastSequence: '2',
};

async function expectSignedSource(page: Page) {
  const messages = page.getByRole('list', { name: 'Recent messages' });
  await expect(messages.locator('.syntax')).toBeVisible();
  const colors = await messages.locator('.syntax span').evaluateAll(spans =>
    new Set(spans.map(span => getComputedStyle(span).color)).size);
  expect(colors).toBeGreaterThanOrEqual(3);
  for (const [name, main, other] of [['added', 1, 0], ['removed', 0, 1]] as const) {
    const rgb = await messages.locator('.' + name).evaluate(line => getComputedStyle(line).color.match(/\d+/gu)?.map(Number));
    expect(rgb?.[main]).toBeGreaterThan(rgb?.[other] ?? 255);
  }
  await expect(messages.locator('.removed')).toHaveText('-  return "Hi, " + name;');
  await expect(messages.locator('.added')).toHaveText('+  return `Welcome back, ${name}!`;');
}

for (const [device, width, theme, userAgent] of devices) {
  test.describe(device + ' Code', () => {
    test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent, viewport: { width, height: 844 } });
    test('open History from a new mobile thread without desktop controls', async ({ context, page, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code?new');
      const history = page.getByRole('button', { name: 'History', exact: true });
      await expect(history).toBeInViewport({ ratio: 1 });
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: info.outputPath('new-thread.png'), scale: 'css', animations: 'disabled' });
      await history.tap();
      const sheet = page.getByRole('dialog', { name: 'History' });
      await expect(sheet).toBeVisible();
      await expectPhoneFrame(page);
      await page.keyboard.press('Escape');
      await expect(sheet).toHaveCount(0);
      await expect(history).toBeFocused();
      await expect(page).toHaveURL(/\/code\?new$/u);
      expect(watch.pageErrors).toEqual([]);
    });
    test('show signed changes in mobile Code without desktop window controls', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
        return route.fulfill({ json: { data: { agentThread: thread } } });
      });
      await page.goto('/code?thread=attention');
      await expectSignedSource(page);
      await expect(page.getByRole('textbox', { name: 'Follow-up' })).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      const toolbar = page.getByRole('navigation', { name: 'Code thread' });
      await expect(toolbar).toBeInViewport({ ratio: 1 });
      await expect(toolbar.getByRole('link', { name: 'New thread' })).toBeInViewport({ ratio: 1 });
      expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBeLessThanOrEqual(844);
      await page.screenshot({ path: info.outputPath('mobile.png'), scale: 'css', animations: 'disabled' });
      await page.setViewportSize({ width: 844, height: width });
      await expectPhoneFrame(page);
      const history = toolbar.getByRole('button', { name: 'History', exact: true });
      await expect(history).toBeInViewport({ ratio: 1 });
      await history.tap();
      await expect(page.getByRole('dialog', { name: 'History' })).toBeVisible();
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('landscape-history.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
