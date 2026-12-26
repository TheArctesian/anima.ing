import type { Page } from '@playwright/test';
import { expect, test } from '../test-hub';
import { disconnectAfterSession } from './outage';

test.use({ signedIn: true, viewport: { width: 320, height: 480 }, hasTouch: true, reducedMotion: 'reduce' });

async function outage(page: Page, path: string, scale: number) {
  await page.addInitScript(() => {
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    localStorage.setItem('anima.theme', 'dark');
  });
  await disconnectAfterSession(page);
  await page.route('**/_app/version.json', route => route.fulfill({ json: { version: '99.1.2' } }));
  await page.goto(path);
  await expect(page.getByText('We can’t reach your hub')).toBeVisible();
  await page.evaluate(percent => {
    document.documentElement.style.fontSize = String(percent) + '%';
    window.dispatchEvent(new Event('vite:preloadError'));
  }, scale);
  const more = page.getByRole('button', { name: 'Show 1 more' });
  await expect(more).toHaveAttribute('aria-expanded', 'false');
  await page.evaluate(async () => { await document.fonts.ready; });
  await expect(more).toHaveCSS('font-family', /OpenDyslexic/);
  await expect(page.locator('.toasts')).toHaveCSS('opacity', '1');
  return more;
}

async function checkNavigation(page: Page) {
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  await expect(nav.getByRole('link')).toHaveCount(5);
  for (const name of ['Devices', 'Hosting', 'Code', 'Extensions', 'Settings']) {
    const link = nav.getByRole('link', { name, exact: true });
    await expect(link).toBeInViewport({ ratio: 1 });
    const bounds = await link.evaluate(node => {
      const box = node.getBoundingClientRect();
      const label = node.querySelector('.words')?.getBoundingClientRect();
      return { width: box.width, contained: label && label.left >= box.left && label.right <= box.right };
    });
    expect(bounds.width).toBeGreaterThanOrEqual(44);
    expect(bounds.contained).toBe(true);
  }
}

async function checkSource(page: Page) {
  const warning = page.getByRole('status').filter({ hasText: 'We can’t reach your hub' });
  await expect(warning.getByText('https://hub.anima.ing', { exact: true })).toBeInViewport({ ratio: 1 });
  await expect(warning.getByText(/Data from/)).toBeInViewport({ ratio: 1 });
  await checkNavigation(page);
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  const top = await nav.evaluate(node => node.getBoundingClientRect().top);
  const bottom = await page.locator('.toasts').evaluate(node => node.getBoundingClientRect().bottom);
  expect(bottom).toBeLessThanOrEqual(top);
}

for (const path of ['/devices', '/hosting/machines', '/hosting/storage', '/hosting']) {
  test('DS-02: OpenDyslexic at 125% keeps retry reachable on ' + path, async ({ page }) => {
    const more = await outage(page, path, 125);
    await checkNavigation(page);
    const warning = page.getByRole('status').filter({ hasText: 'We can’t reach your hub' });
    await expect(warning.getByText(/Data from/)).toBeInViewport({ ratio: 1 });
    await expect(warning.getByText(/^https:/)).toBeInViewport({ ratio: 1 });
    await expect(warning.getByRole('button', { name: 'Close' })).toBeInViewport({ ratio: 1 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
    const retry = page.getByRole('button', { name: 'Try again' });
    await expect(retry).toBeVisible();
    // The inventory and routes settle independently. Both can move Retry.
    if (path === '/hosting') {
      const overview = page.getByRole('region', { name: 'Overview' });
      await expect(overview.getByText('Not read', { exact: true })).toHaveCount(3);
      await expect(overview.getByText('2 things to check')).toBeVisible();
    }
    await page.evaluate(async () => { await document.fonts.ready; });
    await expect.poll(() => page.evaluate(() => {
      const stack = document.querySelector<HTMLElement>('.toasts');
      return stack && Math.abs(Number.parseFloat(getComputedStyle(document.documentElement).scrollPaddingBottom) - (innerHeight - stack.getBoundingClientRect().top)) < 16;
    })).toBe(true);
    await retry.evaluate(node => node.scrollIntoView({ block: 'nearest', behavior: 'instant' }));
    const toggle = await more.elementHandle();
    await expect.poll(() => retry.evaluate((node, button) => {
      const top = button.getBoundingClientRect().top;
      const bottom = node.getBoundingClientRect().bottom;
      const root = document.documentElement;
      return { clear: top - bottom > 0, top, bottom, scrollY, maxScroll: root.scrollHeight - innerHeight,
        padding: getComputedStyle(root).scrollPaddingBottom };
    }, toggle)).toMatchObject({ clear: true });
    await toggle.dispose();
    await page.screenshot({ path: test.info().outputPath('retry.png'), scale: 'css', animations: 'disabled' });
    const failed = page.waitForEvent('requestfailed', request => request.url().endsWith('/graphql'));
    await retry.tap();
    await failed;
    await expect(retry).toBeVisible();
    await expect(more).toHaveAttribute('aria-expanded', 'false');
  });
}

test('DS-02: enlarged stack scrolls inside the visible area above a simulated keyboard', async ({ page }) => {
  const more = await outage(page, '/devices', 200);
  await page.evaluate(() => {
    const area = window.visualViewport;
    if (!area) throw new Error('Missing visual viewport');
    Object.defineProperties(area, { offsetTop: { configurable: true, value: 42 }, height: { configurable: true, value: 270 } });
    area.dispatchEvent(new Event('resize'));
  });
  await expect(page.getByRole('navigation', { name: 'Main' })).toBeHidden();
  await more.tap();
  const fewer = page.getByRole('button', { name: 'Show fewer' });
  const panel = page.locator('.toasts');
  await expect(fewer).toHaveAttribute('aria-expanded', 'true');
  expect(await panel.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThanOrEqual(42);
  expect(await panel.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(312);
  const close = page.getByRole('status').filter({ hasText: 'We can’t reach your hub' }).getByRole('button', { name: 'Close' });
  await close.focus();
  await expect(close).toBeFocused();
  await expect(close).toBeInViewport({ ratio: 1 });
  await expect(fewer).toBeInViewport({ ratio: 1 });
  await fewer.tap();
  await expect(more).toHaveAttribute('aria-expanded', 'false');
  await expect(page.getByRole('button', { name: 'Reload' })).toBeHidden();
  await expect(close).toBeInViewport({ ratio: 1 });
  const edge = await panel.evaluate(node => node.getBoundingClientRect().top);
  const padding = () => page.evaluate(() => Number.parseFloat(getComputedStyle(document.documentElement).scrollPaddingBottom));
  await expect.poll(padding).toBeGreaterThan(480 - edge);
  const before = await padding();
  await page.evaluate(() => {
    const area = window.visualViewport;
    if (!area) throw new Error('Missing visual viewport');
    Object.defineProperty(area, 'offsetTop', { value: 0 });
    area.dispatchEvent(new Event('scroll'));
  });
  await expect.poll(padding).toBeCloseTo(before + 42, 0);
  expect(await panel.evaluate(node => node.getBoundingClientRect().top)).toBeCloseTo(edge - 42, 0);
});

test('DS-02: enlarged notices scroll vertically without losing the close or reload actions', async ({ page }) => {
  const more = await outage(page, '/devices', 200);
  const panel = page.locator('.toasts');
  const warning = page.getByRole('status').filter({ hasText: 'We can’t reach your hub' });
  const close = warning.getByRole('button', { name: 'Close' });
  await expect(close).toBeInViewport({ ratio: 1 });
  const age = warning.getByText(/Data from/);
  await age.evaluate(node => node.scrollIntoView({ block: 'nearest' }));
  await expect(age).toBeInViewport({ ratio: 1 });
  const viewport = panel.locator('.window');
  await viewport.evaluate(node => { node.scrollTop = node.scrollHeight; });
  await expect.poll(() => viewport.evaluate(node =>
    node.scrollTop > 0 && Math.abs(node.scrollHeight - node.clientHeight - node.scrollTop) <= 1)).toBe(true);
  await checkSource(page);
  await page.screenshot({ path: test.info().outputPath('network-end.png'), scale: 'css', animations: 'disabled' });
  await more.tap();
  const reload = panel.getByRole('button', { name: 'Reload' });
  await reload.focus();
  await expect(reload).toBeInViewport({ ratio: 1 });
  await expect(panel.getByRole('button', { name: 'Show fewer' })).toBeInViewport({ ratio: 1 });
  expect(await panel.locator('.window').evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await close.focus();
  await expect(close).toBeInViewport({ ratio: 1 });
  await expect(warning.getByText('We can’t reach your hub')).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('close-large.png'), scale: 'css', animations: 'disabled' });
  await close.tap();
  await expect(warning).toBeHidden();
  await expect(reload).toBeVisible();
});

test('DS-02: the full network address and age remain reachable above phone navigation', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 844 });
  const more = await outage(page, '/devices', 200);
  const banner = page.getByRole('status').filter({ hasText: 'We can’t reach your hub' });
  const viewport = page.locator('.toasts .window');
  const close = banner.getByRole('button', { name: 'Close' });
  await expect(close).toBeInViewport({ ratio: 1 });
  const box = await close.boundingBox();
  expect(box?.width).toBeGreaterThanOrEqual(44);
  expect(box?.height).toBeGreaterThanOrEqual(44);
  await checkSource(page);
  await page.screenshot({ path: test.info().outputPath('network-large.png'), scale: 'css', animations: 'disabled' });
  await more.tap();
  const fewer = page.getByRole('button', { name: 'Show fewer' });
  await expect(fewer).toHaveAttribute('aria-expanded', 'true');
  await viewport.evaluate(node => { node.scrollTop = node.scrollHeight; });
  await checkSource(page);
  await page.screenshot({ path: test.info().outputPath('network-expanded.png'), scale: 'css', animations: 'disabled' });
  await expect(fewer).toBeInViewport({ ratio: 1 });
  await fewer.tap();
  await expect(more).toHaveAttribute('aria-expanded', 'false');
  await close.tap();
  await expect(banner).toBeHidden();
  await expect(page.getByRole('button', { name: 'Reload' })).toBeInViewport({ ratio: 1 });
});
