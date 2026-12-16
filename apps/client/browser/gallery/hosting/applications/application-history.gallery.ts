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

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h158/', import.meta.url));
const actor = 'Alexandra Chen · Site Reliability Engineering';
const operations = [
  { id: 'retry', kind: 'UPDATE', state: 'RUNNING', queuedAt: '2026-12-15T13:22:00Z', endedAt: null, reason: null, actorName: 'Sam' },
  { id: 'back', kind: 'BACK', state: 'DONE', queuedAt: '2026-12-15T12:11:00Z', endedAt: '2026-12-15T12:12:00Z', reason: null, actorName: actor },
  { id: 'failed', kind: 'UPDATE', state: 'FAILED', queuedAt: '2026-12-15T12:03:00Z', endedAt: '2026-12-15T12:05:00Z', reason: 'limit_disk', actorName: 'Sam' },
  { id: 'install', kind: 'INSTALL', state: 'DONE', queuedAt: '2026-12-11T09:11:00Z', endedAt: '2026-12-11T09:12:00Z', reason: null, actorName: 'Alex' },
];

async function setup(page: Page): Promise<void> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: { applicationId?: string } };
    const operation = getOperationAST(parse(request.query))?.name?.value;
    switch (operation) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: [{ node: { ...inventory.readable, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } }],
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        return;
      case 'Containers':
        await route.fulfill({ json: { data: { containers: inventory.containers.filter((row) => row.managedApplicationId === inventory.managed).map((row) => ({
          ...row, image: 'example.invalid/mosaic:1', actionsAvailable: true, status: '', ports: [], createdAt: null,
          composeService: null, composeWorkingDir: null, composeFiles: [], composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
        })) } } });
        return;
      case 'HostingApplies':
        await route.fulfill({ json: { data: { applicationApplies: [] } } });
        return;
      case 'HostingApplicationWork':
        expect(request.variables.applicationId).toBe(inventory.managed);
        await route.fulfill({ json: { data: { applicationWork: { nodes: operations, pageInfo: { hasNextPage: false } } } } });
        return;
      default:
        await route.fallback();
    }
  });
}

for (const mode of [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1440, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'narrow-dark' },
] satisfies readonly Mode[]) {
  test(`H158 application history at ${mode.width}px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    await setup(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const application = page.locator(`tr.summary[data-selection-id="${inventory.managed}"]`);
    await application.getByRole('button', { name: 'mosaic on atlas', exact: true }).press('Enter');
    const history = page.getByRole('region', { name: 'Application history' });
    const rows = history.getByRole('listitem');
    await expect(rows).toHaveCount(4);
    await expect(rows.nth(0)).toContainText('Running');
    await expect(rows.nth(1)).toContainText('Back to earlier images');
    await expect(rows.nth(1)).toContainText(actor);
    await expect(rows.nth(2)).toContainText('limit_disk');
    await expect(rows.nth(3)).toContainText('Install');
    await page.evaluate(() => document.fonts.ready);
    await history.evaluate((panel) => { panel.scrollIntoView({ block: 'center' }); });
    expect(await history.evaluate((panel) => panel.scrollWidth <= panel.clientWidth)).toBe(true);
    const columns = await rows.locator('.state').evaluateAll((states) => states.map((state) => state.getBoundingClientRect().left));
    expect(new Set(columns).size).toBe(1);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-history.png` });
  });
}
