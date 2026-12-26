import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function target(control: Locator) {
  // Read layout dimensions directly. Firefox can lose precision subtracting translated edges.
  const box = await control.evaluate(el => el.getBoundingClientRect().toJSON() as { width: number; height: number });
  expect(box.height).toBeGreaterThanOrEqual(44);
  expect(box.width).toBeGreaterThanOrEqual(44);
  await expect(control).toBeInViewport({ ratio: 0.99 });
}

for (const width of [320, 390]) {
  test('DS-14: filter phone conversations and return through History at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 700 : 844 });
    await context.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.goto('/code');
    const workspace = page.getByRole('group', { name: 'Code workspace' });
    await expect(workspace.getByRole('button', { name: 'New project' })).toBeVisible();
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = size;
      await document.fonts.ready;
    }, width === 320 ? '200%' : '100%');
    const find = workspace.getByRole('button', { name: 'Find a conversation' });
    for (const name of ['Find a conversation', 'Refresh threads', 'New thread', 'Code on a node']) {
      await target(workspace.getByRole('button', { name, exact: true }));
    }
    await find.tap();
    const field = workspace.getByRole('searchbox', { name: 'Search conversations' });
    await expect(field).toBeFocused();
    await field.fill('no such title');
    await expect(workspace.getByText('No matching conversations.')).toBeVisible();
    await field.fill(' BUILD-BOX ');
    const results = workspace.getByRole('list', { name: 'Threads found' });
    await expect(results.getByRole('link')).toHaveCount(1);
    await expect(results.getByRole('link')).toContainText('Run integration tests');
    await field.fill('storefront');
    const hit = results.getByRole('link', { name: /Review checkout changes/ });
    await target(hit);
    expect(await hit.locator('strong').evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await page.screenshot({ path: info.outputPath('found.png'), animations: 'disabled', scale: 'css' });
    await hit.tap();
    await expect(page).toHaveURL(/\/code\?thread=attention$/);
    const history = page.getByRole('button', { name: 'History', exact: true });
    await target(history);
    await history.tap();
    const sheet = page.getByRole('dialog', { name: 'History' });
    const search = sheet.getByRole('button', { name: 'Find a conversation' });
    await target(search);
    await search.press('Enter');
    const again = sheet.getByRole('searchbox');
    await expect(again).toBeFocused();
    await expect(again).toHaveValue('');
    await again.fill('checkout');
    const match = sheet.getByRole('link', { name: /Review checkout/ });
    await expect(match).toBeVisible();
    expect(await match.locator('strong').evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await page.screenshot({ path: info.outputPath('history.png'), animations: 'disabled', scale: 'css' });
    await search.tap();
    await expect(again).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(sheet).toHaveCount(0);
    await expect(history).toBeFocused();
    await page.goBack();
    await expect(find).toHaveAttribute('aria-pressed', 'false');
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: only a horizontal edge swipe reveals phone thread history', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 600, height: 390 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.goto('/code?thread=attention');
  const workspace = page.getByRole('group', { name: 'Code workspace' });
  const history = page.getByRole('dialog', { name: 'History' });
  const swipe = (start: number, drop: number) => workspace.evaluate((el, [x, y]) => {
    // WebKit does not expose a Touch constructor. Supply the touch lists used by the recogniser.
    function dispatch(name: string, touches: object[], changedTouches: object[]) {
      const event = new Event(name, { bubbles: true });
      Object.assign(event, { touches, changedTouches });
      el.dispatchEvent(event);
    }
    const first = { clientX: x, clientY: 60, identifier: 7 };
    dispatch('touchstart', [first], [first]);
    dispatch('touchend', [], [{ clientX: 160, clientY: y, identifier: 7 }]);
  }, [start, drop]);
  await expect(workspace.getByRole('button', { name: 'History' })).toBeVisible();
  await swipe(80, 62);
  await expect(history).toHaveCount(0);
  await swipe(4, 180);
  await expect(history).toHaveCount(0);
  await swipe(4, 62);
  await expect(history).toBeVisible();
  await expect(history.getByRole('link', { name: /Review checkout/ })).toBeVisible();
  await page.screenshot({ path: info.outputPath('landscape.png'), animations: 'disabled', scale: 'css' });
  const lastBot = history.getByRole('list', { name: 'Bots' }).getByRole('button').last();
  await lastBot.scrollIntoViewIfNeeded();
  await expect(lastBot).toBeInViewport({ ratio: 0.99 });
  await lastBot.tap({ trial: true });
  await page.screenshot({ path: info.outputPath('landscape-scrolled.png'), animations: 'disabled', scale: 'css' });
  await page.keyboard.press('Escape');
  await expect(history).toHaveCount(0);
  await expect(page).toHaveURL(/\/code\?thread=attention$/);
  expect(watch.pageErrors).toEqual([]);
});
