import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../../synthetic/access';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: IPHONE,
});

const PATCH = [
  '```diff',
  '-const total = cart.subtotal + shipping + tax;',
  '+const total = cart.subtotal + shipping + tax - discount;',
  '```',
].join('\n');
const DRAFT = 'What about free shipping?';
const REPLY = 'The discounted total now matches the invoice.';

function answer(sequence: number, text: string) {
  return { sequence: String(sequence), content: { change: 'said', event: { kind: 'message', text } } };
}

async function openThread(page: Page) {
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  let reveal!: () => void;
  const controls = new Promise<void>(resolve => { reveal = resolve; });
  const sent: string[] = [];
  const entries = Array.from({ length: 24 }, (_, i) => i % 2 === 0
    ? { sequence: String(i + 1), content: { change: 'prompt', text: 'Check order ' + String(i + 1) } }
    : answer(i + 1, i === 7 ? PATCH : 'The shipping charge is correct for order ' + String(i)));
  const agentThread = { ...THREAD, entries, lastSequence: String(entries.length) };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (query.includes('MobileRemoteControl')) await controls;
    if (query.includes('MobileRemotePrompt')) sent.push(query);
    if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/u.test(query)) return route.fallback();
    return route.fulfill({ json: { data: { agentThread } } });
  });
  await page.goto('/code?thread=attention');
  return { sent, reveal, next: answer(entries.length + 1, REPLY) };
}

for (const width of [320, 390]) checkDiff(width);

function checkDiff(width: number) {
  test('DS-10: read a panned diff through a live reply and jump back with the draft intact at ' + String(width) + 'px', async ({ page, hub, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    const { sent, reveal, next } = await openThread(page);
    const input = page.getByRole('textbox', { name: 'Follow-up' });
    const messages = page.getByRole('list', { name: 'Recent messages' });
    const diff = messages.locator('pre[data-language="diff"]');
    const jump = page.getByRole('button', { name: /Jump to latest message/u });
    const last = messages.getByText('The shipping charge is correct for order 23');
    try {
      await expect(last).toBeInViewport({ ratio: 0.99 });
      await expect(input).toHaveCount(0);
    } finally {
      reveal();
    }
    await expect(input).toBeVisible();
    await expectPhoneFrame(page);
    await page.screenshot({ path: info.outputPath('opened.png'), scale: 'css' });
    await expect(last).toBeInViewport({ ratio: 0.99 });
    await expect(jump).toHaveCount(0);
    await input.fill(DRAFT);
    await expect(diff.locator('.removed')).toContainText('-const total');
    await expect(diff.locator('.added')).toContainText('+const total');
    await diff.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await expectPhoneFrame(page);
    await page.screenshot({ path: info.outputPath('diff.png'), animations: 'disabled', scale: 'css' });
    await diff.evaluate(el => { el.scrollLeft = el.scrollWidth; });
    await expect(jump).toHaveAccessibleName('Jump to latest message');
    await expect(diff).toBeInViewport({ ratio: 0.99 });
    const position = () => diff.evaluate(el => ({ top: el.getBoundingClientRect().top, left: el.scrollLeft }));
    const reading = await position();
    expect(reading.left).toBeGreaterThan(0);
    expect(hub.push('MobileThreadEntries', { agentThreadEntries: next })).toBe(1);
    await expect(jump).toHaveAccessibleName('Jump to latest message, 1 unread');
    await expect(messages.getByText(REPLY)).not.toBeInViewport();
    expect(await position()).toEqual(reading);
    await expect(input).toBeFocused();
    await expect(input).toHaveValue(DRAFT);
    await expectPhoneFrame(page);
    await page.screenshot({ path: info.outputPath('reading.png'), scale: 'css' });
    await jump.tap();
    await expect(jump).toHaveCount(0);
    await expect(messages.getByText(REPLY)).toBeInViewport({ ratio: 0.99 });
    await expect(input).toHaveValue(DRAFT);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    await expectPhoneFrame(page);
    await page.screenshot({ path: info.outputPath('latest.png'), scale: 'css' });
    expect(sent).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}

test.describe('Android', () => {
  test.use({ userAgent: ANDROID });
  checkDiff(360);
});

test('follow the end through text enlargement only while reading the latest message', async ({ page, watch }, info) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const { reveal } = await openThread(page);
  reveal();
  const input = page.getByRole('textbox', { name: 'Follow-up' });
  const messages = page.getByRole('list', { name: 'Recent messages' });
  const jump = page.getByRole('button', { name: /Jump to latest message/u });
  const end = page.locator('.conversation-history .latest');
  await expect(input).toBeVisible();
  await expect(end).toBeInViewport();
  await input.fill(DRAFT);
  const resize = async (percent: number) => {
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = String(size) + '%';
      await document.fonts.ready;
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    }, percent);
  };
  await resize(150);
  await expect(end).toBeInViewport();
  await expect(jump).toHaveCount(0);
  await page.screenshot({ path: info.outputPath('following.png'), scale: 'css' });
  await messages.locator('pre').evaluate(el => el.scrollIntoView({ block: 'center' }));
  await expect(jump).toBeVisible();
  await resize(200);
  await expect(end).not.toBeInViewport();
  await expect(jump).toBeVisible();
  await expect(input).toHaveValue(DRAFT);
  await page.screenshot({ path: info.outputPath('earlier.png'), scale: 'css' });
  await jump.tap();
  await expect(end).toBeInViewport();
  expect(watch.pageErrors).toEqual([]);
});

async function expectPatchFocus(patch: Locator) {
  await expect(patch).toBeFocused();
  await expect.poll(() => patch.evaluate(node => {
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
  })).toBe(true);
}

test('DS-10: a late composer keeps an earlier focused patch and its horizontal position', async ({ page, watch, browserName }, info) => {
  await page.setViewportSize({ width: 320, height: 844 });
  const { reveal } = await openThread(page);
  const messages = page.getByRole('list', { name: 'Recent messages' });
  const patch = messages.locator('pre[data-language="diff"]');
  const last = messages.getByText('The shipping charge is correct for order 23');
  let offset: number;
  try {
    await expect(last).toBeInViewport({ ratio: 0.99 });
    await page.evaluate(() => document.fonts.ready);
    // Scroll the transcript once. A second scroll in the same frame can replace the first in WebKit.
    await expect(page.locator('.conversation-history .latest')).toBeInViewport();
    await patch.evaluate(el => {
      const history = el.closest<HTMLElement>('.conversation-history');
      if (!history) throw new Error('Missing conversation history');
      const distance = el.getBoundingClientRect().bottom - history.getBoundingClientRect().bottom;
      history.scrollBy({ top: distance + 8, behavior: 'instant' });
    });
    await expect(last).not.toBeInViewport();
    await expect(page.getByRole('button', { name: /Jump to latest message/u })).toBeVisible();
    await expect(patch).toBeInViewport({ ratio: 1 });
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await patch.focus();
    await page.keyboard.press('Shift+' + tab);
    await expect(patch).not.toBeFocused();
    await page.keyboard.press(tab);
    await expectPatchFocus(patch);
    await page.keyboard.press('ArrowRight');
    await expectPatchFocus(patch);
    await expect(patch).toBeInViewport({ ratio: 1 });
    offset = await patch.evaluate(el => el.scrollLeft);
    expect(offset).toBeGreaterThan(0);
    await expect(last).not.toBeInViewport();
    await page.screenshot({ path: info.outputPath('reading.png'), scale: 'css' });
  } finally {
    reveal();
  }
  await expect(page.getByRole('textbox', { name: 'Follow-up' })).toBeVisible();
  await expectPatchFocus(patch);
  await expect(last).not.toBeInViewport();
  await page.screenshot({ path: info.outputPath('offered.png'), scale: 'css' });
  await expect(patch).toBeInViewport({ ratio: 1 });
  expect(await patch.evaluate(el => el.scrollLeft)).toBe(offset);
  expect(watch.pageErrors).toEqual([]);
});
