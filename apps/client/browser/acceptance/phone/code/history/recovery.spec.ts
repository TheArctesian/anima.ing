import type { Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../../../synthetic/access';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { IPHONE } from '../../../../gallery/code-phone/phone-frame';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent: IPHONE,
  viewport: { width: 320, height: 700 },
});

test('History distinguishes unavailable from empty and keeps keyboard focus through retry', async ({ page, context, watch }, info) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  let reads = 0;
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await context.route(HUB_ORIGIN + '/graphql', async route => {
    if (!route.request().postData()?.includes('MobileThreadInbox')) return route.fallback();
    reads++;
    if (reads === 1) return route.fulfill({ json: { errors: [{ message: 'Temporary interruption', extensions: { code: 'INTERNAL' } }] } });
    if (reads === 2) {
      await pending;
      return route.fulfill({ json: { data: { agentThreads: { nodes: [], pageInfo: { hasNextPage: false, endCursor: null } } } } });
    }
    return route.fallback();
  });
  await page.goto('/code?thread=attention');
  const draft = page.getByRole('textbox', { name: 'Follow-up' });
  await draft.fill('Keep my draft');
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  const history = page.getByRole('button', { name: 'History' });
  await history.press('Enter');
  const sheet = page.getByRole('dialog', { name: 'History' });
  const retry = sheet.getByRole('button', { name: 'Refresh threads' });
  const empty = sheet.getByRole('heading', { name: 'No threads yet' });
  const status = sheet.getByRole('status');
  await expect(status).toHaveText('Temporary interruption');
  await expect(status).toBeInViewport({ ratio: 0.99 });
  await expect(empty).toHaveCount(0);
  await page.screenshot({ path: info.outputPath('failure.png'), scale: 'css', animations: 'disabled' });
  await tabToRefresh(sheet, retry);
  await page.keyboard.press('Enter');
  try {
    await expect(status).toHaveText('Loading threads…');
    await expect(retry).toBeDisabled();
    await page.screenshot({ path: info.outputPath('pending.png'), scale: 'css', animations: 'disabled' });
    await expectFocusRing(retry);
    await page.keyboard.press('Enter');
  } finally {
    release();
  }
  await expect(status.getByRole('heading', { name: 'No threads yet' })).toBeVisible();
  expect(reads).toBe(2);
  await page.screenshot({ path: info.outputPath('empty.png'), scale: 'css', animations: 'disabled' });
  await expect(empty).toBeInViewport({ ratio: 0.99 });
  await expectFocusRing(retry);
  await expectToolbarTargets(sheet);
  await retry.tap();
  await expect(sheet.getByRole('link', { name: /Review checkout/ })).toBeVisible();
  await expect(empty).toHaveCount(0);
  expect(reads).toBe(3);
  await page.keyboard.press('Escape');
  await expect(history).toBeFocused();
  await expect(draft).toHaveValue('Keep my draft');
  expect(watch.pageErrors).toEqual([]);
});

async function expectToolbarTargets(sheet: Locator) {
  const controls = await Promise.all(['Find a conversation', 'Refresh threads', 'New thread'].map(async name => {
    const button = sheet.getByRole('button', { name, exact: true });
    await expect(button).toBeInViewport({ ratio: 1 });
    return button.evaluate(node => {
      const { x, y, width, height } = node.getBoundingClientRect();
      return { x, y, width, height, hit: node.contains(document.elementFromPoint(x + width / 2, y + height / 2)) };
    });
  }));
  for (const button of controls) {
    expect(button.hit).toBe(true);
    expect(Math.min(button.width, button.height)).toBeGreaterThanOrEqual(44);
  }
  controls.reduce((previous, button) => {
    expect(button.y).toBe(previous.y);
    expect(button.x - previous.x - previous.width).toBeGreaterThanOrEqual(4);
    return button;
  });
}

async function tabToRefresh(sheet: Locator, retry: Locator) {
  const keyboard = sheet.page().keyboard;
  const search = sheet.getByRole('button', { name: 'Find a conversation' });
  for (let i = 0; i < 3 && !(await search.evaluate(node => node === document.activeElement)); i++) {
    await keyboard.press('Tab');
  }
  await expectFocusRing(search);
  await keyboard.press('Tab');
  await expectFocusRing(retry);
}

async function expectFocusRing(button: Locator) {
  await expect(button).toBeFocused();
  await expect(button).toHaveCSS('outline-style', 'solid');
  await expect(button).not.toHaveCSS('outline-width', '0px');
  await expect(button).toBeInViewport({ ratio: 1 });
  const outside = await button.evaluate(node => {
    const style = getComputedStyle(node);
    return parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
  });
  expect(outside).toBeLessThanOrEqual(0);
}
