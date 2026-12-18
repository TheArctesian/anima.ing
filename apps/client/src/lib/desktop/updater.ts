import { invoke, isTauri } from '@tauri-apps/api/core';

export interface AvailableUpdate {
  readonly version: string;
  /**
   * Downloads and verifies the signature (UPD-002); the shell keeps the bytes and installs them at the exit, so the
   * files of the running app do not change under it (UPD-003). Rejects when the download or the check fails.
   */
  download(): Promise<void>;
}

export interface UpdaterPort {
  check(): Promise<AvailableUpdate | null>;
  /** Ends the app, which installs the downloaded update, and starts it again (UPD-003). */
  restart(): Promise<void>;
  currentVersion(): Promise<string>;
}

export type UpdaterStep = 'check' | 'download' | 'restart' | 'version';

const MESSAGES: Record<UpdaterStep, string> = {
  check: 'The update feed could not be checked.',
  download: 'The update could not be downloaded.',
  restart: 'The app could not restart.',
  version: 'The app version could not be read.',
};

/** The three cases the operator can act on: no release for this target, a refused signature (UPD-002), or anything else. */
export type UpdateFailure = 'no-feed' | 'signature' | 'other';

const NO_FEED = /valid release JSON|was not found in the response|fallback platforms/i;
const SIGNATURE = /signature|signed for/i;

/** Only the sort is kept, never the plugin's error text (LOG-007). The shell answers `{ code, message }`. */
function failureOf(error: unknown): UpdateFailure {
  if (typeof error === 'object' && error !== null && 'code' in error) return error.code === 'signature' ? 'signature' : 'other';
  const text = typeof error === 'string' ? error : error instanceof Error ? error.message : '';
  if (SIGNATURE.test(text)) return 'signature';
  if (NO_FEED.test(text)) return 'no-feed';
  return 'other';
}

/** An updater failure. The message is fixed text chosen here; nothing from the plugin's error is kept (LOG-007). */
export class UpdaterError extends Error {
  constructor(
    readonly step: UpdaterStep,
    readonly reason: UpdateFailure = 'other',
  ) {
    super(MESSAGES[step]);
    this.name = 'UpdaterError';
  }
}

async function inShell<T>(step: UpdaterStep, call: () => Promise<T>): Promise<T> {
  try {
    return await call();
  } catch (error) {
    throw new UpdaterError(step, failureOf(error));
  }
}

/** B8l: the updater's feed and signing key belong to the installed bundle. */
export async function installedChannel(): Promise<'stable' | 'nightly' | null> {
  if (!isTauri()) return null;
  const { getIdentifier } = await import('@tauri-apps/api/app');
  const identifier = await getIdentifier();
  if (identifier === 'ing.anima.desktop.nightly') return 'nightly';
  if (identifier === 'ing.anima.desktop') return 'stable';
  return null;
}

/**
 * The plugins load on first use, so the web and iOS clients never load them (UPD-001); the plugin verifies the
 * signature (UPD-002), and `allowDowngrades` is set in the shell's configuration (R-006).
 */
export const desktopUpdater: UpdaterPort = {
  async check(): Promise<AvailableUpdate | null> {
    const { check } = await import('@tauri-apps/plugin-updater');
    const found = await inShell('check', () => check());
    if (found === null) return null;
    return {
      version: found.version,
      download: () =>
        inShell('download', async () => {
          try {
            // The shell takes its own copy of the update, so the handle can close after (UPD-003).
            await invoke('update_download', { rid: found.rid });
          } finally {
            // Frees the shell's handle; a failure to free it does not change whether the download worked.
            await found.close().catch(() => {
              console.warn('The update handle could not be closed.');
            });
          }
        }),
    };
  },

  async restart(): Promise<void> {
    const { relaunch } = await import('@tauri-apps/plugin-process');
    await inShell('restart', () => relaunch());
  },

  async currentVersion(): Promise<string> {
    const { getVersion } = await import('@tauri-apps/api/app');
    return inShell('version', () => getVersion());
  },
};

/** What the exit of the shell stops on this computer, by the rule of its exit (`on_run_event`, UPD-013). */
export type ExitStop =
  /** A build step that runs here; the exit cancels it (BLD-026). */
  | 'build-step'
  /** The device link that the app runs and no unit keeps with the app closed. */
  | 'device-link'
  /** The system VPN of this computer through an exit (R-896). */
  | 'vpn-exit'
  /** The VPN exit that this computer shares with other devices, while they use it or its link does not say (R-899). */
  | 'shared-exit'
  /** An install of the daemon that runs (MET-019, R-896). */
  | 'daemon-install'
  /** A remote desktop that this computer hosts. */
  | 'remote-desktop';

/** Every stop that the shell names, in the order of the banner. */
export const EXIT_STOPS: readonly ExitStop[] = [
  'build-step',
  'device-link',
  'vpn-exit',
  'shared-exit',
  'daemon-install',
  'remote-desktop',
];

/** The counts of the hub on this computer, which the shell asks of that hub itself (UPD-003, R-896). */
export interface HubCounts {
  readonly liveSessions: number;
  readonly builds: number;
}

/** What the shell reads for a restart for an update. */
export interface ShellFacts {
  /** The window is hidden or minimised (UPD-003). */
  readonly hidden: boolean;
  readonly stops: readonly ExitStop[];
  /** `null` when no hub runs on this computer; `unknown` when it runs and did not answer. */
  readonly hubHere: HubCounts | null | 'unknown';
}

const isExitStop = (value: unknown): value is ExitStop => (EXIT_STOPS as readonly unknown[]).includes(value);

const isCount = (value: unknown): value is number =>
  typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;

/** The shell's `hubHere`; anything it does not know is `unknown`, so the app does not restart on a guess. */
function hubHereOf(value: unknown): ShellFacts['hubHere'] {
  if (typeof value !== 'object' || value === null || !('state' in value)) return 'unknown';
  if (value.state === 'absent') return null;
  if (value.state !== 'runs' || !('liveSessions' in value) || !('builds' in value)) return 'unknown';
  const { liveSessions, builds } = value;
  return isCount(liveSessions) && isCount(builds) ? { liveSessions, builds } : 'unknown';
}

/** The answer of `update_restart_facts`, or `null` for anything that is not one: a stop it does not know is not idle. */
export function shellFactsOf(value: unknown): ShellFacts | null {
  if (typeof value !== 'object' || value === null || !('hidden' in value) || !('stops' in value)) return null;
  const { hidden, stops } = value;
  if (typeof hidden !== 'boolean' || !Array.isArray(stops)) return null;
  const named: unknown[] = stops;
  if (!named.every(isExitStop)) return null;
  return { hidden, stops: named, hubHere: hubHereOf('hubHere' in value ? value.hubHere : undefined) };
}

/** Asks the shell; `null` outside it or when it cannot say. The shell's error text is not kept (LOG-007). */
export async function readShellFacts(): Promise<ShellFacts | null> {
  if (!isTauri()) return null;
  try {
    return shellFactsOf(await invoke('update_restart_facts'));
  } catch {
    return null;
  }
}
