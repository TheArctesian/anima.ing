import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { COPIES } from '../../../../src/lib/model-copies/fixtures/copies';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { closeSheet } from './sheet';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const ADDRESS = 'qwen3:8b-q4_k_m';

for (const mode of MODES.filter((entry) => !entry.dyslexic && [430, 1280, 1600].includes(entry.width))) {
  test.describe(`model-copy-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-model-copy.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      await onOperations(page, ['HostingModelCopies'], (route) => route.fulfill({ json: { data: { modelCopies: COPIES } } }));
      await onOperations(page, ['HostingFoundModels'], (route) => route.fulfill({ json: { data: { foundModels: [] } } }));
      const removals: string[] = [];
      await onOperations(page, ['HostingRemoveModelCopy'], (route) => {
        const { variables } = route.request().postDataJSON() as { variables: { id: string } };
        removals.push(variables.id);
        return route.fulfill({ json: { data: { removeModelCopy: null } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/models`);
      const pop = page.getByRole('button', { name: `Details for ${ADDRESS} on pop-os` });
      await expect(pop).toBeVisible();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-copies.png` });
      await pop.press('Enter');
      const details = page.getByRole('region', { name: `${ADDRESS} on pop-os` });
      await expect(details.getByText('c-pop-qwen', { exact: true })).toBeVisible();
      await expect(details.getByText('2.0 GiB of 5.0 GiB', { exact: true })).toBeVisible();
      expect(await details.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      await details.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-copy.png` });

      await page.getByRole('button', { name: 'Full details' }).press('Enter');
      await expect(page.locator('[data-hosting-sheet]')).toHaveCount(0);
      await expect(details.getByText('c-pop-qwen', { exact: true })).toBeVisible();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-copy-full.png` });
      await page.getByRole('button', { name: 'Back to list' }).press('Enter');
      await closeSheet(page);
      await page.getByRole('button', { name: `Details for ${ADDRESS} on nas` }).press('Enter');
      const failed = page.getByRole('region', { name: `${ADDRESS} on nas` });
      await expect(failed.getByText('A file did not match its SHA-256 value.')).toBeVisible();
      await expect(details).toHaveCount(0);
      await closeSheet(page);
      await page.getByRole('button', { name: `Remove ${ADDRESS} from nas` }).press('Enter');
      const dialog = page.locator('[role="dialog"], [role="alertdialog"]');
      await expect(dialog).toBeVisible();
      await expect(dialog.locator('.material-overlay')).toHaveAttribute('data-solid', 'true');
      await expect(dialog).toContainText(`Remove ${ADDRESS} from nas?`);
      await expect.poll(() => dialog.evaluate((panel) => getComputedStyle(panel).opacity)).toBe('1');
      expect(removals).toEqual([]);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-copy-removal.png` });
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
      expect(removals).toEqual([]);
    });
  });
}
