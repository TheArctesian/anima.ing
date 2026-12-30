import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

// The first two signed lines resemble a file boundary. Only the second pair starts a new file.
const old = '--- remove a draft whenever a connection drops';
const next = '+++ keep an unsent draft until the person chooses to discard it';
const patch = [
  '--- a/rules.txt', '+++ b/rules.txt', '@@ -1 +1 @@', old, next, '\\ No newline at end of file',
  '--- /dev/null', '+++ b/hint.txt', '@@ -0,0 +1 @@', '+Saved locally',
].join('\n');
const thread = {
  ...THREAD, summary: { ...THREAD.summary, title: 'Draft recovery' },
  entries: [
    { sequence: '1', content: { change: 'prompt', text: 'Show both edits.' } },
    { sequence: '2', content: { change: 'said', event: { kind: 'message', text: '~~~diff\n' + patch + '\n~~~' } } },
  ],
  lastSequence: '2',
};

async function expectKeyboardRing(block: Locator) {
  await expect(block).toBeFocused();
  await expect(block).toBeInViewport({ ratio: 1 });
  await expect.poll(() => block.evaluate(node => {
    const swatch = document.createElement('span');
    swatch.hidden = true;
    swatch.style.color = 'var(--focus-ring)';
    node.append(swatch);
    const expected = getComputedStyle(swatch).color;
    swatch.remove();
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle === 'solid'
      && parseFloat(style.outlineWidth) > 0 && style.outlineColor === expected;
  })).toBe(true);
}

async function checkShortAddition(block: Locator) {
  const result = await block.locator('.added').last().evaluate(row => {
    const sign = row.querySelector('.sign');
    const pre = row.closest('pre');
    if (!sign || !pre) throw new Error('Missing patch or sign');
    const range = document.createRange();
    range.selectNodeContents(row);
    range.setStartAfter(sign);
    const text = range.getBoundingClientRect();
    const marker = sign.getBoundingClientRect();
    const hit = document.elementFromPoint(text.left + text.width / 2, text.top + text.height / 2);
    return {
      content: range.toString(),
      gap: text.left - marker.right,
      width: text.width,
      inside: text.right <= pre.getBoundingClientRect().right && row.contains(hit) && !sign.contains(hit),
    };
  });
  expect(result.content).toBe('Saved locally');
  expect(result.width).toBeGreaterThan(0);
  expect(Math.abs(result.gap)).toBeLessThan(2);
  expect(result.inside).toBe(true);
}

async function checkMarkers(block: Locator) {
  const signs = block.locator('.sign');
  await expect(signs).toHaveText(['-', '+', '+']);
  const offsets = await block.evaluate(node => {
    // Signs start at the text inset and stick to the viewport edge as the source pans.
    const inset = Math.max(0, parseFloat(getComputedStyle(node).paddingLeft) - node.scrollLeft);
    const edge = node.getBoundingClientRect().left + node.clientLeft + inset;
    return Array.from(node.querySelectorAll('.sign'), sign => Math.abs(sign.getBoundingClientRect().left - edge));
  });
  for (const offset of offsets) expect(offset).toBeLessThan(3);
  const colors = await signs.evaluateAll(nodes => nodes.map(node => getComputedStyle(node).color));
  expect(colors[0]).not.toBe(colors[1]);
  expect(colors[1]).toBe(colors[2]);
}

for (const [width, theme, userAgent] of [[320, 'dark', IPHONE], [390, 'light', ANDROID]] as const) {
  test.describe('Multi-file diff at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, colorScheme: theme, signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent });
    test('DS-10: distinguish signed source from file headings after panning', async ({ page, context, watch, browserName }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
        return route.fulfill({ json: { data: { agentThread: thread } } });
      });
      await page.goto('/code?thread=attention');
      const draft = page.getByRole('textbox', { name: 'Follow-up' });
      await draft.fill('Keep both files.');
      const block = page.getByRole('list', { name: 'Recent messages' }).getByRole('group', { name: 'Code', exact: true });
      await expect(block.locator('.file')).toHaveText(['--- a/rules.txt', '+++ b/rules.txt', '--- /dev/null', '+++ b/hint.txt']);
      await expect(block.locator('.removed')).toHaveText(old);
      await expect(block.locator('.added')).toHaveText([next, '+Saved locally']);
      await expect(block.locator('.hunk')).toHaveCount(2);
      await page.evaluate(() => document.fonts.ready);
      // Enter the patch from the adjacent composer so the browser uses keyboard focus styling.
      await expect(draft).toBeFocused();
      const option = browserName === 'webkit' && process.platform === 'darwin';
      await page.keyboard.press(option ? 'Alt+Shift+Tab' : 'Shift+Tab');
      await expectKeyboardRing(block);
      expect(await block.evaluate(node => node.scrollLeft)).toBe(0);
      await checkMarkers(block);
      await page.screenshot({ path: info.outputPath('files.png'), scale: 'css' });
      await page.keyboard.press('ArrowRight');
      await expect.poll(() => block.evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
      const remaining = () => block.evaluate(node => node.scrollWidth - node.clientWidth - node.scrollLeft);
      for (let step = 0; step < 20 && await remaining() > 1; step++) await page.keyboard.press('ArrowRight');
      expect(await remaining()).toBeLessThanOrEqual(1);
      await expectKeyboardRing(block);
      await checkMarkers(block);
      await page.screenshot({ path: info.outputPath('panned.png'), scale: 'css' });
      await checkShortAddition(block);
      const selection = await block.evaluate(node => {
        const range = document.createRange();
        range.selectNodeContents(node);
        const selected = window.getSelection();
        selected?.removeAllRanges();
        selected?.addRange(range);
        return selected?.toString();
      });
      expect(selection).toBe(patch);
      await expect(draft).toHaveValue('Keep both files.');
      await expectPhoneFrame(page);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
