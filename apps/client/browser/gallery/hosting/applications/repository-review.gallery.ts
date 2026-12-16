import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h86/', import.meta.url));
const DEVICE = '0190a000-0000-7000-8002-000000000086';
const REPO = '0190a000-0000-7000-8006-000000000086';
const SHA = 'e35db623db9a0057666435f8cf6adc01956327b9';
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 1440, theme: 'light', dyslexic: false, folder: 'desktop-light' },
];

async function connected(page: Page, branch: string): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const mutations: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: unknown };
    const operation = getOperationAST(parse(wire.query));
    if (operation?.operation === 'mutation') mutations.push(operation.name?.value ?? '');
    switch (operation?.name?.value) {
      case 'HostingApplyTargets':
        await route.fulfill({ json: { data: { applicationApplyTargets: [{ id: DEVICE, name: 'atlas' }] } } });
        break;
      case 'HostingSourceRepositories':
        await route.fulfill({ json: { data: { projects: {
          edges: [{ node: { repositories: [{ id: REPO, fullName: 'team/photos', access: 'READY', gone: false, leftOut: false }] } }],
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        break;
      case 'ForgeBranches':
        expect(wire.variables).toMatchObject({ repository: REPO, fresh: true });
        await route.fulfill({ json: { data: { branches: {
          edges: [{ node: { name: branch, sha: SHA, protected: true, default: true } }],
          read: { at: '2026-12-11T20:00:00Z', stale: false, problem: null },
          pageInfo: { hasNextPage: false, endCursor: null, hasPreviousPage: false, startCursor: null },
        } } } });
        break;
      default:
        await route.fallback();
    }
  });
  return mutations;
}

for (const mode of MODES) {
  test(`H86 repository revision preview at ${mode.width}px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const branch = mode.width === 320 ? 'release/' + 'candidate'.repeat(8) : 'main';
    const path = mode.width === 320 ? 'deploy/' + 'production'.repeat(7) + '/compose.yaml' : 'deploy/compose.yaml';
    const mutations = await connected(page, branch);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    await page.getByRole('button', { name: 'Deploy Compose' }).click();
    const editor = page.getByRole('dialog', { name: 'Deploy Compose' });
    await editor.getByRole('radio', { name: 'From a repository' }).click();
    await editor.getByRole('textbox', { name: 'Branch or commit' }).fill(branch);
    await editor.getByRole('textbox', { name: 'Path' }).fill(path);
    await editor.getByRole('button', { name: 'Read branch commit' }).click();
    const pinned = editor.getByRole('button', { name: 'Use this commit' });
    await expect(editor.getByText(SHA, { exact: true })).toBeVisible();
    await expect(editor.getByText(path, { exact: true })).toBeVisible();
    await expect(editor.getByText(branch, { exact: true })).toBeVisible();
    await pinned.scrollIntoViewIfNeeded();
    await expect(editor).toHaveCSS('opacity', '1');
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-review.png` });
    await expect(editor.getByRole('heading', { name: 'Requested revision' })).toBeVisible();
    await expect(editor.getByRole('region', { name: 'Branch observation' })).toContainText('Observed branch head');
    expect(await editor.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await pinned.focus();
    await page.keyboard.press('Enter');
    await expect(editor.getByRole('textbox', { name: 'Branch or commit' })).toHaveValue(SHA);
    await expect(editor.getByRole('combobox', { name: 'Follow the branch' })).toBeDisabled();
    expect(mutations.filter((operation) => /Apply|Hosting.*Approve/u.test(operation))).toEqual([]);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-pinned.png` });
  });
}
