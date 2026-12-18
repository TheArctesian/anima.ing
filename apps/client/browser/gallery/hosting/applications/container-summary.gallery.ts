import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';

const MACHINE = '0190a000-0000-7000-8002-000000000002';
const CONTAINER = 'a'.repeat(64);
const PATH = `/hosting/machines/${MACHINE}/containers/${CONTAINER}`;
const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting/', import.meta.url));

async function inventory(page: Page): Promise<void> {
  const hub = await installSyntheticHub(page.context());
  await hub.signIn();
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: { deviceId?: string } };
    const operation = getOperationAST(parse(wire.query));
    switch (operation?.name?.value) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: [{ node: { id: MACHINE, name: 'atlas', status: 'UP', metricsSource: 'DAEMON', metricsStale: false,
            readings: null, ssh: { enabled: true } } }], pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        break;
      case 'Containers':
        expect(wire.variables.deviceId).toBe(MACHINE);
        await route.fulfill({ json: { data: { containers: [{
          id: CONTAINER, name: 'relay', image: 'example.invalid/relay:1', state: 'RUNNING', health: 'UNHEALTHY',
          actionsAvailable: false, managedApplicationId: null, status: 'Up (unhealthy)', ports: ['0.0.0.0:18080->8080/tcp'],
          createdAt: '2026-11-18T18:00:00Z', composeProject: null, composeService: null, composeProjectState: null,
          composeWorkingDir: null, composeFiles: [], composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
        }] } } });
        break;
      case 'ContainerInventorySummary':
        expect(wire.variables).toEqual({ deviceId: MACHINE });
        expect(wire.query).not.toMatch(/containerDetail|\b(?:command|mounts|processes|labels|environmentNames|restartCount|status)\b/u);
        await route.fulfill({ json: { data: { containers: [{
          containerId: CONTAINER, name: 'relay', image: 'example.invalid/relay:1',
          observedState: 'RUNNING', observedHealth: 'UNHEALTHY', ports: ['0.0.0.0:18080->8080/tcp'],
          createdAt: '2026-11-18T18:00:00Z', managedApplicationId: null,
        }] } } });
        break;
      case 'ContainerDetail': throw new Error('The inventory summary requested operator detail.');
      default: await route.fallback();
    }
  });
}

for (const mode of MODES.filter((each) => !each.dyslexic && (each.width === 1280 || each.width === 390))) {
  test.describe(`hosting-container-summary-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of Hosting are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('H79 an inventory row opens the exact container summary', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await inventory(page);
      await page.goto(`${HUB_ORIGIN}/hosting`);
      await page.getByRole('radio', { name: 'Containers', exact: true }).click();
      await page.getByRole('button', { name: 'relay on atlas', exact: true }).press('Enter');
      const link = page.getByRole('link', { name: 'relay', exact: true });
      await expect(link).toHaveAttribute('href', PATH);
      await link.click();
      await expect(page).toHaveURL(`${HUB_ORIGIN}${PATH}`);
      const view = page.getByRole('region', { name: 'Container inventory summary' });
      await expect(view.getByRole('heading', { name: 'relay', exact: true })).toBeVisible();
      await expect(view.getByText('Running', { exact: true })).toBeVisible();
      await expect(view.getByText('Unhealthy', { exact: true })).toBeVisible();
      await expect(view.getByText('0.0.0.0:18080->8080/tcp')).toBeVisible();
      await expect(view.getByText('Created', { exact: true })).toBeVisible();
      await view.getByText('Container references', { exact: true }).click();
      await expect(view.getByText(CONTAINER, { exact: true })).toBeVisible();
      expect(await view.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/container-inventory-summary.png` });
    });
  });
}
