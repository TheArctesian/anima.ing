import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings, type Mode } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const MACHINE = { id: 'model-workstation', name: 'pop-os' };
const OTHER = { id: 'storage-nas', name: 'nas' };
const JOB = '0190a000-0000-7000-8003-000000000003';
const PLACE = { kind: 'MACHINE', ...MACHINE };
const MODEL = 'qwen3:8b';
const KEY = 'a'.repeat(64);
const AT = '2026-12-11T10:00:00Z';
const COMMON = { place: PLACE, fileCount: 1, sizeBytes: 5_368_709_120, readAt: AT };
const DISCOVERED = { ...COMMON, found: KEY, tool: 'OLLAMA', name: MODEL, format: 'GGUF', usable: true };
const INELIGIBLE = { ...COMMON, found: 'b'.repeat(64), tool: 'HUGGINGFACE', name: 'Qwen/Qwen3-8B/model.safetensors', format: 'SAFETENSORS', usable: false };
const COPY = { ...COMMON, id: 'copy-qwen', address: MODEL, origin: 'FOUND', format: 'GGUF', quantisation: '', repository: 'ollama', createdAt: AT, state: 'QUEUED', reason: null, progress: null, load: null };

const modes: readonly Mode[] = [
  ...MODES.filter((mode) => !mode.dyslexic && mode.width === 1280),
  { width: 430, theme: 'light', dyslexic: false, folder: 'light-430' },
];

for (const mode of modes) {
  test.describe(`discovered-models-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-discovered-models.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      let scanned = false;
      let adopted = false;
      await onOperations(page, ['HostingModelCopies'], (route) => route.fulfill({ json: { data: { modelCopies: adopted ? [COPY] : [] } } }));
      await onOperations(page, ['HostingFoundModels'], (route) => route.fulfill({ json: { data: { foundModels: scanned && !adopted ? [INELIGIBLE, DISCOVERED] : [INELIGIBLE] } } }));
      await onOperations(page, ['HostingModelScanTargets'], (route) => route.fulfill({ json: { data: { devicePolicies: [MACHINE, OTHER].map((device) => ({ device, stopReason: null })) } } }));
      await onOperations(page, ['HostingFindModels'], (route) => {
        expect(route.request().postDataJSON()).toMatchObject({ variables: { deviceId: MACHINE.id } });
        return route.fulfill({ json: { data: { findModels: JOB } } });
      });
      await onOperations(page, ['HostingModelScan'], (route) => {
        expect(route.request().postDataJSON()).toMatchObject({ variables: { id: JOB } });
        scanned = true;
        return route.fulfill({ json: { data: { job: { job: { id: JOB, type: 'model_report', state: 'DONE', endedAt: AT } } } } });
      });
      await onOperations(page, ['HostingUseFoundModel'], (route) => {
        expect(route.request().postDataJSON()).toMatchObject({ variables: { deviceId: MACHINE.id, found: KEY } });
        adopted = true;
        return route.fulfill({ json: { data: { useFoundModel: COPY } } });
      });

      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/models`);
      const section = page.getByRole('region', { name: 'Found on the machines' });
      const select = section.getByRole('combobox', { name: 'Scan machine' });
      await expect(select.locator('option', { hasText: MACHINE.name })).toHaveCount(1);
      await select.selectOption(MACHINE.id);
      await section.getByRole('button', { name: 'Find models' }).press('Enter');
      await expect(section.getByText('Queued', { exact: true })).toBeVisible();
      await expect(section.getByText('Complete', { exact: true })).toBeVisible({ timeout: 15_000 });
      await expect(section.getByText(JOB, { exact: true })).toBeVisible();
      await expect(section.getByText('GGUF required', { exact: true })).toBeVisible();
      const use = section.getByRole('button', { name: `Use ${MODEL} on ${MACHINE.name} where it is` });
      await expect(use).toBeVisible();
      expect(await section.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      await section.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-discovered-models.png` });

      await use.press('Enter');
      await expect(use).toHaveCount(0);
      await expect(section.getByText('GGUF required', { exact: true })).toBeVisible();
      await expect(page.getByText(MODEL, { exact: true })).toBeVisible();
    });
  });
}
