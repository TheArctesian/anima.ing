import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { ENTRIES } from '../../../src/lib/catalogue/fixtures/entries';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { onOperations } from '../steps';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/', import.meta.url));

for (const chosen of MODES.filter((mode) => !mode.dyslexic && [800, 1280, 1600].includes(mode.width))) {
  test.describe(`catalogue-${chosen.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: chosen.width, height: HEIGHT }, colorScheme: chosen.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${chosen.folder}`, { recursive: true }));

    test('hosting-catalogue-recipes.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(chosen));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      await onOperations(page, ['CatalogueEntries'], (route) => route.fulfill({ json: { data: { catalogueEntries: ENTRIES } } }));
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/catalogue`);
      await expect(page.getByRole('navigation', { name: 'Hosting sections' })).toBeVisible();
      await expect(page.getByRole('button', { name: /uptime[ -]kuma/iu })).toHaveCount(0);
      const featured = page.getByRole('button', { name: 'View jellyfin recipe' });
      await expect(featured).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${chosen.folder}/hosting-catalogue-browse.png` });
      await featured.press('Enter');

      const detail = page.getByRole('group', { name: 'jellyfin recipe' });
      const entries = page.getByRole('region', { name: 'Entries' });
      await expect(detail).toBeFocused();
      await page.screenshot({ path: `${FOLDER}${chosen.folder}/hosting-catalogue-recipes.png` });
      const facts = detail.getByText('Recipe details and image digests', { exact: true });
      await expect(detail.getByText('sha256:0', { exact: true })).toBeHidden();
      await facts.press('Enter');
      await expect(detail.getByText('Not tested on a machine', { exact: true })).toBeVisible();
      await expect(detail.getByText('sha256:0', { exact: true })).toBeVisible();
      expect(await detail.getByRole('region', { name: 'About jellyfin' }).evaluate(
        (card) => card.scrollWidth - card.clientWidth,
      )).toBe(0);
      expect(await detail.getByRole('button', { name: 'Install on gpu-box' }).evaluate(
        (button) => button.scrollWidth - button.clientWidth,
      )).toBe(0);
      const [listBox, detailBox] = await Promise.all([entries.boundingBox(), detail.boundingBox()]);
      if (listBox === null || detailBox === null) throw new Error('Catalogue list and recipe are visible');
      if (chosen.width === 800) expect(detailBox.y).toBeGreaterThanOrEqual(listBox.y + listBox.height);
      else expect(detailBox.x).toBeGreaterThanOrEqual(listBox.x + listBox.width);

      await facts.scrollIntoViewIfNeeded();
      await page.screenshot({ path: `${FOLDER}${chosen.folder}/hosting-catalogue-facts.png` });

      await detail.getByRole('button', { name: 'Close' }).click();
      await expect(featured).toBeFocused();
      await entries.getByRole('combobox', { name: 'Class' }).selectOption('SHELL');
      await entries.getByRole('combobox', { name: 'Tag' }).selectOption('linuxserver');
      const shell = entries.getByRole('button', { name: /code-server/u });
      await expect(shell).toBeVisible();
      await expect(entries.getByRole('button', { name: /jellyfin/u })).toHaveCount(0);
      await expect(page.getByRole('region', { name: 'Featured recipes' })).toHaveCount(0);
      const search = entries.getByRole('searchbox');
      await search.press('ArrowDown');
      await expect(shell).toBeFocused();
      const shellDetail = page.getByRole('group', { name: 'code-server recipe' });
      await expect(shellDetail).toBeVisible();
      await shell.press('Enter');
      await expect(shellDetail).toBeFocused();
      await shellDetail.getByRole('button', { name: 'Close the description' }).press('Enter');
      await expect(shell).toBeFocused();
    });
  });
}
