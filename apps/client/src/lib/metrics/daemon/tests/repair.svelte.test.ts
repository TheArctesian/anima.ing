// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { OlderDaemon, ThisComputerShell } from '$lib/desktop/daemon/shell';
import { ENROLMENT, button, click, pass, settle, setUp, show, tearDown, text } from './panel.fixture';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

beforeEach(setUp);
afterEach(tearDown);

const device = (metricsStale: boolean, daemonVersion: string | null = '0.0.44') => ({
  DaemonStatus: { device: { id: 'd1', metricsSource: 'DAEMON', metricsStale, daemonVersion, readings: { at: '2026-11-09T02:30:00Z' } } },
});
const reading = (at: string) => ({ metricsAdded: { deviceId: 'd1', at, samples: [], readings: null } });
const older = (why: string): OlderDaemon => ({ installed: '0.0.39', app: '0.0.44', why });

function shellWith(answer: () => OlderDaemon | null | undefined, install = vi.fn(() => Promise.resolve({ ok: true as const }))) {
  const shell: ThisComputerShell = {
    ownsHost: () => Promise.resolve(true),
    bundled: () => Promise.resolve(true),
    leftOlder: () => Promise.resolve(answer()),
    install,
  };
  return { shell, install };
}

const repairs = () => [...document.querySelectorAll('button')].filter((each) => each.textContent.trim() === 'Repair daemon');
const chip = () => document.querySelector('.pill')?.textContent;

describe('The daemon of this computer (HMD-055, MET-018)', () => {
  it('a daemon that runs and is up to date keeps the repair closed, and says when it updates', async () => {
    await show(device(false), { source: 'DAEMON', shell: shellWith(() => null).shell });
    expect(chip()).toBe('Running');
    expect(text()).toContain('Version 0.0.44');
    expect(text()).toContain('updates with the app');
    expect(text()).toContain('Up to date');
    expect(repairs()).toHaveLength(1);
    expect(repairs()[0]?.closest('[hidden]')).not.toBeNull();
  });

  it('claims no update that the shell cannot confirm', async () => {
    await show(device(false), { source: 'DAEMON', shell: shellWith(() => undefined).shell });
    expect(text()).not.toContain('Up to date');
    expect(text()).not.toContain('updates with the app');
  });

  it('after a failed update that left no daemon, says so, since when, and offers the one repair in plain sight', async () => {
    let left: OlderDaemon | null = older('sign-in');
    const { shell, install } = shellWith(() => left);
    install.mockImplementation(() => { left = null; return Promise.resolve({ ok: true as const }); });
    const answers = { ...device(true, '0.0.39'), ...ENROLMENT };
    const { fake } = await show(answers, { source: 'DAEMON', shell });
    expect(chip()).toBe('Stopped');
    expect(text()).toContain('Since ');
    expect(text()).toContain('Version 0.0.39');
    expect(text()).toContain('Not updated to 0.0.44. The daemon has no sign-in it can use');
    expect(repairs()).toHaveLength(1);
    expect(repairs()[0]?.closest('[hidden]')).toBeNull();

    button('Repair daemon').focus();
    Object.assign(answers, device(false, null));
    await click('Repair daemon');
    expect(install).toHaveBeenCalledOnce();
    expect(text()).not.toContain('Not updated to');
    expect(document.activeElement).not.toBe(document.body);
    expect(document.querySelector('[role="status"]')?.textContent).toContain('Waiting for the first readings…');
    fake.push('MetricsAdded', reading('2026-11-09T10:00:10Z'));
    await settle();
    expect(document.querySelector('[role="status"]')?.textContent).toContain('Current');
  });

  it('shows the error of a failed repair beside its button', async () => {
    const { shell } = shellWith(() => older('down'), vi.fn(() => Promise.resolve({ ok: false as const, problem: 'busy' as const, message: 'An install is already running.' })) as never);
    await show({ ...device(true), ...ENROLMENT }, { source: 'DAEMON', shell });
    await click('Repair daemon');
    expect(document.querySelector('[role="alert"]')?.textContent).toBe('An install is already running.');
    expect(repairs()).toHaveLength(1);
  });

  it('stale metrics alone never claim that the daemon stopped', async () => {
    await show(device(true), { source: 'DAEMON', shell: shellWith(() => null).shell });
    expect(chip()).toBe('No metrics');
  });
});

describe('The panel of an enrolled daemon as the page opens', () => {
  it('WCAG 2.4.3: it takes no focus', async () => {
    await show(device(false), { source: 'DAEMON' });
    expect(document.activeElement).toBe(document.body);
  });
});

describe('The state of the daemon on an open page (MET-018, MET-024)', () => {
  const reads = (fake: { requests: readonly { operation: string }[] }) => fake.requests.filter(({ operation }) => operation === 'DaemonStatus').length;

  it('readings that come back make it current, and the version is read once more', async () => {
    const answers = { ...device(true) };
    const { fake } = await show(answers, { source: 'DAEMON' });
    expect(text()).toContain('Stale');
    Object.assign(answers, device(false));
    fake.push('MetricsAdded', reading('2026-11-09T10:00:10Z'));
    await settle();
    expect(reads(fake)).toBe(2);
    fake.push('MetricsAdded', reading('2026-11-09T10:00:20Z'));
    await settle();
    expect(reads(fake)).toBe(2);
  });

  it('a silence asks the hub once, which says that the metrics are stale, and a page with readings asks nothing', async () => {
    const answers = { ...device(false) };
    const { fake } = await show(answers, { source: 'DAEMON' });
    for (let turn = 0; turn < 6; turn += 1) {
      await pass(10);
      fake.push('MetricsAdded', reading('2026-11-09T10:01:00Z'));
      await settle();
    }
    expect(reads(fake)).toBe(1);
    Object.assign(answers, device(true));
    await pass(120);
    expect(text()).toContain('Stale');
    expect(reads(fake)).toBe(2);
  });

  it('a closed panel leaves no subscription', async () => {
    const { fake } = await show(device(false), { source: 'DAEMON' });
    expect(fake.listeners('MetricsAdded')).toBe(1);
    await tearDown();
    expect(fake.listeners('MetricsAdded')).toBe(0);
  });
});
