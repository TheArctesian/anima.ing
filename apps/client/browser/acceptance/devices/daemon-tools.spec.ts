import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const gpu = '100.64.0.7';
const mini = '100.64.0.12';
const digest = 'd'.repeat(64);
const button = (panel: Locator, name: string) => panel.getByRole('button', { name, exact: true });

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => {
          if (device.id === DEVICE_IDS.macMini) return { ...device, host: mini, metricsSource: 'NONE', readings: null };
          if (device.id !== DEVICE_IDS.gpuBox) return device;
          return { ...device, host: gpu, metricsSource: 'DAEMON', daemonVersion: '0.0.44', metricsStale: false };
        }),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

// Runs inside the gallery shell. Only reads have answers. Record any unexpected write without its arguments.
function daemon({ address, theme, checksum }: { address: string; theme: string; checksum: string }) {
  localStorage.setItem('anima.enrollment.off:' + location.origin, '1');
  localStorage.setItem('anima.theme', theme);
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
  };
  const invoke = shell.invoke;
  const calls: string[] = [];
  Reflect.set(window, '__daemonCalls', calls);
  let vpnAddress = address;
  window.addEventListener('fixture-moved', () => { vpnAddress = '100.64.0.8'; });
  shell.invoke = async (command, args) => {
    if (command === 'this_machine_read') return { user: 'ada', name: 'Fixture', os: 'MACOS', vpnAddress, sshListening: true };
    if (command === 'daemon_bundled') return true;
    if (command === 'daemon_update_state') return null;
    if (command === 'daemon_tools' && args?.request === 'review') {
      calls.push('review');
      if (calls.length === 1) throw new Error('Synthetic review unavailable');
      return [{ name: 'codex', available: false, approved: false, source: 'https://example.invalid/package', version: '1.2.3', sha256: checksum }];
    }
    if (command === 'daemon_tools' || command === 'daemon_install') {
      calls.push(command);
      throw new Error('Unexpected write');
    }
    return invoke(command, args);
  };
}

async function open(page: Page, theme: string, id: string) {
  await installDesktopShell(page.context(), { rows: [], threads: {}, running: [], listings: [], updates: [] });
  await page.context().addInitScript(daemon, { address: id === DEVICE_IDS.gpuBox ? gpu : mini, theme, checksum: digest });
  await onOperations(page, ['VpnLoginServer'], route => route.fulfill({ json: { data: { vpnLoginServer: 'https://vpn.example' } } }));
  await page.goto('/devices/' + id + '?tab=settings');
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  const panel = page.locator('#daemon');
  await expect(panel).toBeVisible();
  await page.evaluate(async () => { await document.fonts.ready; });
  return panel;
}

async function tabTo(from: Locator, target: Locator) {
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await from.press(tab);
  await expect(target).toBeFocused();
  await expect.poll(() => target.evaluate(node => node.matches(':focus-visible'))).toBe(true);
}

async function capture(panel: Locator, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect(target).toBeFocused();
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  expect(await panel.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await panel.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function refusedInstall(page: Page, theme: string) {
  const requests: unknown[] = [];
  await onOperations(page, ['EnrolDaemon'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    requests.push(variables);
    await route.fulfill({ json: { data: null, errors: [{ message: 'Not allowed.', extensions: { code: 'FORBIDDEN' } }] } });
  });
  const panel = await open(page, theme, DEVICE_IDS.macMini);
  const local = button(panel, 'Install on this computer');
  await expect(local).toBeVisible();
  const remote = panel.getByRole('checkbox', { name: 'Allow supervised remote Code starts' });
  await remote.press('Space');
  await expect(local).toHaveCount(0);
  await expect(panel).toContainText('Use the install command to leave remote Code starts off.');
  const manual = button(panel, 'Show install command');
  await tabTo(remote, manual);
  await capture(panel, manual, 'manual-only');
  await remote.press('Space');
  await tabTo(remote, local);
  await page.keyboard.press('Enter');
  await expect(panel.getByRole('alert')).toHaveText('Not allowed.');
  await expect(local).toHaveAttribute('aria-busy', 'false');
  await expect(manual).toBeEnabled();
  await expect(panel.getByText('Enrolment code')).toHaveCount(0);
  await capture(panel, local, 'install-refused');
  expect(requests).toEqual([{ deviceId: DEVICE_IDS.macMini }]);
  expect(await page.evaluate(() => Reflect.get(window, '__daemonCalls'))).toEqual([]);
}

async function checkRetryClearance(error: Locator, retry: Locator) {
  await expect(error).toBeInViewport({ ratio: 1 });
  const bottom = await error.evaluate(node => node.getBoundingClientRect().bottom);
  const ring = await retry.evaluate(node => {
    const style = getComputedStyle(node);
    const width = Number.parseFloat(style.outlineWidth);
    const offset = Number.parseFloat(style.outlineOffset);
    return { width, top: node.getBoundingClientRect().top - width - offset };
  });
  expect(ring.width).toBeGreaterThan(0);
  expect(ring.top).toBeGreaterThan(bottom);
}

async function changedOwner(page: Page, theme: string) {
  const panel = await open(page, theme, DEVICE_IDS.gpuBox);
  const review = button(panel, 'Review');
  await expect(review).toHaveAttribute('aria-expanded', 'false');
  await review.press('Enter');
  const hide = button(panel, 'Hide');
  await expect(hide).toHaveAttribute('aria-expanded', 'true');
  const error = panel.getByRole('alert');
  await expect(error).toContainText('Could not verify Code tools.');
  const retry = button(panel, 'Review again');
  await tabTo(hide, retry);
  await capture(panel, retry, 'review-failed');
  await checkRetryClearance(error, retry);
  await page.keyboard.press('Enter');
  const terms = panel.getByRole('link', { name: 'OpenAI terms' });
  await expect(terms).toHaveAttribute('rel', 'noreferrer');
  const summary = panel.locator('summary').filter({ hasText: 'Installation details' });
  await tabTo(terms, summary);
  await page.keyboard.press('Enter');
  await expect(panel.getByText('SHA-256 ' + digest)).toBeVisible();
  const install = button(panel, 'Install and repair');
  await tabTo(summary, install);
  await capture(panel, install, 'verify-source');
  await page.evaluate(() => window.dispatchEvent(new Event('fixture-moved')));
  await page.keyboard.press('Enter');
  await expect(error).toHaveText('This computer has changed. Reopen its device settings to continue.');
  await expect(install).toHaveCount(0);
  await expect(panel.getByText('SHA-256 ' + digest)).toHaveCount(0);
  await tabTo(hide, retry);
  await capture(panel, retry, 'ownership-changed');
  await checkRetryClearance(error, retry);
  await hide.press('Enter');
  await expect(review).toHaveAttribute('aria-expanded', 'false');
  await expect(retry).toBeHidden();
  expect(await page.evaluate(() => Reflect.get(window, '__daemonCalls'))).toEqual(['review', 'review']);
}

for (const theme of ['light', 'dark']) {
  test.describe('Daemon settings ' + theme, () => {
    test.use({ viewport: { width: 1280, height: 900 } });
    test('MET-019: opt out of local setup and recover from refused enrolment', async ({ page, hub, watch }) => {
      await refusedInstall(page, theme);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('Code tools: retry package verification and refuse installation after ownership changes', async ({ page, hub, watch }) => {
      await changedOwner(page, theme);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
