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

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h87/', import.meta.url));
const QUEUED = 'a12d533d5369ed019a41d76ccf0a003f231a4c14';
const PENDING = 'b34e733d5369ed019a41d76ccf0a003f231a4c16';
const APPLIED = '8bcc6f2eec84f4e9864cb3cb2ba57ecd23ee4817';
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function injectSource(page: Page): Promise<{ observed: unknown[]; applied: unknown[]; mutations: string[] }> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();

  const observed: unknown[] = [];
  const applied: unknown[] = [];
  const mutations: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: { applicationId?: string } };
    const operation = getOperationAST(parse(request.query));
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
          ...member, image: 'registry.example.test/mosaic:1', actionsAvailable: true, status: '', ports: [],
          createdAt: null, composeService: null, composeWorkingDir: null, composeFiles: [],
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
        observed.push(request.variables);
        await route.fulfill({ json: { data: { applicationSource: {
          applicationId: inventory.managed, repository: '0190a000-0000-7000-8005-000000000087',
          path: 'deploy/production/compose.yaml', branch: 'stable', commit: QUEUED, follow: 'AUTO',
          pending: PENDING, held: 'NEW_VARIABLE', checkedAt: '2026-12-11T18:00:00Z', problem: 'The repository could not be read.',
        } } } });
        break;
      case 'HostingAppliedRepositorySource':
        applied.push(request.variables);
        await route.fulfill({ json: { data: { applicationAppliedSource: applied.length === 2
          ? null
          : { commit: applied.length === 1 ? APPLIED : QUEUED, settledAt: '2026-12-11T17:40:00Z' } } } });
        break;
      default:
        await route.fallback();
    }
  });
  return { observed, applied, mutations };
}

for (const mode of MODES) {
  test(`H87 expands the recorded source for one managed application at ${mode.width}px ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const { observed, applied, mutations } = await injectSource(page);

    await page.goto(`${HUB_ORIGIN}/hosting`);
    const menu = page.locator(`tr.summary[data-selection-id="${inventory.managed}"]`).getByRole('button', { name: `mosaic on ${inventory.readable.name}`, exact: true });
    await expect(menu).toBeVisible();
    expect(observed).toEqual([]);
    expect(applied).toEqual([]);
    await menu.click();
    const panel = page.getByRole('region', { name: 'Repository source' });
    await expect(panel).toContainText('Last queued commit');
    await expect(panel).toContainText('Last observed pending commit');
    await expect(panel).toContainText('New environment variable reference');
    await expect(panel).toContainText(QUEUED);
    await expect(panel).toContainText(PENDING);
    await expect(panel).toContainText('The repository could not be read.');
    expect(observed).toEqual([{ applicationId: inventory.managed }]);
    const evidence = page.getByRole('region', { name: 'Applied repository evidence' });
    await expect(evidence).toContainText(APPLIED);
    await expect(evidence).toContainText('Settled at');
    await expect(evidence).not.toContainText(QUEUED);
    await expect(evidence).not.toContainText(PENDING);
    expect(await panel.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    const target = { applicationId: inventory.managed, deviceId: inventory.readable.id };
    expect(applied).toEqual([target]);
    expect(mutations).toEqual([]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    await evidence.evaluate((region) => { region.scrollIntoView({ block: 'center' }); });
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-source.png` });
    const refresh = panel.getByRole('button', { name: 'Read source again' });
    await refresh.click();
    await expect(evidence).toContainText('Unavailable');
    await expect(evidence.locator('time')).toHaveCount(0);
    expect(applied).toEqual([target, target]);
    expect(mutations).toEqual([]);
    if (mode.width === 390) {
      await evidence.evaluate((region) => { region.scrollIntoView({ block: 'center' }); });
      await page.screenshot({ path: `${FOLDER}${mode.folder}-unavailable.png` });
    }
    await refresh.click();
    await expect(evidence).toContainText(QUEUED);
    await expect(evidence).not.toContainText(APPLIED);
    await expect(evidence.locator('time')).toHaveCount(1);
    expect(applied).toEqual([target, target, target]);
    expect(observed).toEqual([target, target, target].map(({ applicationId }) => ({ applicationId })));
    expect(mutations).toEqual([]);
  });
}
