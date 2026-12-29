import type { Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { expect } from '../../test-hub';

export const owner = 'independent-research-collective';
export const name = owner + '/LongContext-Reasoner-Instruct-32B-Q4_K_M-GGUF';
export const task = '<em>text-generation</em>';

export async function search(page: Page, scale: number) {
  await page.addInitScript(() => {
    localStorage.setItem('anima.theme', innerWidth === 320 ? 'dark' : 'light');
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  });
  await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels: [] } } }));
  await onOperations(page, ['HostingModelHubSettings'], route => route.fulfill({
    json: { data: { featuredModelRepositories: ['example/demo'], modelHubCommunitySearch: true, libraryModels: [] } },
  }));
  await onOperations(page, ['HostingModelHubSearch'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { scope: string } };
    const approved = { repository: 'example/demo', organisation: 'example', approved: true, featured: true,
      formats: ['GGUF'], downloads: 8200, likes: 300, task: 'text-generation', baseModel: null,
      licence: 'apache-2.0', createdAt: '2026-12-09T09:30:00Z' };
    const community = { ...approved, repository: name, organisation: owner, approved: false,
      featured: false, formats: ['GGUF', 'MLX'], task, baseModel: 'example/demo' };
    const repositories = variables.scope === 'COMMUNITY' ? [community, approved] : [approved];
    return route.fulfill({ json: { data: { modelHubSearch: { repositories, readAt: '2026-12-11T10:00:00Z', organisationsLeftOut: 0 } } } });
  });
  await page.goto('/hosting/hugging-face');
  await expect(page.getByText('example/demo', { exact: true }).last()).toBeVisible();
  await page.evaluate(async size => {
    document.documentElement.style.fontSize = String(size) + '%';
    await document.fonts.ready;
  }, scale);
  await page.getByRole('combobox', { name: 'Search scope' }).selectOption('COMMUNITY');
  await page.getByRole('searchbox').press('Enter');
  await expect(page.getByText(name, { exact: true })).toBeVisible();
}
