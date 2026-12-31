import { checkAlertContrast } from './alert-contrast';
import type { Page } from '@playwright/test';
import { copy } from '../../../../src/lib/model-copies/fixtures/copies';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const model = copy({ id: 'pulled', state: 'DOWNLOADING', address: 'qwen3:8b-q4_k_m-long-variant-for-mobile' });
const refusal = 'The machine is busy. Try again.';

async function synthetic(page: Page) {
  const writes: unknown[] = [];
  let reads = 0;
  const blocked = { device: { id: 'nas', name: 'NAS' }, takesModelWork: false, stopReason: 'NO_SWITCH' };
  const eligible = { device: { id: model.place.id, name: model.place.name }, takesModelWork: true, stopReason: null };
  const variant = { address: model.address, referenceSpeed: null, sizeBytes: model.sizeBytes };
  await onOperations(page, ['HostingFoundModels'], route => route.fulfill({ json: { data: { foundModels: [] } } }));
  await onOperations(page, ['HostingModelCopies'], route =>
    route.fulfill({ json: { data: { modelCopies: writes.length === 2 ? [model] : [] } } }));
  await onOperations(page, ['ModelPullChoices'], route => {
    reads += 1;
    const devicePolicies = reads === 1 ? [blocked] : [eligible, blocked];
    const variants = reads === 3 ? [{ ...variant, address: 'another:v1' }] : [{ ...variant, address: '' }, { ...variant, address: '  ' }, variant];
    return route.fulfill({ json: { data: { devicePolicies, libraryModels: [{ variants }] } } });
  });
  await onOperations(page, ['HostingPullModel'], route => {
    writes.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (writes.length === 1) return route.fulfill({ json: { errors: [{ message: refusal, extensions: { code: 'CONFLICT' } }] } });
    return route.fulfill({ json: { data: { pullModel: model } } });
  });
  return writes;
}

for (const width of [320, 390, 1280]) {
  test.describe('Pull at ' + String(width) + 'px', () => {
    const phone = width < 768;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('PULL-001 exclude machines without a switch, reject stale choices and retry the exact variant', async ({ page }) => {
      const writes = await synthetic(page);
      await page.addInitScript(size => localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark'), width);
      await page.goto('/hosting/models');
      const open = page.getByRole('button', { name: 'Pull a model', exact: true });
      const dialog = page.getByRole('dialog', { name: 'Pull a model' });
      const pull = dialog.getByRole('button', { name: 'Pull', exact: true });
      const machine = dialog.getByRole('combobox', { name: 'Machine' });
      const variant = dialog.getByRole('combobox', { name: 'Model' });
      await open.click();
      await expect(dialog).toContainText('No machine has asked');
      await expect(pull).toBeDisabled();
      await dialog.getByRole('button', { name: 'Cancel' }).click();
      await open.click();
      await machine.selectOption(model.place.id);
      await expect(variant.locator('option')).toHaveCount(2);
      await expect(variant).toHaveValue('');
      await expect(pull).toBeDisabled();
      await pull.press('Enter');
      expect(writes).toEqual([]);
      await expect(machine.locator('option[value="nas"]')).toHaveCount(0);
      await variant.selectOption(model.address);
      await expect(pull).toBeEnabled();
      await dialog.getByRole('button', { name: 'Cancel' }).click();
      await open.click();
      await expect(variant.locator('option[value="another:v1"]')).toHaveCount(1);
      await expect(pull).toBeDisabled();
      expect(writes).toEqual([]);
      await dialog.getByRole('button', { name: 'Cancel' }).click();
      await open.click();
      await machine.selectOption(model.place.id);
      await variant.selectOption(model.address);
      await pull.press('Enter');
      await expect(dialog.getByRole('alert')).toHaveText(refusal);
      await checkAlertContrast(dialog.getByRole('alert'));
      await expect(machine).toHaveValue(model.place.id);
      await expect(variant).toHaveValue(model.address);
      await expect(dialog).toHaveCSS('opacity', '1');
      await page.screenshot({ path: test.info().outputPath('retry.png'), animations: 'disabled', scale: 'css' });
      if (phone) {
        const selection = dialog.locator('p').filter({ hasText: model.address });
        await expect(selection).toBeVisible();
        expect(await selection.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
        for (const field of [machine, variant, pull]) expect((await field.boundingBox())?.height).toBeGreaterThanOrEqual(44);
        await pull.tap();
      } else await pull.press('Enter');
      await expect(dialog).toHaveCount(0);
      const input = { deviceId: model.place.id, model: model.address };
      expect(writes).toEqual([input, input]);
      await expect(page.getByRole('button', { name: 'Details for ' + model.address + ' on ' + model.place.name })).toBeVisible();
    });
  });
}
