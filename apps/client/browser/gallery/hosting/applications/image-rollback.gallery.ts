import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h91/', import.meta.url));
const DEVICE = '0190a000-0000-7000-8002-000000000084';
const APPLICATION = '0190a000-0000-7000-8006-000000000084';
const apply = { id: 'apply-updated', applicationId: APPLICATION, deviceId: DEVICE, state: 'done', reason: null, health: 'healthy' };
const receipt = { ...apply, id: 'rollback-kept-images', state: 'queued', health: null, dataNotRestored: null };
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 1440, theme: 'light', dyslexic: false, folder: 'desktop-light' },
];

async function installRollback(page: Page): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const requests: string[] = [];
  let reads = 0;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: unknown };
    switch (getOperationAST(parse(wire.query))?.name?.value) {
      case 'HostingApplyTargets':
        await route.fulfill({ json: { data: { applicationApplyTargets: [{ id: DEVICE, name: 'atlas' }] } } });
        break;
      case 'HostingQueueApply':
        await route.fulfill({ json: { data: { queueApplicationApply: apply } } });
        break;
      case 'HostingQueueBack':
        expect(wire.variables).toEqual({ applicationId: APPLICATION });
        requests.push('rollback');
        await route.fulfill({ json: { data: { queueApplicationBack: receipt } } });
        break;
      case 'HostingBackStatus':
        expect(wire.variables).toEqual({ id: receipt.id });
        requests.push('read');
        reads += 1;
        if (reads === 1) await route.fulfill({ json: { errors: [{ message: 'Unavailable.', extensions: { code: 'UNAVAILABLE' } }] } });
        else await route.fulfill({ json: { data: { applicationBack: { ...receipt, state: 'done', health: 'healthy', dataNotRestored: true } } } });
        break;
      default:
        await route.fallback();
    }
  });
  return requests;
}

for (const mode of MODES) {
  test(`H91 exact rollback review and receipt at ${mode.width}px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const requests = await installRollback(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    await page.getByRole('button', { name: 'Deploy Compose' }).click();
    const editor = page.getByRole('dialog', { name: 'Deploy Compose' });
    await editor.getByRole('textbox', { name: 'Compose file' }).fill('services:\n  web:\n    image: nginx:1.27\n');
    await editor.getByText('Update an existing application', { exact: true }).click();
    await editor.getByRole('textbox', { name: 'Application ID' }).fill(APPLICATION);
    await editor.getByRole('button', { name: 'Review deployment' }).click();
    await editor.getByRole('button', { name: 'Queue apply' }).click();
    const ids = editor.getByText('Application and device IDs', { exact: true });
    await ids.focus();
    await page.keyboard.press('Enter');
    await expect(editor.getByText(DEVICE, { exact: true })).toBeVisible();
    await ids.click();
    await editor.getByRole('button', { name: 'Go back to earlier images' }).click();
    const panel = editor.getByRole('region', { name: 'Earlier images' });
    await expect(panel.getByRole('heading', { name: 'Roll back images for this application?' })).toBeFocused();
    await expect(panel).toContainText('may be incompatible');
    await expect(panel.getByText(APPLICATION, { exact: true })).toBeVisible();
    await expect(panel.getByText(DEVICE, { exact: true })).toBeVisible();
    expect(await panel.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    expect(requests).toEqual([]);
    await expect(editor).toHaveCSS('opacity', '1');
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-review.png` });
    await panel.getByRole('button', { name: 'Queue image rollback' }).click();
    await expect(panel).toContainText(receipt.id);
    await panel.getByRole('button', { name: 'Read rollback status' }).click();
    await expect(panel.getByRole('alert')).toContainText('Read the same receipt again.');
    await panel.getByRole('button', { name: 'Read rollback status again' }).click();
    await expect(panel.getByRole('status')).toContainText('The application is healthy.');
    await expect(panel.getByRole('status')).toContainText('The data in its volumes was not brought back.');
    expect(requests).toEqual(['rollback', 'read', 'read']);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-receipt.png` });
  });
}
