import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const address = HUB_ORIGIN + '/graphql';
const prompt = 'Keep my draft while checking the lab';
const unavailable = { data: null, errors: [{ message: 'The relay is unavailable.', extensions: { code: 'UNAVAILABLE' } }] };

async function start(page: Page) {
  await page.goto('/code');
  await page.getByRole('button', { name: 'New project' }).tap();
  await page.getByLabel('Project name').fill('Clock');
  await page.getByLabel('First prompt').fill(prompt);
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.getByRole('button', { name: 'Start thread' }).tap();
}

async function delayFirstReceipt(page: Page) {
  let release!: () => void;
  const hold = new Promise<void>(resolve => { release = resolve; });
  const starts: string[] = [], reads: string[] = [];
  let state = 'unknown';
  await page.route(address, async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: { launch: string }; command: string } };
    if (query.includes('MobileRemoteStart')) {
      starts.push(variables.input.launch);
      const startAgentThread = { launch: variables.input.launch, state: 'started', binding: 'bound', thread: 'attention', firstCommand: 'first' };
      return route.fulfill({ json: { data: { startAgentThread } } });
    }
    if (!query.includes('MobileRemoteCommand')) return route.fallback();
    reads.push(variables.command);
    if (reads.length === 1) await hold;
    const agentThreadCommand = { command: variables.command, state };
    return route.fulfill({ json: state === 'unknown' ? unavailable : { data: { agentThreadCommand } } });
  });
  return { release, starts, reads, setState(next: string) { state = next; } };
}

async function check(page: Page, text: string, name: string, focused?: Locator) {
  const status = page.getByRole('status').filter({ hasText: text });
  await expect(status).toBeVisible();
  if (focused) {
    await expect(focused).toBeFocused();
    await expect.poll(() => focused.evaluate(node => {
      const bar = document.getElementById('main-nav');
      const box = node.getBoundingClientRect();
      const style = getComputedStyle(node);
      const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
      return bar && ring > 0 && box.top >= ring && box.bottom + ring <= bar.getBoundingClientRect().top;
    }), { timeout: 2000 }).toBe(true);
  } else if (name === 'checking') await status.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(status).toBeInViewport({ ratio: 1 });
  expect(await status.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function expectClearRetry(retry: Locator, nav: Locator) {
  await expect.poll(async () => {
    const { box, clearance, hits } = await retryBounds(retry, nav);
    return box.y >= 0 && clearance >= 0 && hits.every(Boolean);
  }).toBe(true);
}

async function checkTouchRetry(page: Page, retry: Locator) {
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  await retry.tap({ trial: true });
  await expectClearRetry(retry, nav);
  await expect(retry).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('touch-retry.png'), scale: 'css', animations: 'disabled' });
  // Check the complete action after scrolling down as well.
  await retry.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(retry).toBeInViewport({ ratio: 1 });
  await expectClearRetry(retry, nav);
  await retry.tap({ trial: true });
  await page.screenshot({ path: test.info().outputPath('scrolled-retry.png'), scale: 'css', animations: 'disabled' });
}

for (const [width, height, theme, userAgent] of [
  [320, 568, 'dark', ANDROID], [390, 844, 'light', IPHONE], [600, 800, 'dark', ANDROID],
] as const) {
  test.describe('First prompt ' + String(width) + 'px ' + theme, () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height }, colorScheme: theme });
    test('a delayed first receipt preserves keyboard navigation through delivery', async ({ page, context, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const { release, starts, reads, setState } = await delayFirstReceipt(page);
      await start(page);
      const open = page.getByRole('link', { name: 'Open thread' });
      try {
        await expect(open).toBeVisible();
        await expect.poll(() => reads.length).toBe(1);
        await check(page, 'Checking first prompt delivery', 'checking');
      } finally { release(); }
      const retry = page.getByRole('button', { name: 'Check first prompt' });
      await expect(retry).toBeEnabled();
      // Check arrival before any action can scroll the new receipt into view.
      await expectClearRetry(retry, page.getByRole('navigation', { name: 'Main', exact: true }));
      await expect(page.getByRole('status').filter({ hasText: 'The hub could not confirm' })).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('initial-retry.png'), scale: 'css', animations: 'disabled' });
      await check(page, 'The hub could not confirm whether the first prompt arrived.', 'unavailable');
      expect(await retry.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
      await checkTouchRetry(page, retry);
      await open.focus();
      await page.keyboard.press('Shift+Tab');
      await expect(retry).toBeFocused();
      await expect(retry).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('retry.png'), scale: 'css', animations: 'disabled' });
      setState('waiting');
      await page.keyboard.press('Enter');
      await check(page, 'First prompt · Waiting for the computer.', 'pending', open);
      await expect(open).toBeFocused();
      for (const [next, message] of [
        ['delivered', 'Sent to the computer. Waiting for its result.'],
        ['recorded', 'The computer confirmed the action.'],
      ] as const) {
        setState(next);
        await page.evaluate(() => window.dispatchEvent(new Event('online')));
        await check(page, 'First prompt · ' + message, next, open);
        await expect(open).toBeFocused();
      }
      expect(starts).toHaveLength(1);
      expect(new Set(reads)).toEqual(new Set(['first']));
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function retryBounds(retry: Locator, nav: Locator) {
  const [box, bar] = await Promise.all([retry.boundingBox(), nav.boundingBox()]);
  if (!box || !bar) throw new Error('Missing first prompt action or navigation');
  const hits = await retry.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const x = rect.left + rect.width / 2;
    return [rect.top + 2, rect.top + rect.height / 2, rect.bottom - 2].map(y => node.contains(document.elementFromPoint(x, y)));
  });
  return { box, navTop: bar.y, clearance: bar.y - box.y - box.height, hits };
}

test.describe('First receipt on a short Android phone', () => {
  test.use({
    signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent: ANDROID,
    viewport: { width: 320, height: 568 }, colorScheme: 'dark',
  });

  test('DS-14: read the untouched first receipt and scroll to Check first prompt at 200% text', async ({ page, context, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.addInitScript(() => localStorage.setItem('anima.theme', 'dark'));
    const { release, starts, reads, setState } = await delayFirstReceipt(page);
    const nav = page.getByRole('navigation', { name: 'Main', exact: true });
    const retry = page.getByRole('button', { name: 'Check first prompt', exact: true });
    // No status centering, locator action, focus transfer or trial tap between submission and arrival.
    try {
      await start(page);
      await expect(page.getByRole('status').filter({ hasText: 'Checking first prompt delivery' })).toBeVisible();
      await expect.poll(() => reads.length).toBe(1);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: info.outputPath('untouched-checking.png'), scale: 'css' });
    } finally { release(); }
    const warning = page.getByRole('status').filter({ hasText: 'The hub could not confirm whether the first prompt arrived.' });
    await expect(warning).toBeVisible();
    await expect(warning).toBeInViewport({ ratio: 1 });
    await expect(retry).toBeEnabled();
    await expectPhoneFrame(page);
    await expectClearRetry(retry, nav);
    await page.screenshot({ path: info.outputPath('untouched-arrival.png'), scale: 'css' });
    const before = await retryBounds(retry, nav);
    await info.attach('arrival-bounds', { body: JSON.stringify(before), contentType: 'application/json' });
    // Keep the action usable when the reader scrolls further.
    await page.mouse.move(160, Math.floor(before.navTop / 2));
    await page.mouse.wheel(0, 360);
    await expect.poll(async () => (await retryBounds(retry, nav)).box.y).toBeLessThan(before.box.y);
    await expectClearRetry(retry, nav);
    await expect(retry).toBeInViewport({ ratio: 1 });
    const after = await retryBounds(retry, nav);
    await info.attach('wheel-bounds', { body: JSON.stringify(after), contentType: 'application/json' });
    expect(after.box.y).toBeLessThanOrEqual(before.box.y);
    expect(Math.min(after.box.width, after.box.height)).toBeGreaterThanOrEqual(44);
    await page.screenshot({ path: info.outputPath('wheel-retry.png'), scale: 'css' });
    expect(reads).toEqual(['first']);
    setState('waiting');
    const { x, y, width, height } = after.box;
    await page.touchscreen.tap(x + width / 2, y + height / 2);
    await expect(page.getByRole('status').filter({ hasText: 'First prompt · Waiting for the computer.' })).toBeVisible();
    expect(reads).toEqual(['first', 'first']);
    expect(starts).toHaveLength(1);
    expect(watch.pageErrors).toEqual([]);
  });
});
