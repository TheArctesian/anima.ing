import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../../synthetic/access';

async function checkSigns(changes: Locator) {
  const signs = await changes.evaluate(node => {
    const bounds = node.getBoundingClientRect();
    return Array.from(node.querySelectorAll('.removed, .added'), line => {
      const first = document.createTreeWalker(line, NodeFilter.SHOW_TEXT).nextNode();
      if (!first) throw new Error('Missing patch text');
      const glyph = document.createRange();
      glyph.setStart(first, 0);
      glyph.setEnd(first, 1);
      const box = glyph.getBoundingClientRect();
      return box.width > 0 && box.left >= bounds.left && box.right <= bounds.right ? glyph.toString() : 'clipped';
    });
  });
  expect(signs).toEqual(['-', '+']);
  const markers = changes.locator('.sign');
  await expect(markers).toHaveCount(2);
  for (const sign of await markers.all()) {
    expect(await sign.evaluate(node => Math.abs(node.getBoundingClientRect().left -
      (node.closest('pre')?.getBoundingClientRect().left ?? -100)))).toBeLessThan(3);
  }
}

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
    await changes.evaluate(node => { node.scrollLeft = node.scrollWidth; });
    await page.screenshot({ path: info.outputPath('panned.png'), scale: 'css', animations: 'disabled' });
    await checkSigns(changes);
    expect(await changes.textContent()).toBe(patch);
    await changes.evaluate(node => { node.scrollLeft = 40; });
    await page.keyboard.press('Shift+' + tab);
    await expect(snippet).toBeFocused();
    await page.keyboard.press('ArrowLeft');
    await expect.poll(() => snippet.evaluate(node => node.scrollLeft)).toBe(0);
    expect(await changes.evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
    await page.screenshot({ path: info.outputPath('source.png'), scale: 'css' });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    expect(watch.pageErrors).toEqual([]);
    await expect(snippet).toHaveAccessibleDescription('Block 1, ts');
    const selection = await changes.evaluate(node => {
      const range = document.createRange();
      range.selectNodeContents(node);
      const selected = window.getSelection();
      selected?.removeAllRanges();
      selected?.addRange(range);
      return selected?.toString();
    });
    expect(selection).toBe(patch);
    await expect(changes).toHaveAccessibleDescription('Block 2, diff');
  });
}

test('Mobile Code keeps the focused diff visible when the follow-up field arrives late', async ({ page, browserName, watch }, info) => {
  let release!: () => void;
  const ready = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    if (route.request().postData()?.includes('MobileRemoteControl')) await ready;
    await route.fallback();
  });
  const composer = page.getByRole('textbox', { name: 'Follow-up' });
  const blocks = page.getByRole('list', { name: 'Recent messages' }).getByRole('group', { name: 'Code', exact: true });
  const changes = blocks.last();
  try {
    await page.goto('/code?thread=attention');
    await expect(blocks).toHaveCount(2);
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '150%';
      await document.fonts.ready;
    });
    await expect(blocks.first().locator('.syntax')).toBeVisible();
    await expect(composer).toBeHidden();
    await blocks.first().press('ArrowRight');
    await expect.poll(() => blocks.first().evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
    await page.keyboard.press(browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(changes).toBeFocused();
    await page.screenshot({ path: info.outputPath('before-offer.png'), scale: 'css' });
    await expect.soft(changes).toBeInViewport({ ratio: 1 });
  } finally {
    release();
  }
  await expect(composer).toBeVisible();
  await expect(changes).toBeFocused();
  await expectPhoneFrame(page);
  await page.screenshot({ path: info.outputPath('after-offer.png'), scale: 'css' });
  await expect(changes).toBeInViewport({ ratio: 1 });
  expect(await changes.evaluate(node => node.scrollLeft)).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});
