import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../../screens';
import { openOverview, prepare } from './phone';

const deviceId = DEVICE_IDS.gpuBox;
const address = 'workstation-east.example.invalid';
const longName = 'WorkstationGatewayReachability';
const samples = [
  { id: 'primary', name: longName, status: 'UP', paused: false },
  { id: 'secondary', name: 'Backup', status: 'DOWN', paused: true },
  { id: 'service', name: 'Web', status: 'DOWN', message: 'No reply', paused: false },
];

async function shot(page: Page, name: string): Promise<void> {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

function overview(width: number, count: number): void {
  test('expanded Overview with ' + String(count) + ' checks', async ({ page, watch }) => {
    await openOverview(page, width);
    const summary = page.locator('.health summary');
    await expect(summary).toContainText(count === 0 ? 'No active checks' : 'checks passing');
    await summary.press('Enter');
    await expect(page.locator('.health')).toHaveAttribute('open', '');
    const checks = page.locator('.phone-device-checks');
    await expect(checks.locator('li')).toHaveCount(count);
    if (count === 0) {
      await expect(page.locator('#phone-checks')).toHaveCount(0);
    } else {
      await checks.evaluate(el => el.scrollIntoView({ block: 'center' }));
      await shot(page, 'checks');
      await expect(checks.locator('.name').first()).toHaveText(longName);
      await expect(checks.locator('.value')).toHaveText(count === 3 ? ['14 ms', 'Paused', 'Down'] : ['14 ms']);
      const overflow = await checks.locator('li, .name, .value').evaluateAll(nodes => nodes.flatMap(el => {
        const x = el.scrollWidth - el.clientWidth;
        const y = el.scrollHeight - el.clientHeight;
        return x > 0 || y > 0 ? [{ text: el.textContent, x, y }] : [];
      }));
      expect(overflow).toEqual([]);
    }
    await summary.press('Enter');
    await expect(page.locator('.health')).not.toHaveAttribute('open');
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [width, count] of [[320, 3], [390, 1], [600, 0]] as const) {
  test.describe('DS-14: device detail at ' + String(width) + 'px', () => {
    test.use({
      reducedMotion: 'reduce', hasTouch: true,
      hub: async ({ context }, use) => {
        const hub = await installSyntheticHub(context, {
          fixtures: loaded => ({
            ...loaded,
            // The synthetic hub returns fixture order. Mirror the hub's STATUS sort after changing one device.
            devices: loaded.devices.map(row => row.id === deviceId
              ? { ...row, host: address, status: count === 3 ? 'DOWN' : 'UP' } : row)
              .sort((a, b) => Number(b.status === 'DOWN') - Number(a.status === 'DOWN')),
            checks: samples.slice(0, count).map(sample => ({ ...loaded.checks[0], ...sample, deviceId })),
          }),
        });
        await hub.signIn();
        await use(hub);
      },
    });
    test.beforeEach(async ({ page }) => {
      await prepare(page, width);
      if (width === 390) await page.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
    });

    overview(width, count);
  });
}

// A day count or response time alone cannot convey the state of a check.
test.describe('DS-14: device readings without colour', () => {
  test.use({
    reducedMotion: 'reduce', hasTouch: true,
    hub: async ({ context }, use) => {
      const hub = await installSyntheticHub(context, {
        fixtures: loaded => ({
          ...loaded,
          checks: [
            { id: 'expiry', name: 'TLS', status: 'DEGRADED', certificateDaysLeft: 5 },
            { id: 'renew', name: 'Domain', status: 'DOWN', domainDaysLeft: -1 },
            { id: 'service', name: 'Ping', status: 'UP' },
            { id: 'held', name: 'Backup', status: 'DOWN', certificateDaysLeft: 2, paused: true },
          ].map(row => ({ ...loaded.checks[0], deviceId, ...row })),
        }),
      });
      await hub.signIn();
      await use(hub);
    },
  });

  for (const width of [320, 390]) {
    test('read check states alongside their values at ' + String(width) + 'px', async ({ page, watch }) => {
      await prepare(page, width);
      if (width === 390) await page.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
      await openOverview(page, width);
      const summary = page.locator('.health summary');
      await expect(summary).toContainText('checks passing');
      await summary.tap();
      const section = page.getByRole('region', { name: 'Check readings' });
      const rows = section.getByRole('listitem');
      await expect(rows).toHaveCount(4);
      await rows.first().evaluate(el => el.scrollIntoView({ block: 'center' }));
      await shot(page, 'expiry');
      const readings = [['TLS', 'Degraded', '5 d'], ['Domain', 'Down', '-1 d'], ['Ping', 'Up', '14 ms'], ['Backup', 'Paused']];
      for (const [index, words] of readings.entries()) {
        const row = rows.nth(index);
        await row.evaluate(el => el.scrollIntoView({ block: 'center' }));
        const accessible = await row.ariaSnapshot();
        for (const word of words) {
          await expect(row.getByText(word, { exact: true })).toBeVisible();
          expect(accessible).toContain(word);
        }
        const overflow = await row.evaluate(el => [el, ...el.querySelectorAll('span')].flatMap(part => {
          const x = part.scrollWidth - part.clientWidth;
          const y = part.scrollHeight - part.clientHeight;
          return x > 0 || y > 0 ? [{ text: part.textContent, name: part.className, x, y }] : [];
        }));
        expect(overflow).toEqual([]);
      }
      await expect(rows.last()).not.toContainText(/2 d|Down/);
      await shot(page, 'paused');
      const counts = page.getByRole('region', { name: 'Checks', exact: true }).locator('dl');
      await expect(counts.locator('dt')).toHaveText(['Down', 'Degraded', 'Up', 'Paused']);
      await expect(counts.locator('dd')).toHaveText(['1', '1', '1', '1']);
      await summary.press('Enter');
      await expect(page.locator('.health')).not.toHaveAttribute('open');
      await expect(summary).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });
  }
});
