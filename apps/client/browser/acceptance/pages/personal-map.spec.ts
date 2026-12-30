import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

for (const width of [320, 390, 800, 1280]) {
  for (const view of ['List', 'Grid']) {
    test('EXT-001: Personal map in ' + view + ' at ' + String(width) + 'px', async ({ page, watch }) => {
      await page.setViewportSize({ width, height: 844 });
      await page.addInitScript(light => {
        localStorage.setItem('anima.theme', light ? 'light' : 'dark');
        localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, width === 390 || width === 1280);
      await page.goto('/extensions');
      // At 800px double text folds the sidebar. Apply it before the tap so the
      // row is scrolled in the chosen view's final column width.
      if (width === 320 || width === 800) {
        await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      }
      const option = page.getByRole('radio', { name: view, exact: true });
      await option.tap();
      await expect(option).toBeChecked();
      const name = page.getByText('Personal map', { exact: true });
      const row = page.getByRole('listitem').filter({ has: name });
      await expect(row).toContainText('Coming soon');
      await expect(row.getByRole('switch')).toHaveCount(0);
      await expect(row.locator('a, button, img')).toHaveCount(0);
      await expect(page.locator('a[href="/map"]')).toHaveCount(0);
      await expect(row.locator('.hint')).toContainText('where you were');
      await page.evaluate(async () => { await document.fonts.ready; });
      if (width === 800) expect(await page.getByRole('button', { name: 'Expand sidebar' }).count()).toBe(1);
      await name.evaluate(node => node.scrollIntoView({ block: 'center', inline: 'nearest' }));
      await page.screenshot({ path: test.info().outputPath('personal.png'), animations: 'disabled', scale: 'css' });
      const clipped = await row.evaluate(node => {
        const items = [...node.querySelectorAll('.name, .tag, .hint')];
        return items.filter(el => el.scrollWidth > el.clientWidth + 1 || el.getBoundingClientRect().right > innerWidth)
          .map(el => el.textContent);
      });
      expect(clipped).toEqual([]);
      await expect(name).toBeInViewport({ ratio: 0.99 });
      const control = page.locator('.extension').getByRole('switch').first();
      await control.evaluate(node => node.scrollIntoView({ block: 'center' }));
      await expect.poll(() => control.evaluate(node => {
        const box = node.getBoundingClientRect();
        const x = box.left + box.width / 2;
        const y = box.top + box.height / 2;
        return [-21, 21].every(d => document.elementFromPoint(x + d, y) === node && document.elementFromPoint(x, y + d) === node);
      })).toBe(true);
      expect(watch.pageErrors).toEqual([]);
    });
  }
}

for (const [label, focus] of [
  ['Personal map', 'none'],
  ['the focused Library switch', 'visible'],
  ['Personal map after scrolling away from Library', 'offscreen'],
] as const) {
  test('EXT-001: keep ' + label + ' in view when text doubles in a scrolled list', async ({ page, watch }, info) => {
    await page.setViewportSize({ width: 800, height: 844 });
    await page.addInitScript(() => localStorage.setItem('anima.typeface.ui', 'opendyslexic'));
    await page.goto('/extensions');
    await page.getByRole('radio', { name: 'List', exact: true }).tap();
    const library = page.getByRole('switch', { name: 'Library', exact: true });
    const target = focus === 'visible' ? library : page.getByText('Personal map', { exact: true });
    await expect(target).toBeVisible();
    await page.evaluate(async () => { await document.fonts.ready; });
    if (focus !== 'none') await library.focus();
    await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await expect(target).toBeInViewport({ ratio: 0.99 });
    await page.screenshot({ path: info.outputPath('before.png'), scale: 'css' });
    if (focus === 'offscreen') {
      await expect(library).toBeFocused();
      await expect(library).not.toBeInViewport();
    }
    expect(await page.evaluate(() => scrollY)).toBeGreaterThan(0);
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await expect(page.getByRole('button', { name: 'Expand sidebar' })).toBeVisible();
    await page.screenshot({ path: info.outputPath('after.png'), scale: 'css' });
    await expect(target).toBeInViewport({ ratio: 0.99 });
    if (focus !== 'none') await expect(library).toBeFocused();
    else await expect(target).not.toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}
