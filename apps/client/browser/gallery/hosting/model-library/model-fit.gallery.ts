import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { FITS, LIBRARY, MANIFESTS, fit } from '../../../../src/lib/model-library/fixtures/library';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const ADDRESS = 'qwen3:8b-q4_k_m';
const TARGET = 'm-pop-os';
const EMPTY = 'm-no-reading';

interface FitVariables {
  readonly model: string;
  readonly filter: { readonly deviceId?: string; readonly contextTokens: number | null };
}

async function fitReads(page: Page, asked: FitVariables[]): Promise<void> {
  await onOperations(page, ['HostingLibrary'], (route) => route.fulfill({ json: { data: { libraryModels: LIBRARY } } }));
  await onOperations(page, ['HostingLibraryModel'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: { name: string } };
    return route.fulfill({ json: { data: { libraryModel: MANIFESTS[variables.name] ?? null } } });
  });
  await onOperations(page, ['DeviceNames'], (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: { after: string | null } };
    expect(request.query).toMatch(/node\s*\{\s*id\s+name\s*\}/u);
    const first = request.variables.after === null;
    if (!first) expect(request.variables.after).toBe('next-device-page');
    return route.fulfill({ json: { data: { devices: {
      edges: [{ node: first ? { id: TARGET, name: 'pop-os' } : { id: EMPTY, name: 'No hardware' } }],
      pageInfo: { hasNextPage: first, endCursor: first ? 'next-device-page' : null },
    } } } });
  });
  await onOperations(page, ['HostingModelFits'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: FitVariables };
    asked.push(variables);
    const modelFits = variables.filter.deviceId === undefined
      ? FITS[variables.model] ?? []
      : variables.filter.deviceId === TARGET
        ? [fit(ADDRESS, 'pop-os', {
          state: 'FITS', placement: 'PARTIAL', backend: 'cuda', contextTokens: 32768, neededBytes: 4.9e9, usableBytes: 6e9,
          reason: 'Fits with part of the model in the system memory.',
        })]
        : [];
    return route.fulfill({ json: { data: { modelFits } } });
  });
}

for (const mode of MODES.filter((entry) => !entry.dyslexic && [430, 1280].includes(entry.width))) {
  test.describe(`model-fit-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-model-fit.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      const asked: FitVariables[] = [];
      await fitReads(page, asked);
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/library`);
      await page.getByRole('region', { name: 'The models of the library' }).getByRole('button', { name: /qwen3/u }).press('Enter');
      const detail = page.getByRole('group', { name: 'qwen3 details' });
      await detail.getByText('Compare fit on a machine', { exact: true }).press('Enter');
      const target = detail.getByRole('combobox', { name: 'Target machine' });
      await target.selectOption(TARGET);
      await detail.getByRole('spinbutton', { name: 'Context tokens' }).fill('40960');
      const estimate = detail.getByRole('button', { name: 'Estimate' });
      await estimate.press('Enter');

      const verdict = detail.getByText('Partly on the GPU', { exact: true });
      await expect(verdict).toBeVisible();
      await expect(detail.getByText('32,768 tokens', { exact: true })).toBeVisible();
      expect(asked.at(-1)).toEqual({ model: ADDRESS, filter: { deviceId: TARGET, contextTokens: 40960 } });
      const section = detail.locator('details').filter({ hasText: 'Compare fit on a machine' });
      expect(await section.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      await section.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-model-fit.png`, animations: 'disabled' });

      await target.selectOption(EMPTY);
      await estimate.press('Enter');
      await expect(detail.getByText('The hub has no hardware estimate for this machine.')).toBeVisible();
      await expect(verdict).toHaveCount(0);
      expect(asked.at(-1)).toEqual({ model: ADDRESS, filter: { deviceId: EMPTY, contextTokens: 40960 } });
    });
  });
}
