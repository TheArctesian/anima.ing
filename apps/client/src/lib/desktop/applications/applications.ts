import { invoke, isTauri } from '@tauri-apps/api/core';

/** The switch "Manage applications" of this computer, as the daemon's copy answers (task H32, HOST-027). */
export type ApplicationsState = 'on' | 'off' | 'no-daemon' | 'old-daemon';

export type ApplicationsTurn = { readonly ok: true; readonly on: boolean } | { readonly ok: false; readonly message: string; /** The person closed the password window. */ readonly declined?: true };

const STATES: ReadonlySet<string> = new Set<ApplicationsState>(['on', 'off', 'no-daemon', 'old-daemon']);

/** The shell gives one fixed word; the daemon's own text never reaches the page (LOG-007). */
const MESSAGES: Readonly<Record<string, string>> = {
  declined: 'Nothing changed: the password was not given.',
  'no-engine': 'This computer has no system Docker engine, and Anima could not install one. Install Docker Engine, then try again. A rootless Docker is not supported yet.',
  'no-docker': 'The Docker programs were not found, and Anima could not install them on this system. Install Docker Engine with its Compose plug-in.',
  'not-beside': 'The applications program is not beside the daemon. Restart the app, then try again.',
  root: 'The daemon of this computer runs as root. Run `anima-daemon applications on` as root in a terminal.',
  'docker-right':
    'This daemon cannot separate hosting from your login in the group docker. Update Anima, then turn on Manage applications again.',
  'no-dialog': 'This system has no password window (pkexec). Run `anima-daemon applications on` in a terminal.',
  'timed-out': 'The password window or the install of Docker took too long. Try again.',
  'no-daemon': 'Install the daemon on this computer first, in Monitoring.',
  'old-daemon': 'The daemon on this computer is older than the app. Restart the app to update it, then try again.',
};
/** On a Mac the program runs as the user who owns Docker Desktop's engine (R-799): other causes, other steps. */
const MAC_MESSAGES: Readonly<Record<string, string>> = {
  'no-engine': 'The Docker engine of your user does not run. Start the one that you use (Docker Desktop, OrbStack or Colima), then try again.',
  'no-docker': 'The Docker programs were not found, and Anima could not install them. Install Docker Desktop, then try again.',
  root: 'The daemon of this Mac runs as root. Run `anima-daemon applications on` in a terminal as the user who runs Docker Desktop.',
};
const BUSY = 'A setup of this computer already runs. If it waits for your password, its window can be behind another one.';
const FAILED = 'Manage applications did not change. Run `anima-daemon applications on` or `off` in a terminal to see why.';

/** `null` outside the desktop app, or when the shell cannot ask the daemon. */
export async function readManageApplications(): Promise<ApplicationsState | null> {
  if (!isTauri()) return null;
  try {
    const answer = await invoke('daemon_applications_state');
    return typeof answer === 'string' && STATES.has(answer) ? (answer as ApplicationsState) : null;
  } catch {
    return null;
  }
}

/** The message of a refusal of the daemon of a computer whose system is `os`. */
export function refusal(answer: unknown, os: string): string {
  if (typeof answer !== 'string') return FAILED;
  return (os === 'MACOS' ? MAC_MESSAGES[answer] : undefined) ?? MESSAGES[answer] ?? FAILED;
}

/** The system asks for the password in its own window; the page never sees it. */
export async function turnManageApplications(on: boolean, os: string): Promise<ApplicationsTurn> {
  if (!isTauri()) return { ok: false, message: FAILED };
  try {
    const answer = await invoke('daemon_applications_turn', { on });
    if (answer === 'on' || answer === 'already-on') return { ok: true, on: true };
    if (answer === 'off' || answer === 'already-off') return { ok: true, on: false };
    return { ok: false, message: refusal(answer, os), ...(answer === 'declined' && { declined: true }) };
  } catch (reason) {
    const busy = typeof reason === 'object' && reason !== null && 'code' in reason && reason.code === 'busy';
    return { ok: false, message: busy ? BUSY : FAILED };
  }
}
