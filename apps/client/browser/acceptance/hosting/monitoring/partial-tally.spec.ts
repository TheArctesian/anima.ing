import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';
import { DEVICE_IDS } from '../../screens';
import { readings } from '../fixtures/readings';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function partialInventory(page: Page) {
  // Atlas has two containers belonging to one application. The second machine is online but slow.
  await readings(page, 'current');
  const ssh = { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } };
  const nodes = [
    { id: DEVICE_IDS.gpuBox, name: 'atlas', os: 'LINUX' },
    { id: DEVICE_IDS.macMini, name: 'mini', os: 'MACOS' },
  ];
  const edges = nodes.map(node => ({ node: { ...node, ssh, status: 'UP', metricsSource: 'DAEMON', readings: null } }));
  const pageInfo = { hasNextPage: false, endCursor: null };
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: { data: { devices: { edges, pageInfo } } } }));
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const reads = { atlas: 0, mini: 0 };
  await onOperations(page, ['Containers'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { deviceId: string } };
    if (variables.deviceId !== DEVICE_IDS.macMini) {
      reads.atlas++;
      return route.fallback();
    }
    if (++reads.mini === 1) {
      await held;
      return route.fulfill({ json: { errors: [{ message: 'Inventory unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    return route.fulfill({ json: { data: { containers: [] } } });
  });
  return { reads, release };
}

for (const [width, theme] of [[1280, 'light'], [390, 'dark']] as const) {
  test.describe('Machines at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('HSE-017 distinguish missing inventory from zero until a fleet refresh', async ({ page, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const { reads, release } = await partialInventory(page);
      const summary = page.locator('dl[aria-label="Hosting readiness"]');
      const online = summary.locator('div').filter({ hasText: 'Monitored online' }).locator('dd');
      const docker = summary.locator('div').filter({ hasText: 'Docker readable' }).locator('dd');
      const total = page.locator('dl[aria-label="Hosting readiness"] + span');
      const mini = page.locator('tr').filter({ has: page.getByRole('link', { name: 'mini', exact: true }) });
      const count = mini.locator('td[data-label="Applications"]');
      const refresh = page.getByRole('button', { name: 'Refresh', exact: true });
      try {
        await page.goto('/hosting/machines');
        await expect(online).toHaveText('2 of 2');
        await expect(docker).toHaveText(/^1\s*·\s*Still checking$/);
        await expect(total).toHaveText(/^1\s*application observed$/);
        await expect(count).toHaveText('Reading');
        await page.screenshot({ path: info.outputPath('checking.png'), scale: 'css' });
      } finally {
        release();
      }
      await expect(count).toHaveAccessibleName('Applications: Not read');
      await expect(mini.getByText('Docker unavailable')).toBeVisible();
      await expect(docker).toHaveText('1');
      await expect(total).toHaveText(/^1\s*application observed$/);
      await expect(total).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('incomplete.png'), scale: 'css' });
      if (phone) await refresh.tap();
      else await refresh.press('Enter');
      await expect(count).toHaveText('0');
      await expect(mini.getByText('Docker readable')).toBeVisible();
      await expect(docker).toHaveText('2');
      await expect(online).toHaveText('2 of 2');
      await expect(total).toHaveText(/^1\s*application$/);
      await expect(total).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('complete.png'), scale: 'css' });
      expect(reads).toEqual({ atlas: 2, mini: 2 });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
