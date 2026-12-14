import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { FITS, LIBRARY, MANIFESTS } from '../../../../src/lib/model-library/fixtures/library';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings, type Mode } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const MACHINES = [
  { id: '0190a000-0000-7000-8002-000000000002', name: 'pop-os', os: 'LINUX' },
  { id: '0190a000-0000-7000-8002-000000000003', name: 'windows-lab', os: 'WINDOWS' },
] as const;
const ADDRESS = 'qwen3:8b-q4_k_m';

async function configure(page: Page, mode: Mode) {
  await page.context().addInitScript((settings) => {
    for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
  }, storedSettings(mode));
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context());
  await onOperations(page, ['HostingLibrary'], (route) => route.fulfill({ json: { data: { libraryModels: LIBRARY } } }));
  await onOperations(page, ['HostingLibraryModel'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: { name: string } };
    return route.fulfill({ json: { data: { libraryModel: MANIFESTS[variables.name] ?? null } } });
  });
  await onOperations(page, ['HostingModelFits'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: { model: string } };
    return route.fulfill({ json: { data: { modelFits: FITS[variables.model] ?? [] } } });
  });
  const setup = { lists: 0 };
  await onOperations(page, ['HostingModelEndpointMachines'], (route) => {
    setup.lists += 1;
    return route.fulfill({ json: { data: { devicePolicies: MACHINES.map(({ id, name }) => ({ device: { id, name } })) } } });
  });
  const endpoints: { device: string; target: string }[] = [];
  await onOperations(page, ['HostingModelEndpoint'], (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { device: string; target: string } };
    endpoints.push(variables);
    expect(query).not.toMatch(/modelKey|Credential|routeModelRequest|payload|password|token/u);
    return route.fulfill({ json: { data: {
      device: MACHINES.find((machine) => machine.id === variables.device) ?? null,
      libraryModel: LIBRARY.find((model) => model.name === 'qwen3'),
      modelAddressModels: [{ id: 'qwen3', anima: { alias: null, variants: [{
        tag: '8b-q4_k_m', copies: [{ node: { id: MACHINES[0].id }, load: 'ready' }],
      }] } }],
    } } });
  });
  await hub.signIn();
  return { setup, endpoints };
}

const modes: readonly Mode[] = [
  ...MODES.filter((mode) => !mode.dyslexic && mode.width === 1280),
  { width: 430, theme: 'light', dyslexic: false, folder: 'light-430' },
];

for (const mode of modes) {
  test.describe(`model-endpoint-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-model-endpoint.png', async ({ page }) => {
      const { setup, endpoints } = await configure(page, mode);
      await page.goto(`${HUB_ORIGIN}/hosting/library`);
      const model = page.getByRole('region', { name: 'The models of the library' }).getByRole('button', { name: /qwen3/u });
      await expect(model).toBeVisible();
      await model.press('Enter');
      const group = page.getByRole('group', { name: 'qwen3 details' });
      await expect(group.getByText('Compare fit on a machine', { exact: true })).toBeAttached();
      const summary = group.getByText('Model endpoint', { exact: true });
      await expect(summary).toBeAttached();
      expect(setup.lists).toBe(0);
      await summary.press('Enter');
      const panel = summary.locator('..');
      const picker = panel.getByRole('combobox', { name: 'Machine', exact: true });
      await expect(picker).toBeEnabled();
      expect(endpoints).toEqual([]);
      await picker.selectOption(MACHINES[0].id);
      await expect(group.getByText('Unavailable off-host · listener unverified')).toBeVisible();
      await expect(group.locator('dd').getByText('ready', { exact: true })).toBeVisible();
      await expect(group.getByText('Aliases for qwen3', { exact: true })).toBeVisible();
      expect(endpoints).toEqual([{ device: MACHINES[0].id, target: ADDRESS }]);
      await panel.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      expect(await panel.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-model-endpoint.png`, animations: 'disabled' });

      await picker.selectOption(MACHINES[1].id);
      await expect(group.getByText('Unsupported on this platform')).toBeVisible();
      await expect(group.getByText('No eligible entry on this machine')).toBeVisible();
      await expect(group.locator('dd').getByText('ready', { exact: true })).toHaveCount(0);
      expect(endpoints[1]).toEqual({ device: MACHINES[1].id, target: ADDRESS });
      const unavailable = panel.getByText('No eligible entry on this machine', { exact: true });
      await unavailable.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      const viewport = page.viewportSize();
      const box = await unavailable.boundingBox();
      if (viewport === null || box === null) throw new Error('The empty catalogue observation is visible.');
      expect(box.y + box.height).toBeLessThan(viewport.height - 60);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-model-endpoint-unavailable.png`, animations: 'disabled' });
    });
  });
}
