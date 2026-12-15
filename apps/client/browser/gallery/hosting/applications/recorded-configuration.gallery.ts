import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h89/', import.meta.url));
const TARGET = { applicationId: inventory.managed, deviceId: inventory.readable.id };
const VERSION = '0190a000-0000-7000-8005-000000000089';
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

function record() {
  return {
    ...TARGET, state: 'RECORDED', recorded: {
      version: VERSION, recordedAt: '2026-12-11T18:00:00Z', services: [
        { service: 'api', restartPolicy: { mode: 'UNLESS_STOPPED', failureLimit: null } },
        { service: 'jobs', restartPolicy: { mode: 'ON_FAILURE', failureLimit: '0' } },
        { service: 'migrations', restartPolicy: null },
        { service: 'worker', restartPolicy: { mode: 'ON_FAILURE', failureLimit: '3' } },
      ],
    },
  };
}

async function seed(page: Page): Promise<{ reads: unknown[]; mutations: string[] }> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const reads: unknown[] = [];
  const mutations: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    const operation = getOperationAST(parse(query));
    const name = operation?.name?.value ?? 'Unknown';
    if (operation?.operation === 'mutation') mutations.push(name);
    switch (name) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: [{ node: { ...inventory.readable, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } }],
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        break;
      case 'Containers':
        await route.fulfill({ json: { data: { containers: inventory.containers.map((member) => ({
          ...member, image: 'registry.example.test/mosaic:1', actionsAvailable: true, status: '', ports: [], createdAt: null,
          composeService: null, composeWorkingDir: null, composeFiles: [],
          composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
        })) } } });
        break;
      case 'HostingApplies':
        await route.fulfill({ json: { data: { applicationApplies: [] } } });
        break;
      case 'HostingApplicationWork':
        await route.fulfill({ json: { data: { applicationWork: { nodes: [], pageInfo: { hasNextPage: false } } } } });
        break;
      case 'HostingRecordedApplicationSource':
        await route.fulfill({ json: { data: { applicationSource: null } } });
        break;
      case 'HostingApplicationConfiguration': {
        expect(operation?.selectionSet.selections.map((selection) => selection.kind === 'Field' && selection.name.value)).toEqual(['managedApplicationConfig']);
        reads.push(variables);
        const configuration = [record(), record(), { ...TARGET, state: 'RECONCILING', recorded: null }, null][reads.length - 1];
        await route.fulfill({ json: { data: { managedApplicationConfig: configuration } } });
        break;
      }
      default:
        await route.fallback();
    }
  });
  return { reads, mutations };
}

async function checkRestartDetails(panel: Locator) {
  const exit = panel.getByRole('region', { name: 'Container exit' });
  await expect(exit).toContainText('Policies vary by service');
  await expect(exit).toContainText('On failure (up to 3 retries)');
  await expect(exit).toContainText('Restart unless stopped');
  const health = panel.getByRole('region', { name: 'Health checks' });
  await expect(health).toContainText('A failed health check alone does not trigger a restart.');
  await expect(health).toContainText('15 minutes');
  await expect(health).toContainText('informational only');
  await expect(health).toContainText('does not automatically roll back the app or move it');
  return { exit, health };
}

for (const mode of MODES) {
  test(`H89 H140 shows only the selected configuration at ${mode.width}px ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const { reads, mutations } = await seed(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const managed = page.locator(`tr.summary[data-selection-id="${inventory.managed}"]`).getByRole('button', { name: `mosaic on ${inventory.readable.name}`, exact: true });
    await managed.click();
    const panel = page.getByRole('region', { name: 'Recorded configuration' });
    await expect(panel.getByRole('button', { name: 'Read configuration', exact: true })).toBeVisible();
    expect(reads).toEqual([]);
    await panel.getByRole('button', { name: 'Read configuration', exact: true }).click();
    await expect(panel).toContainText(VERSION);
    const { exit, health } = await checkRestartDetails(panel);
    expect(reads).toEqual([TARGET]);
    await expect(panel).toContainText('On failure (no retry limit)');
    await expect(panel).not.toContainText('0 retries');
    await expect(panel).toContainText('No declaration');
    await expect(panel.locator('time')).toHaveAttribute('datetime', '2026-12-11T18:00:00Z');
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    await panel.evaluate((element) => { element.scrollIntoView({ block: 'center' }); });
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-configuration.png` });
    await panel.getByRole('button', { name: 'Compare a restart policy' }).click();
    const service = panel.getByRole('combobox', { name: 'Service', exact: true });
    await expect(service).toBeFocused();
    await service.selectOption('worker');
    await panel.getByRole('combobox', { name: 'Proposed restart' }).selectOption('ON_FAILURE');
    await panel.getByLabel('Retry limit').fill('8');
    const compare = panel.getByRole('button', { name: 'Compare', exact: true });
    await compare.focus();
    await page.keyboard.press('Enter');
    await expect(panel.getByRole('status')).toContainText('worker · Different');
    await expect(panel.getByRole('status')).toContainText('On failure (8 retries)');
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await panel.evaluate((element) => {
      element.scrollIntoView({ block: 'center' });
      if (window.innerWidth < 500) window.scrollBy(0, 130);
    });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-comparison.png` });
    await panel.getByRole('button', { name: 'Discard draft' }).click();
    await expect(panel.getByRole('button', { name: 'Compare a restart policy' })).toBeFocused();
    await expect(service).toHaveCount(0);
    const again = panel.getByRole('button', { name: 'Read configuration again' });
    await again.click();
    await expect(panel).toContainText('Installation is being reconciled');
    await expect(panel).not.toContainText(VERSION);
    await expect(exit).toHaveCount(0);
    await expect(health).toHaveCount(0);
    await again.click();
    await expect(panel).toContainText('no verified configuration');
    expect(reads).toEqual([TARGET, TARGET, TARGET, TARGET]);
    expect(mutations).toEqual([]);
  });
}
