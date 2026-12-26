import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../screens';

const states = ['DOWN', 'DEGRADED', 'UNKNOWN', 'MAINTENANCE'] as const;

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map((device, index) => ({
          ...device, name: 'lab-' + device.name, status: states[index] ?? 'UP',
        })),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function open(page: Page, width: number) {
  await page.addInitScript(size => {
    localStorage.setItem('anima.theme', size === 320 ? 'light' : 'dark');
    if (size === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, width);
  await page.goto('/devices');
  const group = page.getByRole('group', { name: 'Show devices by status' });
  await expect(group.getByRole('button')).toHaveCount(5);
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  return group;
}

for (const width of [320, 390]) {
  test.describe('DS-07: phone status filters at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: width === 320 ? 568 : 844 } });

    test('five status buttons fit at 200% and remain reachable in tab order', async ({ page, watch }) => {
      const group = await open(page, width);
      const search = page.getByRole('searchbox', { name: 'Search by name' });
      await page.screenshot({ path: test.info().outputPath('filters.png'), scale: 'css', animations: 'disabled' });
      expect(await search.evaluate(input => {
        const styles = getComputedStyle(input, '::placeholder');
        const canvas = document.createElement('canvas').getContext('2d');
        if (!canvas) throw new Error('Missing canvas context');
        canvas.font = styles.fontWeight + ' ' + styles.fontSize + ' ' + styles.fontFamily;
        return canvas.measureText(input.getAttribute('placeholder') ?? '').width <= input.clientWidth;
      })).toBe(true);
      await search.focus();
      await page.keyboard.press('Tab');
      await expect(page.getByRole('button', { name: 'Add device', exact: true })).toBeFocused();
      for (const name of [/1 down/i, /1 degraded/i, /1 unknown/i, /1 in maintenance/i, /4 up/i]) {
        await page.keyboard.press('Tab');
        const action = group.getByRole('button', { name });
        await expect(action).toBeFocused();
        await expect.poll(() => action.evaluate(node => {
          const box = node.getBoundingClientRect();
          return {
            fits: node.scrollHeight <= node.clientHeight && node.scrollWidth <= node.clientWidth,
            target: box.width >= 44 && box.height >= 44,
            reachable: [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
              node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y)))),
          };
        }), { timeout: 2000 }).toEqual({ fits: true, target: true, reachable: true });
      }
      expect(watch.pageErrors).toEqual([]);
    });

    test('a live change keeps search focused and lets a tap filter the updated counts', async ({ page, hub, watch }) => {
      const group = await open(page, width);
      const search = page.getByRole('searchbox', { name: 'Search by name' });
      await search.fill('lab');
      await expect(page).toHaveURL(url => url.searchParams.get('q') === 'lab');
      await expect.poll(() => hub.recording.where({ channel: 'graphql-socket', operation: 'DeviceStatusChanged' }).length).toBeGreaterThan(0);
      expect(hub.push('DeviceStatusChanged', {
        deviceStatusChanged: { deviceId: DEVICE_IDS.macMini, status: 'DOWN', at: '2026-12-25T10:00:00Z' },
      })).toBeGreaterThan(0);
      const down = group.getByRole('button', { name: /2 down/i });
      await expect(down).toBeVisible();
      await expect(group.getByRole('button', { name: /unknown/i })).toHaveCount(0);
      await expect(search).toBeFocused();
      await expect(search).toHaveValue('lab');
      await down.tap();
      await expect(page).toHaveURL(url => url.searchParams.get('q') === 'lab' && url.searchParams.get('status') === 'DOWN');
      await expect(group.getByRole('button', { name: /down/i })).toHaveAttribute('aria-pressed', 'true');
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
