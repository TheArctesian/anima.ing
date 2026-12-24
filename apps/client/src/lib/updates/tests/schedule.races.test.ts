// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { fakeUpdater, offering, recordingLog, scheduleHarness as setup } from './updates.fixture';
import { CHECK_FAILED_LINE, CHECK_INTERVAL_MS } from '../schedule';
import { Updates } from '../updates.svelte';
import { BROWSER, DESKTOP_MAC } from '$lib/platform/answers.fixture';
import type { Capabilities } from '$lib/platform/platform';
import DesktopProbe from './DesktopProbe.svelte';

describe('overlapping work', () => {
  it('UPD-001: a tick during downloading starts no second check', async () => {
    const s = setup();
    let finish: (() => void) | undefined;
    s.port.next = () => Promise.resolve(offering(s.port, '1.1.0', () => new Promise((resolve) => { finish = resolve; })));
    s.schedule.start();
    await vi.waitFor(() => { expect(s.last().state.kind).toBe('downloading'); });
    s.fire();
    expect(s.port.checks).toBe(1);
    finish?.();
    await vi.waitFor(() => { expect(s.last().state.kind).toBe('ready'); });
    expect(s.port.downloads).toEqual(['1.1.0']);
  });

  it('UPD-001: stop then start runs a fresh schedule with an immediate check', async () => {
    const s = setup();
    s.schedule.start();
    await vi.waitFor(() => { expect(s.last().state.kind).toBe('idle'); });
    s.schedule.stop();
    s.schedule.start();
    await vi.waitFor(() => { expect(s.port.checks).toBe(2); });
    expect(s.timers.map((t) => t.cancelled)).toEqual([true, false]);
  });
});

describe('Updates store', () => {
  it('UPD-001: the function start returns stops the scheduled checks', () => {
    const cancelled: boolean[] = [];
    const updates = new Updates(fakeUpdater(), recordingLog(), () => () => { cancelled.push(true); });
    updates.start()();
    expect(cancelled).toEqual([true]);
  });

  it('UPD-006: a version that cannot be read leaves current null', async () => {
    const port = fakeUpdater();
    port.currentVersion = () => Promise.reject(new Error('x'));
    const updates = new Updates(port, recordingLog());
    await updates.loadVersion();
    expect(updates.current).toBeNull();
  });
});

const shell = vi.hoisted(() => ({ answers: undefined as Capabilities | undefined, checks: 0, loads: 0, broken: false, warn: vi.fn(), goto: vi.fn() }));
const updater = vi.hoisted(() => ({
  check: () => {
    shell.checks += 1;
    return Promise.resolve(null);
  },
  restart: vi.fn(() => Promise.resolve()),
  currentVersion: () => Promise.resolve('1.0.0'),
}));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => shell.answers }));
vi.mock('$lib/desktop/updater', () => {
  shell.loads += 1;
  return {
    // A failure on use of the loaded module, not a failed import.
    get desktopUpdater() {
      if (shell.broken) throw new Error('the updater did not load');
      return updater;
    },
    readShellFacts: () => Promise.resolve(null),
  };
});
vi.mock('$lib/desktop/process-log', () => ({ warnToProcessLog: shell.warn }));
vi.mock('$app/navigation', () => ({ goto: shell.goto }));

let app: ReturnType<typeof mount> | undefined;

function run(answers: Capabilities, dev: boolean, ready = Promise.resolve(true)): void {
  shell.answers = answers;
  vi.stubEnv('DEV', dev);
  app = mount(DesktopProbe, { target: document.body, props: { ready } });
  flushSync();
}

describe('provideDesktopUpdates', () => {
  afterEach(async () => {
    if (app) await unmount(app);
    app = undefined;
    document.body.innerHTML = '';
    vi.unstubAllEnvs();
    vi.useRealTimers();
    shell.checks = 0;
    shell.broken = false;
    shell.warn.mockClear();
  });

  it('UPD-001: the desktop production app checks at start, loading the updater to do it', async () => {
    run(DESKTOP_MAC, false);
    await vi.waitFor(() => {
      expect(shell.checks).toBe(1);
    });
    expect(shell.loads).toBe(1);
  });

  it('UPD-001, UPD-006: an updater that cannot be loaded fails the check, logs it, and the next tick checks again', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
    shell.broken = true;
    run(DESKTOP_MAC, false);
    await vi.waitFor(() => {
      expect(document.querySelector('[data-update-state]')?.textContent).toBe('failed');
    });
    expect(shell.warn).toHaveBeenCalledExactlyOnceWith(CHECK_FAILED_LINE);
    expect(shell.checks).toBe(0);
    shell.broken = false;
    vi.advanceTimersByTime(CHECK_INTERVAL_MS);
    await vi.waitFor(() => {
      expect(shell.checks).toBe(1);
    });
    await vi.waitFor(() => {
      expect(document.querySelector('[data-update-state]')?.textContent).toBe('idle');
    });
  });

  it('UPD-001: a dev shell does not check', async () => {
    run(DESKTOP_MAC, true);
    await settle();
    expect(shell.checks).toBe(0);
  });

  it('UPD-001: the web and iOS clients do not check', async () => {
    run(BROWSER, false);
    await settle();
    expect(shell.checks).toBe(0);
  });
});

describe('provideDesktopUpdates and the open screen', () => {
  afterEach(async () => {
    if (app) await unmount(app);
    app = undefined;
    document.body.innerHTML = '';
    vi.unstubAllEnvs();
    shell.goto.mockClear();
    updater.restart.mockReset();
    updater.restart.mockImplementation(() => Promise.resolve());
    localStorage.clear();
  });

  it('UPD-003: the start after a restart for an update opens the screen that was open', async () => {
    localStorage.setItem('anima.update.screen', JSON.stringify({ path: '/devices/abc', at: Date.now() }));
    run(DESKTOP_MAC, false);
    await vi.waitFor(() => {
      expect(shell.goto).toHaveBeenCalledExactlyOnceWith('/devices/abc', { replaceState: true });
    });
    expect(localStorage.getItem('anima.update.screen')).toBeNull();
  });

  it.each([true, false])('UPD-003: wait for the startup guard before restoring Hosting (ready %s)', async (allowed) => {
    const guard = Promise.withResolvers<boolean>();
    localStorage.setItem('anima.update.screen', JSON.stringify({ path: '/hosting/catalogue', at: Date.now() }));
    run(DESKTOP_MAC, false, guard.promise);
    await settle();
    expect(shell.goto).not.toHaveBeenCalled();
    guard.resolve(allowed);
    await settle();
    expect(shell.goto).toHaveBeenCalledTimes(allowed ? 1 : 0);
    expect(localStorage.getItem('anima.update.screen')).toBeNull();
  });

  it('UPD-003: a deliberate navigation while Link starts takes priority', async () => {
    const guard = Promise.withResolvers<boolean>();
    localStorage.setItem('anima.update.screen', JSON.stringify({ path: '/hosting/catalogue', at: Date.now() }));
    run(DESKTOP_MAC, false, guard.promise);
    window.history.replaceState(null, '', '/projects');
    guard.resolve(true);
    await settle();
    expect(shell.goto).not.toHaveBeenCalled();
  });

  it('UPD-003: a restart keeps the open screen for the next start, and forgets it when the restart fails', async () => {
    window.history.replaceState(null, '', '/logs?level=warn');
    run(DESKTOP_MAC, false);
    document.querySelector<HTMLButtonElement>('[data-restart]')?.click();
    await vi.waitFor(() => {
      expect(updater.restart).toHaveBeenCalledOnce();
    });
    expect(JSON.parse(localStorage.getItem('anima.update.screen') ?? '{}')).toMatchObject({ path: '/logs?level=warn' });
    updater.restart.mockImplementation(() => Promise.reject(new Error('refused')));
    document.querySelector<HTMLButtonElement>('[data-restart]')?.click();
    await vi.waitFor(() => {
      expect(localStorage.getItem('anima.update.screen')).toBeNull();
    });
  });
});

async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
}
