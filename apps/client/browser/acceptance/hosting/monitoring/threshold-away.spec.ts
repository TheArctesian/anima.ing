import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function holdRefresh(page: Page) {
  const reads: unknown[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['DeviceThresholdMachineAlerts'], async route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (reads.length === 1) return route.fulfill({ json: { data: { deviceThresholdAlerts: [] } } });
    await held;
    return route.fulfill({ json: { errors: [{ message: 'Unavailable', extensions: { code: 'FORBIDDEN' } }] } });
  });
  return { reads, release };
}

async function captureFocus(target: Locator, name: string) {
  await expect(target).toBeFocused();
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const nav = document.getElementById('main-nav')?.getBoundingClientRect();
    const bottom = nav && nav.width > nav.height ? nav.top : innerHeight;
    return ring > 0 && box.top >= ring && box.bottom + ring <= bottom
      && box.left >= ring && box.right + ring <= innerWidth
      && [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Threshold refresh at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });
    test('H125: a delayed failed refresh preserves keyboard focus on Hide thresholds', async ({ page, watch }, info) => {
      await page.addInitScript(mode => localStorage.setItem('anima.theme', mode), theme);
      const { reads, release } = await holdRefresh(page);
      const device = DEVICE_IDS.gpuBox;
      await page.goto('/hosting/machines/' + device);
      const panel = page.getByRole('region', { name: 'CPU & memory thresholds' });
      const open = panel.getByRole('button', { name: 'Read thresholds' });
      const hide = panel.getByRole('button', { name: 'Hide thresholds' });
      const refresh = panel.getByRole('button', { name: 'Refresh', exact: true });
      const status = panel.getByRole('status');
      const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
      await open.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await open.press('Enter');
      await expect(status).toHaveText('No threshold rules for this device.');
      await expect(hide).toBeFocused();
      await page.keyboard.press('Shift+' + tab);
      await expect(refresh).toBeFocused();
      try {
        await page.keyboard.press('Enter');
        await expect.poll(() => reads.length).toBe(2);
        await expect(refresh).toHaveAttribute('aria-busy', 'true');
        await expect(refresh).toHaveAttribute('aria-disabled', 'true');
        await expect(refresh).toBeFocused();
        await page.keyboard.press('Enter');
        await expect(refresh).toHaveAttribute('aria-busy', 'true');
        expect(reads).toHaveLength(2);
        await expect(refresh).toBeFocused();
        await page.keyboard.press(tab);
        await captureFocus(hide, 'pending-away');
      } finally {
        release();
      }
      await expect(status).toHaveText('Threshold observations are unavailable for this device.');
      await expect(refresh).toHaveCount(0);
      await expect(hide).toHaveAttribute('aria-expanded', 'true');
      await captureFocus(hide, 'failed-away');
      await page.keyboard.press(tab);
      await captureFocus(panel.getByRole('button', { name: 'Read again' }), 'retry-next');
      expect(reads).toEqual([{ device }, { device }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
