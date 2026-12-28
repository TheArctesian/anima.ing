import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../../synthetic/access';

test.use({ signedIn: true, hasTouch: true, userAgent: IPHONE, reducedMotion: 'reduce', viewport: { width: 320, height: 844 } });

const source = 'const title = "Welcome to the workspace";';
const patch = ['', '--- a/title.ts', '+++ b/title.ts', '@@ -1 +1 @@', '-const title = "Welcome";', '+' + source].join('\n');
const reply = ['New title', '', '~~~ts', source, '~~~', '', 'Changes', '', '~~~', patch, '~~~'].join('\n');
const thread = {
  ...THREAD,
  summary: { ...THREAD.summary, title: 'Workspace title' },
  entries: [
    { sequence: '1', content: { change: 'prompt', text: 'Update the workspace title.' } },
    { sequence: '2', content: { change: 'said', event: { kind: 'message', text: reply } } },
  ], lastSequence: '2',
};

test.beforeEach(async ({ page, context }) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
    return route.fulfill({ json: { data: { agentThread: thread } } });
  });
});

for (const theme of ['light', 'dark']) {
  test('Mobile Code identifies and independently pans source and an inferred diff in ' + theme, async ({ page, browserName, watch }, info) => {
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code?thread=attention');
    const messages = page.getByRole('list', { name: 'Recent messages' });
    const groups = messages.getByRole('group', { name: 'Code', exact: true });
    await expect(groups).toHaveCount(2);
    await expectPhoneFrame(page);
    await page.evaluate(() => { document.documentElement.style.fontSize = '150%'; });
    await page.evaluate(() => document.fonts.ready);
    const snippet = groups.first();
    const changes = groups.last();
    await expect(snippet.locator('.syntax')).toBeVisible();
    expect(await changes.textContent()).toBe(patch);
    await expect(changes.locator('.file')).toHaveCount(2);
    await expect(changes.locator('.removed')).toHaveText('-const title = "Welcome";');
    await expect(changes.locator('.added')).toHaveText('+' + source);
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await snippet.press('ArrowRight');
    await expect.poll(() => snippet.evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
    await page.keyboard.press(tab);
    await expect(changes).toBeFocused();
    await expect(changes).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('diff.png'), scale: 'css' });
    expect(await changes.evaluate(node => node.scrollLeft)).toBe(0);
    await page.keyboard.press('ArrowRight');
    await expect.poll(() => changes.evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
    await page.keyboard.press('Shift+' + tab);
    await expect(snippet).toBeFocused();
    await page.keyboard.press('ArrowLeft');
    await expect.poll(() => snippet.evaluate(node => node.scrollLeft)).toBe(0);
    expect(await changes.evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
    await page.screenshot({ path: info.outputPath('source.png'), scale: 'css' });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    expect(watch.pageErrors).toEqual([]);
    await expect(snippet).toHaveAccessibleDescription('Block 1, ts');
    await expect(changes).toHaveAccessibleDescription('Block 2, diff');
  });
}
