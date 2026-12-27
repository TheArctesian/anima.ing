import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, theme, input] of [[1280, 'dark', 'keyboard'], [1280, 'light', 'mouse'], [390, 'dark', 'touch']] as const) {
  test.describe('H145 Machines with ' + input, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: input === 'touch' });

    test('reset a filter miss without losing the sort or refetching the inventory', async ({ page, hub, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting/machines');
      const fleet = page.getByRole('region', { name: 'Machine inventory' });
      const names = fleet.getByRole('link');
      const search = page.getByRole('searchbox', { name: 'Find by name or ID' });
      const sort = page.getByRole('combobox', { name: 'Sort', exact: true });
      const all = page.getByRole('radio', { name: /^All/ });
      const needs = page.getByRole('radio', { name: /^Needs you/ });
      const clear = page.getByRole('button', { name: 'Clear filters' });
      const reads = () => hub.recording.where({ operation: 'HostingMachines' }).length;
      await expect(fleet.getByRole('link', { name: 'gpu-box', exact: true })).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await sort.selectOption('processor');
      await expect(sort).toHaveValue('processor');
      const original = await fleet.evaluate(node => Array.from(node.querySelectorAll('tbody th a'), link => link.textContent.trim()));
      expect(original.length).toBeGreaterThan(1);
      const before = reads();
      expect(before).toBeGreaterThan(0);
      await needs.press('Space');
      await expect(needs).toHaveAttribute('aria-checked', 'true');
      await search.fill('no-match-h145');
      await expect(page.getByText('No machines match these filters.')).toBeVisible();
      await expect(names).toHaveCount(0);
      if (input === 'keyboard') {
        for (const next of [sort, page.getByRole('button', { name: 'Refresh', exact: true }), fleet, clear]) {
          await page.keyboard.press('Tab');
          await expect(next).toBeFocused();
        }
        await page.keyboard.press('Enter');
      } else if (input === 'touch') await clear.tap();
      else await clear.click();
      await expect(clear).toHaveCount(0);
      await expect(search).toHaveValue('');
      await expect(all).toHaveAttribute('aria-checked', 'true');
      await expect(sort).toHaveValue('processor');
      await expect(names).toHaveText(original);
      await page.screenshot({ path: info.outputPath('reset.png'), scale: 'css', animations: 'disabled' });
      if (input === 'keyboard') {
        await expect(search).toBeFocused();
        await page.keyboard.press('Tab');
        await expect(sort).toBeFocused();
      } else await expect(search).not.toBeFocused();
      expect(reads()).toBe(before);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
