import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h88/', import.meta.url));
const APP = inventory.managed;
const DEVICE = inventory.readable.id;
const RECEIPT = '0190a000-0000-7000-8500-000000000088';
const ROUTE = '0190a000-0000-7000-8500-000000000089';
const CANARY = '/srv/private-impact-canary';
const phone: Mode = { width: 430, theme: 'light', dyslexic: false, folder: 'phone-light' };
const modes: readonly { mode: Mode; volumes: boolean; count: number | null; receipt: string }[] = [
  {
    mode: { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
    volumes: false, count: null, receipt: 'retain-data option for managed volumes',
  },
  {
    mode: { width: 1600, theme: 'light', dyslexic: false, folder: 'desktop-light' },
    volumes: true, count: 0, receipt: 'reported a volume count of 0',
  },
  {
    mode: { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
    volumes: true, count: null, receipt: 'The machine returned no volume count.',
  },
  { mode: phone, volumes: true, count: 1, receipt: 'reported a volume count of 1' },
  {
    mode: { ...phone, folder: 'phone-light-unavailable' },
    volumes: true, count: null, receipt: 'The machine returned no volume count.',
  },
];

function containers() {
  return inventory.containers.filter((member) => member.managedApplicationId === APP).map((member) => ({
    ...member,
    name: member.name.replace('mosaic', 'tracks'),
    image: member.name.endsWith('db') ? 'postgres:17' : 'registry.example.test/tracks:1',
    composeProject: 'tracks', actionsAvailable: true, status: '', ports: [], createdAt: null,
    composeService: null, composeWorkingDir: CANARY, composeFiles: [],
    composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
  }));
}

async function prepare(page: Page, mode: Mode, volumes: boolean, count: number | null): Promise<string[]> {
  await page.context().addInitScript((settings) => {
    for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
  }, storedSettings(mode));
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context());
  const calls: string[] = [];
  await onOperations(page, ['HostingMachines'], (route) => route.fulfill({ json: { data: { devices: {
    edges: [{ node: { ...inventory.readable, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } }],
    pageInfo: { hasNextPage: false, endCursor: null },
  } } } }));
  await onOperations(page, ['Containers'], (route) => route.fulfill({ json: { data: { containers: containers() } } }));
  await onOperations(page, ['HostingApplies'], (route) => route.fulfill({ json: { data: { applicationApplies: [] } } }));
  await onOperations(page, ['HostingRemovalMembers'], (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    expect(query).not.toMatch(/composeWorkingDir|source|environment|mount/u);
    expect(variables).toEqual({ deviceId: DEVICE });
    calls.push('members');
    return route.fulfill({ json: { data: { containers: containers() } } });
  });
  await onOperations(page, ['HostingRemovalRoutes'], (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    expect(query).not.toMatch(/proofRecordValue|redirectTo/u);
    expect(variables).toEqual({ applicationId: APP });
    calls.push('routes');
    return route.fulfill({ json: { data: { applicationRoutes: [
      { id: ROUTE, name: 'tracks.example.test', applicationId: APP, deviceId: DEVICE, proofRecordValue: CANARY },
    ] } } });
  });
  await onOperations(page, ['ContainerStorageRead'], () => { throw new Error('The plan must not infer ownership from Docker consumer names.'); });
  await prepareReceipt(page, calls, volumes, count);
  await hub.signIn();
  return calls;
}

async function prepareReceipt(page: Page, calls: string[], volumes: boolean, count: number | null): Promise<void> {
  const receipt = { id: RECEIPT, applicationId: APP, deviceId: DEVICE, reason: null, volumes, images: false };
  await onOperations(page, ['HostingQueueRemoval'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    expect(variables).toEqual({ input: { applicationId: APP, volumes, images: false } });
    calls.push('queue');
    return route.fulfill({ json: { data: { queueApplicationRemove: { ...receipt, state: 'queued', removed: null } } } });
  });
  await onOperations(page, ['HostingRemovalStatus'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    expect(variables).toEqual({ id: RECEIPT });
    const retry = calls.includes('status');
    calls.push('status');
    return route.fulfill({ json: { data: { applicationRemove: retry
      ? { ...receipt, state: 'done', removed: { containers: { count: 2 }, networks: { count: 1 }, volumes: count === null ? null : { count }, images: null } }
      : null,
    } } });
  });
}

for (const { mode, volumes, count, receipt } of modes) {
  test(`H88 / H107 removal impact and receipt at ${mode.width}px (${mode.folder})`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    const calls = await prepare(page, mode, volumes, count);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const row = page.locator(`tr.summary[data-selection-id="${APP}"]`);
    const name = `Details for tracks on ${inventory.readable.name}`;
    await row.getByRole('button', { name: `tracks on ${inventory.readable.name}`, exact: true }).press('Enter');
    await page.getByRole('table', { name, exact: true }).getByRole('button', { name: 'Remove tracks' }).press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Remove tracks' });
    await expect(dialog).toContainText('tracks.example.test');
    await expect(dialog).toContainText(ROUTE);
    await expect(dialog).toContainText('including any stored Compose revision');
    await expect(dialog).toContainText('Exact purge ownership is unknown');
    await expect(dialog).toContainText('The Hub resolves the current machine when submission starts.');
    await expect(dialog).not.toContainText(CANARY);
    const volumeOption = dialog.getByRole('checkbox', { name: /also delete/i });
    await expect(volumeOption).not.toBeChecked();
    await expect(dialog.getByRole('checkbox', { name: /also remove its images/i })).not.toBeChecked();
    const remove = dialog.getByRole('button', { name: 'Remove tracks', exact: true });
    await expect(remove).toHaveAttribute('aria-disabled', 'true');
    expect(calls).toEqual(['members', 'routes']);
    expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await expect(dialog).toHaveCSS('opacity', '1');
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-plan.png` });

    if (volumes) await volumeOption.check();
    await dialog.getByRole('textbox', { name: 'Type tracks to remove it' }).fill('tracks');
    await remove.press('Enter');
    await expect(dialog.getByRole('status')).toContainText('Queued');
    await expect(dialog.getByRole('alert')).toContainText('The latest state of this receipt is unavailable.');
    await dialog.getByRole('button', { name: 'Check again' }).press('Enter');
    await expect(dialog.getByRole('status')).toContainText('Removed 2 containers, 1 network.');
    await expect(dialog).toContainText(receipt);
    await expect(dialog).toContainText(RECEIPT);
    await expect(dialog).toContainText(DEVICE);
    const heading = !volumes ? 'Retention requested' : count === null ? 'Volume count unavailable' : 'Reported volume count';
    await expect(dialog.getByRole('heading', { name: heading })).toBeVisible();
    expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    expect(calls).toEqual(['members', 'routes', 'queue', 'status', 'status']);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-receipt.png` });
  });
}
