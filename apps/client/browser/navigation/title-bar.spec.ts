import { expect, test } from '../test-hub';
import { standInShell } from '../design/shell';
import { BEARER_TOKEN, HUB_ORIGIN } from '../synthetic/access';

for (const [name, platform, theme] of [
  ['Windows', 'Windows NT 10.0; Win64; x64', 'dark'],
  ['macOS', 'Macintosh; Intel Mac OS X 10_15_7', 'light'],
] as const) {
  test.describe(name + ' sidebar', () => {
    test.use({
      signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 },
      userAgent: 'Mozilla/5.0 (' + platform + ') AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
    });
    test('retain the desktop drag region and keyboard navigation in Devices', async ({ page, watch }, info) => {
      await page.addInitScript(standInShell, { origin: HUB_ORIGIN, port: 1234, linkKey: 'synthetic', token: BEARER_TOKEN });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      const nav = page.getByRole('navigation', { name: 'Main', exact: true });
      await expect(nav.locator('.bar[data-tauri-drag-region]')).toBeVisible();
      await expect(nav.locator('.brand[data-tauri-drag-region="deep"]')).toHaveCount(name === 'Windows' ? 1 : 0);
      const devices = nav.getByRole('link', { name: 'Devices', exact: true });
      await expect(devices).toHaveAttribute('aria-current', 'page');
      const search = page.getByRole('searchbox', { name: 'Search by name' });
      await expect(search).toBeVisible();
      await expect(page.getByRole('link', { name: /^mac-mini/ }).first()).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: info.outputPath('expanded.png'), scale: 'css', animations: 'disabled' });
      await nav.getByRole('button', { name: 'Collapse sidebar' }).press('Enter');
      const expand = nav.getByRole('button', { name: 'Expand sidebar' });
      await expect(expand).toBeVisible();
      await expect(devices).toHaveAttribute('title', 'Devices');
      await page.screenshot({ path: info.outputPath('rail.png'), scale: 'css', animations: 'disabled' });
      await expand.press('Enter');
      await expect(devices).toHaveAttribute('aria-current', 'page');
      await expect(search).toBeInViewport();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
