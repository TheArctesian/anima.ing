import type { Locator } from '@playwright/test';
import { expectPhoneFrame, IPHONE } from '../../gallery/code-phone/phone-frame';
import { installSyntheticHub, type SyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const packs = [{ name: 'Internal', state: 'DISCHARGING' }, { name: 'Dock', state: 'CHARGING' }];
const operation = 'BatteryChargesAdded';

test.use({
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === DEVICE_IDS.macMini ? { ...device, batteries: packs } : device),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

function publish(hub: SyntheticHub, deviceId: string, charges: Record<string, number>) {
  const samples = Object.entries(charges).map(([label, value]) => ({ kind: 'BATTERY_PERCENT', label, value }));
  expect(hub.push(operation, { metricsAdded: { deviceId, samples } })).toBeGreaterThan(0);
}

async function capture(mark: Locator, name: string) {
  await mark.evaluate(node => node.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' }));
  await expect(mark).toBeInViewport({ ratio: 1 });
  await expect(mark.locator('svg[aria-hidden="true"]')).toBeVisible();
  await expect.poll(() => mark.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await mark.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function readings(hub: SyntheticHub, row: Locator) {
  const pending = row.getByRole('img', { name: 'Battery: Internal —, on battery; Dock —, charging', exact: true });
  await expect(pending).toHaveText('—');
  await expect(row.getByRole('meter')).toHaveCount(0);
  await capture(pending, 'awaiting-sample');
  await expect.poll(() => hub.recording.where({ channel: 'graphql-socket', operation }).length).toBeGreaterThan(0);
  publish(hub, DEVICE_IDS.macMini, { Internal: 20, Dock: 65 });
  const mark = row.getByRole('meter', { name: 'Battery', exact: true });
  await expect(mark).toHaveAttribute('aria-valuenow', '20');
  await expect(mark).toHaveAttribute('aria-valuetext', 'Internal 20 %, low, on battery; Dock 65 %, charging');
  await expect(mark).toHaveClass(/\blow\b/);
  await capture(mark, 'low-pack');
  const warning = await mark.locator('svg').innerHTML();

  // A sample for another device and an invalid charge must not replace the known Internal value.
  publish(hub, DEVICE_IDS.gpuBox, { Internal: 1 });
  publish(hub, DEVICE_IDS.macMini, { Internal: 101, Dock: 8 });
  await expect(mark).toHaveAttribute('aria-valuenow', '8');
  const spoken = 'Dock 8 %, charging; Internal 20 %, low, on battery';
  await expect(mark).toHaveAttribute('aria-valuetext', spoken);
  await expect(mark).toHaveAttribute('title', 'Battery: ' + spoken);
  await expect(mark).toHaveText('8 %');
  await expect(mark).not.toHaveClass(/\blow\b/);
  expect(await mark.locator('svg').innerHTML()).not.toEqual(warning);
  await capture(mark, 'charging-pack');
}

for (const width of [390, 800, 1280]) {
  const phone = width === 390;
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Agent usage battery at ' + String(width) + 'px in ' + theme, () => {
      test.use({ viewport: { width, height: 844 }, hasTouch: phone, colorScheme: theme,
        reducedMotion: theme === 'dark' ? 'reduce' : 'no-preference', ...(phone ? { userAgent: IPHONE } : {}) });

      test('MET-032: follow the lowest battery across live device batches without treating unknown values as zero', async ({ page, hub, watch }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/agents/usage');
        const usage = page.getByRole('dialog', { name: 'Agent usage' });
        const tab = usage.getByRole('tab', { name: /^Device/ });
        await expect(tab).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        if (phone) {
          await expectPhoneFrame(page);
          await tab.tap();
        } else await tab.press('Enter');
        await expect(tab).toHaveAttribute('aria-selected', 'true');
        const table = usage.getByRole('table', { name: 'By device' });
        const header = table.getByRole('rowheader').filter({ hasText: 'mac-mini' });
        await expect(header).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await readings(hub, header);
        if (phone) {
          await tab.press('Tab');
          await header.getByRole('button').focus();
          const panel = page.getByRole('status', { name: 'Sessions of mac-mini' });
          await expect(panel).toBeVisible();
          await expect.poll(() => panel.evaluate(element => {
            const bounds = element.getBoundingClientRect();
            return bounds.left >= 0 && bounds.right <= innerWidth && element.scrollWidth <= element.clientWidth;
          })).toBe(true);
          await page.screenshot({ path: test.info().outputPath('phone-sessions.png'), animations: 'disabled', scale: 'css' });
          const lastSession = panel.getByRole('listitem').last();
          await expect(lastSession).toBeAttached();
          await panel.evaluate(element => { element.scrollTop = element.scrollHeight; });
          await expect(lastSession).toBeInViewport({ ratio: 1 });
          await page.screenshot({ path: test.info().outputPath('phone-sessions-end.png'), animations: 'disabled', scale: 'css' });
        }
        const other = table.getByRole('rowheader').filter({ hasText: 'gpu-box' });
        await expect(other).toBeVisible();
        await expect(other.getByRole('meter')).toHaveCount(0);
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
}
