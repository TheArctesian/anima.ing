import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true });

test('MOB-010: the five items of the phone bar fit on a small phone, and Settings opens the logs', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto(`${HUB_ORIGIN}/devices`);
  const bar = page.locator('#main-nav');
  const items = bar.locator('a');
  await expect(items).toHaveText(['Devices', 'Hosting', 'Code', 'Extensions', 'Settings']);
  const boxes = await items.evaluateAll((links) => links.map((link) => {
    const words = link.querySelector('.words')?.getBoundingClientRect();
    const item = link.getBoundingClientRect();
    return { wide: item.width, high: item.height, fits: words !== undefined && words.left >= item.left && words.right <= item.right };
  }));
  for (const box of boxes) {
    expect(box.fits).toBe(true);
    expect(Math.min(box.wide, box.high)).toBeGreaterThanOrEqual(44);
  }

  await items.filter({ hasText: 'Settings' }).click();
  await page.getByRole('navigation', { name: 'Settings sections' }).getByRole('link', { name: 'Logs', exact: true }).click();
  await expect(page).toHaveURL(/\/logs$/u);
  await expect(bar.locator('[aria-current="page"]')).toHaveText('Settings');
});

test('MOB-010: OpenDyslexic labels fit without ellipses as the phone bar widens', async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    localStorage.setItem('anima.theme', 'dark');
  });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/settings#settings-appearance');
  const links = page.locator('#main-nav > .item');
  await expect(links).toHaveCount(5);
  await expect(page.locator('html')).toHaveAttribute('data-font-ui', 'opendyslexic');
  await page.evaluate(() => document.fonts.ready);
  for (const width of [390, 384, 412, 430, 432, 440]) {
    await page.setViewportSize({ width, height: 844 });
    const boxes = await links.evaluateAll(items => items.map(item => {
      const label = item.querySelector<HTMLElement>('.words');
      if (!label) throw new Error('Missing destination label');
      const box = item.getBoundingClientRect();
      // scrollWidth rounds to CSS pixels, hiding subpixel truncation on Retina screens.
      const available = label.getBoundingClientRect().width;
      label.style.maxInlineSize = 'none';
      const intrinsic = label.getBoundingClientRect().width;
      label.style.removeProperty('max-inline-size');
      return { name: label.textContent, overflow: Math.max(intrinsic - available, label.scrollWidth - label.clientWidth),
        left: box.left, top: box.top, right: box.right, width: box.width, height: box.height };
    }));
    let edge = 0;
    for (const box of boxes) {
      expect(box.overflow, String(width) + 'px ' + String(box.name)).toBeLessThanOrEqual(0);
      // Adjacent edges can differ by float precision in Firefox. Require a continuous row.
      expect(box.left).toBeCloseTo(edge, 3);
      expect(box.top).toBe(boxes[0]?.top);
      expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
      edge = box.right;
    }
    expect(edge).toBeCloseTo(width, 3);
  }
});
