import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import scenario from '../../../../../../crates/anima-cli/tests/it/hosting/readiness.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h68/', import.meta.url));
const SETUP_FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h69/', import.meta.url));
const modes: readonly Mode[] = [
  { width: 1920, theme: 'light', dyslexic: false, folder: 'wide-light' },
  { width: 1024, theme: 'light', dyslexic: false, folder: 'compact-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

const machines = scenario.machines.map(({ device }) => ({ ...device, readings: device.name === 'atlas'
  ? { at: scenario.receivedAt, cpuPercent: 34, memoryPercent: 61, diskPercent: 48, vramPercent: null, vramGpu: null } : null }));
const targets = scenario.machines.filter((machine) => machine.composeAdvertisement).map(({ device }) => ({ id: device.id, name: device.name }));
const capabilities = scenario.machines.filter((machine) => machine.tools !== null).map(({ device, inventoryOs, tools }) => ({
  device: { id: device.id }, foundAt: scenario.receivedAt, os: inventoryOs, tools,
}));

function data(value: object): object { return { data: value }; }

function containers(id: string | undefined): object {
  const probe = scenario.machines.find(({ device }) => device.id === id)?.docker;
  if (probe?.state === 'unavailable') return { data: null, errors: [{ message: probe.reason, extensions: { code: probe.code } }] };
  if (probe?.state !== 'observed') throw new Error(`Unexpected synthetic Docker probe ${String(id)}`);
  const rows = Array.from({ length: probe.value ?? 0 }, (_, index) => ({
    id: String(index).padStart(64, 'a'), name: 'paper-web', image: 'example.invalid/paper:1',
    state: 'RUNNING', status: 'Up 2 hours', health: 'HEALTHY', ports: [], createdAt: null,
    actionsAvailable: false, managedApplicationId: null, composeProject: null, composeService: null,
    composeProjectState: null, composeWorkingDir: null, composeFiles: [], composeAdopted: false,
    composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
  }));
  return data({ containers: rows });
}

const responses: Readonly<Record<string, object>> = {
  HostingApplyTargets: data({ applicationApplyTargets: targets }),
  HostingMachineTools: data({ capabilities }),
  ContainerStorage: data({ containerStorage: { images: [], volumes: [], usage: [] } }),
  HostingApplies: data({ applicationApplies: [] }),
  HostingModelCopies: data({ modelCopies: [] }),
  ApplicationRoutes: data({ applicationRoutes: [], devices: { edges: [] } }),
};

function history(id?: string): object {
  if (id === undefined || id !== machines[0]?.id) return data({ device: null });
  const points = Array.from({ length: 60 }, (_, index) => {
    const value = 34 + Math.floor(Math.sin(index / 5) * 10);
    return { at: new Date(Date.now() - (59 - index) * 60_000).toISOString(), value, min: value, max: value };
  });
  return data({ device: { id, metricsSource: 'DAEMON',
    storage: { drives: [] }, readings: null, gpus: [], batteries: [],
    metrics: [{ kind: 'CPU_PERCENT', label: '', gpuIndex: null, points }] } });
}

async function attach(page: Page, fleet = machines): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const reads: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables?: { id?: string; deviceId?: string; diagnose?: boolean } };
    const op = getOperationAST(parse(request.query));
    const name = op?.name?.value ?? '';
    const response = responses[name];
    if (response !== undefined) {
      await route.fulfill({ json: response });
      return;
    }
    switch (name) {
      case 'DeviceMetrics':
        await route.fulfill({ json: history(request.variables?.id) });
        return;
      case 'HostingDaemonVersion':
        await route.fulfill({ json: data({ device: fleet.find((device) => device.id === request.variables?.id) ?? null }) });
        return;
      case 'HostingMachines': {
        // The sidebar asks only for ordinary inventory. Setup fields require the separate diagnostic selection.
        const edges = fleet.map(({ id, name, status, os, metricsSource, metricsStale, readings, work, ssh }) => {
          const setup = request.variables?.diagnose === true ? { work, ssh } : { ssh: { enabled: ssh.enabled } };
          return { node: { id, name, status, os, host: `${name}.example.invalid`, metricsSource, metricsStale, readings, ...setup } };
        });
        await route.fulfill({ json: data({ devices: { edges, pageInfo: { hasNextPage: false, endCursor: null } } }) });
        return;
      }
      case 'Containers':
        reads.push(request.variables?.deviceId ?? 'unknown');
        await route.fulfill({ json: containers(request.variables?.deviceId) });
        return;
      default:
        expect(op?.operation).not.toBe('mutation');
        await route.fallback();
    }
  });
  return reads;
}

async function captureVersion(setup: Locator, mode: Mode): Promise<void> {
  const version = setup.locator('div').filter({ has: setup.page().getByText('Daemon version at last check') });
  await expect(version.locator('dd').first()).toHaveText('This machine reports metrics over SSH.');
  await expect(version.locator('code')).toHaveText('NON_DAEMON_SOURCE');
  await version.evaluate((node) => node.scrollIntoView({ block: 'center' }));
  await expect(version).toBeInViewport({ ratio: 1 });
  await version.screenshot({ animations: 'disabled', path: `${SETUP_FOLDER}${mode.folder}-version.png` });
}

async function verifyOlderHub(page: Page): Promise<void> {
  let rejected = false;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string };
    if (rejected || !request.query.includes('HostingDaemonVersion')) return route.fallback();
    rejected = true;
    await route.fulfill({ json: { errors: [{ message: 'Cannot query field "daemonVersion" on type "Device".' }] } });
  });
  const panel = page.getByRole('region', { name: 'Hosting readiness' });
  await panel.getByRole('button', { name: 'Refresh readiness' }).press('Enter');
  await expect(panel).toContainText('Daemon version unavailable.');
  await expect(panel).not.toContainText('1.2.3-rc.1');
  await expect(panel).toContainText('Recently advertised');
  await expect(panel).toContainText('Docker was not read');
}

for (const mode of modes) {
  test(`H68 readiness observations at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const reads = await attach(page);
    await page.goto(`${HUB_ORIGIN}/hosting/machines`);
    const fleet = page.locator('dl[aria-label="Hosting readiness"]');
    await expect(fleet.locator('dd')).toHaveText(['7 of 7', '2', '3']);
    const machine = scenario.machines.find(({ device }) => device.name === 'elm');
    if (machine === undefined) throw new Error('The synthetic scene needs elm.');
    // H226: gum has a credential and no accepted host key, so its Docker is not read either.
    expect(reads.toSorted()).toEqual(machines.filter(({ ssh }) => ssh.enabled && ssh.credentialStored && ssh.hostKey !== null).map((device) => device.id).toSorted());
    mkdirSync(FOLDER, { recursive: true });
    await page.evaluate(() => document.fonts.ready);
    const atlas = page.getByRole('row').filter({ has: page.getByRole('link', { name: 'atlas', exact: true }) });
    const atlasReadiness = atlas.getByText('Docker readable');
    await expect(atlas.locator('time')).toHaveAttribute('datetime', scenario.receivedAt);
    const visibleCells = [atlasReadiness, atlas.locator('time')];
    const inventory = page.getByRole('region', { name: 'Machine inventory' });
    expect(await inventory.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    if (mode.width >= 1280) {
      visibleCells.push(page.getByRole('columnheader', { name: 'Volumes', exact: true }), atlas.getByRole('cell').nth(5));
    }
    for (const visible of visibleCells) {
      const clipped = await visible.evaluate((node) => {
        const tablePanel = node.closest('.fleet');
        return tablePanel === null ? Infinity : node.getBoundingClientRect().right - tablePanel.getBoundingClientRect().right;
      });
      expect(clipped, `Fleet item ${await visible.innerText()} overflows by ${clipped} px`).toBeLessThanOrEqual(0);
    }
    await page.screenshot({ scale: 'css', animations: 'disabled', path: `${FOLDER}${mode.folder}-fleet.png` });

    reads.length = 0;
    await page.getByRole('link', { name: machine.device.name, exact: true }).press('Enter');
    const detail = page.getByRole('region', { name: 'Hosting readiness' });
    await expect(detail).toContainText('Docker was not read: docker did not succeed on the device.');
    await expect(detail).toContainText('Recently advertised');
    await expect(detail).toContainText('Hold until');
    await expect(detail).toContainText('1.2.3-rc.1');
    await expect(detail).toContainText('docker · EXITED');
    expect(reads).toEqual([machine.device.id]);
    expect(await detail.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.screenshot({ scale: 'css', animations: 'disabled', path: `${FOLDER}${mode.folder}-detail.png` });

    await verifyOlderHub(page);
    const cedar = scenario.machines.find(({ device }) => device.name === 'cedar');
    if (cedar === undefined) throw new Error('The synthetic scene needs cedar.');
    reads.length = 0;
    await page.goto(`${HUB_ORIGIN}/hosting/machines/${cedar.device.id}`);
    const setup = page.getByRole('region', { name: 'Hosting readiness' });
    await expect(setup.getByRole('link', { name: 'Open SSH settings' })).toHaveAttribute('href', `/devices/${cedar.device.id}?tab=settings&section=ssh`);
    await expect(setup).toContainText('Machine owner');
    await expect(setup).toContainText('NON_DAEMON_SOURCE');
    await expect(setup).toContainText('Anima holds no SSH credential for this device.');
    expect(reads).toEqual([]);
    mkdirSync(SETUP_FOLDER, { recursive: true });
    await captureVersion(setup, mode);
    await setup.screenshot({ animations: 'disabled', path: `${SETUP_FOLDER}${mode.folder}-setup.png` });
  });
}

for (const mode of modes) {
  test(`H66 machine identity at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const pair = machines.slice(0, 2).map((device, index) => ({ ...device, name: index === 0 ? 'Atlas' : 'atlas' }));
    const selected = pair.at(1);
    if (selected === undefined) throw new Error('Two machines are required.');
    await attach(page, pair);
    await page.goto(`${HUB_ORIGIN}/hosting/machines`);
    const table = page.getByRole('table', { name: 'Machines and Hosting readiness' });
    await expect(table.locator('tbody code')).toHaveCount(2);
    await page.evaluate(() => document.fonts.ready);
    const folder = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h66/', import.meta.url));
    mkdirSync(folder, { recursive: true });
    if (mode.width < 768) {
      const inventory = page.getByRole('region', { name: 'Machine inventory' });
      await inventory.scrollIntoViewIfNeeded();
      expect(await inventory.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      await expect(table.locator('tbody tr').first().getByRole('button', { name: /Clean up/u })).toBeVisible();
      await expect(table.locator('tbody tr').first().locator('.count')).toHaveCount(3);
    }
    await page.screenshot({ animations: 'disabled', path: `${folder}${mode.folder}-fleet.png` });
    await page.getByRole('searchbox', { name: 'Find by name or ID' }).fill(selected.id.toUpperCase());
    await expect(table.locator('tbody tr')).toHaveCount(1);
    await table.getByRole('link', { name: `atlas ${selected.id}` }).click();
    await expect(page.locator('header.head code')).toHaveText(selected.id);
    await expect(page.getByRole('link', { name: 'Device page' })).toHaveAttribute('href', `/devices/${selected.id}`);
    expect(await page.locator('header.head').evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.screenshot({ animations: 'disabled', path: `${folder}${mode.folder}-detail.png` });
  });
}

for (const mode of modes) {
  test(`H162 machine inspector at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    await attach(page);
    await page.goto(`${HUB_ORIGIN}/hosting/machines`);
    const inspect = page.getByRole('button', { name: 'Inspect atlas', exact: true });
    await inspect.press('Enter');
    await expect(page.getByText('CPU history', { exact: true })).toBeVisible();
    await expect(page.getByText(/Last sample/u)).toBeVisible();
    const full = page.getByRole('button', { name: 'Full details' });
    await expect(full).toBeVisible();
    const folder = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h162/', import.meta.url));
    mkdirSync(folder, { recursive: true });
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ scale: 'css', animations: 'disabled', path: `${folder}${mode.folder}-inspector.png` });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    const inventory = page.getByRole('region', { name: 'Machine inventory' });
    if (await inventory.isVisible()) {
      expect(await inventory.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    }
    const close = page.getByRole('button', { name: /^Close(?: inspector)?$/u });
    await expect(close).toBeVisible();
    await close.press('Enter');
    await expect(inspect).toBeFocused();
    await inspect.press('Enter');
    await full.press('Enter');
    await expect(page.getByRole('heading', { name: 'Hardware', exact: true })).toBeVisible();
    await expect(page.getByText('atlas.example.invalid', { exact: true })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Resource metrics' })).toBeVisible();
    await page.screenshot({ scale: 'css', animations: 'disabled', path: `${folder}${mode.folder}-detail.png` });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}
