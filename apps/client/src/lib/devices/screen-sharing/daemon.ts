import type { ScreenSharingSetup } from '$lib/devices/api';
import type { ScreenSharingSetupState } from '$lib/hub/generated/graphql';
import type { ScreenSharingCalls } from './setup';

export type DaemonCalls = Pick<ScreenSharingCalls, 'setUp' | 'setupOf' | 'after' | 'intervalMs'>;

/** How the daemon's setup ended (LVS-001 to LVS-006); `dropped` when a newer run or a cancel replaced it. */
export type DaemonAnswer =
  | { readonly kind: 'set'; readonly text: string }
  | { readonly kind: 'failed'; readonly text: string }
  | { readonly kind: 'dropped' };

export interface DaemonWatch {
  /** False once the run is cancelled or replaced. */
  readonly current: () => boolean;
  /** Hears each sentence while the daemon has not answered. */
  readonly pending: (text: string) => void;
}

/** The daemon answers on its next push, a few seconds; after this the client stops asking. */
export const DAEMON_WAIT_MS = 120_000;

/** Used when the hub sends no sentence of its own; never holds the password (LVS-005). */
const STATE_TEXT: Readonly<Record<ScreenSharingSetupState, string>> = {
  PENDING: 'Waiting for the computer to turn on screen sharing. You do not need to type anything.',
  SET: 'The computer turned on screen sharing with a new VNC password.',
  NO_SERVER: 'The computer has no VNC server. Install the krfb package on it, then try again.',
  FAILED: 'The computer could not turn on screen sharing.',
};

export const NO_DAEMON_ANSWER = 'The computer did not answer in 2 minutes. Make sure that it is on and its Anima daemon runs, then try again.';

export function setupText(setup: ScreenSharingSetup): string {
  const message = setup.message?.trim() ?? '';
  return message === '' ? STATE_TEXT[setup.state] : message;
}

function answerOf(setup: ScreenSharingSetup): DaemonAnswer | null {
  if (setup.state === 'PENDING') return null;
  return { kind: setup.state === 'SET' ? 'set' : 'failed', text: setupText(setup) };
}

function wait(calls: DaemonCalls): Promise<void> {
  return new Promise((resolve) => {
    calls.after(calls.intervalMs, resolve);
  });
}

/** Asks the hub for a setup, then reads its state on the interval until the daemon answers (K1, K8 Section 11). */
export async function askDaemon(calls: DaemonCalls, deviceId: string, watch: DaemonWatch): Promise<DaemonAnswer> {
  const asked = await calls.setUp(deviceId);
  if (!watch.current()) return { kind: 'dropped' };
  if (!asked.ok) return { kind: 'failed', text: asked.error.message };
  let setup: ScreenSharingSetup | null = asked.value;
  for (let waited = 0; ; waited += calls.intervalMs) {
    const answer = setup === null ? null : answerOf(setup);
    if (answer !== null) return answer;
    if (waited >= DAEMON_WAIT_MS) return { kind: 'failed', text: NO_DAEMON_ANSWER };
    watch.pending(setup === null ? STATE_TEXT.PENDING : setupText(setup));
    await wait(calls);
    if (!watch.current()) return { kind: 'dropped' };
    const read = await calls.setupOf(deviceId);
    if (!watch.current()) return { kind: 'dropped' };
    if (!read.ok) return { kind: 'failed', text: read.error.message };
    setup = read.value;
  }
}
