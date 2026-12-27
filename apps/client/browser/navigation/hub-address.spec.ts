import { expect, test } from '../test-hub';
import { standInShell } from '../design/shell';
import { HUB_ORIGIN } from '../synthetic/access';

for (const width of [390, 1280]) {
  test.describe(`shell-${width}`, () => {
    test.use({ viewport: { width, height: 844 }, reducedMotion: 'reduce' });

    test('DS-13: Escape restores the hub switch after an invalid edit', async ({ page, watch }) => {
      await page.addInitScript(standInShell, { origin: HUB_ORIGIN, port: 1234, linkKey: 'synthetic' });
      await page.goto('/sign-in');
      const change = page.getByRole('button', { name: 'Change hub address' });
      await change.press('Enter');
      const address = page.getByRole('textbox', { name: 'Hub address' });
      await expect(address).toBeFocused();
      await expect(address).toHaveValue(HUB_ORIGIN);
      await address.fill('broken address');
      await address.press('Enter');
      await expect(address).toHaveAttribute('aria-invalid', 'true');
      await expect(address).toHaveAccessibleDescription(/\S/);
      await address.press('Escape');
      await expect(address).toHaveCount(0);
      await expect(change).toBeFocused();
      await expect(change).toBeInViewport({ ratio: 0.99 });
      await page.screenshot({ path: test.info().outputPath('restored.png'), animations: 'disabled', scale: 'css' });
      await page.keyboard.press('Enter');
      await expect(address).toBeFocused();
      await expect(address).toHaveValue(HUB_ORIGIN);
      await expect(address).not.toHaveAttribute('aria-invalid', 'true');
      expect(await page.evaluate(() => localStorage.getItem('anima.hubAddress'))).toBe(HUB_ORIGIN);
      expect(watch.pageErrors).toEqual([]);
      expect(watch.cspViolations).toEqual([]);
    });
  });
}
