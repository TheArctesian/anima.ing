import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true });

test('DS-14: phone Hub shows reachability beside the address without clipping at double text size', async ({ page, watch }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto('/settings#settings-hub');
  const row = page.locator('.phone-kv').filter({ hasText: new URL(HUB_ORIGIN).host });
  const status = row.getByRole('status');
  await expect(status).toHaveText('Reachable');
  await expect(status).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  for (const width of [320, 390]) {
    await page.setViewportSize({ width, height: 740 });
    await page.evaluate(large => {
      document.documentElement.style.fontSize = large ? '200%' : '';
    }, width === 320);
    const sections = page.getByRole('navigation', { name: 'Settings sections' });
    const hub = sections.getByRole('link', { name: 'Hub', exact: true });
    await expect(hub).toHaveAttribute('aria-current', 'page');
    await expect(hub).toBeInViewport({ ratio: 0.99 });
    await expect.poll(() => hub.evaluate(el => el.getBoundingClientRect().height)).toBeLessThanOrEqual(56);
    const targets = await sections.getByRole('link').evaluateAll(links => links.map(link => {
      const box = link.getBoundingClientRect();
      return Math.min(box.width, box.height);
    }));
    expect(Math.min(...targets)).toBeGreaterThanOrEqual(44);
    await expect(row).toBeInViewport();
    await expect.poll(() => row.evaluate(node => [node, ...node.querySelectorAll('span')].every(el =>
      el.scrollWidth <= el.clientWidth + 1 && el.scrollHeight <= el.clientHeight + 1))).toBe(true);
    const address = row.getByText(new URL(HUB_ORIGIN).host, { exact: true });
    await expect(address).toBeVisible();
    await expect(address.locator('wbr')).toHaveCount(2);
    const lines = await status.evaluate(el => {
      const text = document.createRange();
      const label = [...el.childNodes].find(node => node.nodeType === Node.TEXT_NODE && node.textContent?.trim());
      if (!label) throw new Error('Missing hub status text');
      text.selectNodeContents(label);
      return text.getClientRects().length;
    });
    expect(lines).toBe(1);
    // The bar grows after text scaling. Check the visible label before centering the entire row.
    const bar = page.locator('#main-nav');
    await expect.poll(() => status.evaluate(node => {
      const rect = node.getBoundingClientRect();
      return node.contains(document.elementFromPoint(rect.left + rect.width / 2, rect.bottom - 1));
    })).toBe(true);
    await page.screenshot({ path: test.info().outputPath('settings-' + String(width) + '.png'), animations: 'disabled', scale: 'css' });
    await row.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await expect(row).toBeInViewport({ ratio: 1 });
    const top = await bar.evaluate(node => node.getBoundingClientRect().top);
    expect(await row.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(top);
    await row.screenshot({ path: test.info().outputPath('hub-' + String(width) + '.png'), animations: 'disabled', scale: 'css' });
  }
  expect(watch.pageErrors).toEqual([]);
});
