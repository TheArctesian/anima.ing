import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../shots';
import { onOperations } from '../steps';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h95/', import.meta.url));
const modes: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

interface Import {
  readonly repository: string;
  readonly confirmUntrusted: boolean;
  readonly name: string;
}

async function attach(page: Page, imports: Import[]): Promise<void> {
  const hub = await installSyntheticHub(page.context());
  await onOperations(page, ['HostingLibrary'], (route) => route.fulfill({ json: { data: { libraryModels: [] } } }));
  await onOperations(page, ['HostingModelHubSettings'], (route) => route.fulfill({
    json: { data: { featuredModelRepositories: [], modelHubCommunitySearch: false, libraryModels: [] } },
  }));
  await onOperations(page, ['HostingModelHubSearch'], (route) => route.fulfill({
    json: { data: { modelHubSearch: { repositories: [], readAt: '2026-12-11T10:00:00Z', organisationsLeftOut: 0 } } },
  }));
  await onOperations(page, ['HostingModelSourcePolicy'], (route) => route.fulfill({
    json: { data: { approvedModelSources: ['Arbor'], modelPublisherApproval: 'BASE_MODEL' } },
  }));
  await onOperations(page, ['HostingAddLibraryModel'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: Import };
    imports.push(variables);
    return route.fulfill({ json: { data: { addLibraryModel: { name: 'fern' } } } });
  });
  await onOperations(page, ['HostingPullModel', 'HostingSetModelHubCommunity'], () => {
    throw new Error('Import review must queue no machine pull and make no community policy change.');
  });
  await hub.signIn();
}

for (const mode of modes) {
  test(`H95 exact repository review at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const imports: Import[] = [];
    await attach(page, imports);
    await page.goto(`${HUB_ORIGIN}/hosting/hugging-face`);
    const open = page.getByRole('button', { name: 'Add repository', exact: true });
    await open.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Add a repository' });
    const untrusted = mode.width === 390;
    const repository = untrusted ? 'Elsewhere/Fern-GGUF' : 'Arbor/Fern-GGUF';
    await dialog.getByRole('textbox', { name: 'Hugging Face repository', exact: true }).fill(repository);
    await dialog.getByRole('textbox', { name: 'Library name (optional)', exact: true }).fill('fern');
    await dialog.getByRole('button', { name: 'Review repository' }).press('Enter');
    await expect(dialog.getByRole('heading', { name: repository })).toBeFocused();
    expect(imports).toEqual([]);
    await expect(dialog.getByText('Existing variants', { exact: false })).toBeVisible();
    if (untrusted) await expect(dialog.getByText('Unapproved source.', { exact: true })).toBeVisible();
    else await expect(dialog.getByText('Approved source', { exact: true })).toBeVisible();
    expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-review.png` });

    await dialog.getByRole('button', { name: untrusted ? 'Add unapproved repository' : 'Add to library' }).press('Enter');
    await expect(dialog.getByRole('status')).toHaveText('Saved library model fern. No machine download was queued.');
    expect(imports).toEqual([{ repository, name: 'fern', confirmUntrusted: untrusted }]);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-receipt.png` });
    await dialog.getByRole('button', { name: 'Done' }).press('Enter');
    await expect(dialog).toBeHidden();
    await expect(open).toBeFocused();
  });
}
