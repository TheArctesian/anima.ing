import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h84/', import.meta.url));
const DEVICE = '0190a000-0000-7000-8002-000000000084';
const ENVIRONMENT = 'SITE_LABEL=synthetic-local-environment';
const FILE = 'services:\n  web:\n    image: nginx:1.27\n    ports: ${SITE_LABEL}\n';
const COMMAND = 'docker run --label site=$SITE_LABEL --cidfile ./synthetic.id nginx:1.27';
const CONVERTED = 'services:\n  web:\n    image: nginx:1.27\n    labels:\n      site: ${SITE_LABEL}\n';
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function attachDiagnostics(page: Page): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const requests: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables?: unknown };
    const operation = getOperationAST(parse(request.query));
    const name = operation?.name?.value;
    if (operation?.operation === 'mutation' && /Apply/.test(name ?? '')) {
      requests.push('unexpected mutation');
      await route.abort();
      return;
    }
    switch (name) {
      case 'HostingApplyTargets':
        await route.fulfill({ json: { data: { applicationApplyTargets: [{ id: DEVICE, name: 'atlas' }] } } });
        break;
      case 'HostingCheckCompose':
        expect(request.variables).toEqual({ file: FILE });
        requests.push(name);
        await route.fulfill({ json: { data: { composeFileCheck: {
          syntaxValid: false, cut: false,
          problems: [{ code: 'WRONG_TYPE', severity: 'ERROR', line: 4, column: 5, serviceNumber: 1, key: 'ports' }],
        } } } });
        break;
      case 'HostingComposeFromRun':
        expect(request.variables).toEqual({ command: COMMAND });
        requests.push(name);
        await route.fulfill({ json: { data: { composeFromDockerRun: {
          composeFile: CONVERTED, refusal: null, refusedAt: null, notes: ['VARIABLES_KEPT'], notConverted: ['--cidfile'],
        } } } });
        break;
      default:
        await route.fallback();
    }
  });
  return requests;
}

for (const mode of MODES) {
  test(`H84 Compose diagnostics at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const requests = await attachDiagnostics(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    await page.getByRole('button', { name: 'Deploy Compose' }).click();
    const editor = page.getByRole('dialog', { name: 'Deploy Compose' });
    await editor.getByRole('radio', { name: /Environment file/ }).click();
    await editor.getByRole('textbox', { name: 'Variables' }).fill(ENVIRONMENT);
    await editor.getByRole('radio', { name: 'Compose file' }).click();
    const compose = editor.getByRole('textbox', { name: 'Compose file' });
    await compose.fill('  # line\n'.repeat(60));
    await compose.evaluate((input) => { input.scrollTop = input.scrollHeight; });
    const gutter = editor.locator('.gutter');
    await expect(gutter.locator('span').last()).toHaveText('61');
    const bottom = await compose.evaluate((input) => input.scrollTop);
    expect(bottom).toBeGreaterThan(0);
    await expect.poll(() => gutter.evaluate((node) => node.scrollTop)).toBe(bottom);
    await compose.evaluate((input) => { input.scrollTop = 110; });
    await expect.poll(() => gutter.evaluate((node) => node.scrollTop)).toBe(110);
    await compose.fill(FILE);
    await editor.getByRole('button', { name: 'Check syntax' }).click();
    const diagnostic = editor.getByRole('button', { name: /Line 4, column 5.*Wrong type.*Service 1.*ports/ });
    await expect(diagnostic).toBeVisible();
    await expect(editor).toHaveCSS('opacity', '1');
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-syntax.png` });
    await editor.getByRole('radio', { name: 'From docker run' }).click();
    await editor.getByRole('textbox', { name: 'docker run command' }).fill(COMMAND);
    await editor.getByRole('button', { name: 'Convert', exact: true }).click();
    await expect(editor.getByRole('list', { name: 'Conversion notes' })).toContainText('--cidfile');
    await expect(editor.getByText('Converted. Check the file, then use it.')).toBeVisible();
    await editor.getByRole('button', { name: 'Use this file' }).scrollIntoViewIfNeeded();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-conversion.png` });
    await editor.getByRole('button', { name: 'Use this file' }).click();
    await expect(editor.getByRole('textbox', { name: 'Compose file' })).toHaveValue(CONVERTED);
    expect(requests).toEqual(['HostingCheckCompose', 'HostingComposeFromRun']);
    const fits = await editor.locator('.editor').evaluate((content) => content.scrollWidth <= content.clientWidth);
    expect(fits).toBe(true);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}
