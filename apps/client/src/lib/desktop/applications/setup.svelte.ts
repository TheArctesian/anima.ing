import { isMac } from '$lib/platform/mac';
import { readManageApplications, turnManageApplications, type ApplicationsState, type ApplicationsTurn } from './applications';

/** In the storage of this computer while its hosting setup has no result that the person knows. */
const UNFINISHED = 'anima.hosting.setup.unfinished';

const STOPPED = 'The setup stopped before it finished.';

/** Why this computer does not host although its setup asked for it; `null` shows no notice. */
export const hostingSetup = $state<{ problem: string | null }>({ problem: null });

function remember(unfinished: boolean): void {
  try {
    if (unfinished) window.localStorage.setItem(UNFINISHED, '1');
    else window.localStorage.removeItem(UNFINISHED);
  } catch {
    // With no storage the notice shows in this start only.
  }
}

function isUnfinished(): boolean {
  try {
    return window.localStorage.getItem(UNFINISHED) !== null;
  } catch {
    return false;
  }
}

/** The person knows the result: hosting is on, or they closed the password window or the notice. */
export function settleHostingSetup(): void {
  remember(false);
  hostingSetup.problem = null;
}

/** Makes this computer a hosting node. Each failure but a closed password window stays as a notice, also after a restart. */
export async function setUpHosting(turn: typeof turnManageApplications = turnManageApplications): Promise<ApplicationsTurn> {
  remember(true);
  const done = await turn(true, isMac(navigator.userAgent) ? 'MACOS' : 'LINUX');
  if (done.ok || done.declined) settleHostingSetup();
  else hostingSetup.problem = done.message;
  return done;
}

/** At a start of the app: a setup that failed or stopped before shows its notice again while hosting is off. */
export async function recallHostingSetup(read: () => Promise<ApplicationsState | null> = readManageApplications): Promise<void> {
  if (!isUnfinished()) return;
  const state = await read();
  if (state === 'on') settleHostingSetup();
  else if (state === 'off') hostingSetup.problem ??= STOPPED;
}
