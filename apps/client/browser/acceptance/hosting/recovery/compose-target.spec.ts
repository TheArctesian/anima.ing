import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

const atlas = { id: '0190a000-0000-7000-8002-000000000085', name: 'atlas' };
const birch = { id: '0190a000-0000-7000-8002-000000000086', name: 'birch' };
const applicationId = '0190a000-0000-7000-8006-000000000085';
const id = '0190a000-0000-7000-8008-000000000085';
const composeFile = 'services:\n  web:\n    image: example.invalid/web:1\n';
const environmentFile = 'EXAMPLE=synthetic-draft';

async function failedTransfer(page: Page) {
  let lists = 0;
  const queues: unknown[] = [];
  const reads: unknown[] = [];
  const receipt = { id, applicationId, deviceId: atlas.id, state: 'queued', reason: null, health: null };
  await onOperations(page, ['HostingApplyTargets'], route => {
    lists++;
    const applicationApplyTargets = lists === 1 ? [atlas] : lists === 2 ? [birch] : [birch, atlas];
    return route.fulfill({ json: { data: { applicationApplyTargets } } });
  });
  await onOperations(page, ['HostingQueueApply'], route => {
    queues.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { queueApplicationApply: receipt } } });
  });
  await onOperations(page, ['HostingApplyStatus'], route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const applicationApply = { ...receipt, state: 'failed', reason: 'secret_failed' };
    return route.fulfill({ json: { data: { applicationApply } } });
  });
  return { queues, reads, lists: () => lists };
}

for (const width of [320, 1280]) {
  test('H85: keep a failed file transfer on the original target when the only available device changes at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 760 });
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    const { queues, reads, lists } = await failedTransfer(page);
    const capture = (name: string) => page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
    await page.goto('/hosting');
    await page.getByRole('button', { name: 'Deploy Compose' }).click();
    const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
    const button = (name: string) => dialog.getByRole('button', { name, exact: true });
    const input = (name: string) => dialog.getByRole('textbox', { name });
    const target = dialog.getByRole('combobox', { name: 'Target device' });
    const variables = dialog.getByRole('radio', { name: 'Environment file' });
    await expect(target).toHaveValue(atlas.id);
    await input('Compose file').fill(composeFile);
    await variables.click();
    await input('Variables').fill(environmentFile);
    await dialog.getByText('Update an existing application', { exact: true }).click();
    await input('Application ID').fill(applicationId);
    await button('Review deployment').click();
    await button('Queue apply').press('Enter');
    const receipt = dialog.getByRole('region', { name: 'Deployment receipt' });
    await expect(receipt).toContainText('Submit a fresh apply');
    await expect(receipt).toContainText(id);
    await expect(dialog).not.toContainText(environmentFile);
    await capture('failed');
    await button('Close').focus();
    await page.keyboard.press('Tab');
    await expect(button('Prepare fresh apply')).toBeFocused();
    await page.keyboard.press('Enter');
    await expect.poll(lists).toBe(2);
    await expect(dialog.getByText('Finding devices ready for Compose…')).toHaveCount(0);
    await expect(target).toHaveCount(0);
    await expect(dialog.getByRole('alert')).toContainText('original device');
    await expect(button('Refresh devices')).toBeFocused();
    await expect(button('Refresh devices')).toHaveCSS('outline-style', 'solid');
    await capture('missing');
    await expect(button('Review deployment')).toBeDisabled();
    if (width === 320) await button('Refresh devices').tap();
    else await page.keyboard.press('Enter');
    await expect(target).toHaveValue(atlas.id);
    await expect(target).toBeFocused();
    await expect(input('Application ID')).toHaveValue(applicationId);
    await expect(input('Compose file')).toHaveValue('');
    await expect(dialog.getByRole('alert')).toHaveCount(0);
    await capture('restored');
    await variables.click();
    await expect(input('Variables')).toHaveValue('');
    await expect(button('Review deployment')).toBeDisabled();
    expect(lists()).toBe(3);
    expect(queues).toEqual([{ input: { deviceId: atlas.id, applicationId, composeFile, environmentFile, pull: true, keepPrevious: true } }]);
    // The installation row and receipt dialog each follow the same apply.
    expect(reads).toEqual([{ id }, { id }]);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const restored of [true, false]) {
  test('H85: preserve Apply ID focus when device refresh returns ' + (restored ? 'a device' : 'empty'), async ({ page, watch }, info) => {
    let reads = 0;
    let release!: () => void;
    const pending = new Promise<void>(resolve => { release = resolve; });
    await onOperations(page, ['HostingApplyTargets'], async route => {
      if (++reads === 2) await pending;
      const applicationApplyTargets = restored && reads === 2 ? [atlas] : [];
      return route.fulfill({ json: { data: { applicationApplyTargets } } });
    });
    await page.setViewportSize({ width: restored ? 390 : 1280, height: 810 });
    await page.goto('/hosting');
    await page.getByRole('button', { name: 'Deploy Compose' }).click();
    const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
    const refresh = dialog.getByRole('button', { name: 'Refresh devices' });
    await refresh.press('Enter');
    await expect(dialog.getByText('Finding devices ready for Compose…')).toBeVisible();
    await dialog.getByText('Track an apply', { exact: true }).press('Enter');
    const field = dialog.getByRole('textbox', { name: 'Apply ID' });
    await field.fill('draft-');
    release();
    if (restored) await expect(dialog.getByRole('combobox', { name: 'Target device' })).toHaveValue(atlas.id);
    else await expect(refresh).toBeVisible();
    await expect(field).toBeFocused();
    await page.keyboard.type('next');
    await expect(field).toHaveValue('draft-next');
    await expect(field).toBeInViewport({ ratio: 1 });
    await expect.poll(() => field.evaluate(input => {
      const box = input.getBoundingClientRect();
      return [box.top + 2, box.bottom - 2].every(y => document.elementFromPoint(box.left + box.width / 2, y) === input);
    })).toBe(true);
    await page.screenshot({ path: info.outputPath('track.png'), animations: 'disabled' });
    expect(reads).toBe(2);
    expect(watch.pageErrors).toEqual([]);
  });
}
