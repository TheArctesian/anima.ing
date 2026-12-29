import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function installReport(page: Page) {
  const common = { repository: 'worker', containerCount: 0, sharedSize: '120MB' };
  const images = [
    { ...common, id: 'sha256:' + 'a'.repeat(64), tag: 'current', size: '470MB', uniqueSize: '350MB', containers: ['jobs'] },
    { ...common, id: 'sha256:' + 'b'.repeat(64), tag: 'old', size: '210MB', uniqueSize: '90MB', containers: [] },
  ];
  let reads = 0;
  await onOperations(page, ['ContainerStorage'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { deviceId: string } };
    if (variables.deviceId !== DEVICE_IDS.gpuBox) return route.fallback();
    reads++;
    return route.fulfill({ json: { data: { containerStorage: { volumes: [], usage: [], images } } } });
  });
  return () => reads;
}

async function reveal(control: Locator, screenshot?: string) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  if (screenshot) await capture(control.page(), screenshot);
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const { width, height, left, top } = node.getBoundingClientRect();
    const targets = [0.1, 0.9].flatMap(x => [0.1, 0.9].map(y => {
      const hit = document.elementFromPoint(left + x * width, top + y * height);
      return { x, y, inside: node.contains(hit), tag: hit?.tagName, id: hit?.id, classes: hit?.className };
    }));
    return { width, height, left, top, targets, largeEnough: width >= 44 && height >= 44, clear: targets.every(hit => hit.inside) };
  })).toEqual(expect.objectContaining({ largeEnough: true, clear: true }));
}

async function checkFilters(page: Page) {
  const group = page.getByRole('radiogroup', { name: 'Show', exact: true });
  await expect(group.getByRole('radio')).toHaveCount(4);
  expect(await group.evaluate(node => {
    const bounds = node.getBoundingClientRect();
    return Array.from(node.querySelectorAll('[role="radio"]'), option => {
      const box = option.getBoundingClientRect();
      return box.width >= 44 && box.height >= 44 && box.left >= bounds.left && box.right <= bounds.right &&
        box.top >= bounds.top && box.bottom <= bounds.bottom;
    });
  })).toEqual([true, true, true, true]);
}

async function focusByTab(control: Locator) {
  const { keyboard } = control.page();
  const alt = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+' : '';
  await control.focus();
  await keyboard.press(alt + 'Shift+Tab');
  await expect(control).not.toBeFocused();
  await keyboard.press(alt + 'Tab');
  await expect(control).toBeFocused();
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect(control).not.toHaveCSS('outline-width', '0px');
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function inspect(tile: Locator, phone: boolean) {
  const page = tile.page();
  if (phone) await tile.tap();
  else await page.keyboard.press('Enter');
  const report = page.getByRole(phone ? 'dialog' : 'complementary', { name: 'worker:current', exact: true });
  await expect(report.getByRole('heading', { name: 'Image usage' })).toBeVisible();
  const warning = report.getByText('Reports disagree', { exact: true });
  await expect(warning).toBeInViewport({ ratio: 1 });
  await expect(report.getByText('350MB', { exact: true })).toBeVisible();
  await expect(report.getByText(/Shared layers may remain/)).toBeVisible();
  await expect(report.getByRole('link', { name: 'Open volume details' })).toHaveCount(0);
  await capture(page, 'image-usage');
  if (phone) await report.getByRole('button', { name: 'Close', exact: true }).tap();
  else await report.getByRole('button', { name: 'Close inspector' }).press('Enter');
  await expect(report).toHaveCount(0);
  await expect(tile).toBeFocused();
  await expect(tile).toHaveAttribute('aria-pressed', 'false');
}

for (const [width, theme] of [[1280, 'light'], [390, 'dark']] as const) {
  test.describe('Storage at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('H104: conflicting image reports stay out of Not used', async ({ page, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const reads = await installReport(page);
      await page.goto('/hosting/storage');
      const chart = page.getByRole('group', { name: 'Storage by size on gpu-box' });
      const tile = chart.getByRole('button', { name: 'Inspect worker:current on gpu-box, 350MB', exact: true });
      const current = page.getByRole('button', { name: 'worker:current', exact: true });
      const old = page.getByRole('button', { name: 'worker:old', exact: true });
      await expect(page.locator('tr').filter({ has: current }).getByText('Reports disagree')).toBeVisible();
      await expect(page.locator('tr').filter({ has: old }).getByText('Not used')).toBeVisible();
      await expect(tile).toContainText('Reports disagree');
      await expect(tile).not.toContainText('Not used');
      if (!phone) await focusByTab(tile);
      await reveal(tile);
      await capture(page, 'inventory');
      await inspect(tile, phone);

      const unused = page.getByRole('radio', { name: /Not used/ });
      if (phone) {
        await reveal(unused, 'unused-filter');
        await checkFilters(page);
        await unused.tap();
      } else await unused.press('Space');
      await expect(unused).toHaveAttribute('aria-checked', 'true');
      await expect(current).toHaveCount(0);
      await expect(tile).toHaveCount(0);
      await expect(old).toBeVisible();
      await expect(chart.getByRole('button')).toHaveCount(1);
      if (phone) {
        await focusByTab(unused);
        await reveal(unused, 'unused-selected');
      }
      await reveal(chart.getByRole('button', { name: 'Inspect worker:old on gpu-box, 90MB', exact: true }));
      await capture(page, 'unused');
      expect(reads()).toBe(1);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
