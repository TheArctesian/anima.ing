import { untrack } from 'svelte';
import { goto } from '$app/navigation';
import type { UpdaterPort } from '$lib/desktop/updater';
import { warnToProcessLog } from '$lib/desktop/process-log';
import { capabilities } from '$lib/platform/platform';
import type { Sessions } from '$lib/sessions/sessions.svelte';
import { isLocalBuild } from './local-build';
import { watchActivity, type Activity } from './restart/activity';
import { gatherFacts } from './restart/facts';
import { createIdleRestart } from './restart/idle-restart';
import { forgetScreen, rememberScreen, screenToReopen } from './restart/screen';
import { everyInterval, provideUpdates, Updates } from './updates.svelte';

/** The shell's updater, loaded by the first call that needs it: a client that never calls it never loads it (UPD-001). */
const load = () => import('$lib/desktop/updater');
const lazyUpdater: UpdaterPort = {
  check: async () => (await load()).desktopUpdater.check(),
  restart: async () => (await load()).desktopUpdater.restart(),
  currentVersion: async () => (await load()).desktopUpdater.currentVersion(),
};

/** The screen that is open goes with the restart, so the new start opens it again (UPD-003). */
const keepingScreen: UpdaterPort = {
  ...lazyUpdater,
  restart: async () => {
    rememberScreen(localStorage, new URL(window.location.href), Date.now());
    try {
      await lazyUpdater.restart();
    } catch (error) {
      forgetScreen(localStorage);
      throw error;
    }
  },
};

export function readInstalledVersion(): Promise<string> {
  return lazyUpdater.currentVersion();
}

export async function readInstalledChannel(): Promise<'stable' | 'nightly' | null> {
  return (await load()).installedChannel();
}

/** The restart by itself (UPD-003); `start` watches the window from the start of the app, so the last input is true. */
function idleRestartFor(updates: Updates, sessions: Pick<Sessions, 'tabs'>) {
  let activity: Activity | null = null;
  const idle = createIdleRestart({
    ready: () => updates.snapshot.state.kind === 'ready',
    facts: async () =>
      activity === null
        ? null
        : gatherFacts({
            shell: async () => (await load()).readShellFacts(),
            windowSessions: () => sessions.tabs.filter((tab) => tab.sessionId !== null).length,
            activity,
          }),
    onFacts: (facts) => {
      updates.restartFacts = facts;
    },
    restart: () => updates.restart(),
    repeat: everyInterval,
    now: Date.now,
    log: { warn: warnToProcessLog },
  });
  return {
    start: (): (() => void) => {
      const watching = watchActivity(window, Date.now);
      activity = watching;
      idle.start();
      return () => {
        idle.stop();
        watching.stop();
        activity = null;
      };
    },
    look: () => idle.look(),
  };
}

/** The start after a restart for an update opens the screen that was open (UPD-003). */
async function reopenScreen(ready: Promise<boolean>): Promise<void> {
  const initial = window.location.href;
  const screen = screenToReopen(localStorage, Date.now());
  // Consume the marker once, but never override sign-in or a navigation made while Link started.
  if (screen === null || !(await ready) || window.location.href !== initial) return;
  // eslint-disable-next-line svelte/no-navigation-without-resolve -- a path of this client that screen.ts checked; no route ID names a stored path
  await goto(screen, { replaceState: true });
}

/**
 * Only a release build checks: dev shells and trial bundles have no updater plugin (UPD-001, DEF-001). It restarts by
 * itself into a downloaded update when idle (UPD-003).
 */
export function provideDesktopUpdates(sessions: Pick<Sessions, 'tabs'>, ready: Promise<boolean>): void {
  const updates = new Updates(keepingScreen, { warn: warnToProcessLog });
  provideUpdates(updates);
  const updating = capabilities().updates && !import.meta.env.DEV && !isLocalBuild();
  $effect(() => (updating ? updates.start() : undefined));
  if (!updating) return;
  const idle = idleRestartFor(updates, sessions);
  $effect(() => {
    void reopenScreen(ready).catch(() => { console.warn('Could not reopen the previous screen.'); });
  });
  $effect(() => untrack(idle.start));
  // The first look comes as soon as the update is ready, not a minute later.
  $effect(() => {
    if (updates.snapshot.state.kind === 'ready') untrack(() => void idle.look());
  });
}
