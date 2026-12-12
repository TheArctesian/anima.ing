import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h70/', import.meta.url));
const target = inventory.readable;
const peer = inventory.denied;
const model = { name: 'fern', aliases: [], publisher: 'Arbor', family: null, parameterCount: null,
  contextLength: null, capabilities: [], licence: null, variants: [{ address: 'fern:q4', tag: 'q4', format: 'GGUF', quantisation: 'Q4', sizeBytes: 3e9 }] };
const fit = { variant: 'q4', address: 'fern:q4', state: 'FITS', placement: 'CPU', backend: null,
  contextTokens: 8192, largestContext: null, sizeBytes: 3e9, neededBytes: 4e9, usableBytes: 8e9, reason: 'Fits on the processor.' };

const modes: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

function data(value: object): object { return { data: value }; }

const responses: Readonly<Record<string, object>> = {
  HostingMachines: data({ devices: { edges: [target, peer].map((device) => ({ node: {
    ...device, status: 'UP', metricsSource: 'DAEMON', readings: null, metricsStale: false,
    ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey', algorithm: 'ssh-ed25519' } },
    work: null,
  } })), pageInfo: { hasNextPage: false, endCursor: null } } }),
  HostingApplyTargets: data({ applicationApplyTargets: [target, peer] }),
  HostingApplies: data({ applicationApplies: [] }),
  HostingMachineTools: data({ capabilities: [] }),
  DeviceMetrics: data({ device: null }),
  HostingModelCopies: data({ modelCopies: [] }),
  HostingFoundModels: data({ foundModels: [] }),
  ApplicationRoutes: data({ applicationRoutes: [], devices: { edges: [] } }),
  HostingLibrary: data({ libraryModels: [model] }),
};

interface Variables { id?: string; deviceId?: string; filter?: { deviceId?: string } }

function scopedResponse(operation: string, variables: Variables): object | undefined {
  switch (operation) {
    case 'Containers':
      expect(variables.deviceId).toBe(target.id);
      return data({ containers: inventory.containers.map((container) => ({
        ...container, image: 'example.invalid/mosaic:1', actionsAvailable: true, status: '', ports: [], createdAt: null,
        composeService: null, composeWorkingDir: null, composeFiles: [],
        composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
      })) });
    case 'ContainerStorage':
      expect(variables.deviceId).toBe(target.id);
      return { data: null, errors: [{ message: 'Volume inventory unavailable.', extensions: { code: 'UNAVAILABLE' } }] };
    case 'HostingApplyStatus': {
      const id = variables.id;
      expect(['peer-apply', 'target-apply']).toContain(id);
      const belongsHere = id === 'target-apply';
      return data({ applicationApply: { id, deviceId: belongsHere ? target.id : peer.id,
        applicationId: belongsHere ? inventory.managed : inventory.other, state: 'done', reason: null, health: null } });
    }
    case 'HostingModelFits':
      expect(variables.filter?.deviceId).toBe(target.id);
      return data({ modelFits: [target, peer].map((device) => ({ ...fit, place: { ...device, kind: 'MACHINE' } })) });
    default:
      return undefined;
  }
}

async function attach(page: Page): Promise<void> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables?: Variables };
    const statement = getOperationAST(parse(request.query));
    expect(statement?.operation).not.toBe('mutation');
    const operation = statement?.name?.value ?? '';
    const response = responses[operation] ?? scopedResponse(operation, request.variables ?? {});
    if (response === undefined) await route.fallback();
    else await route.fulfill({ json: response });
  });
}

for (const mode of modes) {
  test(`H70 machine workload navigation at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    await attach(page);
    await page.goto(`${HUB_ORIGIN}/hosting/machines/${target.id}`);
    const workloads = page.getByRole('navigation', { name: 'Workloads' });
    await expect(workloads.locator('strong')).toHaveText(['4', '0', 'Unavailable', '0']);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await workloads.scrollIntoViewIfNeeded();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-workloads.png` });

    await workloads.getByRole('link', { name: /Volumes/ }).press('Enter');
    await expect(page).toHaveURL(/#machine-volumes$/);
    await expect(page.getByRole('heading', { name: 'Volumes', exact: true })).toBeFocused();
    await expect(page.getByText('Volume inventory unavailable.', { exact: true })).toBeVisible();

    await page.getByRole('button', { name: 'Deploy Compose' }).press('Enter');
    const deploy = page.getByRole('dialog', { name: 'Deploy Compose' });
    await expect(deploy.getByLabel('Target device')).toHaveValue(target.id);
    await expect(deploy.getByRole('option', { name: peer.name })).toHaveCount(0);
    await deploy.getByText('Track an apply').click();
    await deploy.getByLabel('Apply ID').fill('peer-apply');
    await deploy.getByRole('button', { name: 'Check status' }).click();
    await expect(deploy.getByRole('alert')).toHaveText('This apply belongs to a different device.');
    await expect(deploy.getByRole('button', { name: 'Go back to earlier images' })).toHaveCount(0);
    await deploy.getByLabel('Apply ID').fill('target-apply');
    await deploy.getByRole('button', { name: 'Check status' }).click();
    await expect(deploy.getByRole('button', { name: 'Go back to earlier images' })).toBeVisible();
    await expect(deploy.getByText(inventory.managed, { exact: true })).toBeVisible();
    await deploy.getByRole('button', { name: 'Close' }).click();
    await expect(deploy).toBeHidden();

    await page.getByRole('button', { name: 'Install here' }).press('Enter');
    const catalogue = page.getByRole('dialog', { name: `Install on ${target.name}` });
    await expect(catalogue.getByRole('combobox', { name: 'Machine', exact: true })).toHaveValue(target.id);
    await expect(catalogue.getByRole('option', { name: peer.name })).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(catalogue).toBeHidden();

    await workloads.getByRole('link', { name: 'Check model fit here' }).press('Enter');
    await expect(page).toHaveURL(new RegExp(`/hosting/library\\?device=${target.id}$`));
    await expect(page.getByRole('button', { name: `Pull to ${target.name}` })).toBeVisible();
    await expect(page.getByRole('button', { name: `Pull to ${peer.name}` })).toHaveCount(0);
    await page.getByText('Fit estimates for this machine').scrollIntoViewIfNeeded();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-fit.png` });
    await page.getByRole('link', { name: 'Back to machine' }).press('Enter');
    await expect(page.getByRole('heading', { name: target.name, exact: true })).toBeVisible();
  });
}
