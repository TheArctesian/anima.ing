import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { FITS, LIBRARY, MANIFESTS } from '../../../../src/lib/model-library/fixtures/library';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));

for (const chosen of MODES.filter((mode) => !mode.dyslexic && [430, 800, 1280, 1600].includes(mode.width))) {
  test.describe(`model-library-${chosen.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: chosen.width, height: HEIGHT }, colorScheme: chosen.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${chosen.folder}`, { recursive: true }));

    test('hosting-model-library.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(chosen));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      await onOperations(page, ['HostingLibrary'], (route) => route.fulfill({ json: { data: { libraryModels: LIBRARY } } }));
      await onOperations(page, ['HostingLibraryModel'], (route) => {
        const request = route.request().postDataJSON() as { query: string; variables: { name: string } };
        expect(request.query).toContain('sourceRepository');
        return route.fulfill({ json: { data: { libraryModel: MANIFESTS[request.variables.name] ?? null } } });
      });
      await onOperations(page, ['HostingModelFits'], (route) => {
        const variables = route.request().postDataJSON() as { variables: { model: string } };
        return route.fulfill({ json: { data: { modelFits: FITS[variables.variables.model] ?? [] } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/library`);
      await expect(page.getByRole('navigation', { name: 'Hosting sections' })).toBeVisible();
      const list = page.getByRole('region', { name: 'The models of the library' });
      await expect(list.getByRole('button', { name: /qwen3/u })).toBeVisible();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${chosen.folder}/hosting-model-library-list.png` });
      await list.getByRole('button', { name: /qwen3/u }).press('Enter');

      const detail = page.getByRole('group', { name: 'qwen3 details' });
      await expect(detail.getByRole('heading', { name: /^qwen3/u })).toBeFocused();
      await expect(detail.getByText('Apache-2.0', { exact: false })).toBeVisible();
      const [listBox, detailBox] = await Promise.all([list.boundingBox(), detail.boundingBox()]);
      if (listBox === null || detailBox === null) throw new Error('The library and selected model are visible');
      if (await page.locator('[data-hosting-sheet]').isVisible()) await expect(page.getByRole('dialog')).toBeVisible();
      else expect(detailBox.x).toBeGreaterThanOrEqual(listBox.x + listBox.width);

      const pull = detail.getByRole('button', { name: 'Pull to pop-os' });
      expect(await pull.evaluate((button) => button.scrollWidth - button.clientWidth)).toBe(0);
      const files = detail.getByRole('region', { name: 'Files for qwen3:8b-q4_k_m' });
      await expect(files.getByText('unsloth/Qwen3-8B-GGUF', { exact: true })).toBeVisible();
      await expect(files.getByText('2'.repeat(64), { exact: true })).toBeVisible();
      expect(await detail.evaluate((pane) => pane.scrollWidth - pane.clientWidth)).toBe(0);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${chosen.folder}/hosting-model-library.png` });
      await files.scrollIntoViewIfNeeded();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${chosen.folder}/hosting-model-library-files.png` });

      await page.getByRole('button', { name: 'Full details' }).press('Enter');
      await expect(page.locator('[data-hosting-sheet]')).toHaveCount(0);
      await expect(files).toBeVisible();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${chosen.folder}/hosting-model-library-full.png` });
      const selected = detail.getByRole('radio', { name: /^8b-q4_k_m/u });
      await selected.press('ArrowLeft');
      const larger = detail.getByRole('radio', { name: /^8b-q8_0/u });
      await expect(larger).toBeFocused();
      await expect(larger).toHaveAttribute('aria-checked', 'true');
      await expect(detail.getByRole('region', { name: 'Files for qwen3:8b-q8_0' }).getByText('1'.repeat(64), { exact: true })).toBeVisible();
    });
  });
}
