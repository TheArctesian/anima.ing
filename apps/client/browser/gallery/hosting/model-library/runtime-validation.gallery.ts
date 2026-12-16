import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { copy, GIB } from '../../../../src/lib/model-copies/fixtures/copies';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings, type Mode } from '../../shots';
import { closeSheet } from './sheet';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const ID = 'runtime-gemma-pop';
const MODEL = 'gemma3:4b-q8_0';
const PASSED_AT = '2026-12-11T10:00:00Z';
const LOADED = { state: 'READY', idleSeconds: 900, pinned: false, readAt: '2026-12-11T18:25:00Z' } as const;

const modes: readonly Mode[] = [
  ...MODES.filter((mode) => !mode.dyslexic && mode.width === 1280),
  { width: 430, theme: 'light', dyslexic: false, folder: 'light-430' },
];

for (const mode of modes) {
  test.describe(`runtime-validation-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-runtime-validation.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      const model = { address: MODEL, quantisation: 'Q8_0', sizeBytes: 4 * GIB, repository: 'bartowski/gemma-3-4b-it-GGUF' };
      const machineCopy = copy({ ...model, id: ID, load: LOADED });
      const peer = copy({ ...model, id: 'runtime-gemma-nas', place: { id: 'm-nas', name: 'nas', kind: 'MACHINE' } });
      let runs = 0;
      let state = machineCopy.state;
      await onOperations(page, ['HostingModelCopies'], (route) => {
        if (runs === 1) state = 'VALIDATED';
        if (runs === 2) state = 'DOWNLOADED';
        const reason = runs === 2 ? 'probe_failed' : null;
        return route.fulfill({ json: { data: { modelCopies: [peer, { ...machineCopy, state, reason }] } } });
      });
      await onOperations(page, ['HostingFoundModels'], (route) => route.fulfill({ json: { data: { foundModels: [] } } }));
      await onOperations(page, ['HostingValidateModelCopy'], (route) => {
        expect(route.request().postDataJSON()).toMatchObject({ variables: { id: ID } });
        runs += 1;
        state = 'VALIDATING';
        return route.fulfill({ json: { data: { validateModelCopy: { id: ID, state, reason: null } } } });
      });
      await onOperations(page, ['HostingModelCombinations'], (route) => {
        const rows = runs === 0 ? [] : [{ copyId: ID, deviceId: machineCopy.place.id, runtime: 'llama_server', version: 'b8100', backend: 'cuda',
          state, validatedAt: state === 'VALIDATED' ? PASSED_AT : null }];
        return route.fulfill({ json: { data: { modelCombinations: rows } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/models`);
      await page.getByRole('button', { name: `Details for ${MODEL} on nas` }).press('Enter');
      const runtime = page.getByRole('region', { name: 'Runtime validation' });
      await expect(runtime.getByRole('button', { name: 'Validate runtime' })).toBeDisabled();
      await expect(runtime.getByText('Load this copy before validating it.')).toBeVisible();
      await closeSheet(page);
      await page.getByRole('button', { name: `Details for ${MODEL} on pop-os` }).press('Enter');
      const validate = runtime.getByRole('button', { name: 'Validate runtime' });
      await validate.press('Enter');
      await expect(runtime.getByText('Validating', { exact: true })).toBeVisible();
      await expect(runtime.getByText('Passed', { exact: true })).toBeVisible({ timeout: 15_000 });
      await expect(runtime.getByText('b8100', { exact: true })).toBeVisible();
      await expect(runtime.getByText('cuda', { exact: true })).toBeVisible();
      expect(await runtime.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      await runtime.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-runtime-validation.png` });

      await validate.press('Enter');
      await expect(runtime.getByText('Failed', { exact: true })).toBeVisible({ timeout: 15_000 });
      await expect(page.getByText('The runtime did not pass the fixed request.', { exact: true }).last()).toBeVisible();
      await expect(page.getByText('Download reported complete', { exact: true })).toBeVisible();
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-runtime-validation-failed.png` });
    });
  });
}
