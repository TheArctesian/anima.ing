import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

for (const [height, theme] of [[360, 'dark'], [390, 'light']] as const) {
  test('DS-14: open Settings from the Devices rail at 844 by ' + String(height), async ({ page, watch }, info) => {
    await page.setViewportSize({ width: 844, height });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/devices');
    const rail = page.getByRole('navigation', { name: 'Main', exact: true });
    const devices = rail.getByRole('link', { name: 'Devices', exact: true });
    const settings = rail.getByRole('link', { name: 'Settings', exact: true });
    await expect(devices).toHaveAttribute('aria-current', 'page');
    await expect(page.getByRole('button', { name: 'Add device', exact: true })).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await expect(rail).toHaveCSS('overflow-y', 'auto');
    await page.screenshot({ path: info.outputPath('expanded.png'), scale: 'css', animations: 'disabled' });
    await rail.getByRole('button', { name: 'Collapse sidebar' }).tap();
    await expect(page.locator('html')).toHaveAttribute('data-nav', 'icons');
    await rail.evaluate(node => { node.scrollTop = node.scrollHeight; });
    await expect(settings).toBeInViewport({ ratio: 1 });
    const box = await settings.boundingBox();
    expect(box?.width).toBeGreaterThanOrEqual(44);
    expect(box?.height).toBeGreaterThanOrEqual(44);
    await page.screenshot({ path: info.outputPath('devices-rail.png'), scale: 'css', animations: 'disabled' });
    await settings.tap();
    await expect(settings).toHaveAttribute('aria-current', 'page');
    await expect(page).toHaveURL(/\/settings(?:[/?#]|$)/u);
    expect(watch.pageErrors).toEqual([]);
  });
}
