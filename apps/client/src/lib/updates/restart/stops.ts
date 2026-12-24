import type { ExitStop, ShellFacts } from '$lib/desktop/updater';

/** The hub that this computer runs as a background program of the app, which the restart stops (ROL-020). */
export interface HubHere {
  /** The live sessions of the hub, of each operator (RA-034). */
  readonly liveSessions: number;
  /** The release builds that a builder runs for the hub now (BLD-026). */
  readonly builds: number;
}

export interface RestartFacts {
  readonly shell: ShellFacts;
  /** The live sessions that are open in this window (RA-034). */
  readonly windowSessions: number;
  /** `null` when this computer does not run the hub. */
  readonly hubHere: HubHere | null;
}

/** One thing that a restart stops on this computer (UPD-013). */
export type Stop =
  | { readonly kind: 'live-sessions'; readonly count: number; readonly everyOperator: boolean }
  | { readonly kind: 'hub-builds'; readonly count: number }
  | { readonly kind: ExitStop };

/**
 * The list of UPD-013. With the hub on this computer, the sessions are all the hub's, because the hub stops too; else
 * they are the ones of this window.
 */
/** The place of each stop of the exit on the banner; a `Record`, so a new stop of the shell must get one. */
const EXIT_ORDER: Readonly<Record<ExitStop, number>> = {
  'build-step': 0,
  'device-link': 1,
  'vpn-exit': 2,
  'shared-exit': 3,
  'daemon-install': 4,
  'remote-desktop': 5,
};

export function restartStops({ shell, windowSessions, hubHere }: RestartFacts): Stop[] {
  const sessions = hubHere === null ? windowSessions : hubHere.liveSessions;
  const stops: Stop[] = [];
  if (sessions > 0) stops.push({ kind: 'live-sessions', count: sessions, everyOperator: hubHere !== null });
  if (hubHere !== null && hubHere.builds > 0) stops.push({ kind: 'hub-builds', count: hubHere.builds });
  const exit = [...new Set(shell.stops)].sort((a, b) => EXIT_ORDER[a] - EXIT_ORDER[b]);
  return [...stops, ...exit.map((kind) => ({ kind }))];
}

const plural = (count: number, one: string, many: string): string => (count === 1 ? `1 ${one}` : `${String(count)} ${many}`);

function lineOf(stop: Stop): string {
  switch (stop.kind) {
    case 'live-sessions':
      return stop.everyOperator
        ? `Ends ${plural(stop.count, 'live session', 'live sessions')} of the hub, of each operator.`
        : `Ends ${plural(stop.count, 'live session', 'live sessions')} in this window.`;
    case 'hub-builds':
      return `Stops ${plural(stop.count, 'build', 'builds')} of the hub.`;
    case 'build-step':
      return 'Cancels the build step that runs on this computer.';
    case 'device-link':
      return 'Stops the device link of this computer.';
    case 'vpn-exit':
      return 'Ends the system VPN of this computer.';
    case 'shared-exit':
      return 'Ends the VPN exit that other devices use through this computer.';
    case 'daemon-install':
      return 'Stops the install of the daemon that runs.';
    case 'remote-desktop':
      return 'Closes the remote desktop that this computer hosts.';
  }
}

export const HUB_STOPS_LINE = 'The hub on this computer stops for the restart.';
export const THREADS_CONTINUE_LINE = 'Agent threads of the daemon continue.';

/**
 * The lines that the banner adds under UPD-004: none when the restart stops nothing. The hub that stops is a line but
 * not a stop, because the app restarts by itself while the hub has no session and no build (UPD-003).
 */
export function restartLines(stops: readonly Stop[], hubHere: boolean): string[] {
  const lines = [...(hubHere ? [HUB_STOPS_LINE] : []), ...stops.map(lineOf)];
  return lines.length === 0 ? [] : [...lines, THREADS_CONTINUE_LINE];
}
