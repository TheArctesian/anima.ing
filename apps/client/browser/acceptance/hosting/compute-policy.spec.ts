import type { Page } from '@playwright/test';
import { POLICY, POLICY_DEVICE } from '../../../src/lib/hosting/policy/fixtures/policy';
import { expect, test } from '../../test-hub';
import { onOperations } from '../../gallery/steps';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function policyFixture(page: Page) {
  const machine = { id: POLICY_DEVICE, name: 'pop-os', status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } };
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: {
    data: { devices: { edges: [{ node: machine }], pageInfo: { hasNextPage: false, endCursor: null } } },
  } }));
  await onOperations(page, ['Containers'], route => route.fulfill({ json: { data: { containers: [] } } }));
  let failed = false;
  const other = { ...POLICY, device: { id: 'm-nas' }, memorySharePercent: 99 };
  await onOperations(page, ['HostingComputePolicies'], route => {
    if (failed) return route.fulfill({ json: { data: { devicePolicies: [other, POLICY] } } });
    failed = true;
    return route.fulfill({ json: { errors: [{ message: 'Policy unavailable', extensions: { code: 'CONFLICT' } }] } });
  });
  const writes: unknown[] = [];
  await onOperations(page, ['HostingSetComputePolicy'], route => {
    const request = route.request().postDataJSON() as { variables: unknown };
    writes.push(request.variables);
    const setDevicePolicy = writes.length === 1 ? other : { ...POLICY, localOnly: true };
    return route.fulfill({ json: { data: { setDevicePolicy } } });
  });
  return writes;
}

for (const width of [320, 1280]) {
  test('H71: recover from a failed policy read and a different machine response at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 740 });
    await page.addInitScript(narrow => {
      localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
      if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, phone);
    const writes = await policyFixture(page);
    await page.goto('/hosting/machines/' + POLICY_DEVICE);
    const panel = page.getByRole('region', { name: 'Compute policy' });
    const activate = async (name: string) => {
      const button = panel.getByRole('button', { name });
      if (phone) await button.tap();
      else await button.press('Enter');
    };
    await expect(panel.getByRole('alert')).toBeVisible();
    await activate('Read again');
    await expect(panel.getByText('70%', { exact: true })).toBeVisible();
    await expect(panel.getByRole('heading', { name: 'Compute policy' })).toBeFocused();
    await activate('Edit policy');
    const memory = panel.getByRole('spinbutton', { name: 'Memory share (%)' });
    await expect(memory).toBeFocused();
    const local = panel.getByRole('checkbox', { name: 'Keep model inference local to this machine' });
    if (phone) {
      const targets = await panel.evaluate(node =>
        Array.from(node.querySelectorAll('label.choice'), label => label.getBoundingClientRect().height));
      expect(targets).toHaveLength(4);
      expect(Math.min(...targets)).toBeGreaterThanOrEqual(44);
      await local.tap();
    } else await local.press('Space');
    await activate('Save policy');
    const alert = panel.getByRole('alert');
    await expect(alert).toContainText('The hub returned a different machine.');
    await expect(panel.getByRole('status')).toHaveCount(0);
    await expect(memory).toHaveValue('70');
    await expect(local).toBeChecked();
    await expect(local).toHaveAccessibleDescription(/Local models can still run/);
    const guidance = panel.getByText(/Local models can still run/);
    expect(await guidance.evaluate(node => getComputedStyle(node).color)).not.toBe(await alert.evaluate(node => getComputedStyle(node).color));
    await page.evaluate(() => document.fonts.ready);
    const save = panel.getByRole('button', { name: 'Save policy' });
    await expect(save).toBeInViewport({ ratio: 1 });
    expect(await save.evaluate(node => innerHeight - node.getBoundingClientRect().bottom)).toBeGreaterThanOrEqual(4);
    await page.screenshot({ path: test.info().outputPath('mismatch.png'), animations: 'disabled', scale: 'css' });
    await expect(alert).toBeInViewport({ ratio: 1 });
    await activate('Save policy');
    await expect(panel.getByRole('status')).toHaveText('Policy saved.');
    await expect(panel.getByText('Local only', { exact: true })).toBeVisible();
    await expect(panel.getByRole('button', { name: 'Edit policy' })).toBeFocused();
    const expected = { deviceId: POLICY_DEVICE, input: {
      memorySharePercent: 70, diskSharePercent: 80, quietHours: POLICY.quietHours, mainsOnly: true, idleOnly: true, localOnly: true,
    } };
    expect(writes).toEqual([expected, expected]);
    expect(watch.pageErrors).toEqual([]);
  });
}
