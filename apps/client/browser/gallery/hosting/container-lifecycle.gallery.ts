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

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h81/', import.meta.url));
const ACTION_ID = '0190a000-0000-7000-8000-000000000022';
const TARGET = 'a'.repeat(64);
const DEVICE = inventory.readable.id;
const NAME = 'paper-web';
const modes: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

function container(afterAction: boolean) {
  return { id: TARGET, name: NAME, image: 'example.invalid/paper:1', state: 'RUNNING',
    status: afterAction ? 'Up 1 second (unhealthy)' : 'Up 3 hours (healthy)',
    health: afterAction ? 'UNHEALTHY' : 'HEALTHY', actionsAvailable: true,
    ports: [], createdAt: null, managedApplicationId: null, composeProject: null, composeService: null,
    composeProjectState: null, composeWorkingDir: null, composeFiles: [], composeAdopted: false,
    composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
  };
}

async function lifecycleHub(page: Page): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const trace: string[] = [];
  let finished = false;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    const operation = getOperationAST(parse(request.query));
    switch (operation?.name?.value) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: [{ node: { ...inventory.readable, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } }],
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        return;
      case 'Containers':
        expect(request.variables).toEqual({ deviceId: DEVICE });
        trace.push(finished ? 'health' : 'inventory');
        await route.fulfill({ json: { data: { containers: [container(finished)] } } });
        return;
      case 'HostingApplies':
        await route.fulfill({ json: { data: { applicationApplies: [] } } });
        return;
      case 'QueueContainerAction':
        expect(request.variables).toEqual({ input: { deviceId: DEVICE, containerId: TARGET, action: 'RESTART' } });
        trace.push('queue');
        await route.fulfill({ json: { data: { queueContainerAction: { id: ACTION_ID, state: 'queued', reason: null } } } });
        return;
      case 'ContainerActionStatus':
        expect(request.variables).toEqual({ id: ACTION_ID });
        trace.push('status');
        finished = true;
        await route.fulfill({ json: { data: { containerAction: { id: ACTION_ID, state: 'done', reason: null } } } });
        return;
      default:
        await route.fallback();
    }
  });
  return trace;
}

for (const mode of modes) {
  test(`H81 container lifecycle at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const trace = await lifecycleHub(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    await page.getByRole('radio', { name: 'Containers', exact: true }).click();
    const actions = page.getByRole('button', { name: `Actions for ${NAME}` });
    await expect(actions).toBeVisible();
    await actions.press('Enter');
    const dialog = page.getByRole('dialog', { name: `${NAME} on atlas` });
    await dialog.getByRole('combobox', { name: 'Action' }).selectOption('RESTART');
    await expect(dialog).toContainText('This can interrupt requests to the container.');
    await expect(dialog).toContainText(TARGET);
    await expect(dialog).toHaveCSS('opacity', '1');
    expect(trace).toEqual(['inventory']);
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-confirm.png` });

    await dialog.getByRole('button', { name: 'Queue restart' }).press('Enter');
    await expect(dialog.getByRole('status')).toContainText('Queued');
    await expect(dialog).toContainText(ACTION_ID);
    await expect(dialog.getByRole('region', { name: 'Current container health' })).toContainText('Unhealthy');
    await expect(dialog.getByRole('status')).toContainText('Completed');
    expect(trace).toEqual(['inventory', 'queue', 'status', 'health']);
    expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-result.png` });
  });
}
