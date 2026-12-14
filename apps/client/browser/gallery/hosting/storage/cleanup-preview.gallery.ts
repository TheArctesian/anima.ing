import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { loadFixtures } from '../../../synthetic/fixtures';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting-cleanup/', import.meta.url));
const RECEIPT = '0190a000-0000-7000-8000-000000000106';

async function cleanupFixture(page: Page, deviceId: string) {
  let storageRead = false;
  let submissions = 0;
  const checked: string[] = [];
  const chosen = ['CONTAINERS', 'IMAGES'];
  const receipt = () => ({ id: RECEIPT, deviceId, state: 'queued', reason: null, what: chosen, removed: null });
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: { deviceId?: string; id?: string; input?: unknown } };
    switch (getOperationAST(parse(wire.query))?.name?.value) {
      case 'ContainerStorage':
        expect(wire.variables.deviceId).toBe(deviceId);
        storageRead = true;
        await route.fallback();
        break;
      case 'HostingQueuePrune':
        submissions += 1;
        expect(storageRead).toBe(true);
        expect(wire.variables.input).toEqual({ deviceId, what: chosen });
        await route.fulfill({ json: { data: { queueDockerPrune: receipt() } } });
        break;
      case 'HostingPruneStatus':
        checked.push(wire.variables.id ?? '');
        expect(wire.variables.id).toBe(RECEIPT);
        if (checked.length === 1) {
          await route.fulfill({ json: { errors: [{ message: 'The Hub could not read the cleanup status.', extensions: { code: 'UNAVAILABLE' } }] } });
        } else {
          await route.fulfill({ json: { data: { dockerPrune: {
            ...receipt(), state: 'done', removed: { containers: { count: 2 }, images: { count: 0 }, networks: null },
          } } } });
        }
        break;
      default:
        await route.fallback();
    }
  });
  return { checked, submissions: () => submissions };
}

for (const mode of MODES.filter((each) => !each.dyslexic)) {
  test.describe(`h106-cleanup-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Hosting gallery is opt-in.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('operator preview and exact status retry', async ({ page }) => {
      await page.context().addInitScript((stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const deviceId = loadFixtures().devices.find((device) => device.name === 'gpu-box')?.id;
      if (typeof deviceId !== 'string') throw new Error('The cleanup fixture needs gpu-box.');
      const hub = await installSyntheticHub(page.context(), {
        fixtures: (loaded) => ({
          ...loaded,
          devices: loaded.devices.map((device) => device.id === deviceId
            ? { ...device, ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } } }
            : device),
        }),
      });
      await hub.signIn();
      const observed = await cleanupFixture(page, deviceId);
      await page.goto(`${HUB_ORIGIN}/hosting/machines`);
      const open = page.getByRole('button', { name: 'Clean up gpu-box' });
      await expect(open).toBeVisible();
      await open.click();
      const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
      await expect(dialog.getByText('Estimates apply to the Docker engine as a whole.')).toBeVisible();
      await expect(dialog.getByText('Docker estimate 13.6MB (1%)')).toBeVisible();
      await expect(dialog.getByRole('checkbox', { name: /^Volumes/ })).toHaveCount(0);
      await dialog.getByRole('checkbox', { name: /Unused networks/ }).uncheck();
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/preview.png`, animations: 'disabled' });
      expect(observed.submissions()).toBe(0);

      await dialog.getByRole('button', { name: 'Clean up', exact: true }).click();
      const retry = dialog.getByRole('button', { name: 'Retry status' });
      await expect(retry).toBeVisible();
      await expect(dialog.getByRole('status')).toContainText('Last observed');
      await expect(dialog.getByText(RECEIPT)).toBeVisible();
      await page.screenshot({ path: `${FOLDER}${mode.folder}/receipt-retry.png`, animations: 'disabled' });
      await retry.click();
      await expect(dialog.getByText('2 containers removed')).toBeVisible();
      await expect(dialog.getByText('0 images removed')).toBeVisible();
      expect(observed.checked).toEqual([RECEIPT, RECEIPT]);
      expect(observed.submissions()).toBe(1);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/receipt-done.png`, animations: 'disabled' });
    });
  });
}
