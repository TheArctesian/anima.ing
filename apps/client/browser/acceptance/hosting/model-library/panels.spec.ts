import type { Locator, Page } from '@playwright/test';
import { FITS, LIBRARY, MANIFESTS, QWEN, fit } from '../../../../src/lib/model-library/fixtures/library';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

const name = 'InferenceWorkstationForResearchAndDevelopmentSouthwestRegion';
const device = { id: 'm-' + name, name, os: 'LINUX' };
const address = 'qwen3:8b-q4_k_m';
const alias = 'InternalResearchModelWithAnUnbrokenProductionAlias';
test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function configure(page: Page) {
  const operations = { estimates: 0, endpoints: 0 };
  await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels: LIBRARY } } }));
  await onOperations(page, ['HostingLibraryModel'], route => route.fulfill({ json: { data: { libraryModel: MANIFESTS[QWEN.name] } } }));
  await onOperations(page, ['DeviceNames'], route => {
    const devices = { edges: [{ node: device }], pageInfo: { hasNextPage: false, endCursor: null } };
    return route.fulfill({ json: { data: { devices } } });
  });
  await onOperations(page, ['HostingModelFits'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { model: string; filter: { deviceId?: string; contextTokens?: number } } };
    if (!variables.filter.deviceId) return route.fulfill({ json: { data: { modelFits: FITS[variables.model] ?? [] } } });
    expect(variables).toEqual({ model: address, filter: { deviceId: device.id, contextTokens: 40960 } });
    operations.estimates++;
    const modelFits = [fit(address, name, { state: 'FITS', placement: 'PARTIAL', contextTokens: 40960 })];
    return route.fulfill({ json: { data: { modelFits } } });
  });
  await onOperations(page, ['HostingModelEndpointMachines'], route => route.fulfill({ json: { data: { devicePolicies: [{ device }] } } }));
  await onOperations(page, ['HostingModelEndpoint'], route => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    expect(variables).toEqual({ target: address, device: device.id });
    operations.endpoints++;
    const copies = [{ node: { id: device.id }, load: 'ready' }];
    const modelAddressModels = [{ id: QWEN.name, anima: { alias: null, variants: [{ tag: '8b-q4_k_m', copies }] } }];
    return route.fulfill({ json: { data: { device, libraryModel: { ...QWEN, aliases: [alias] }, modelAddressModels } } });
  });
  return operations;
}

async function capture(panel: Locator, target: Locator, file: string) {
  await target.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await panel.page().screenshot({ path: test.info().outputPath(file + '.png'), scale: 'css', animations: 'disabled' });
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await panel.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
}

async function touchTarget(control: Locator) {
  await control.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(control).toBeInViewport({ ratio: 1 });
  expect(await control.evaluate(el => {
    const { height, width, left, top } = el.getBoundingClientRect();
    return height >= 44 && width >= 44 && el.contains(document.elementFromPoint(left + width / 2, top + height / 2));
  })).toBe(true);
}

async function choose(panel: Locator, picker: Locator, file: string) {
  await picker.selectOption(device.id);
  const label = picker.locator('..').getByText(name, { exact: true }).filter({ visible: true });
  await expect(label).toBeVisible();
  expect(await label.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
  await touchTarget(picker);
  await capture(panel, picker, file);
}

async function toggle(panel: Locator) {
  const summary = panel.locator('summary');
  await touchTarget(summary);
  await expect(summary).toHaveCSS('list-style-type', 'none');
  await expect(summary).toHaveCSS('display', 'flex');
  const icon = summary.locator('svg[aria-hidden="true"]');
  await expect(icon).toBeVisible();
  await expect(icon).toHaveCSS('transform', 'none');
  expect(await summary.evaluate(el => {
    const arrow = el.querySelector('svg')?.getBoundingClientRect();
    const rect = el.getBoundingClientRect();
    return arrow && arrow.left > rect.x + rect.width / 2 && arrow.right <= rect.right + 1;
  })).toBe(true);
  await summary.tap();
  await expect(panel).toHaveJSProperty('open', true);
  await expect(icon).not.toHaveCSS('transform', 'none');
  await summary.press('Space');
  await expect(panel).toHaveJSProperty('open', false);
  await expect(summary).toBeFocused();
  await expect(icon).toHaveCSS('transform', 'none');
  await summary.press('Enter');
  await expect(panel).toHaveJSProperty('open', true);
  await expect(summary).toBeFocused();
}

for (const [width, scale] of [[430, 100], [320, 200]] as const) {
  test.describe('Hosting model panels at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 900 } });
    test('compare and read a model on a machine with a long identifier', async ({ page, watch }) => {
      const operations = await configure(page);
      await page.goto('/hosting/library');
      await page.getByRole('region', { name: 'The models of the library' }).getByRole('button', { name: /qwen3/u }).tap();
      const detail = page.getByRole('group', { name: 'qwen3 details' });
      await expect(detail).toBeVisible();
      await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
      await page.evaluate(() => document.fonts.ready);
      const compare = detail.getByText('Compare fit on a machine', { exact: true }).locator('..');
      const endpoint = detail.getByText('Model endpoint', { exact: true }).locator('..');
      await toggle(compare);
      const target = compare.getByRole('combobox', { name: 'Target machine' });
      await choose(compare, target, 'fit-machine');
      const context = compare.getByRole('spinbutton', { name: 'Context tokens' });
      await touchTarget(context);
      await context.fill('40960');
      const estimate = compare.getByRole('button', { name: 'Estimate' });
      await touchTarget(estimate);
      await estimate.tap();
      const verdict = compare.getByText('Partly on the GPU', { exact: true });
      await expect(verdict).toBeVisible();
      await capture(compare, verdict, 'fit');
      await toggle(endpoint);
      const picker = endpoint.getByRole('combobox', { name: 'Machine' });
      await choose(endpoint, picker, 'endpoint-machine');
      const result = endpoint.locator('dd').getByText(alias, { exact: true });
      await expect(result).toBeVisible();
      await capture(endpoint, result, 'endpoint');
      expect(operations).toEqual({ estimates: 1, endpoints: 1 });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
