import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { POLICY, POLICY_DEVICE } from '../../../src/lib/hosting/policy/fixtures/policy';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { onOperations } from '../steps';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/', import.meta.url));

for (const chosen of MODES.filter((mode) => !mode.dyslexic && [430, 1280].includes(mode.width))) {
  test.describe(`compute-policy-${chosen.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: chosen.width, height: HEIGHT }, colorScheme: chosen.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${chosen.folder}`, { recursive: true }));

    test('hosting-compute-policy.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(chosen));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      const machine = { id: POLICY_DEVICE, name: 'pop-os', status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } };
      await onOperations(page, ['HostingMachines'], (route) => route.fulfill({ json: {
        data: { devices: { edges: [{ node: machine }], pageInfo: { hasNextPage: false, endCursor: null } } },
      } }));
      await onOperations(page, ['Containers'], (route) => route.fulfill({ json: { data: { containers: [] } } }));
      const other = { ...POLICY, device: { id: 'm-nas' }, memorySharePercent: 99 };
      await onOperations(page, ['HostingComputePolicies'], (route) => route.fulfill({ json: { data: { devicePolicies: [other, POLICY] } } }));
      await onOperations(page, ['HostingSetComputePolicy'], (route) => {
        const request = route.request().postDataJSON() as { variables: Record<string, unknown> };
        expect(request.variables).toEqual({
          deviceId: POLICY_DEVICE,
          input: { memorySharePercent: 55, diskSharePercent: 80, quietHours: POLICY.quietHours, mainsOnly: true, idleOnly: true },
        });
        return route.fulfill({ json: { data: { setDevicePolicy: { ...POLICY, memorySharePercent: 55 } } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/machines/${POLICY_DEVICE}`);
      await expect(page.getByRole('navigation', { name: 'Hosting sections' })).toBeVisible();
      const policy = page.getByRole('region', { name: 'Compute policy' });
      await expect(policy.getByText('70%', { exact: true })).toBeVisible();
      await expect(policy.getByText('99%', { exact: true })).toHaveCount(0);
      await expect(policy.getByText('22:00–07:00 · America/Los_Angeles', { exact: true })).toBeVisible();
      await expect(policy.getByText('Mains only', { exact: true })).toBeVisible();
      await expect(policy.getByText('Idle only', { exact: true })).toBeVisible();
      await expect(policy.getByText('Change Takes work on this machine.')).toBeVisible();
      await policy.evaluate((panel) => panel.scrollIntoView({ block: 'nearest' }));
      await page.evaluate(() => document.fonts.ready);
      expect(await policy.evaluate((panel) => panel.scrollWidth - panel.clientWidth)).toBe(0);
      if (chosen.width === 1280) {
        const rows = await policy.locator('dl dt').evaluateAll((labels) => labels.map((label) => label.getBoundingClientRect().top));
        expect(new Set(rows).size).toBe(1);
      }
      await page.screenshot({ path: `${FOLDER}${chosen.folder}/hosting-compute-policy.png` });

      await policy.getByRole('button', { name: 'Edit policy' }).press('Enter');
      const memory = policy.getByRole('spinbutton', { name: 'Memory share (%)' });
      await expect(memory).toBeFocused();
      await expect(policy.getByRole('checkbox', { name: 'Set quiet hours' })).toBeChecked();
      await policy.evaluate((panel) => panel.scrollIntoView({ block: 'nearest' }));
      await page.screenshot({ path: `${FOLDER}${chosen.folder}/hosting-compute-policy-edit.png` });
      await memory.fill('55');
      await policy.getByRole('button', { name: 'Save policy' }).press('Enter');
      await expect(policy.getByRole('status')).toHaveText('Policy saved.');
      await expect(policy.getByRole('button', { name: 'Edit policy' })).toBeFocused();
      await expect(policy.getByText('55%', { exact: true })).toBeVisible();
      await expect(policy.getByText('Change Takes work on this machine.')).toBeVisible();
    });
  });
}
