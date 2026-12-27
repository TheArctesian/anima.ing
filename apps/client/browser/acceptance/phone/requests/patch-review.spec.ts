import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers, THREAD } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

const path = 'src/checkout/OrderSummaryWithDiscounts.svelte';
const first = [
  'diff --git a/' + path + ' b/' + path, '--- a/' + path, '+++ b/' + path,
  '@@ -1 +1 @@', '-<div>Total</div>', '+<output>Order total</output>',
].join('\n');
const second = [
  'diff --git a/receipt.txt b/receipt.txt', '--- a/receipt.txt', '+++ b/receipt.txt',
  '@@ -0,0 +1 @@', '+Discount applied',
].join('\n');
const patch = first + '\n' + second;
const raw = '*** Begin Patch\n*** Add File: receipt.txt\n+Discount applied\n*** End Patch';

async function readOnlyThread(page: Page, diff = patch) {
  const sent: string[] = [];
  const requests = [
    { kind: 'file_change', subject: 'Update the order summary', diff },
    { kind: 'file_change', subject: '', diff: raw },
    { kind: 'command', subject: 'Run checkout tests' },
  ];
  const thread = {
    summary: { ...THREAD.summary, state: 'needs_you' },
    entries: requests.map((detail, index) => ({
      sequence: String(index + 1), content: { change: 'asked', request: 'review-' + String(index), detail },
    })),
    lastSequence: String(requests.length),
  };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) {
      return route.fulfill({ json: { data: { agentThread: thread } } });
    }
    if (query.includes('MobileRemoteControl')) {
      return route.fulfill({ json: { data: { agentThreadControl: { thread: 'attention', offer: null } } } });
    }
    if (query.includes('MobileRemoteAnswer')) sent.push(query);
    return route.fallback();
  });
  return sent;
}

async function reach(control: Locator) {
  await control.evaluate(el => { el.scrollIntoView({ block: 'center', behavior: 'instant' }); });
  await expect(control).toBeInViewport({ ratio: 0.99 });
  expect(await control.evaluate(el => el.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  await control.tap({ trial: true });
}

async function checkFocusRing(file: Locator) {
  const ring = await file.evaluate(el => {
    const clip = el.closest('.conversation-history')?.getBoundingClientRect();
    if (!clip) throw new Error('Missing thread scroll area');
    const rect = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    const width = Number.parseFloat(style.outlineWidth);
    const extent = width + Number.parseFloat(style.outlineOffset);
    const gap = Math.min(rect.top - clip.top, clip.bottom - rect.bottom, rect.left - clip.left, clip.right - rect.right);
    return { width, clearance: gap - extent };
  });
  expect(ring.width).toBeGreaterThan(0);
  expect(ring.clearance).toBeGreaterThanOrEqual(0);
}

async function readEnd(block: Locator) {
  await block.evaluate(el => { el.scrollIntoView({ block: 'end', behavior: 'instant' }); });
  expect(await block.evaluate(el => {
    const rect = el.getBoundingClientRect();
    return el === document.elementFromPoint(rect.left + rect.width / 2, rect.bottom - 2);
  })).toBe(true);
}

async function readOnlyNotice(pending: Locator) {
  const notice = pending.getByText('Open the thread on its computer to respond.');
  await notice.scrollIntoViewIfNeeded();
  await expect(notice).toBeInViewport({ ratio: 0.99 });
  const controls = pending.locator('summary, .request > pre, details[open] > pre');
  await expect(controls).toHaveCount(9);
  for (const node of await controls.all()) {
    const size = await node.evaluate(el => ({ width: el.clientWidth, content: el.scrollWidth }));
    expect(size.width).toBeGreaterThan(0);
    expect(size.content).toBeLessThanOrEqual(size.width + 1);
  }
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function checkDisclosure(control: Locator, open: boolean) {
  await expect(control).toHaveCSS('list-style-type', 'none');
  const marker = control.locator('.chevron[aria-hidden="true"]');
  await expect(marker.locator('svg')).toBeVisible();
  await expect.poll(() => marker.evaluate(el => {
    const transform = getComputedStyle(el).transform;
    const matrix = new DOMMatrix(transform === 'none' ? undefined : transform);
    return Math.atan2(matrix.b, matrix.a);
  })).toBeCloseTo(open ? Math.PI / 2 : 0);
}

async function checkCounts(control: Locator) {
  const added = await control.locator('.added').evaluate(el => getComputedStyle(el).color);
  const removed = await control.locator('.removed').evaluate(el => getComputedStyle(el).color);
  expect(added).not.toBe(removed);
}

async function inspectFile(page: Page, change: Locator, files: Locator) {
  const file = change.locator('details details summary').first();
  await expect(file).toHaveText(path + ' · +1 −1');
  await reach(file);
  await checkDisclosure(file, false);
  await checkCounts(file);
  await files.press('Tab');
  await expect(file).toBeFocused();
  await file.press('Enter');
  await checkDisclosure(file, true);
  await expect(file).toBeFocused();
  const entry = change.locator('details details').first().locator('pre');
  await expect(entry).toBeVisible();
  expect(await entry.textContent()).toBe(first + '\n');
  await expect(entry.locator('.removed')).toHaveText('-<div>Total</div>');
  await expect(entry.locator('.added')).toHaveText('+<output>Order total</output>');
  await checkCounts(entry);
  await capture(page, 'file');
  await checkFocusRing(file);
  await file.press('Space');
  await checkDisclosure(file, false);
  await expect(entry).toBeHidden();
  await expect(change.getByText('receipt.txt · +1 −0', { exact: true })).toBeVisible();
}

async function inspectFullPatch(page: Page, change: Locator) {
  const full = change.locator('summary').filter({ hasText: /^Full patch$/ });
  await reach(full);
  await full.tap();
  const fullText = change.locator('details details').last().locator('pre');
  await expect(fullText).toBeVisible();
  expect(await fullText.textContent()).toBe(patch);
  await readEnd(fullText);
  await capture(page, 'full');
}

async function openReview(page: Page, width: number, height: number, theme: string) {
  await page.setViewportSize({ width, height });
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  const sent = await readOnlyThread(page);
  await page.goto('/code?thread=attention');
  const pending = page.getByRole('region', { name: 'Needs you' });
  const requests = pending.locator('.request');
  await expect(requests).toHaveCount(3);
  if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  const change = requests.first();
  await expect(change.getByRole('heading')).toHaveText('File change approval');
  await expect(change.locator(':scope > pre')).toHaveText('Update the order summary');
  const files = change.locator(':scope > details > summary');
  await expect(files).toHaveText('View changes · +2 −1');
  // Resolve the enlarged font metrics before choosing a scroll position in WebKit.
  await files.evaluate(async el => {
    el.getBoundingClientRect();
    await document.fonts.ready;
    await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
  });
  return { sent, pending, requests, change, files };
}

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light'], [600, 800, 'dark']] as const) {
  test('MOB-019: inspect a pending patch without sending a decision at ' + String(width) + 'px', async ({ page, watch }) => {
    const { sent, pending, requests, change, files } = await openReview(page, width, height, theme);
    await reach(files);
    await capture(page, 'summary');
    await checkDisclosure(files, false);
    await checkCounts(files);
    await files.tap();
    await checkDisclosure(files, true);
    await inspectFile(page, change, files);
    await inspectFullPatch(page, change);
    const fallback = requests.nth(1);
    await expect(fallback.locator(':scope > pre')).toHaveCount(0);
    await expect(fallback.locator('pre')).toBeHidden();
    const reveal = fallback.locator('summary');
    await expect(reveal).toHaveText('View changes');
    await reach(reveal);
    await reveal.press('Enter');
    await expect(fallback.locator('pre')).toHaveText(raw);
    await expect(fallback.locator('summary')).toHaveCount(1);
    await expect(requests.last().getByRole('heading')).toHaveText('Command approval');
    await expect(requests.last().locator('summary')).toHaveCount(0);
    await expect(requests.last().locator('pre')).toHaveText('Run checkout tests');
    await readEnd(fallback.locator('pre'));
    await capture(page, 'raw');
    await readOnlyNotice(pending);
    await capture(page, 'readonly');
    await expect(page.getByRole('button', { name: /Allow once|Decline/ })).toHaveCount(0);
    expect(sent).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}

test.describe('Android system bars', () => {
  test.use({ userAgent: 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36' });

  test('MOB-019: review a wrapped filename and final patch line at 320px and 200% text', async ({ page, watch }) => {
    const { sent, change, files } = await openReview(page, 320, 568, 'dark');
    // Native insets can arrive after the first render. The thread must reflow without a reload.
    await page.evaluate(() => {
      const root = document.documentElement;
      root.dataset['os'] = 'android';
      root.style.setProperty('--android-top', '29px');
      root.style.setProperty('--android-bottom', '48px');
    });
    await expect(page.locator('body')).toHaveCSS('padding-top', '29px');
    await expect(page.locator('#main-nav')).toHaveCSS('padding-bottom', '48px');
    await reach(files);
    await files.tap();
    await inspectFile(page, change, files);
    await inspectFullPatch(page, change);
    const toolbar = page.getByRole('navigation', { name: 'Code thread' });
    expect(await toolbar.evaluate(el => el.getBoundingClientRect().top)).toBeGreaterThanOrEqual(29);
    const navTop = await page.locator('#main-nav').evaluate(el => el.getBoundingClientRect().top);
    const historyEnd = await page.locator('.conversation-history').evaluate(el => el.getBoundingClientRect().bottom);
    expect(historyEnd).toBeLessThanOrEqual(navTop);
    expect(sent).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
});

test('MOB-019: separate unified files without counting signed content as headers', async ({ page, watch }) => {
  const greeting = [
    '--- a/greet.ts', '+++ b/greet.ts', '@@ -1 +1 @@',
    '-const title = "Hi";', '+const title = "Welcome";',
  ].join('\n');
  const message = [
    '--- a/message.txt', '+++ b/message.txt', '@@ -1,2 +1,2 @@',
    ' Greeting', '--- old text', '+++ new text',
  ].join('\n');
  const unified = greeting + '\n' + message;
  await page.setViewportSize({ width: 390, height: 844 });
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  const sent = await readOnlyThread(page, unified);
  await page.goto('/code?thread=attention');
  const change = page.getByRole('region', { name: 'Needs you' }).locator('.request').first();
  const summary = change.locator(':scope > details > summary');
  await reach(summary);
  await summary.tap();
  await capture(page, 'unified-files');
  await expect(summary).toHaveText('View changes · +2 −2');
  const files = change.locator('details details');
  await expect(files.locator('summary')).toHaveText(['greet.ts · +1 −1', 'message.txt · +1 −1', 'Full patch']);
  for (const [index, text] of [greeting + '\n', message, unified].entries()) {
    const file = files.nth(index);
    const control = file.locator('summary');
    await reach(control);
    await control.tap();
    const body = file.locator('pre');
    await expect(body).toBeVisible();
    expect(await body.textContent()).toBe(text);
    if (index === 1) {
      await expect(body.locator('.removed')).toHaveText('--- old text');
      await expect(body.locator('.added')).toHaveText('+++ new text');
    }
    await readEnd(body);
    await capture(page, 'unified-' + String(index));
    await control.tap();
    await expect(body).toBeHidden();
  }
  await expect(page.getByRole('button', { name: /Allow once|Decline/ })).toHaveCount(0);
  expect(sent).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});
