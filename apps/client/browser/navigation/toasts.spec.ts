import type { Page } from '@playwright/test';
import { expect, test } from '../test-hub';
import { disconnectAfterSession } from './outage';

test.use({ signedIn: true, viewport: { width: 1280, height: 800 }, colorScheme: 'light' });

async function disconnect(page: Page, reachable = () => false) {
  const theme = page.viewportSize()?.width === 320 ? 'dark' : 'light';
  await page.addInitScript(choice => { localStorage.setItem('anima.theme', choice); }, theme);
  await disconnectAfterSession(page, reachable);
  await page.goto('/devices');
  const notice = page.getByRole('status').filter({ hasText: 'We can’t reach your hub' });
  await expect(notice).toBeVisible();
  await expect(notice).toContainText('Data from');
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  await expect(notice).toHaveAttribute('aria-atomic', 'true');
  return notice;
}

async function capture(page: Page, name: string) {
  await page.evaluate(async () => { await document.fonts.ready; });
  await expect(page.locator('.toasts')).toHaveCSS('opacity', '1');
  await page.screenshot({ path: test.info().outputPath(name), animations: 'disabled', scale: 'css' });
}

async function offerUpdate(page: Page) {
  await page.route('**/_app/version.json', route => route.fulfill({ json: { version: '99.1.2' } }));
  await page.evaluate(() => { window.dispatchEvent(new Event('vite:preloadError')); });
  return page.getByRole('status').filter({ hasText: 'Anima 99.1.2 is available' });
}

test('DS-02: connectivity stays below the update and Escape dismisses only the focused toast', async ({ page }) => {
  const warning = await disconnect(page);
  const offer = await offerUpdate(page);
  await expect(offer).toBeInViewport({ ratio: 1 });
  await expect(warning).toBeInViewport({ ratio: 1 });
  const positions = await offer.or(warning).evaluateAll(nodes => nodes.map(node => {
    const { top, bottom } = node.getBoundingClientRect();
    return { top, bottom };
  }));
  expect(positions).toHaveLength(2);
  expect(positions[1]?.top ?? 0).toBeGreaterThan(await page.evaluate(() => innerHeight / 2));
  expect(positions[0]?.bottom ?? Infinity).toBeLessThanOrEqual(positions[1]?.top ?? 0);
  await capture(page, 'stack.png');
  await offer.getByRole('button', { name: 'Reload' }).press('Escape');
  await expect(offer).toBeHidden();
  await expect(warning).toBeVisible();
  await expect(warning.getByRole('button', { name: 'Close' })).toBeFocused();
  await page.evaluate(() => { window.dispatchEvent(new Event('offline')); });
  const offline = page.getByRole('status').filter({ hasText: 'You’re offline' });
  await expect(offline).toContainText('We’ll try to reconnect automatically.');
  await offline.getByRole('button', { name: 'Close' }).press('Escape');
  await expect(offline).toBeHidden();
  await page.evaluate(() => { window.dispatchEvent(new Event('online')); });
  await expect(warning).toBeHidden();
});

test('DS-02: dismissal lasts for one outage and resets after a successful retry', async ({ page }) => {
  let reachable = false;
  const warning = await disconnect(page, () => reachable);
  await warning.getByRole('button', { name: 'Close' }).click();
  await expect(warning).toBeHidden();
  const retry = page.getByRole('alert').filter({ hasText: 'Devices did not load' }).getByRole('button', { name: 'Try again' });
  const failed = page.waitForEvent('requestfailed', request => /query\s+Devices\b/.test(request.postData() ?? ''));
  await retry.click();
  await failed;
  await expect(warning).toBeHidden();
  reachable = true;
  await retry.click();
  await expect(page.getByRole('link', { name: 'mac-studio', exact: true })).toBeVisible();
  await expect(warning).toBeHidden();
  reachable = false;
  await page.getByRole('button', { name: 'Sort: Status' }).click();
  await page.getByRole('radio', { name: 'Name' }).click();
  await expect(warning).toBeVisible();
});

test.describe('Compact toast stack', () => {
  test.use({ viewport: { width: 320, height: 480 }, hasTouch: true, reducedMotion: 'reduce', colorScheme: 'dark' });

  test('DS-02: keyboard dismissal hands focus to the revealed notice', async ({ page }) => {
    const warning = await disconnect(page);
    const offer = await offerUpdate(page);
    await expect(page.getByRole('button', { name: 'Show 1 more' })).toBeVisible();
    await expect(offer).toBeHidden();
    await warning.getByRole('button', { name: 'Close' }).press('Escape');
    await expect(offer.getByRole('button', { name: 'Close' })).toBeFocused();
    await expect(warning).toBeHidden();
  });

  test('DS-02: touch expansion keeps the network warning above the bottom navigation', async ({ page }) => {
    const warning = await disconnect(page);
    const nav = page.getByRole('navigation', { name: 'Main', exact: true });
    await expect(nav).toBeVisible();
    const offer = await offerUpdate(page);
    const more = page.getByRole('button', { name: 'Show 1 more' });
    await expect(more).toHaveAttribute('aria-expanded', 'false');
    await expect(offer).toBeHidden();
    await expect(warning).toBeInViewport({ ratio: 1 });
    expect(await warning.evaluate(node => node.getBoundingClientRect().bottom))
      .toBeLessThanOrEqual(await nav.evaluate(node => node.getBoundingClientRect().top));
    const close = warning.getByRole('button', { name: 'Close' });
    for (const target of [more, close]) {
      expect(await target.evaluate(node => {
        const { width, height } = node.getBoundingClientRect();
        return Math.min(width, height);
      })).toBeGreaterThanOrEqual(44);
    }
    const retry = page.getByRole('button', { name: 'Try again' });
    await expect(retry).toBeInViewport({ ratio: 1 });
    expect(await retry.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    expect(await retry.evaluate(node => node.getBoundingClientRect().bottom))
      .toBeLessThan(await more.evaluate(node => node.getBoundingClientRect().top));
    await capture(page, 'folded.png');
    const failed = page.waitForEvent('requestfailed', request => /query\s+Devices\b/.test(request.postData() ?? ''));
    await retry.tap();
    await failed;
    await expect(retry).toBeVisible();
    await expect(more).toHaveAttribute('aria-expanded', 'false');
    await expect(warning).toBeVisible();
    await more.tap();
    await expect(offer).toBeVisible();
    await capture(page, 'expanded.png');
    await page.getByRole('button', { name: 'Show fewer' }).tap();
    await expect(offer).toBeHidden();
    await close.tap();
    await expect(warning).toBeHidden();
    await expect(more).toBeHidden();
    await expect(offer).toBeInViewport({ ratio: 1 });
    await offer.getByRole('button', { name: 'Close' }).tap();
    await expect(offer).toBeHidden();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
  });
});

test.describe('Android safe areas', () => {
  test.use({ viewport: { width: 412, height: 915 }, hasTouch: true, reducedMotion: 'reduce' });

  test('MOB-011: navigation and outage follow system bars and the keyboard', async ({ page }) => {
    const warning = await disconnect(page);
    const nav = page.getByRole('navigation', { name: 'Main', exact: true });
    const labels = nav.locator('.item .words');
    await expect(labels).toHaveCount(5);
    await page.evaluate(() => { document.documentElement.dataset['os'] = 'android'; });
    // Older shells keep the gesture allowance until the native measurement arrives.
    await expect(nav).toHaveCSS('padding-bottom', '24px');
    for (const bottom of [48, 24, 48]) {
      await page.evaluate(value => {
        const style = document.documentElement.style;
        style.setProperty('--android-bottom', String(value) + 'px');
        style.setProperty('--android-top', '32px');
      }, bottom);
      await expect(nav).toHaveCSS('padding-bottom', String(bottom) + 'px');
      await expect(page.locator('body')).toHaveCSS('padding-top', '32px');
      const limit = 915 - bottom;
      const ends = await labels.evaluateAll(rows => rows.map(row => row.getBoundingClientRect().bottom));
      expect(Math.max(...ends)).toBeLessThanOrEqual(limit);
      const edge = await nav.evaluate(row => row.getBoundingClientRect().top);
      expect(await warning.evaluate(row => row.getBoundingClientRect().bottom)).toBeLessThan(edge);
    }
    // Reducing the window alone must not imitate the native keyboard.
    await page.setViewportSize({ width: 412, height: 572 });
    await expect(nav).toBeVisible();
    await page.evaluate(() => document.documentElement.toggleAttribute('data-keyboard', true));
    await page.setViewportSize({ width: 390, height: 500 });
    await expect(nav).toBeHidden();
    await expect(page.locator('body')).toHaveCSS('padding-bottom', '0px');
    await expect(warning).toBeInViewport({ ratio: 1 });
    await page.evaluate(() => document.documentElement.toggleAttribute('data-keyboard', false));
    await page.setViewportSize({ width: 412, height: 915 });
    await expect(nav).toBeVisible();
    await expect(nav).toHaveCSS('padding-bottom', '48px');
    await warning.getByRole('button', { name: 'Close' }).tap();
    await expect(warning).toBeHidden();
  });

  test('MOB-011: landscape tablets keep the stack inside system controls', async ({ page }) => {
    await page.setViewportSize({ width: 915, height: 412 });
    const warning = await disconnect(page);
    await page.evaluate(() => {
      const root = document.documentElement;
      root.dataset['os'] = 'android';
      root.style.setProperty('--android-left', '48px');
      root.style.setProperty('--android-bottom', '48px');
    });
    const panel = page.locator('.toasts');
    await expect(panel).toHaveCSS('bottom', '72px');
    const rail = page.getByRole('navigation', { name: 'Main', exact: true });
    const width = await rail.evaluate(node => node.getBoundingClientRect().width);
    expect(await panel.evaluate(node => node.getBoundingClientRect().left)).toBeGreaterThanOrEqual(width + 48);
    await expect(warning).toBeInViewport({ ratio: 1 });
  });
});
