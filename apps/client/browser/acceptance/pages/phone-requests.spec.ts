import { getOperationAST, parse } from 'graphql';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

for (const width of [320, 390]) {
  test('MOB-015: reach a pending request below the list at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 640 });
    await page.addInitScript(light => localStorage.setItem('anima.theme', light ? 'light' : 'dark'), width === 320);
    await page.route('**/graphql', async route => {
      const { query } = route.request().postDataJSON() as { query: string };
      if (getOperationAST(parse(query))?.name?.value !== 'PhoneMachines') return route.fallback();
      const node = { id: DEVICE_IDS.gpuBox, name: 'gpu-box', work: { heldOffUntil: new Date(Date.now() + 3600000).toISOString() } };
      await route.fulfill({ json: { data: { devices: { edges: [{ node }], pageInfo: { hasNextPage: false, endCursor: null } } } } });
    });
    await page.goto('/devices');
    const summary = page.locator('summary').filter({ hasText: 'Needs you' });
    const last = page.getByRole('link', { name: /mac-studio/ });
    await expect(last).toBeVisible();
    await expect(summary).toHaveText('Needs you · 1');
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready.then(() => undefined));
    const size = await summary.evaluate(el => ({
      width: el.clientWidth, height: el.clientHeight, line: parseFloat(getComputedStyle(el).lineHeight),
      label: el.querySelector('span')?.getBoundingClientRect().height,
    }));
    expect(size.height, JSON.stringify(size)).toBeLessThanOrEqual(Math.ceil(size.line));
    expect(size.label, JSON.stringify(size)).toBeLessThanOrEqual(Math.ceil(size.line));
    expect(await summary.evaluate(el => el.scrollWidth <= el.clientWidth && el.clientHeight >= 44)).toBe(true);
    const end = await last.boundingBox();
    expect(end).not.toBeNull();
    expect((await summary.boundingBox())?.y).toBeGreaterThanOrEqual((end?.y ?? 0) + (end?.height ?? 0));
    if (width === 320) await summary.press('Enter');
    else await summary.tap();
    const link = page.getByRole('link', { name: /gpu-box · Work paused/ });
    await expect(link).toHaveAttribute('href', '/devices/' + DEVICE_IDS.gpuBox);
    if (width === 320) {
      await page.keyboard.press('Tab');
      await expect(link).toBeFocused();
    } else await link.scrollIntoViewIfNeeded();
    await expect(link).toBeInViewport({ ratio: 0.99 });
    const bar = page.getByRole('navigation', { name: 'Main', exact: true });
    const destinations = bar.getByRole('link');
    await expect(destinations).toHaveCount(5);
    await expect.poll(() => destinations.evaluateAll(items => items.every(item => {
      const label = item.querySelector('.words');
      const box = item.getBoundingClientRect();
      return label && label.scrollWidth <= label.clientWidth && box.left >= 0 &&
        box.right <= innerWidth + 0.01 && box.width >= 44 && box.height >= 44;
    }))).toBe(true);
    await expect.poll(async () => {
      const [request, navigation] = await Promise.all([link.boundingBox(), bar.boundingBox()]);
      if (!request || !navigation) throw new Error('Missing request link or main navigation');
      return request.y + request.height - navigation.y;
    }).toBeLessThanOrEqual(0);
    expect(await link.evaluate(el => el.scrollWidth <= el.clientWidth && el.clientHeight >= 44)).toBe(true);
    await page.screenshot({ path: test.info().outputPath('request.png'), scale: 'css', animations: 'disabled' });
    if (width === 320) await page.keyboard.press('Enter');
    else await link.tap();
    await expect(page).toHaveURL(new RegExp('/devices/' + DEVICE_IDS.gpuBox));
    expect(watch.pageErrors).toEqual([]);
  });
}
