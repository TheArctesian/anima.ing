import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const FEATURED = 'unsloth/Qwen3-8B-GGUF';
const FIRST = 'unsloth/Qwen3-Coder-GGUF';
const COMMUNITY = 'researcher/Qwen3-Reasoner-MLX';
const ABSENT = 'mlx-community/Qwen3-4bit';
const PROVIDER_TEXT = '<em>text-generation</em>';

interface Filters {
  readonly text: string;
  readonly scope: 'APPROVED' | 'COMMUNITY';
  readonly sort: string;
  readonly first: number;
}

function repository(name: string, downloads: number, likes: number) {
  return {
    repository: name, organisation: name.split('/')[0], approved: name !== COMMUNITY,
    featured: name === FEATURED, formats: [name === COMMUNITY ? 'MLX' : 'GGUF'],
    downloads, likes, task: name === COMMUNITY ? PROVIDER_TEXT : 'text-generation',
    baseModel: 'Qwen/Qwen3-8B', licence: 'apache-2.0', createdAt: '2026-12-09T09:30:00Z',
  };
}

async function discovery(page: Page, reads: Filters[]): Promise<void> {
  const hub = await installSyntheticHub(page.context());
  await onOperations(page, ['HostingLibrary'], (route) => route.fulfill({ json: { data: { libraryModels: [] } } }));
  await onOperations(page, ['HostingModelHubSettings'], (route) => route.fulfill({
    json: { data: { featuredModelRepositories: [FEATURED, ABSENT], modelHubCommunitySearch: true, libraryModels: [] } },
  }));
  await onOperations(page, ['HostingModelHubSearch'], (route) => {
    const { variables } = route.request().postDataJSON() as { variables: Filters };
    reads.push(variables);
    const approved = [repository(FIRST, 9_400_000, 4100), repository(FEATURED, 8_200_000, 3600)];
    const repositories = variables.scope === 'APPROVED' ? approved : [repository(COMMUNITY, 2400, 6200), ...approved];
    return route.fulfill({
      json: { data: { modelHubSearch: { repositories: repositories.slice(0, variables.first), readAt: '2026-12-11T10:00:00Z', organisationsLeftOut: 0 } } },
    });
  });
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/hosting/hugging-face`);
}

for (const mode of MODES.filter((entry) => !entry.dyslexic && [430, 1280, 1600].includes(entry.width))) {
  test.describe(`model-discovery-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-model-discovery.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const reads: Filters[] = [];
      await discovery(page, reads);

      const pane = page.getByRole('region', { name: 'Models on Hugging Face' });
      const detail = page.getByRole('region', { name: 'Selected repository' });
      await expect(pane.getByRole('listitem').first()).toContainText(FIRST);
      expect(reads[0]).toEqual({ text: '', scope: 'APPROVED', sort: 'DOWNLOADS', first: 30 });
      await expect(page.getByRole('switch', { name: 'Community search policy' })).toHaveAttribute('aria-checked', 'true');
      await pane.getByText('Featured by Anima').click();
      await expect(pane.getByRole('button', { name: `Find ${ABSENT}` })).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-discovery.png` });

      await pane.getByRole('combobox', { name: 'Search scope' }).selectOption('COMMUNITY');
      await pane.getByRole('combobox', { name: 'Sort' }).selectOption('LIKES');
      await pane.getByRole('spinbutton', { name: 'Limit' }).fill('2');
      await pane.getByRole('searchbox').fill('qwen');
      await pane.getByRole('searchbox').press('Enter');
      await expect.poll(() => reads.at(-1)).toEqual({ text: 'qwen', scope: 'COMMUNITY', sort: 'LIKES', first: 2 });

      await pane.getByText('Featured by Anima').click();
      const row = pane.getByRole('button', { name: new RegExp(COMMUNITY, 'u') });
      await row.press('Enter');
      await expect(detail.getByText('Unapproved publisher', { exact: true })).toBeVisible();
      await expect(detail.getByText(PROVIDER_TEXT, { exact: true })).toBeVisible();
      await expect(detail.locator('em')).toHaveCount(0);
      await expect(page.getByRole('switch', { name: 'Community search policy' })).toHaveAttribute('aria-checked', 'true');
      expect(await detail.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      if (mode.width === 430) await expect(detail).toBeFocused();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-discovery-detail.png` });
      if (mode.width >= 1280) {
        await page.getByRole('button', { name: 'Full details' }).press('Enter');
      await expect(page.locator('[data-hosting-sheet]')).toHaveCount(0);
        await expect(detail.getByText('Unapproved publisher', { exact: true })).toBeVisible();
        await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/hosting-model-discovery-full.png` });
      }
      if (mode.width === 430) {
        await detail.getByRole('button', { name: 'Back to results' }).press('Enter');
        await expect(row).toBeFocused();
      }
    });
  });
}
