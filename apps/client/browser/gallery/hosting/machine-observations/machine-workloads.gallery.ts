import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h70/', import.meta.url));
const target = inventory.readable;
const peer = inventory.denied;
const model = { name: 'fern', aliases: [], publisher: 'Arbor', family: null, parameterCount: null,
  contextLength: null, capabilities: [], licence: null, variants: [{ address: 'fern:q4', tag: 'q4', format: 'GGUF', quantisation: 'Q4', sizeBytes: 3e9 }] };
const createdAt = '2026-12-11T15:58:00Z';
const copyOn = (place: typeof target, id: string) => ({
  id, place: { ...place, kind: 'MACHINE' }, address: 'fern:q4', origin: 'PULLED', format: 'GGUF', quantisation: 'Q4',
  repository: 'Arbor/Fern-GGUF', sizeBytes: 3e9, fileCount: 1, state: 'DOWNLOADED', progress: null, reason: null, load: null, createdAt,
});
const routeOn = (deviceId: string, id: string, name: string) => ({
  id, deviceId, name, kind: 'WEB', access: 'PUBLIC', applicationId: inventory.managed, port: 8000, listenPort: null,
  protocol: null, redirectTo: null, proof: 'PROVEN', failedReads: 0, proofRecordName: null, proofRecordValue: null, machineConsent: false,
  certificateNotAfter: null, waitsFor: 'MACHINE_CONSENT', checkedAt: null, requests: 0, bytesIn: 0, bytesOut: 0, refused: 0, createdAt,
});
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
  HostingDaemonVersion: data({ device: null }),
  HostingMachineTools: data({ capabilities: [] }),
  DeviceMetrics: data({ device: null }),
  HostingModelCopies: data({ modelCopies: [copyOn(target, 'target-copy'), copyOn(peer, 'peer-copy')] }),
  HostingFoundModels: data({ foundModels: [] }),
  ApplicationRoutes: data({ applicationRoutes: [routeOn(target.id, 'target-route', 'target.example.test'), routeOn(peer.id, 'peer-route', 'peer.example.test')],
    devices: { edges: [target, peer].map((node) => ({ node })) } }),
  HostingLibrary: data({ libraryModels: [model] }),
  HostingLibraryModel: data({ libraryModel: { name: model.name, variants: [{ address: 'fern:q4', sourceRepository: 'Arbor/Fern-GGUF', revision: 'abc', files: [] }] } }),
};

interface Variables { id?: string; deviceId?: string; model?: string; filter?: { deviceId?: string; contextTokens?: number } }

function scopedResponse(operation: string, variables: Variables, withStorage: boolean): object | undefined {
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
      return withStorage
        ? data({ containerStorage: { images: [], volumes: [{ name: 'atlas-data', driver: 'local', size: '48 MB', containerCount: 0, containers: [] }], usage: [] } })
        : { data: null, errors: [{ message: 'Volume inventory unavailable.', extensions: { code: 'UNAVAILABLE' } }] };
    case 'HostingApplyStatus': {
      const id = variables.id;
      expect(['peer-apply', 'target-apply']).toContain(id);
      const belongsHere = id === 'target-apply';
      return data({ applicationApply: { id, deviceId: belongsHere ? target.id : peer.id,
        applicationId: belongsHere ? inventory.managed : inventory.other, state: 'done', reason: null, health: null } });
    }
    case 'HostingModelFits':
      expect(variables.filter?.deviceId).toBe(target.id);
      if (variables.model === 'fern:q4') {
        expect(variables.filter?.contextTokens).toBe(4096);
        return data({ modelFits: withStorage ? [{ ...fit, contextTokens: 4096, place: { ...target, kind: 'MACHINE' } }] : [] });
      }
      return data({ modelFits: [target, peer].map((device) => ({ ...fit, place: { ...device, kind: 'MACHINE' } })) });
    default:
      return undefined;
  }
}

async function attach(page: Page, withStorage: boolean): Promise<void> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables?: Variables };
    const statement = getOperationAST(parse(request.query));
    expect(statement?.operation).not.toBe('mutation');
    expect(statement?.name?.value).not.toBe('DeviceNames');
    const operation = statement?.name?.value ?? '';
    const response = responses[operation] ?? scopedResponse(operation, request.variables ?? {}, withStorage);
    if (response === undefined) await route.fallback();
    else await route.fulfill({ json: response });
  });
}

async function inspectWorkloadIds(page: Page): Promise<void> {
  const application = page.locator(`tr[data-selection-id="${inventory.managed}"]`);
  await application.getByRole('button', { name: 'mosaic', exact: true }).click();
  await expect(page.getByText(inventory.managed, { exact: true })).toBeVisible();
  await page.getByRole('button', { name: `Details for fern:q4 on ${target.name}` }).click();
  await expect(page.getByText('target-copy', { exact: true })).toBeVisible();
  await expect(page.getByText('peer-copy', { exact: true })).toHaveCount(0);
  await page.getByRole('button', { name: /target.example.test/ }).click();
  const routeId = page.getByText('target-route', { exact: true });
  await expect(routeId).toBeHidden();
  await page.locator('summary').filter({ hasText: 'Target identifiers' }).press('Enter');
  await expect(routeId).toBeVisible();
  await expect(page.getByText('peer-route', { exact: true })).toHaveCount(0);
}

async function checkDeploymentTarget(page: Page): Promise<void> {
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
  await expect(deploy.getByText(inventory.managed, { exact: true })).toBeHidden();
  await deploy.getByText('Application and device IDs', { exact: true }).press('Enter');
  await expect(deploy.getByText(inventory.managed, { exact: true })).toBeVisible();
  await expect(deploy.getByText(target.id, { exact: true })).toBeVisible();
  await deploy.getByRole('button', { name: 'Close' }).click();
  await expect(deploy).toBeHidden();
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
    const withStorage = mode.width > 390;
    await attach(page, withStorage);
    await page.goto(`${HUB_ORIGIN}/hosting/machines/${target.id}`);
    const workloads = page.getByRole('navigation', { name: 'Workloads' });
    await expect(workloads.locator('strong')).toHaveText(['4', '1', withStorage ? '1' : 'Unavailable', '1']);
    const models = page.getByRole('region', { name: 'Models', exact: true });
    const volumes = page.getByRole('region', { name: 'Volumes', exact: true });
    await expect(models.getByRole('combobox', { name: 'Machine', exact: true })).toHaveCount(0);
    await expect(volumes.getByRole('combobox', { name: 'Machine', exact: true })).toHaveCount(0);
    await expect(page.getByRole('button', { name: /Pull a model/ })).toHaveText('Pull a model here');
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await workloads.scrollIntoViewIfNeeded();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-workloads.png` });

    await workloads.getByRole('link', { name: /Volumes/ }).press('Enter');
    await expect(page).toHaveURL(/#machine-volumes$/);
    await expect(page.getByRole('heading', { name: 'Volumes', exact: true })).toBeFocused();
    if (withStorage) await expect(page.getByRole('rowheader', { name: /atlas-data/ })).toBeVisible();
    else await expect(page.getByText('Volume inventory unavailable.', { exact: true })).toBeVisible();
    await inspectWorkloadIds(page);

    await checkDeploymentTarget(page);

    await page.getByRole('button', { name: 'Install here' }).press('Enter');
    const catalogue = page.getByRole('dialog', { name: `Install on ${target.name}` });
    await expect(catalogue.getByRole('combobox', { name: 'Machine', exact: true })).toHaveValue(target.id);
    await expect(catalogue.getByRole('option', { name: peer.name })).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(catalogue).toBeHidden();

    await workloads.getByRole('link', { name: 'Check model fit here' }).press('Enter');
    await expect(page).toHaveURL(new RegExp(`/hosting/library\\?device=${target.id}$`));
    await checkFit(page, mode, withStorage);
    await page.getByRole('link', { name: 'Back to machine' }).press('Enter');
    await expect(page.getByRole('heading', { name: target.name, exact: true })).toBeVisible();
  });
}

async function openLibraryModel(page: Page): Promise<void> {
  const library = page.getByRole('region', { name: 'The models of the library' });
  await expect(library.getByText('1 model', { exact: true })).toBeVisible();
  await library.getByRole('button', { name: /^fern / }).press('Enter');
  await expect(page.getByRole('group', { name: 'fern details' })).toBeVisible();
}

async function checkFit(page: Page, mode: Mode, withStorage: boolean): Promise<void> {
  await openLibraryModel(page);
  await expect(page.getByRole('button', { name: `Pull to ${target.name}` })).toBeVisible();
  await expect(page.getByRole('button', { name: `Pull to ${peer.name}` })).toHaveCount(0);
  const compare = page.locator('details').filter({ hasText: 'Compare fit on this machine' });
  await compare.getByText('Compare fit on this machine').click();
  await expect(compare.getByRole('combobox')).toHaveCount(0);
  await expect(compare.getByText(target.name, { exact: true })).toBeVisible();
  await compare.getByLabel('Context tokens').fill('4096');
  await compare.getByRole('button', { name: 'Estimate' }).click();
  const estimate = withStorage
    ? compare.getByText('4,096 tokens', { exact: true })
    : compare.getByText('The hub has no hardware estimate for this machine.');
  await expect(estimate).toBeVisible();
  const sheet = page.getByRole('dialog', { name: model.name, exact: true });
  if (mode.width === 390) {
    await expect(sheet).toBeVisible();
    await expect(sheet).toHaveCSS('opacity', '1');
  }
  await compare.scrollIntoViewIfNeeded();
  await expect(estimate).toBeInViewport({ ratio: 1 });
  await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-fit.png` });
  if (mode.width === 390) {
    await page.keyboard.press('Escape');
    await expect(sheet).toBeHidden();
  }
}
