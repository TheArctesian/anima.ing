import type { Locator, Page } from '@playwright/test';
import { POLICY, POLICY_DEVICE } from '../../../src/lib/hosting/policy/fixtures/policy';
import { expect, test } from '../../test-hub';
import { onOperations } from '../../gallery/steps';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function machineFixture(page: Page) {
  const machine = { id: POLICY_DEVICE, name: 'pop-os', status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } };
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: {
    data: { devices: { edges: [{ node: machine }], pageInfo: { hasNextPage: false, endCursor: null } } },
  } }));
  await onOperations(page, ['Containers'], route => route.fulfill({ json: { data: { containers: [] } } }));
}

async function policyFixture(page: Page) {
  await machineFixture(page);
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

const overnight = { start: '23:15', end: '06:45', timeZone: 'America/Argentina/Buenos_Aires' };

async function quietHoursFixture(page: Page, pending = Promise.resolve()) {
  await machineFixture(page);
  const writes: unknown[] = [];
  await onOperations(page, ['HostingComputePolicies'], route => route.fulfill({ json: { data: { devicePolicies: [POLICY] } } }));
  await onOperations(page, ['HostingSetComputePolicy'], async route => {
    const request = route.request().postDataJSON() as { variables: unknown };
    writes.push(request.variables);
    await pending;
    const setDevicePolicy = { ...POLICY, quietHours: writes.length === 1 ? null : overnight };
    return route.fulfill({ json: { data: { setDevicePolicy } } });
  });
  return writes;
}

async function captureSchedule(page: Page, target: Locator, state: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath(state + '.png'), scale: 'css', animations: 'disabled' });
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2));
  })).toBe(true);
}

for (const width of [320, 390, 1280]) {
  test('H71: cancel, remove and restore overnight quiet hours at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 740 });
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
    const writes = await quietHoursFixture(page);
    await page.goto('/hosting/machines/' + POLICY_DEVICE);
    const panel = page.getByRole('region', { name: 'Compute policy' });
    const edit = panel.getByRole('button', { name: 'Edit policy' });
    const save = panel.getByRole('button', { name: 'Save policy' });
    const quiet = panel.getByRole('checkbox', { name: 'Set quiet hours' });
    const toggle = () => width === 1280 ? quiet.press('Space') : quiet.tap();
    const activate = (button: Locator) => width === 1280 ? button.press('Enter') : button.tap();
    const start = panel.getByLabel('Start', { exact: true });
    const end = panel.getByLabel('End', { exact: true });
    const zone = panel.getByLabel('Time zone', { exact: true });
    await expect(edit).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    await activate(edit);
    await expect(quiet).toBeChecked();
    await start.fill('21:30');
    await toggle();
    await expect(start.or(end).or(zone)).toHaveCount(0);
    await activate(panel.getByRole('button', { name: 'Cancel' }));
    await expect(edit).toBeFocused();
    expect(writes).toEqual([]);
    await activate(edit);
    await expect(start).toHaveValue('22:00');
    await toggle();
    await activate(save);
    await expect(panel.getByRole('status')).toHaveText('Policy saved.');
    const expected = { memorySharePercent: 70, diskSharePercent: 80, mainsOnly: true, idleOnly: true };
    expect(writes).toEqual([{ deviceId: POLICY_DEVICE, input: { ...expected, quietHours: null } }]);
    await captureSchedule(page, panel.getByText('None set', { exact: true }), 'disabled');
    await activate(edit);
    await expect(quiet).not.toBeChecked();
    await toggle();
    await start.fill(overnight.start);
    await end.fill(overnight.end);
    await zone.fill(' ' + overnight.timeZone + ' ');
    await captureSchedule(page, end, 'editing');
    await activate(save);
    await expect(edit).toBeFocused();
    await expect(panel.getByRole('status')).toHaveText('Policy saved.');
    expect(writes).toEqual([
      { deviceId: POLICY_DEVICE, input: { ...expected, quietHours: null } },
      { deviceId: POLICY_DEVICE, input: { ...expected, quietHours: overnight } },
    ]);
    const summary = panel.getByText('23:15–06:45 · ' + overnight.timeZone, { exact: true });
    await captureSchedule(page, summary, 'restored');
    expect(await summary.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('H71: a delayed policy save preserves focus outside the form', async ({ browserName, page, watch }, info) => {
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  const writes = await quietHoursFixture(page, pending);
  await page.goto('/hosting/machines/' + POLICY_DEVICE);
  const panel = page.getByRole('region', { name: 'Compute policy' });
  const device = page.getByRole('link', { name: 'Device page', exact: true });
  await panel.getByRole('button', { name: 'Edit policy' }).press('Enter');
  await panel.getByRole('checkbox', { name: 'Set quiet hours' }).press('Space');
  await panel.getByRole('button', { name: 'Save policy' }).press('Enter');
  try {
    await expect.poll(() => writes.length).toBe(1);
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await page.getByRole('link', { name: '← Machines', exact: true }).press(tab);
    await expect(device).toBeFocused();
  } finally {
    release();
  }
  await expect(panel.getByRole('status')).toHaveText('Policy saved.');
  await expect(panel.getByText('None set', { exact: true })).toBeVisible();
  await expect(device).toBeFocused();
  await expect(device).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: info.outputPath('retained-focus.png'), scale: 'css', animations: 'disabled' });
  expect(watch.pageErrors).toEqual([]);
});
