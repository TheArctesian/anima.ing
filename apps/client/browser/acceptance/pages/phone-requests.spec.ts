import type { Locator, Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function expectHeader(page: Page, trigger: Locator, add: Locator): Promise<void> {
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  const field = await page.locator('.phone-search').boundingBox();
  const plus = await add.boundingBox();
  const bell = await trigger.boundingBox();
  if (!field || !plus || !bell) throw new Error('Missing header controls');
  expect(field.x + field.width).toBeLessThan(plus.x);
  expect(plus.x + plus.width).toBeLessThan(bell.x);
  expect(Math.abs(plus.y - field.y)).toBeLessThan(1);
  expect(Math.abs(bell.y - field.y)).toBeLessThan(1);
  expect(bell.width).toBeGreaterThanOrEqual(44);
  expect(bell.height).toBeGreaterThanOrEqual(44);
  await expect(trigger).toBeInViewport({ ratio: 1 });
  expect(await trigger.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
  const space = await page.locator('.phone-search input').evaluate(input => {
    const canvas = document.createElement('canvas').getContext('2d');
    if (!canvas) throw new Error('Missing text metrics');
    const style = getComputedStyle(input);
    canvas.font = style.fontSize + ' ' + style.fontFamily;
    return input.clientWidth - canvas.measureText(input.getAttribute('placeholder') ?? '').width;
  });
  expect(space).toBeGreaterThanOrEqual(0);
  await page.screenshot({ path: test.info().outputPath('pending.png'), scale: 'css', animations: 'disabled' });
}

async function expectNavigation(page: Page): Promise<void> {
  const bar = page.getByRole('navigation', { name: 'Main', exact: true });
  const destinations = bar.getByRole('link');
  await expect(destinations).toHaveCount(5);
  await expect.poll(() => destinations.evaluateAll(items => items.every(item => {
    const label = item.querySelector('.words');
    const box = item.getBoundingClientRect();
    return label && label.scrollWidth <= label.clientWidth && box.left >= 0 &&
      box.right <= innerWidth + 0.01 && box.width >= 44 && box.height >= 44;
  }))).toBe(true);
}

for (const width of [320, 390]) {
  test('MOB-015: reach pending requests from the search row at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 640 });
    await page.addInitScript(light => localStorage.setItem('anima.theme', light ? 'light' : 'dark'), width === 320);
    await page.route('**/graphql', async route => {
      const { query } = route.request().postDataJSON() as { query: string };
      if (getOperationAST(parse(query))?.name?.value !== 'PhoneMachines') return route.fallback();
      const node = { id: DEVICE_IDS.gpuBox, name: 'gpu-box', work: { heldOffUntil: new Date(Date.now() + 3600000).toISOString() } };
      await route.fulfill({ json: { data: { devices: { edges: [{ node }], pageInfo: { hasNextPage: false, endCursor: null } } } } });
    });
    await page.goto('/devices');
    const trigger = page.getByRole('button', { name: '1 pending request' });
    const add = page.getByRole('button', { name: 'Add device', exact: true });
    const search = page.getByRole('searchbox', { name: 'Search by name' });
    await expect(page.getByRole('link', { name: /mac-studio/ })).toBeVisible();
    await expect(page.getByText(/Needs you/)).toHaveCount(0);
    await expect(page.getByText('1 request', { exact: true })).toBeVisible();
    await expect(trigger).toHaveText('1');
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await expectHeader(page, trigger, add);
    await search.fill('mac-mini');
    await expect(page.getByRole('link', { name: /gpu-box/ })).toHaveCount(0);
    await expect(page.getByRole('link', { name: /mac-mini/ })).toBeVisible();
    await search.press('Tab');
    await expect(add).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(trigger).toBeFocused();
    await expectNavigation(page);
    const dialog = page.getByRole('dialog', { name: 'Requests' });
    const link = dialog.getByRole('link', { name: /gpu-box · Work paused/ });
    await page.keyboard.press('Enter');
    await expect(link).toBeFocused();
    await page.keyboard.press('Tab');
    const close = dialog.getByRole('button', { name: 'Close' });
    await expect(close).toBeFocused();
    if (width === 320) await page.keyboard.press('Escape');
    else await close.tap();
    await expect(dialog).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(search).toHaveValue('mac-mini');
    if (width === 320) await page.keyboard.press('Enter');
    else await trigger.tap();
    await expect(link).toBeFocused();
    await expect(link).toHaveAttribute('href', '/devices/' + DEVICE_IDS.gpuBox);
    await expect(link).toBeInViewport({ ratio: 0.99 });
    await expect.poll(async () => {
      const [request, surface] = await Promise.all([link.boundingBox(), dialog.boundingBox()]);
      if (!request || !surface) throw new Error('Missing request or dialog');
      return request.y + request.height - (surface.y + surface.height);
    }).toBeLessThanOrEqual(0);
    expect(await link.evaluate(el => el.scrollWidth <= el.clientWidth && el.clientHeight >= 44)).toBe(true);
    await page.screenshot({ path: test.info().outputPath('request.png'), scale: 'css', animations: 'disabled' });
    if (width === 320) await page.keyboard.press('Enter');
    else await link.tap();
    await expect(page).toHaveURL(new RegExp('/devices/' + DEVICE_IDS.gpuBox));
    await expect(dialog).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
