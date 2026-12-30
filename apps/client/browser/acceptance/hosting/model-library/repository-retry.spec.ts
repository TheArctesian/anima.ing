import type { Locator, Page } from '@playwright/test';
import { FITS, LLAMA, MANIFESTS } from '../../../../src/lib/model-library/fixtures/library';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });
const repository = 'Meta/Llama-3.3-GGUF';
const failure = 'Repository search is temporarily unavailable.';

async function fixture(page: Page) {
  await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels: [LLAMA] } } }));
  await onOperations(page, ['HostingLibraryModel'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { name: string } };
    return route.fulfill({ json: { data: { libraryModel: MANIFESTS[variables.name] ?? null } } });
  });
  await onOperations(page, ['HostingModelFits'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { model: string } };
    return route.fulfill({ json: { data: { modelFits: FITS[variables.model] ?? [] } } });
  });
  const settings = {
    featuredModelRepositories: [], modelHubCommunitySearch: false,
    libraryModels: [{ name: LLAMA.name, sourceRepositories: [repository.toLowerCase()] }],
  };
  await onOperations(page, ['HostingModelHubSettings'], route => route.fulfill({ json: { data: settings } }));
  const searches: unknown[] = [];
  await onOperations(page, ['HostingModelHubSearch'], route => {
    searches.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (searches.length === 1) {
      return route.fulfill({ json: { errors: [{ message: failure, extensions: { code: 'CONFLICT' } }] } });
    }
    const repositories = [{
      repository, organisation: 'Meta', approved: true, featured: false, formats: ['GGUF'],
      downloads: 11200, likes: 250, task: 'text-generation', baseModel: null, licence: 'llama3.3',
      createdAt: '2026-11-01T00:00:00Z',
    }];
    const modelHubSearch = { repositories, organisationsLeftOut: 0, readAt: '2026-12-11T10:00:00Z' };
    return route.fulfill({ json: { data: { modelHubSearch } } });
  });
  return searches;
}

async function capture(target: Locator, name: string) {
  await expect(target).toBeVisible();
  await target.page().evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { top, bottom, left, right } = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth + 1 && left >= 0 && right <= innerWidth &&
      [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint((left + right) / 2, y)));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function touchSize(target: Locator) {
  const box = await target.boundingBox();
  if (!box) throw new Error('Missing touch target');
  expect(box.width).toBeGreaterThanOrEqual(44);
  expect(box.height).toBeGreaterThanOrEqual(44);
}

async function choose(target: Locator, phone: boolean, name: string) {
  await expect(target).toBeVisible();
  const page = target.page();
  if (!phone) {
    const tab = process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab';
    for (let step = 0; step < 48; step++) {
      if (await target.evaluate(node => node === document.activeElement)) break;
      await page.keyboard.press(tab);
    }
    await expect(target).toBeFocused();
    await expect(target).not.toHaveCSS('outline-style', 'none');
  }
  await capture(target, name);
  if (phone) await target.tap();
  else await page.keyboard.press('Enter');
}

async function openFromLibrary(page: Page, phone: boolean) {
  await page.goto('/hosting/library');
  const library = page.getByRole('region', { name: 'The models of the library' });
  const model = library.getByRole('button', { name: /^llama3/u });
  await expect(model).toContainText('Too large');
  await expect(library.getByText('0 with a fitting variant')).toBeVisible();
  const link = library.getByRole('link', { name: /Hugging Face/u });
  await expect(link).toHaveAttribute('href', '/hosting/hugging-face');
  if (phone) await touchSize(link);
  await choose(link, phone, 'library');
  await expect(page).toHaveURL('/hosting/hugging-face');
}

async function checkFit(page: Page, phone: boolean) {
  const detail = page.getByRole('region', { name: 'Selected repository' });
  await expect(detail).toBeFocused();
  if (phone) await expect(page.getByRole('dialog', { name: 'Model' })).toHaveCSS('opacity', '1');
  const source = detail.getByRole('region', { name: repository, exact: true });
  await expect(source.getByText('Approved publisher', { exact: true })).toBeVisible();
  await expect(source.getByText('11.2K downloads · 250 likes')).toBeVisible();
  await expect(detail.getByRole('button', { name: 'Review repository' })).toHaveCount(0);
  const model = detail.getByRole('region', { name: LLAMA.name, exact: true });
  const variant = model.getByRole('radio', { name: /70b-q4_k_m/u });
  await expect(variant).toBeChecked();
  await expect(variant).toContainText('Too large');
  const pull = model.getByRole('button', { name: 'Pull unavailable' });
  await expect(pull).toBeDisabled();
  await capture(variant, 'too-large');
  await expect(pull).toBeInViewport({ ratio: 1 });
  if (phone) {
    await touchSize(pull);
    await touchSize(variant);
    const context = model.getByRole('radiogroup', { name: 'Context', exact: true });
    await expect(context.getByRole('radio')).toHaveCount(3);
    for (const option of await context.getByRole('radio').all()) await touchSize(option);
  }
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Library to repository at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('retry approved search without duplicating an oversized library model', async ({ page, hub, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const searches = await fixture(page);
      await openFromLibrary(page, phone);
      const results = page.getByRole('region', { name: 'Models on Hugging Face' });
      const error = results.getByRole('alert');
      await expect(error).toContainText(failure);
      await expect(results.getByText('No matching repositories with supported files.')).toHaveCount(0);
      const query = { text: '', scope: 'APPROVED', sort: 'DOWNLOADS', first: 30 };
      expect(searches).toEqual([query]);
      await choose(error.getByRole('button', { name: 'Try again' }), phone, 'search-failed');
      const row = results.getByRole('listitem').filter({ hasText: repository }).getByRole('button');
      await expect(row).toContainText('In library');
      await expect(error).toHaveCount(0);
      await expect(results.getByRole('combobox', { name: 'Search scope' })).toHaveValue('APPROVED');
      await choose(row, phone, 'recovered');
      await checkFit(page, phone);
      expect(searches).toEqual([query, query]);
      for (const operation of ['HostingAddLibraryModel', 'HostingPullModel', 'HostingSetModelHubCommunity']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
