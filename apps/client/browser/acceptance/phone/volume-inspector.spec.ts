import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

async function reachable(control: Locator) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return {
      fits: node.scrollWidth <= node.clientWidth && box.width >= 44 && box.height >= 44,
      visible: box.left >= 0 && box.right <= innerWidth,
      hit: [0.1, 0.9].every(x => [0.2, 0.8].every(y =>
        node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y)))),
    };
  }), { timeout: 2500, message: control.toString() }).toEqual({ fits: true, visible: true, hit: true });
}

async function prepare(page: Page, width: number, scale: number) {
  await page.addInitScript(size => {
    localStorage.setItem('anima.theme', size === 320 ? 'dark' : 'light');
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, width);
  await page.goto('/hosting/storage');
  await expect(page.getByRole('group', { name: 'Storage by size on gpu-box' })).toBeVisible();
  await page.evaluate(async size => {
    document.documentElement.style.fontSize = String(size) + '%';
    await document.fonts.ready;
  }, scale);
}

for (const [width, scale] of [[320, 100], [320, 200], [390, 100]] as const) {
  test(`H105: direct volume navigation at ${width}px and ${scale}% text`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 640 : 844 });
    await prepare(page, width, scale);
    const chart = page.getByRole('group', { name: 'Storage by size on gpu-box' });
    const volume = chart.getByRole('button', { name: /^Inspect ollama-data / });
    await reachable(volume);
    await volume.tap();
    const dialog = page.getByRole('dialog', { name: 'ollama-data' });
    const link = dialog.getByRole('link', { name: 'Open volume details' });
    await expect(dialog).toHaveCSS('opacity', '1');
    await expect(link).toBeVisible();
    await link.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: info.outputPath('inspector.png'), scale: 'css' });
    expect((await link.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await reachable(dialog.getByRole('link', { name: 'gpu-box', exact: true }));
    await reachable(link);
    await link.tap();
    await expect(dialog).toHaveCount(0);
    await expect(page).toHaveURL('/hosting/storage/' + DEVICE_IDS.gpuBox + '/volume?volume=ollama-data');
    const detail = page.getByRole('region', { name: 'Volume details' });
    await expect(detail.getByRole('heading', { name: 'ollama-data' })).toBeVisible();
    await expect(detail).toContainText('232.9MB');
    await expect(detail).toContainText('Attached');
    const back = detail.getByRole('link', { name: 'Back to Storage' });
    await reachable(detail.getByRole('link', { name: 'View machine' }));
    await reachable(detail.getByRole('button', { name: 'Refresh' }));
    expect(await detail.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
    await reachable(back);
    await page.screenshot({ path: info.outputPath('detail.png'), scale: 'css' });
    await back.press('Enter');
    await expect(page).toHaveURL('/hosting/storage');
    await expect(dialog).toBeVisible();
    await dialog.getByRole('button', { name: 'Close', exact: true }).press('Enter');
    await expect(dialog).toHaveCount(0);
    await expect(volume).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}
