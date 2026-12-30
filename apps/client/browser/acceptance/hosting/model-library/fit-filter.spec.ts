import type { Locator, Page } from '@playwright/test';
import { FITS, LLAMA, MANIFESTS, QWEN } from '../../../../src/lib/model-library/fixtures/library';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function library(page: Page) {
  const fern = {
    ...LLAMA, name: 'fern', publisher: 'Arbor', aliases: [],
    variants: LLAMA.variants.map(item => ({ ...item, address: 'fern:' + item.tag })),
  };
  const libraryModels = [QWEN, LLAMA, fern];
  const reads: string[] = [];
  await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels } } }));
  await onOperations(page, ['HostingLibraryModel'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { name: string } };
    return route.fulfill({ json: { data: { libraryModel: MANIFESTS[variables.name] ?? null } } });
  });
  await onOperations(page, ['HostingModelFits'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { model: string } };
    reads.push(variables.model);
    return route.fulfill({ json: { data: { modelFits: FITS[variables.model] ?? [] } } });
  });
  return reads;
}

async function capture(list: Locator, name: string) {
  await expect.poll(() => list.evaluate(node => [node, ...node.querySelectorAll('[role="radiogroup"], li button, li .badge')].every(
    part => part.scrollWidth <= part.clientWidth + 1,
  ))).toBe(true);
  await list.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function choose(from: Locator, to: Locator, phone: boolean, key: string) {
  await expect(to).toBeInViewport({ ratio: 1 });
  if (phone) {
    const bounds = await to.evaluate(node => {
      const { x, y, width, height } = node.getBoundingClientRect();
      const reachable = [y + 2, y + height - 2].every(edge => node.contains(document.elementFromPoint(x + width / 2, edge)));
      return { width, height, reachable };
    });
    expect(bounds.reachable).toBe(true);
    expect.soft(bounds.width).toBeGreaterThanOrEqual(44);
    expect.soft(bounds.height).toBeGreaterThanOrEqual(44);
    await to.tap();
  } else {
    await from.page().keyboard.press('Tab');
    await expect(from).toBeFocused();
    await from.page().keyboard.press(key);
    await expect(to).toBeFocused();
    await expect(to).toHaveCSS('outline-style', 'solid');
  }
  await expect(to).toBeChecked();
  await expect(from).not.toBeChecked();
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Library fit filter at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 900 }, hasTouch: phone });

    test('FIT-005: keep the library search when switching between fitting and all models', async ({ page, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const reads = await library(page);
      await page.goto('/hosting/library');
      const list = page.getByRole('region', { name: 'The models of the library' });
      const all = list.getByRole('radio', { name: /^All/ });
      const fits = list.getByRole('radio', { name: /^Fits a machine/ });
      const search = list.getByRole('searchbox', { name: 'Search library' });
      const gpu = list.getByRole('button', { name: /^qwen3/ });
      const large = list.getByRole('button', { name: /^llama3/ });
      const unknown = list.getByRole('button', { name: /^fern/ });
      await expect(all).toBeChecked();
      await expect(list.getByText('1 with a fitting variant', { exact: true })).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await expect(gpu.locator('.mark svg[aria-hidden="true"]')).toBeVisible();
      await expect(unknown.locator('[aria-hidden="true"]')).toHaveText('A');
      await expect(gpu.getByText('Fits on the GPU')).toBeInViewport({ ratio: 1 });
      await expect(large.getByText('Too large')).toBeInViewport({ ratio: 1 });
      await expect(unknown.getByText('No machine')).toBeInViewport({ ratio: 1 });
      await capture(list, 'all-models');

      if (!phone) await search.focus();
      await choose(all, fits, phone, 'ArrowRight');
      await expect(gpu).toBeVisible();
      await expect(large).toHaveCount(0);
      await expect(unknown).toHaveCount(0);
      await capture(list, 'fitting');
      await search.fill('fern');
      await expect(search).toBeFocused();
      await expect(list.getByRole('status')).toHaveText('No models match this search and filter.');
      await expect(gpu).toHaveCount(0);
      await capture(list, 'empty-search');

      await choose(fits, all, phone, 'ArrowLeft');
      await expect(search).toHaveValue('fern');
      await expect(list.getByRole('status')).toHaveCount(0);
      await expect(unknown.getByText('No machine')).toBeInViewport({ ratio: 1 });
      await expect(large).toHaveCount(0);
      await expect(gpu).toHaveCount(0);
      await capture(list, 'restored');
      expect([...reads].sort()).toEqual(['fern', 'llama3.3', 'qwen3']);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
