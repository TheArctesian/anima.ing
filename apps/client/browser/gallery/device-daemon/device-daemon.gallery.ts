import { expect, test, type Page } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { HUB_ORIGIN } from '../../synthetic/access';
import type { Fixtures } from '../../synthetic/fixtures';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { MODES, PHONE_MODES, storedSettings, type Mode } from '../shots';
import { DEVICE_IDS } from '../steps';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

/** The panel "Daemon" of a device's settings, on its own computer and on a different one (MET-019, HMD-055). */

const HERE = '100.64.0.7';
const LAST = '2026-11-06T02:30:00Z';

interface State {
  readonly name: string;
  /** The address of the computer that runs the app; the device is this computer when it is the device's host. */
  readonly machine: string;
  readonly device: Readonly<Record<string, unknown>>;
  readonly older: Readonly<Record<string, unknown>> | null;
  readonly chip: string;
  readonly open?: (page: Page) => Promise<void>;
}

const RUNS = { metricsStale: false, daemonVersion: '0.0.44' };
const AWAY = { metricsStale: true, daemonVersion: '0.0.39' };

const STATES: readonly State[] = [
  { name: 'running', machine: HERE, device: RUNS, older: null, chip: 'Running' },
  {
    name: 'by-hand',
    machine: HERE,
    device: RUNS,
    older: null,
    chip: 'Running',
    open: async (page) => {
      await page.getByRole('button', { name: 'Repair or set up by hand' }).click();
      await expect(page.getByRole('button', { name: 'Repair daemon' })).toBeVisible();
    },
  },
  {
    name: 'not-updated',
    machine: HERE,
    device: AWAY,
    older: { kind: 'older', installed: '0.0.39', app: '0.0.44', why: 'sign-in' },
    chip: 'Stopped',
  },
  { name: 'other-computer', machine: '100.64.0.8', device: RUNS, older: null, chip: 'Running' },
];

const enrolled = (device: State['device']) => (loaded: Fixtures): Fixtures => ({
  ...loaded,
  devices: loaded.devices.map((row) => row.id === DEVICE_IDS.gpuBox
    ? { ...row, host: HERE, metricsSource: 'DAEMON', readings: { at: LAST, cpuPercent: 18.5, memoryPercent: 41.2, diskPercent: 63, vramPercent: null, vramGpu: null }, ...device }
    : row),
});

/** Runs in the page, after the stand-in shell. */
function answerDaemon({ machine, older }: { machine: string; older: unknown }): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown> };
  const before = shell.invoke;
  const answers: Record<string, unknown> = {
    daemon_bundled: true,
    daemon_update_state: older,
    this_machine_read: { name: 'gpu-box', user: 'ada', os: 'MACOS', vpnAddress: machine, sshListening: true },
  };
  shell.invoke = (command, args) => (command in answers ? Promise.resolve(answers[command]) : before(command, args));
}

async function shoot(page: Page, mode: Mode, state: State): Promise<void> {
  await page.setViewportSize({ width: mode.width, height: 900 });
  const context = page.context();
  await context.addInitScript((stored) => {
    // The app under test never installs by itself here: only the panel is shown.
    localStorage.setItem(`anima.enrollment.off:${location.origin}`, '1');
    for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  }, storedSettings(mode));
  await installDesktopShell(context, EVERY_STATE);
  await context.addInitScript(answerDaemon, { machine: state.machine, older: state.older });
  const hub = await installSyntheticHub(context, { fixtures: enrolled(state.device) });
  await hub.signIn();
  // A phone has no row of tabs, so the address names the tab.
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}?tab=settings`);
  const panel = page.locator('#daemon');
  await expect(panel.getByText(state.chip, { exact: true })).toBeVisible();
  await state.open?.(page);
  await panel.scrollIntoViewIfNeeded();
  await page.waitForTimeout(400);
  expect(await panel.evaluate((element) => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
  await panel.screenshot({ path: fileURLToPath(new URL(`../../../gallery-shots/device-daemon/${mode.folder}-${state.name}.png`, import.meta.url)) });
}

for (const mode of [...MODES.filter(({ width }) => width === 1280), ...PHONE_MODES]) {
  for (const state of STATES) {
    test(`device-daemon-${mode.folder}-${state.name}`, async ({ page }) => {
      await shoot(page, mode, state);
    });
  }
}
