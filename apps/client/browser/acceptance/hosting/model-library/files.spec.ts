import type { Locator, Page } from '@playwright/test';
import { FITS, LIBRARY, MANIFESTS, QWEN } from '../../../../src/lib/model-library/fixtures/library';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const address = 'qwen3:8b-q4_k_m';

async function library(page: Page) {
  let reads = 0;
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels: LIBRARY } } }));
  await onOperations(page, ['HostingModelFits'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { model: string } };
    return route.fulfill({ json: { data: { modelFits: FITS[variables.model] ?? [] } } });
  });
  await onOperations(page, ['HostingLibraryModel'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { name: string } };
    const model = MANIFESTS[variables.name];
    if (variables.name !== QWEN.name || !model) return route.fulfill({ json: { data: { libraryModel: model } } });
    reads++;
    if (reads === 1) await pending;
    const variants = reads === 2 ? model.variants.filter(item => item.address !== address)
      : model.variants.map(item => item.address === address ? { ...item, files: [] } : item);
    const libraryModel = reads === 1 ? null : { ...model, variants };
    return route.fulfill({ json: { data: { libraryModel } } });
  });
  return { release, count: () => reads };
}

async function capture(page: Page, section: Locator, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await section.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
}

async function endpointReads(page: Page) {
  const machine = { id: 'a', name: 'Inference workstation', os: 'LINUX' };
  let lists = 0;
  let reads = 0;
  await onOperations(page, ['HostingModelEndpointMachines'], route => {
    lists++;
    if (lists === 1) return route.fulfill({ json: { errors: [{ message: 'Machines unavailable.' }] } });
    const devicePolicies = lists === 2 ? [{ device: machine }] : [];
    return route.fulfill({ json: { data: { devicePolicies } } });
  });
  await onOperations(page, ['HostingModelEndpoint'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { device: string; target: string } };
    expect(variables).toEqual({ device: machine.id, target: address });
    reads++;
    const copies = [{ node: { id: 'other' }, load: 'foreign' }, { node: { id: machine.id }, load: null }];
    const modelAddressModels = [{ id: QWEN.name, anima: { alias: null, variants: [{ tag: '8b-q4_k_m', copies }] } }];
    return route.fulfill({ json: { data: { device: reads === 1 ? null : machine, libraryModel: QWEN, modelAddressModels } } });
  });
  return { machine, lists: () => lists, reads: () => reads };
}

async function expectWholeWord(target: Locator, word: string) {
  const lines = await target.evaluate((element, text) => {
    const nodes = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = nodes.nextNode(); node; node = nodes.nextNode()) {
      const start = node.textContent?.indexOf(text) ?? -1;
      if (start < 0) continue;
      const range = document.createRange();
      range.setStart(node, start);
      range.setEnd(node, start + text.length);
      return new Set(Array.from(range.getClientRects(), rect => Math.round(rect.top))).size;
    }
    return 0;
  }, word);
  expect(lines, word).toBe(1);
}

async function inspectEndpoint(page: Page, detail: Locator, width: number, counts: Awaited<ReturnType<typeof endpointReads>>) {
  const phone = width < 768;
  const activate = (target: Locator) => phone ? target.tap() : target.press('Enter');
  const summary = detail.getByText('Model endpoint', { exact: true });
  await expect(summary).toBeVisible();
  await page.evaluate(async large => {
    if (large) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320);
  expect(counts.lists()).toBe(0);
  await activate(summary);
  const panel = summary.locator('..');
  const picker = panel.getByRole('combobox', { name: 'Machine' });
  const again = panel.getByRole('button', { name: 'Read machines again' });
  await expect(panel.getByRole('alert')).toBeVisible();
  await expect(picker).toBeDisabled();
  await capture(page, panel, again, 'machines');
  if (phone) {
    for (const control of [summary, picker, again]) expect(await control.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  }
  await expectWholeWord(again, 'machines');
  await activate(again);
  await expect(picker).toBeEnabled();
  await picker.selectOption(counts.machine.id);
  await expect(panel.getByRole('alert')).toHaveText('The selected machine or variant is unavailable.');
  const retry = panel.getByRole('button', { name: 'Read again', exact: true });
  await capture(page, panel, retry, 'retry');
  await activate(retry);
  await expect(panel.getByRole('alert')).toHaveCount(0);
  await expect(panel.locator('dd')).toHaveText([counts.machine.name, address, 'coder', 'Unavailable off-host · listener unverified', 'Load unknown']);
  await capture(page, panel, panel.getByText('Load unknown'), 'endpoint');
  const local = panel.getByText('Unavailable off-host · listener unverified');
  await capture(page, panel, local, 'local');
  await expectWholeWord(local, 'Unavailable');
  // Measure the whole list. At normal text size the sheet can fit two columns.
  if (phone) expect(await panel.locator('dl').evaluate(node => node.clientWidth)).toBeGreaterThanOrEqual(width * 0.8);
  await activate(summary);
  await activate(summary);
  await expect(picker).toHaveValue(counts.machine.id);
  expect(counts.lists()).toBe(2);
  expect(counts.reads()).toBe(2);
  const larger = detail.getByRole('radio', { name: /^8b-q8_0/u });
  if (phone) await larger.tap();
  else await detail.getByRole('radio', { name: /^8b-q4_k_m/u }).press('ArrowLeft');
  await expect(larger).toHaveAttribute('aria-checked', 'true');
  await expect(panel).not.toHaveAttribute('open');
  await activate(summary);
  await expect(panel.getByText('The Hub listed no machines.')).toBeVisible();
  await expect(picker).toBeDisabled();
  await expect(panel.locator('dd')).toHaveCount(0);
  expect(counts.lists()).toBe(3);
  expect(counts.reads()).toBe(2);
}

async function openModel(page: Page, width: number, theme: string) {
  await page.addInitScript(settings => {
    localStorage.setItem('anima.theme', settings.theme);
    if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, { width, theme });
  await page.goto('/hosting/library');
  const list = page.getByRole('region', { name: 'The models of the library' });
  const model = list.getByRole('button', { name: /qwen3/u });
  if (width < 768) await model.tap();
  else await model.press('Enter');
  return page.getByRole('group', { name: 'qwen3 details' });
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [800, 'light'], [1280, 'dark'], [1280, 'light']] as const) {
  test.describe('Variant files at ' + String(width) + ' ' + theme, () => {
    const phone = width < 768;
    const activate = (target: Locator) => phone ? target.tap() : target.press('Enter');
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('recover endpoint reads and clear the machine on variant change', async ({ page, watch }) => {
      const manifest = await library(page);
      manifest.release();
      const counts = await endpointReads(page);
      const detail = await openModel(page, width, theme);
      await inspectEndpoint(page, detail, width, counts);
      expect(watch.pageErrors).toEqual([]);
    });
    test('recover a missing manifest and switch from empty files to a file hash', async ({ page, watch }) => {
      const manifest = await library(page);
      const detail = await openModel(page, width, theme);
      const files = detail.getByRole('region', { name: 'Files for ' + address });
      const loading = files.getByRole('status', { name: 'Reading variant files' });
      try {
        await expect(loading).toHaveAttribute('aria-busy', 'true');
        await page.evaluate(async large => {
          if (large) document.documentElement.style.fontSize = '200%';
          await document.fonts.ready;
        }, width === 320);
        await capture(page, files, loading, 'reading');
      } finally {
        manifest.release();
      }
      const retry = files.getByRole('button', { name: 'Read again' });
      await expect(files.getByRole('status')).toHaveText('The hub did not return this model.');
      await capture(page, files, retry, 'failed');
      expect(await retry.evaluate(node => node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight)).toBe(true);
      if (phone) expect(await retry.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      await activate(retry);
      await expect(files.getByRole('status')).toHaveText('The hub did not return files for this variant.');
      await activate(retry);
      const empty = files.getByText('The hub lists no files for this variant.');
      await expect(empty).toBeVisible();
      await expect(retry).toHaveCount(0);
      await capture(page, files, empty, 'empty');
      const larger = detail.getByRole('radio', { name: /^8b-q8_0/u });
      if (phone) await larger.tap();
      else await detail.getByRole('radio', { name: /^8b-q4_k_m/u }).press('ArrowLeft');
      await expect(larger).toHaveAttribute('aria-checked', 'true');
      await expect(files).toHaveCount(0);
      const next = detail.getByRole('region', { name: 'Files for qwen3:8b-q8_0' });
      for (const value of ['qwen3:8b-q8_0', 'unsloth/Qwen3-8B-GGUF', 'a'.repeat(40), '8b-q8_0.gguf']) {
        await expect(next.getByText(value, { exact: true })).toBeVisible();
      }
      await capture(page, next, next.getByText('1'.repeat(64), { exact: true }), 'hash');
      await expect(detail.getByText('Model endpoint', { exact: true })).toBeVisible();
      expect(manifest.count()).toBe(3);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
