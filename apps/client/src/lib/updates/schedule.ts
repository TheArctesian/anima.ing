import type { UpdaterPort } from '$lib/desktop/updater';

/** The feed is checked at start and then every 4 hours (UPD-001). */
export const CHECK_INTERVAL_MS = 4 * 60 * 60 * 1000;

export const CHECK_FAILED_LINE = 'Update check failed.';
export const DOWNLOAD_FAILED_LINE = 'Update download failed.';
export const NO_FEED_LINE = 'Update feed has no release for this computer.';
export const SIGNATURE_REFUSED_LINE = 'Update signature refused.';
export const RESTART_FAILED_LINE = 'Update restart failed.';

/** The only lines the schedule may write: fixed text, since the process log is a file on disk (LOG-007). */
export type UpdateLine =
  | typeof CHECK_FAILED_LINE
  | typeof DOWNLOAD_FAILED_LINE
  | typeof NO_FEED_LINE
  | typeof SIGNATURE_REFUSED_LINE
  | typeof RESTART_FAILED_LINE;

/** Why the last attempt failed (UPD-002); `other` covers the network and the disk. */
export type FailureReason = 'no-feed' | 'signature' | 'other';

function reasonOf(error: unknown): FailureReason {
  const reason = typeof error === 'object' && error !== null && 'reason' in error ? error.reason : undefined;
  return reason === 'no-feed' || reason === 'signature' ? reason : 'other';
}

export interface UpdateLog {
  warn(text: UpdateLine): void;
}

export type UpdateState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'idle' }
  | { readonly kind: 'checking' }
  | { readonly kind: 'downloading'; readonly version: string }
  /** Downloaded and verified; the shell installs it at the exit (UPD-003). */
  | { readonly kind: 'ready'; readonly version: string }
  | { readonly kind: 'failed'; readonly reason: FailureReason };

/** `nextCheckAt` is null before the schedule starts and once an update is ready. */
export interface UpdateSnapshot {
  readonly state: UpdateState;
  readonly nextCheckAt: number | null;
}

export type Repeat = (run: () => void, ms: number) => () => void;

export interface ScheduleDeps {
  readonly port: UpdaterPort;
  readonly log: UpdateLog;
  readonly repeat: Repeat;
  readonly now: () => number;
  readonly onChange: (snapshot: UpdateSnapshot) => void;
}

export interface UpdateSchedule {
  start(): void;
  /** Work already running is not aborted. */
  stop(): void;
  /** One check now (UPD-006); the 4-hour cadence is not moved. */
  checkNow(): Promise<void>;
}

/**
 * A failure is logged once and waits for the next scheduled check (UPD-002, UPD-006); once an update is downloaded no
 * check runs until restart (UPD-005).
 */
export function createUpdateSchedule({ port, log, repeat, now, onChange }: ScheduleDeps): UpdateSchedule {
  let state: UpdateState = { kind: 'unchecked' };
  let nextCheckAt: number | null = null;
  let cancel: (() => void) | null = null;

  function set(next: UpdateState): void {
    state = next;
    onChange({ state, nextCheckAt });
  }

  function cancelTimer(): void {
    cancel?.();
    cancel = null;
    nextCheckAt = null;
  }

  function stop(): void {
    cancelTimer();
    onChange({ state, nextCheckAt });
  }

  function fail(error: unknown, fallback: UpdateLine): void {
    const reason = reasonOf(error);
    log.warn(reason === 'no-feed' ? NO_FEED_LINE : reason === 'signature' ? SIGNATURE_REFUSED_LINE : fallback);
    set({ kind: 'failed', reason });
  }

  async function checkNow(): Promise<void> {
    if (state.kind === 'checking' || state.kind === 'downloading' || state.kind === 'ready') return;
    set({ kind: 'checking' });
    let found;
    try {
      found = await port.check();
    } catch (error) {
      fail(error, CHECK_FAILED_LINE);
      return;
    }
    if (found === null) {
      set({ kind: 'idle' });
      return;
    }
    set({ kind: 'downloading', version: found.version });
    try {
      await found.download();
    } catch (error) {
      fail(error, DOWNLOAD_FAILED_LINE);
      return;
    }
    cancelTimer();
    set({ kind: 'ready', version: found.version });
  }

  function start(): void {
    if (cancel !== null) return;
    nextCheckAt = now() + CHECK_INTERVAL_MS;
    cancel = repeat(() => {
      nextCheckAt = now() + CHECK_INTERVAL_MS;
      void checkNow();
    }, CHECK_INTERVAL_MS);
    void checkNow();
  }

  return { start, stop, checkNow };
}
