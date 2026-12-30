import type { Locator } from '@playwright/test';
import { LLAMA, MANIFESTS, fit } from '../../../../src/lib/model-library/fixtures/library';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 390, height: 844 } });

async function readable(text: Locator, maxLines: number) {
  await expect(text).toBeVisible();
  const lines = await text.evaluate(node => {
    const range = document.createRange();
    range.selectNodeContents(node);
    return new Set(Array.from(range.getClientRects(), rect => Math.round(rect.top))).size;
  });
  expect(lines).toBeGreaterThan(0);
  expect(lines).toBeLessThanOrEqual(maxLines);
}

async function capture(label: Locator, name: string) {
  await expect(label).toBeVisible();
  await label.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(label).toBeInViewport({ ratio: 1 });
  expect(await label.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await label.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

for (const [theme, scale] of [['light', 100], ['dark', 100], ['light', 200], ['dark', 200]] as const) {
  test('FIT-005: refresh partial GPU and missing hardware estimates by touch in ' + theme + ' at ' + scale + '%', async ({ page, watch }) => {
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const contexts: (number | null)[] = [];
    const libraryModel = MANIFESTS[LLAMA.name];
    await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels: [LLAMA] } } }));
    await onOperations(page, ['HostingLibraryModel'], route => route.fulfill({ json: { data: { libraryModel } } }));
    await onOperations(page, ['HostingModelFits'], route => {
      const { variables } = route.request().postDataJSON() as { variables: { model: string; filter: { contextTokens: number | null } } };
      expect(variables.model).toBe(LLAMA.name);
      contexts.push(variables.filter.contextTokens);
      const modelFits = variables.filter.contextTokens === null
        ? [fit('llama3.3:70b-q4_k_m', 'Atlas', { state: 'FITS', placement: 'PARTIAL' })]
        : [];
      return route.fulfill({ json: { data: { modelFits } } });
    });
    await page.goto('/hosting/library');
    const row = page.getByRole('button', { name: /^llama3/ });
    const partial = 'Partly on the GPU';
    await expect(row.getByText(partial)).toBeVisible();
    await page.evaluate(size => { document.documentElement.style.fontSize = size + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await capture(row.getByText(partial), 'partial-list');
    await row.tap();
    const detail = page.getByRole('group', { name: 'llama3.3 details', exact: true });
    const variant = detail.getByRole('radiogroup', { name: 'Variants of llama3.3' });
    const context = detail.getByRole('radiogroup', { name: 'Context' });
    const machine = detail.getByRole('listitem').filter({ hasText: 'Atlas' });
    const empty = detail.getByText(/^No machine sent its hardware values/);
    await expect(variant.getByText(partial)).toBeVisible();
    const tag = variant.getByText('70b-q4_k_m', { exact: true });
    await readable(tag, 2);
    await readable(machine.getByText('Atlas', { exact: true }), 1);
    await readable(machine.getByText('llama3.3:70b-q4_k_m on Atlas', { exact: true }), 4);
    await capture(machine.getByText(partial), 'partial-machine');
    await context.getByRole('radio', { name: '32K' }).tap();
    await expect(empty).toBeVisible();
    await expect(machine).toHaveCount(0);
    await expect(detail.getByText(partial)).toHaveCount(0);
    await readable(tag, 2);
    await capture(variant.getByText('No machine', { exact: true }), 'no-machine');
    await context.getByRole('radio', { name: '8K' }).tap();
    await expect(machine.getByText(partial)).toBeVisible();
    await expect(empty).toHaveCount(0);
    await readable(tag, 2);
    await capture(variant.getByText(partial), 'restored');
    expect(contexts).toEqual([null, 32768, null]);
    expect(watch.pageErrors).toEqual([]);
  });
}
