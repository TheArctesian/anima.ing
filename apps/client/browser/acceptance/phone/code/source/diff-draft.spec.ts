import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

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
    return {
      focused: document.activeElement === node,
      focusVisible: node.matches(':focus-visible'),
      outlineStyle: style.outlineStyle,
      width: parseFloat(style.outlineWidth) > 0 || style.outlineWidth,
      color: style.outlineColor === expected || { actual: style.outlineColor, expected },
    };
  })).toEqual({ focused: true, focusVisible: true, outlineStyle: 'solid', width: true, color: true });
}

async function enterPatches(draft: Locator, blocks: Locator, browserName: string) {
  const option = browserName === 'webkit' && process.platform === 'darwin';
  const back = option ? 'Alt+Shift+Tab' : 'Shift+Tab';
  await draft.focus();
  await expect(draft).toBeFocused();
  await draft.page().keyboard.press(back);
  await expectKeyboardRing(blocks.last());
  await draft.page().keyboard.press(back);
  await expectKeyboardRing(blocks.first());
  return option ? 'Alt+Tab' : 'Tab';
}

async function readLineEnds(block: Locator, expected: string[]) {
  await expect(block).toBeFocused();
  for (let step = 0; step < 20; step++) {
    if (await block.evaluate(node => node.scrollWidth - node.clientWidth - node.scrollLeft <= 1)) break;
    await block.page().keyboard.press('ArrowRight');
  }
  await expectLineEnds(block, expected);
}

async function expectLineEnds(block: Locator, expected: string[]) {
  const values = await block.evaluate(node => {
    const bounds = node.getBoundingClientRect();
    return Array.from(node.querySelectorAll('.removed, .added'), row => {
      const walker = document.createTreeWalker(row, NodeFilter.SHOW_TEXT);
      let text: Node | undefined;
      while (walker.nextNode()) if (walker.currentNode.textContent?.trim()) text = walker.currentNode;
      const sign = row.querySelector('.sign');
      if (!(text instanceof Text) || !sign) throw new Error('Missing signed source');
      const range = document.createRange();
      range.setStart(text, text.length - 1);
      range.setEnd(text, text.length);
      const digit = range.getBoundingClientRect();
      const marker = sign.getBoundingClientRect();
      if (digit.width <= 0 || digit.right > bounds.right || digit.left < marker.right || marker.left < bounds.left) return 'clipped';
      return (sign.textContent ?? '') + range.toString();
    });
  });
  expect(values).toEqual(expected);
}

async function returnFromHistory(blocks: Locator, draft: Locator) {
  const page = blocks.page();
  const offsets = () => blocks.evaluateAll(nodes => nodes.map(node => node.scrollLeft));
  const before = await offsets();
  expect(before).toHaveLength(2);
  for (const offset of before) expect(offset).toBeGreaterThan(0);
  const toolbar = page.getByRole('navigation', { name: 'Code thread' });
  const history = toolbar.getByRole('button', { name: 'History', exact: true });
  await history.tap();
  const drawer = page.getByRole('dialog', { name: 'History', exact: true });
  await expect(drawer.getByRole('link', { name: /Delivery times/ })).toBeVisible();
  await expectPhoneFrame(page);
  const close = drawer.getByRole('button', { name: 'Close', exact: true });
  await expect(close).toBeInViewport({ ratio: 1 });
  await close.tap();
  await expect(drawer).toHaveCount(0);
  await expectPhoneFrame(page);
  await expect(page.getByRole('heading', { name: 'Delivery times', exact: true })).toBeVisible();
  await expect(draft).toHaveValue('Keep change 2');
  expect(await offsets()).toEqual(before);
  // Check the signed values immediately, before any key or scroll can restore the columns.
  await expectLineEnds(blocks.first(), ['-7', '+5']);
  await expectLineEnds(blocks.last(), ['-3', '+2']);
  await history.tap({ trial: true });
  await draft.tap({ trial: true });
}

async function compareValues(blocks: Locator, tab: string, secondOffset: number | undefined) {
  await blocks.first().focus();
  await readLineEnds(blocks.first(), ['-7', '+5']);
  expect(await blocks.last().evaluate(node => node.scrollLeft)).toBe(secondOffset);
  await blocks.page().keyboard.press(tab);
  await readLineEnds(blocks.last(), ['-3', '+2']);
  await expectKeyboardRing(blocks.last());
}

function patch(key: string, oldValue: string, newValue: string) {
  const prefix = 'checkout.delivery.preferences.businessDays.' + key + ' = ';
  return ['~~~diff', '@@ -1 +1 @@', '-' + prefix + oldValue, '+' + prefix + newValue, '~~~'].join('\n');
}

const text = [
  'Standard', patch('standardShippingDays', '7', '5'),
  'Express', patch('expressShippingDays', '3', '2'),
].join('\n\n');
const thread = {
  ...THREAD, summary: { ...THREAD.summary, title: 'Delivery times' },
  entries: [{ sequence: '1', content: { change: 'said', event: { kind: 'message', text } } }],
  lastSequence: '1',
};

async function interceptReview(page: Page) {
  let sends = 0;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (query.includes('MobileRemotePrompt')) {
      sends++;
      return route.abort();
    }
    if (query.includes('MobileThreadInbox')) {
      const agentThreads = { nodes: [thread.summary], pageInfo: { hasNextPage: false, endCursor: null } };
      return route.fulfill({ json: { data: { agentThreads } } });
    }
    if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
    return route.fulfill({ json: { data: { agentThread: thread } } });
  });
  return () => sends;
}

for (const [width, theme, userAgent] of [[320, 'dark', IPHONE], [390, 'light', ANDROID]] as const) {
  test.describe('Phone Code patch review at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent });
    test('Keep both diff positions when correcting a follow-up by keyboard', async ({ page, context, watch, browserName }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      const countSends = await interceptReview(page);
      await page.goto('/code?thread=attention');
      const blocks = page.getByRole('list', { name: 'Recent messages' }).getByRole('group', { name: 'Code', exact: true });
      await expect(blocks).toHaveCount(2);
      await expect(blocks.first()).toHaveAccessibleDescription('Block 1, diff');
      await expect(blocks.last()).toHaveAccessibleDescription('Block 2, diff');
      await expect(blocks.locator('.sign')).toHaveText(['-', '+', '-', '+']);
      await page.evaluate(() => document.fonts.ready);
      const offsets = () => blocks.evaluateAll(nodes => nodes.map(node => node.scrollLeft));
      const draft = page.getByRole('textbox', { name: 'Follow-up' });
      const tab = await enterPatches(draft, blocks, browserName);
      await page.keyboard.press('ArrowRight');
      const [first, second] = await offsets();
      expect(first).toBeGreaterThan(0);
      expect(second).toBe(0);
      await expectKeyboardRing(blocks.first());
      await page.keyboard.press(tab);
      await expectKeyboardRing(blocks.last());
      await page.keyboard.press('ArrowRight');
      await page.keyboard.press('ArrowRight');
      const panned = await offsets();
      expect(panned[0]).toBe(first);
      expect(panned[1]).toBeGreaterThan(first ?? 0);
      await expectKeyboardRing(blocks.last());
      await page.screenshot({ path: info.outputPath('compare.png'), scale: 'css' });

      await draft.tap();
      await expect(draft).toBeFocused();
      await page.keyboard.insertText('Keep change 1');
      await page.keyboard.press('Shift+ArrowLeft');
      await page.keyboard.insertText('2');
      await expect(draft).toHaveValue('Keep change 2');
      await expect(draft).toBeFocused();
      await expect(draft).toBeInViewport({ ratio: 1 });
      expect(await offsets()).toEqual(panned);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('corrected.png'), scale: 'css' });
      await compareValues(blocks, tab, panned[1]);
      await expect(draft).toHaveValue('Keep change 2');
      await page.screenshot({ path: info.outputPath('values.png'), scale: 'css' });
      await returnFromHistory(blocks, draft);
      await page.screenshot({ path: info.outputPath('resumed-review.png'), scale: 'css', animations: 'disabled' });
      expect(countSends()).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
