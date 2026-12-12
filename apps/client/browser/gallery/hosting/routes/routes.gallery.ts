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
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function injectInventory(page: Page): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const mutations: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string };
    const operation = getOperationAST(parse(request.query));
    if (operation?.operation === 'mutation') mutations.push(operation.name?.value ?? 'Unknown mutation');
    if (operation?.name?.value !== 'ApplicationRoutes') {
      await route.fallback();
      return;
    }
    await route.fulfill({ json: { data: {
      applicationRoutes: inventory.routes,
      devices: { edges: [{ node: inventory.device }] },
    } } });
  });
  return mutations;
}

for (const mode of MODES) {
  test(`H108 Routes certificates and detail at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.clock.setFixedTime(new Date(inventory.now));
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const mutations = await injectInventory(page);
    await page.goto(`${HUB_ORIGIN}/hosting/routes`);
    await page.getByRole('radio', { name: 'Certificates', exact: true }).click();
    const expired = page.getByRole('list', { name: 'Expired certificates' });
    const lost = expired.getByRole('button', { name: /photos\.example\.test/ });
    await expect(lost).toContainText('Name lost');
    await expect(lost).toContainText('Certificate ended');
    await expect(page.getByRole('list', { name: 'Not issued certificates' })).toContainText('go.example.test');
    await expect(page.getByText('stream.example.test', { exact: true })).toBeHidden();
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-certificates.png` });
    await lost.press('Enter');
    await expect(page.getByRole('heading', { name: 'photos.example.test' })).toBeVisible();
    await expect(page.getByRole('list', { name: 'Checks' })).toContainText('Previously verified proof was lost. 3 unsuccessful checks reported.');
    await expect(page.getByRole('region', { name: 'DNS records' })).toContainText('anima-route=HubDemo.AbC_9');
    await expect(page.getByRole('region', { name: 'Traffic' })).toContainText('Refused');
    await expect(page.getByRole('region', { name: 'Route', exact: true })).toContainText(inventory.device.id);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    expect(mutations.filter((name) => /(?:ApplicationRoute|Approval)/.test(name))).toEqual([]);
    await page.screenshot({ path: `${FOLDER}${mode.folder}-detail.png` });
    const identity = page.getByRole('region', { name: 'Route', exact: true });
    await identity.evaluate((region) => { region.scrollIntoView({ block: 'start' }); });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-evidence.png` });
  });
}
