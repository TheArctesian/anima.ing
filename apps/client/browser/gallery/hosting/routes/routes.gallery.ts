import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h108/', import.meta.url));
const REMOVAL = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h113/', import.meta.url));
const MODES: readonly Mode[] = [
  { width: 1512, theme: 'dark', dyslexic: false, folder: 'wide-dark' },
  { width: 1512, theme: 'light', dyslexic: false, folder: 'wide-light' },
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function injectInventory(page: Page, supplied = inventory.routes, removeId?: string): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const mutations: string[] = [];
  let rows = supplied;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables?: { id?: string } };
    const operation = getOperationAST(parse(request.query));
    if (operation?.operation === 'mutation') mutations.push(operation.name?.value ?? 'Unknown mutation');
    if (operation?.name?.value === 'RemoveApplicationRoute' && removeId !== undefined) {
      expect(request.variables?.id).toBe(removeId);
      rows = rows.filter((each) => each.id !== removeId);
      await route.fulfill({ json: { data: { removeApplicationRoute: removeId } } });
      return;
    }
    if (operation?.name?.value !== 'ApplicationRoutes') {
      await route.fallback();
      return;
    }
    await route.fulfill({ json: { data: {
      applicationRoutes: rows,
      devices: { edges: [{ node: inventory.device }] },
    } } });
  });
  return mutations;
}

async function hostingScreen(page: Page, mode: Mode): Promise<void> {
  await page.setViewportSize({ width: mode.width, height: HEIGHT });
  await page.emulateMedia({ colorScheme: mode.theme });
  await page.clock.setFixedTime(new Date(inventory.now));
  await page.context().addInitScript((settings) => {
    for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
  }, storedSettings(mode));
  await installDesktopShell(page.context(), EVERY_STATE);
}

for (const mode of MODES) {
  test(`H108 Routes certificates and detail at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await hostingScreen(page, mode);
    const mutations = await injectInventory(page);
    await page.goto(`${HUB_ORIGIN}/hosting/routes`);
    await expect(page.getByText('photos.example.test', { exact: true })).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}-inventory.png` });
    await page.getByRole('radio', { name: 'Certificates', exact: true }).click();
    const expired = page.getByRole('list', { name: 'Expired certificates' });
    const lost = expired.getByRole('button', { name: /photos\.example\.test/ });
    await expect(lost).toContainText('Name lost');
    await expect(lost).toContainText('Certificate ended');
    await expect(page.getByRole('list', { name: 'Not issued certificates' })).toContainText('go.example.test');
    await expect(page.getByText('stream.example.test', { exact: true })).toBeHidden();
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}-certificates.png` });
    await lost.press('Enter');
    await expect(page.getByRole('heading', { name: 'photos.example.test' })).toBeVisible();
    const sheet = page.getByRole('dialog');
    if (await sheet.count()) {
      await expect.poll(() => sheet.evaluate((node) => getComputedStyle(node).opacity)).toBe('1');
      await expect(sheet.getByRole('region', { name: 'Serving status' })).toBeFocused();
    }
    await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}-preview.png` });
    await expect(page.getByRole('list', { name: 'Checks' })).toContainText('Previously verified proof was lost. 3 unsuccessful checks reported.');
    await expect(page.getByRole('region', { name: 'DNS records' })).toContainText('anima-route=HubDemo.AbC_9');
    await expect(page.getByRole('region', { name: 'Traffic' })).toContainText('Refused');
    const toggle = page.locator('summary').filter({ hasText: 'Target identifiers' });
    await toggle.press('Enter');
    await expect(page.getByText(inventory.device.id, { exact: true })).toBeVisible();
    await toggle.press('Enter');
    await expect(page.getByText(inventory.device.id, { exact: true })).toBeHidden();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    expect(mutations.filter((name) => /(?:ApplicationRoute|Approval)/.test(name))).toEqual([]);
    await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}-detail.png` });
    const identity = page.getByRole('region', { name: 'Route', exact: true });
    await identity.evaluate((region) => { region.scrollIntoView({ block: 'start' }); });
    await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}-evidence.png` });
    await page.getByRole('button', { name: 'Full details' }).press('Enter');
    await expect(sheet).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Back to list' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Open atlas' })).toBeVisible();
    await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}-full.png` });
    expect(mutations.filter((name) => /(?:ApplicationRoute|Approval)/.test(name))).toEqual([]);
  });

  test(`H113 removal review and verified receipt at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await hostingScreen(page, mode);
    const [target, redirect] = inventory.routes;
    if (target === undefined || redirect === undefined) throw new Error('The fixture needs a web route and redirect');
    const rows = inventory.routes.map((each) => each.id === redirect.id && each.redirectTo !== null ? { ...each, redirectTo: `https://${target.name}/library` } : each);
    const mutations = await injectInventory(page, rows, target.id);
    await page.goto(`${HUB_ORIGIN}/hosting/routes`);
    const targetRow = page.getByRole('button').filter({ has: page.getByText(target.name, { exact: true }) });
    await targetRow.press('Enter');
    await page.getByRole('button', { name: 'Remove route', exact: true }).press('Enter');
    const dialog = page.getByRole('dialog', { name: `Remove ${target.name}?` });
    await expect(dialog.locator('.material-overlay')).toHaveAttribute('data-solid', 'true');
    await expect(dialog).toContainText('DNS and tunnel configuration stay in place');
    await expect(dialog).toContainText(target.applicationId);
    await expect(dialog).toContainText(redirect.name);
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await expect.poll(() => dialog.evaluate((panel) => getComputedStyle(panel).opacity)).toBe('1');
    expect(mutations.filter((name) => /(?:ApplicationRoute|Approval)/.test(name))).toEqual([]);
    mkdirSync(REMOVAL, { recursive: true });
    await page.screenshot({ scale: 'css', path: `${REMOVAL}${mode.folder}-review.png`, animations: 'disabled' });
    await dialog.getByRole('button', { name: 'Remove route' }).press('Enter');
    await expect(page.getByText(`Removed the route for ${target.name} (${target.id}).`, { exact: true })).toBeVisible();
    await expect(page.getByRole('button', { name: new RegExp(redirect.name) })).toBeVisible();
    await expect(targetRow).toHaveCount(0);
    expect(mutations.filter((name) => /(?:ApplicationRoute|Approval)/.test(name))).toEqual(['RemoveApplicationRoute']);
    await expect(dialog).toBeHidden();
    await page.screenshot({ scale: 'css', path: `${REMOVAL}${mode.folder}-receipt.png`, animations: 'disabled' });
  });
}
