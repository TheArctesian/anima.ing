import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../../screens';

const id = DEVICE_IDS.gpuBox;
const work = { onAtMachine: true, onInHub: false, heldOffUntil: null, excluded: false };

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === id ? { ...row, metricsSource: 'DAEMON', work } : row),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function keyboardOutline(control: Locator): Promise<void> {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => {
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
  })).toBe(true);
}

async function aboveNavigation(target: Locator): Promise<void> {
  const nav = target.page().getByRole('navigation', { name: 'Main', exact: true });
  await expect.poll(async () => {
    const [box, bar] = await Promise.all([target.boundingBox(), nav.boundingBox()]);
    return box !== null && bar !== null && box.y + box.height <= bar.y;
  }).toBe(true);
}

for (const [width, theme] of [[1280, 'light'], [390, 'dark']] as const) {
  test.describe('Hosting work settings at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('H229: review the same machine’s Work card without enabling work', async ({ page, hub, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting/machines/' + id);
      const readiness = page.getByRole('region', { name: 'Hosting readiness' });
      await expect(readiness.getByText('Device on · Hub off', { exact: true })).toBeVisible();
      const link = readiness.getByRole('link', { name: 'Review device work settings' });
      const destination = '/devices/' + id + '#overview-work';
      await expect(link).toHaveAttribute('href', destination);
      await link.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
      if (phone) await aboveNavigation(link);
      else {
        // macOS WebKit uses Option+Tab to include links in keyboard traversal.
        const option = process.platform === 'darwin' && page.context().browser()?.browserType().name() === 'webkit';
        await link.focus();
        await page.keyboard.press(option ? 'Alt+Shift+Tab' : 'Shift+Tab');
        await expect(link).not.toBeFocused();
        await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
        await keyboardOutline(link);
      }
      await page.screenshot({ path: info.outputPath('work-step.png'), scale: 'css' });
      if (phone) await link.tap();
      else await page.keyboard.press('Enter');

      await expect(page).toHaveURL(destination);
      // Let the open disclosure finish loading before asking the engine for its accessibility tree.
      await page.locator('details[open] section[aria-labelledby="overview-work"][aria-busy="false"] #overview-work')
        .waitFor({ state: 'attached' });
      const heading = page.getByRole('heading', { name: 'Work', exact: true });
      const toggle = page.locator('[role="switch"][aria-labelledby="overview-work-on"]');
      await expect(page.locator('details').filter({ has: heading })).toHaveJSProperty('open', true);
      await expect(toggle).toHaveAccessibleName('Takes work');
      await expect(toggle).toBeEnabled();
      await expect(toggle).toHaveAttribute('aria-checked', 'false');
      await expect(heading).toBeFocused();
      await expect(heading).toBeInViewport({ ratio: 1 });
      await expect(toggle).toBeInViewport({ ratio: 1 });
      if (phone) await aboveNavigation(toggle);
      else await keyboardOutline(heading);
      await page.screenshot({ path: info.outputPath('work-card.png'), scale: 'css' });
      expect(hub.recording.where({ operation: 'SetMachineWork' })).toHaveLength(0);
      expect(hub.recording.where({ operation: 'SetMachineWorkExcluded' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
