import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse, type OperationDefinitionNode } from 'graphql';
import inventory from '../../../../../crates/anima-cli/tests/it/containers/network_inventory.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h83/', import.meta.url));
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];
const TARGET = inventory.machines[0]?.id;

function isContainerMutation(operation: OperationDefinitionNode | null | undefined): boolean {
  return operation?.operation === 'mutation' && /Container|DockerPrune/.test(operation.name?.value ?? '');
}

async function attachObservations(page: Page): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const observed: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables?: { deviceId?: string } };
    const op = getOperationAST(parse(request.query));
    const name = op?.name?.value;
    if (isContainerMutation(op)) {
      observed.push('unexpected mutation');
      await route.abort();
      return;
    }
    switch (name) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: inventory.machines.map((machine) => ({ node: { ...machine, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } })),
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        break;
      case 'Containers':
        await route.fulfill({ json: { data: { containers: request.variables?.deviceId === TARGET ? inventory.containers : [] } } });
        break;
      case 'HostingApplies':
        await route.fulfill({ json: { data: { applicationApplies: [] } } });
        break;
      case 'ContainerImageUpdates':
      case 'ContainerNetworks':
        expect(request.variables).toEqual({ deviceId: TARGET });
        observed.push(name);
        await route.fulfill({ json: { data: name === 'ContainerNetworks'
          ? { containerNetworks: inventory.networks }
          : { containerImageUpdates: inventory.updates } } });
        break;
      case 'ContainerDetail':
      case 'ContainerLog':
        observed.push(name);
        await route.abort();
        break;
      default:
        await route.fallback();
    }
  });
  return observed;
}

for (const mode of MODES) {
  test(`H83 container observations at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    if (TARGET === undefined) throw new Error('The inventory needs a synthetic target machine.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const observed = await attachObservations(page);
    const isMachinePage = mode.width === 390;
    await page.goto(`${HUB_ORIGIN}/hosting${isMachinePage ? `/machines/${TARGET}` : ''}`);
    await page.getByRole('radio', { name: 'Containers', exact: true }).click();
    if (isMachinePage) await expect(page.getByRole('heading', { name: 'atlas', exact: true })).toBeVisible();
    else await page.getByRole('combobox', { name: 'Machine' }).selectOption(TARGET);
    expect(observed).toEqual([]);
    await page.getByRole('button', { name: 'Look for newer images' }).press('Enter');
    const table = page.getByRole('table', {
      name: isMachinePage ? 'The applications and the containers of each machine' : 'Containers across machines',
      exact: true,
    });
    await expect(table.getByRole('row', { name: /paper-web/ })).toContainText('Newer image');
    await expect(table.getByRole('row', { name: /paper-cache/ })).toContainText('Registry did not answer');
    await expect(table.getByRole('row', { name: /paper-worker/ })).toContainText('Up to date');
    // The compact fleet puts secondary controls in the selected container's inspector.
    if (mode.width === 320) {
      await table.getByRole('button', { name: 'paper-web on atlas', exact: true }).press('Enter');
      await expect(page.getByRole('table', { name: 'Details for paper-web on atlas' })).toBeVisible();
    }
    const networks = page.getByRole('button', { name: 'Ports and networks for paper-web', exact: true });
    await expect(networks).toBeVisible();
    await networks.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
    await expect(dialog).toContainText(`Container ID ${inventory.containers[0]?.id}`);
    await expect(dialog).toContainText('0.0.0.0:8080->80/tcp');
    await expect(dialog).toContainText('paper_front');
    await expect(dialog.getByText('paper_shadow')).toBeHidden();
    await expect(dialog).toHaveCSS('opacity', '1');
    expect(observed).toEqual(['ContainerImageUpdates', 'ContainerNetworks']);
    expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}.png` });
  });
}
