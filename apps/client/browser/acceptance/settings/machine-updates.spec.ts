import type { Locator, Page } from '@playwright/test';
import { onOperations, section } from '../../gallery/steps';
import { expect, test } from '../../test-hub';
import { expectUpdateDialog } from './update-dialog';

function fleet(paused: boolean) {
  const startedAt = '2026-12-18T09:00:00Z';
  const rollout = paused ? {
    id: 'r1', version: '1.2.0', automatic: false, state: 'PAUSED', firstDeviceId: 'alpha', stoppedFor: null, startedAt,
    steps: [
      { devices: ['alpha'], startedAt, goodAt: '2026-12-18T09:05:00Z' },
      { devices: ['bravo'], startedAt: null, goodAt: null },
    ],
  } : null;
  const updates = {
    hubVersion: '1.2.0', releases: [{ version: '1.2.0', target: 'linux-x86_64', restoreNeeded: false }],
    versionsInUse: paused ? [{ version: '1.2.0', machines: 1 }, { version: '1.1.0', machines: 1 }] : [{ version: '1.1.0', machines: 2 }],
    setting: { automatically: 'MACHINES', window: null }, releaseHost: null, rollout,
  };
  const edges = ['alpha', 'bravo'].map(name => {
    const done = paused && name === 'alpha';
    const state = !paused ? 'AVAILABLE' : done ? 'UP_TO_DATE' : 'WAITING_FOR_STEP';
    const node = {
      id: name, name, kind: 'server', metricsSource: 'DAEMON', metricsStale: false, daemonVersion: done ? '1.2.0' : '1.1.0',
      daemonBuild: { versionKnown: true, updater: 'UNIT' },
      update: { state, cause: null, told: null, available: paused ? null : '1.2.0', tries: null, held: false },
    };
    return { node };
  });
  return { updates, devices: { edges } };
}

async function prepare(page: Page, paused: boolean) {
  const writes: string[] = [];
  await onOperations(page, ['MachineUpdates'], route => route.fulfill({ json: { data: fleet(paused) } }));
  await onOperations(page, [
    'StartRollout', 'PauseRollout', 'StopRollout', 'RollBackRollout', 'SetUpdateSetting', 'HoldDeviceUpdate', 'TryDeviceUpdateAgain',
  ], route => {
    writes.push(route.request().method());
    return route.abort();
  });
  return writes;
}

async function capture(target: Locator, file: string) {
  const page = target.page();
  await page.evaluate(async () => { await document.fonts.ready; });
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await page.screenshot({ path: test.info().outputPath(file + '.png'), animations: 'disabled', scale: 'css' });
}

async function cancelAction(panel: Locator, action: string, message: string, file: string) {
  const button = panel.getByRole('button', { name: action, exact: true });
  await button.press('Enter');
  const dialog = panel.page().getByRole('dialog', { name: action + ' the rollout?' });
  await expect(dialog).toHaveAccessibleDescription(message);
  const cancel = dialog.getByRole('button', { name: 'Cancel' });
  await expect(cancel).toBeFocused();
  await expectUpdateDialog(dialog);
  await capture(cancel, file);
  await cancel.press('Enter');
  await expect(dialog).toBeHidden();
  await expect(button).toBeFocused();
  await expect(panel).toContainText('Paused. The next step starts after Continue.');
}

async function validateWindow(page: Page) {
  const form = page.getByRole('form', { name: 'Window of automatic updates' });
  const any = form.getByRole('radio', { name: 'Any time' });
  await expect(any).toBeChecked();
  await any.press('ArrowRight');
  const hours = form.getByRole('spinbutton', { name: 'Hours' });
  const save = form.getByRole('button', { name: 'Save changes' });
  await hours.fill('25');
  await expect(form.getByRole('alert')).toHaveText('Enter 1 to 24 hours.');
  await expect(save).toBeDisabled();
  await capture(hours, 'invalid-hours');
  await hours.fill('3');
  await expect(save).toBeEnabled();
  await form.getByRole('radio', { name: 'In a window' }).press('ArrowLeft');
  await expect(hours).toHaveCount(0);
  await expect(save).toBeDisabled();
}

async function reviewOffer(page: Page) {
  const writes = await prepare(page, false);
  const choices: (string | null)[] = [];
  await onOperations(page, ['RolloutPlan'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { firstDeviceId: string | null } };
    choices.push(variables.firstDeviceId);
    const order = variables.firstDeviceId === 'bravo' ? ['bravo', 'alpha'] : ['alpha', 'bravo'];
    const steps = order.map(name => ({ machines: [{ deviceName: name, deviceId: name, connected: true, hubComputer: false }] }));
    return route.fulfill({ json: { data: { rolloutPlan: { version: '1.2.0', refusal: null, steps } } } });
  });
  await page.goto('/devices');
  const notice = page.getByRole('status').filter({ hasText: 'Anima 1.2.0 is available for 2 machines' });
  const review = notice.getByRole('button', { name: 'Review update' });
  await expect(page.getByRole('button', { name: 'VNC to mac-mini' })).toBeVisible();
  await capture(review, 'review-offer');
  await review.press('Enter');
  await expect(page).toHaveURL(/\/settings#settings-machine-updates$/);
  await notice.getByRole('button', { name: 'Close' }).click();
  await expect(review).toHaveCount(0);
  const open = section(page, 'Machine updates').getByRole('button', { name: 'Update machines' });
  await open.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Update machines to 1.2.0' });
  await expect(dialog).toContainText('alpha updates first.');
  const first = dialog.getByRole('combobox', { name: 'First machine' });
  await expect(dialog.getByRole('button', { name: 'Update machines' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(first).toBeFocused();
  await first.selectOption('bravo');
  await expect(dialog).toContainText('bravo updates first.');
  await expect(dialog.getByRole('list', { name: 'Remaining steps' })).toContainText('Step 2 alpha');
  await expectUpdateDialog(dialog);
  await expect(first).toBeFocused();
  await expect(first).toHaveCSS('outline-style', 'solid');
  await capture(first, 'replanned');
  await dialog.getByRole('button', { name: 'Cancel' }).press('Enter');
  await expect(dialog).toBeHidden();
  await expect(open).toBeFocused();
  expect(choices).toEqual([null, 'bravo']);
  expect(writes).toEqual([]);
}

for (const theme of ['light', 'dark'] as const) {
  test.describe('Machine updates ' + theme, () => {
    test.use({ signedIn: true, viewport: { width: 1280, height: 900 }, timezoneId: 'UTC', reducedMotion: 'reduce' });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    });

    test('ROL-022 ROL-048: inspect a paused rollout, cancel stop and rollback, and validate a draft window', async ({ page, hub, watch }) => {
      const writes = await prepare(page, true);
      await page.goto('/settings#settings-machine-updates');
      const panel = section(page, 'Rollout of 1.2.0');
      await expect(panel).toContainText('Started by a person');
      await expect(panel).toContainText('Paused. The next step starts after Continue.');
      await expect(panel.getByRole('button', { name: 'Pause' })).toHaveCount(0);
      await expect(panel.getByText('Passed its check')).toBeVisible();
      await expect(panel.getByText('Waiting for its step')).toBeVisible();
      await capture(panel.getByRole('button', { name: 'Continue' }), 'paused');
      await cancelAction(panel, 'Stop', 'No other machine starts its update. The machines that have 1.2.0 keep it.', 'stop');
      await cancelAction(panel, 'Roll back', 'Each machine that has 1.2.0 goes back to its previous version.', 'rollback');
      await expect(page.getByRole('button', { name: 'Hold bravo' })).toBeEnabled();
      await validateWindow(page);
      expect(writes).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('ROL-025: review a machine offer and replan the first step without starting', async ({ page, hub, watch }) => {
      await reviewOffer(page);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('FRN-009: identify an older hub after all link reads fail and retry after compatibility returns', async ({ page, hub, watch }) => {
      let compatible = false;
      const reads: string[] = [];
      for (const operation of ['LinkDevices', 'LinkDevicesWithPresence', 'LinkDevicesBasic']) {
        await onOperations(page, [operation], route => {
          reads.push(operation);
          if (compatible) return route.fulfill({ json: { data: { linkDevices: [] } } });
          return route.fulfill({ json: { errors: [{ message: 'Unknown field "linkDevices" on type "Query".' }] } });
        });
      }
      await onOperations(page, ['LinkRelay'], route => route.fulfill({ json: { data: { linkRelay: null } } }));
      await onOperations(page, ['CompatibilityVersion'], route => route.fulfill({ json: { data: { updates: { hubVersion: '0.8.0' } } } }));
      await page.goto('/settings#settings-link-devices');
      const devices = section(page, 'Devices on the link');
      await expect(devices).toContainText('The hub answered but does not support the device list request.');
      await expect(devices).toContainText('Hub 0.8.0 · App version unavailable');
      const retry = devices.getByRole('button', { name: 'Retry', exact: true });
      await capture(retry, 'older-hub');
      compatible = true;
      await retry.press('Enter');
      await expect(devices).toContainText('No devices yet.');
      await expect(devices).not.toContainText('Hub 0.8.0');
      await expect(retry).toHaveCount(0);
      expect(reads).toEqual(['LinkDevices', 'LinkDevicesWithPresence', 'LinkDevicesBasic', 'LinkDevices']);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
