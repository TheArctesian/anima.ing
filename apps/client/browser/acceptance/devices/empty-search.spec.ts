import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const width of [320, 1280]) {
  test(`DS-02 DS-07: clearing an empty device search restores focus at ${width} px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 844 });
    await page.goto('/devices');
    const search = page.getByRole('searchbox');
    await expect(page.getByText('mac-mini', { exact: true }).first()).toBeVisible();
    await search.fill('no such device');
    const empty = page.getByRole('heading', { name: 'No devices match', level: 3 });
    await expect(empty).toBeVisible();
    const clear = page.locator('.results').getByRole('button', { name: 'Clear filters' });
    await clear.focus();
    await expect(clear).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('empty.png'), scale: 'css' });
    await page.keyboard.press('Enter');
    await expect(empty).toHaveCount(0);
    await expect(page.getByText('mac-mini', { exact: true }).first()).toBeVisible();
    await expect(search).toHaveValue('');
    await expect(search).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}

test.describe('phone touch', () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 680 } });

  test('DS-07: tapping Clear filters leaves the restored list ready to browse', async ({ page, watch }) => {
    await page.goto('/devices');
    const search = page.getByRole('searchbox');
    await search.fill('no such device');
    const clear = page.locator('.results').getByRole('button', { name: 'Clear filters' });
    await expect(clear).toBeVisible();
    expect((await clear.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await clear.tap();
    await expect(page.getByText('mac-mini', { exact: true }).first()).toBeVisible();
    await expect(search).toHaveValue('');
    await expect(search).not.toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
});
