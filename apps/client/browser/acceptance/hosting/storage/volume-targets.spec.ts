import type { Locator } from '@playwright/test';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const machine = DEVICE_IDS.gpuBox;
test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === machine
          ? { ...row, ssh: { ...(row.ssh as Record<string, unknown>), credentialStored: true } }
          : row),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function volumeTarget(control: Locator, touch: boolean, path: string) {
  await expect(control).toBeVisible();
  await control.evaluate(async node => {
    await document.fonts.ready;
    node.scrollIntoView({ block: 'center' });
  });
  await expect(control).toBeInViewport({ ratio: 1 });
  const target = await control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return {
      width: box.width, height: box.height, coarse: matchMedia('(pointer: coarse)').matches,
      hit: [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
        node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y)))),
    };
  });
  expect(target.coarse).toBe(touch);
  expect(target.hit).toBe(true);
  await control.page().screenshot({ path, scale: 'css', animations: 'disabled' });
  if (touch) {
    expect(Math.min(target.width, target.height), JSON.stringify(target)).toBeGreaterThanOrEqual(44);
    await control.tap();
  } else {
    expect(target.height).toBeLessThan(44);
    await control.click();
  }
}

for (const width of [390, 800, 1280]) {
  const touch = width !== 1280;
  test.describe('Volume row targets at ' + String(width) + 'px', () => {
    test.use({ hasTouch: touch, viewport: { width, height: 900 } });
    test('HSE-015: open the same volume from the machine link and fleet inspector', async ({ page, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), width === 800 ? 'dark' : 'light');
      const details = '/hosting/storage/' + machine + '/volume?volume=ollama-data';
      await page.goto('/hosting/machines/' + machine);
      const section = page.getByRole('region', { name: 'Volumes', exact: true });
      await volumeTarget(section.getByRole('link', { name: 'ollama-data', exact: true }), touch, info.outputPath('machine.png'));
      await expect(page).toHaveURL(details);
      await expect(page.getByRole('heading', { name: 'ollama-data', exact: true })).toBeVisible();
      await page.goto('/hosting/storage');
      const row = page.getByRole('button', { name: 'ollama-data', exact: true });
      await volumeTarget(row, touch, info.outputPath('fleet.png'));
      const open = page.getByRole('link', { name: 'Open volume details', exact: true });
      await expect(open).toBeVisible();
      await expect(open).toHaveAttribute('href', details);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
