import { ENTRIES } from '../../../../src/lib/catalogue/fixtures/entries';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const width of [390, 800]) {
  test.describe('Catalogue recipe sheet at ' + width, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });

    test('return to the current opener after filtering away the featured recipe', async ({ page, watch }, info) => {
      await onOperations(page, ['CatalogueEntries'], route => route.fulfill({ json: { data: { catalogueEntries: ENTRIES } } }));
      await page.goto('/hosting/catalogue');
      const featured = page.getByRole('button', { name: 'View jellyfin recipe' });
      const entries = page.getByRole('region', { name: 'Entries' });
      const search = entries.getByRole('searchbox');
      const row = entries.getByRole('button', { name: /code-server/u });
      const sheet = page.getByRole('dialog');
      const close = sheet.getByRole('button', { name: 'Close', exact: true });
      await featured.press('Enter');
      await expect(sheet).toHaveAccessibleName('jellyfin');
      await close.press('Enter');
      await expect(featured).toBeFocused();
      await search.fill('code-server');
      await expect(featured).toHaveCount(0);
      await expect(row).toBeVisible();

      for (const key of ['ArrowDown', 'ArrowUp']) {
        await search.press(key);
        await expect(sheet).toHaveAccessibleName('code-server');
        await close.press('Enter');
        await expect(sheet).toHaveCount(0);
        await expect(search).toBeFocused();
        await expect(search).toHaveValue('code-server');
      }
      await page.screenshot({ path: info.outputPath('search.png'), scale: 'css' });
      if (width === 390) await row.tap();
      else await row.click();
      await expect(sheet).toHaveAccessibleName('code-server');
      if (width === 390) await close.tap();
      else await close.click();
      await expect(sheet).toHaveCount(0);
      await expect(row).toBeFocused();
      await expect(row).toBeInViewport();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
