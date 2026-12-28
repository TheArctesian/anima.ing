import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function delaySibling(page: Page) {
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  let gpuReads = 0;
  let otherReads = 0;
  await onOperations(page, ['ContainerStorage'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { deviceId: string } };
    if (variables.deviceId === DEVICE_IDS.gpuBox) {
      gpuReads++;
      return route.fallback();
    }
    if (++otherReads === 2) await held;
    const message = otherReads === 1 ? 'Disk unavailable.' : 'Retry failed on build-box.';
    return route.fulfill({ json: { errors: [{ message, extensions: { code: 'CONFLICT' } }] } });
  });
  return { release, reads: () => [gpuReads, otherReads] };
}

for (const width of [390, 1280]) {
  const phone = width === 390;
  test.describe('HSE-015 storage machine switch at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('a pending sibling retry leaves the selected machine search usable', async ({ page, watch }, info) => {
      const fixture = await delaySibling(page);
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'light' : 'dark');
      await page.goto('/hosting/storage');
      const gpu = page.getByRole('group', { name: 'Storage by size on gpu-box' });
      const select = page.getByRole('combobox', { name: 'Machine', exact: true });
      const search = page.getByRole('searchbox', { name: 'Find a resource' });
      const retry = page.getByRole('button', { name: 'Retry storage on build-box' });
      const empty = page.getByText('No resources match in the available reports.');
      const clear = page.getByRole('button', { name: 'Clear filters' });
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css' });
      await expect(gpu).toBeVisible();
      await expect(retry).toBeVisible();
      try {
        if (phone) await retry.tap();
        else await retry.press('Enter');
        await expect.poll(fixture.reads).toEqual([1, 2]);
        await expect(page.getByText('Reading…', { exact: true })).toBeVisible();
        await search.fill('absent-volume');
        await expect(empty).toHaveCount(0);
        await select.selectOption(DEVICE_IDS.gpuBox);
        await expect(select).toHaveValue(DEVICE_IDS.gpuBox);
        await expect(empty).toBeVisible();
        await capture('filtered');
        await expect(clear).toBeInViewport({ ratio: 1 });
        await expect(gpu).toHaveCount(0);
        if (phone) await clear.tap();
        else await clear.press('Enter');
        await expect(select).toHaveValue('');
        await expect(search).toHaveValue('');
        await expect(gpu).toBeVisible();
        if (!phone) await expect(search).toBeFocused();
      } finally {
        fixture.release();
      }
      const error = page.getByRole('status').filter({ hasText: 'Retry failed on build-box.' });
      await expect(error).toBeVisible();
      await expect(retry).toBeVisible();
      await expect(gpu).toBeVisible();
      if (!phone) await expect(search).toBeFocused();
      await retry.evaluate(node => node.scrollIntoView({ block: 'center' }));
      await capture('failed');
      expect(fixture.reads()).toEqual([1, 2]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
