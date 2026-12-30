import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';

const version = '0.2.5';
const writes = ['StartRollout', 'PauseRollout', 'StopRollout', 'RollBackRollout', 'HoldDeviceUpdate', 'TryDeviceUpdateAgain', 'SetUpdateSetting'];
const fleet = [
  { id: 'atlas', name: 'Atlas', kind: 'server', metricsStale: false },
  { id: 'birch', name: 'Birch', kind: 'server', metricsStale: false },
  { id: 'cedar', name: 'Cedar', kind: 'server', metricsStale: true },
  { id: 'hub', name: 'Harbour', kind: 'hub', metricsStale: false },
];

async function syntheticUpdates(page: Page) {
  const attempts: string[] = [];
  const choices: unknown[] = [];
  await onOperations(page, writes, async route => {
    attempts.push(route.request().url());
    await route.abort();
  });
  const edges = fleet.map(device => ({ node: {
    ...device, metricsSource: 'DAEMON', daemonVersion: '0.2.4', daemonBuild: { versionKnown: true, updater: 'UNIT' },
    update: { state: 'AVAILABLE', cause: null, told: null, available: version, tries: null, held: false },
  } }));
  const updates = {
    hubVersion: version, releases: [{ version, target: 'linux-x86_64', restoreNeeded: false }],
    versionsInUse: [{ version: '0.2.4', machines: edges.length }], rollout: null, releaseHost: null,
    setting: { automatically: 'MACHINES', window: null },
  };
  await onOperations(page, ['MachineUpdates'], route => route.fulfill({ json: { data: { updates, devices: { edges } } } }));
  await onOperations(page, ['RolloutPlan'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { version: string; firstDeviceId: string | null } };
    choices.push(variables);
    const refused = variables.firstDeviceId === 'birch';
    const steps = fleet.map(device => ({ machines: [{
      deviceId: device.id, deviceName: device.name, connected: !device.metricsStale, hubComputer: device.kind === 'hub',
    }] }));
    const rolloutPlan = { version, refusal: refused ? 'FIRST_MACHINE' : null, steps: refused ? [] : steps };
    await route.fulfill({ json: { data: { rolloutPlan } } });
  });
  return { choices, attempts };
}

async function exposed(item: Locator) {
  await expect(item).toBeInViewport({ ratio: 1 });
  await expect.poll(() => item.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
}

async function center(item: Locator) {
  await item.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await exposed(item);
}

async function capture(page: Page, name: string) {
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function review(page: Page) {
  const notice = page.getByRole('status').filter({ hasText: 'Anima 0.2.5 is available for 4 machines' });
  const open = notice.getByRole('button', { name: 'Review update', exact: true });
  await exposed(open);
  await capture(page, 'notice');
  await open.tap();
  await expect(page).toHaveURL(/\/settings#settings-machine-updates$/);
  await notice.getByRole('button', { name: 'Close', exact: true }).tap();
  await expect(notice).toHaveCount(0);
  const list = page.getByRole('list', { name: 'Machines', exact: true });
  await expect(list.getByRole('listitem')).toHaveCount(4);
  for (const device of fleet) {
    const row = list.getByRole('listitem').filter({ hasText: device.name });
    await expect(row).toContainText('Update available');
    await expect(row.getByRole('button', { name: 'Hold ' + device.name, exact: true })).toBeEnabled();
  }
  await center(list.getByRole('button', { name: 'Hold Birch' }));
  await capture(page, 'machines');
}

async function solidReview(dialog: Locator) {
  await expect(dialog).toHaveCSS('opacity', '1');
  const backing = dialog.locator(':scope > .glass-layer[data-solid]');
  await expect(backing).toHaveCSS('opacity', '1');
  await expect(backing).toHaveCSS('background-color', /^rgb\(\d+, \d+, \d+\)$/);
}

async function preview(page: Page) {
  const opener = page.getByRole('button', { name: 'Update machines', exact: true });
  await center(opener);
  await opener.tap();
  const dialog = page.getByRole('dialog', { name: 'Update machines to 0.2.5' });
  await solidReview(dialog);
  const first = dialog.getByRole('combobox', { name: 'First machine' });
  const remaining = dialog.getByRole('list', { name: 'Remaining steps' });
  const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
  await expect(first.locator('option')).toHaveText(['Chosen by the hub', 'Atlas', 'Birch']);
  await expect(dialog.getByText('Atlas updates first.')).toBeVisible();
  await expect(remaining.getByRole('listitem')).toHaveText(['Step 2 Birch', 'Step 3 Cedar', "Step 4 Harbour, the hub's own computer"]);
  await expect(dialog.getByText('1 machine is not connected. It updates when it connects.')).toBeVisible();
  await exposed(first);
  await exposed(cancel);
  await capture(page, 'steps');
  await first.selectOption('birch');
  const reason = dialog.getByRole('status').filter({ hasText: 'This machine cannot go first.' });
  await expect(remaining).toHaveCount(0);
  await expect(dialog.getByText('Atlas updates first.')).toHaveCount(0);
  await solidReview(dialog);
  await exposed(reason);
  await exposed(cancel);
  await capture(page, 'refused');
  await cancel.tap();
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeEnabled();
}

async function windowDraft(page: Page) {
  const form = page.getByRole('form', { name: 'Window of automatic updates' });
  const any = form.getByRole('radio', { name: 'Any time', exact: true });
  const windowChoice = form.getByRole('radio', { name: 'In a window', exact: true });
  const save = form.getByRole('button', { name: 'Save changes', exact: true });
  await expect(any).toBeChecked();
  await expect(save).toBeDisabled();
  await center(windowChoice);
  await windowChoice.tap();
  await expect(windowChoice).toBeChecked();
  const saturday = form.getByRole('checkbox', { name: 'Sat', exact: true });
  await expect(saturday).not.toBeChecked();
  await center(saturday);
  await saturday.tap();
  await expect(saturday).toBeChecked();
  const hours = form.getByLabel('Hours', { exact: true });
  await hours.fill('25');
  const problem = form.getByRole('alert');
  await expect(problem).toHaveText('Enter 1 to 24 hours.');
  await expect(save).toBeDisabled();
  await center(problem);
  await exposed(save);
  await capture(page, 'window-invalid');
  await hours.fill('6');
  await expect(problem).toHaveText('');
  await expect(save).toBeEnabled();
  await center(any);
  await any.tap();
  await expect(hours).toHaveCount(0);
  await expect(save).toBeDisabled();
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone machine updates at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('review a refused first machine and discard an unsaved update window', async ({ page, hub, watch }) => {
      const { choices, attempts } = await syntheticUpdates(page);
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await page.goto('/devices');
      await review(page);
      await preview(page);
      await windowDraft(page);
      expect(choices).toEqual([{ version, firstDeviceId: null }, { version, firstDeviceId: 'birch' }]);
      expect(attempts).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
