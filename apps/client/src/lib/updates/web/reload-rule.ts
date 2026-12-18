/** How long the page is hidden before it may reload by itself (UPD-016, R-895). */
export const HIDDEN_RELOAD_MS = 15 * 60 * 1000;

/** The facts the rule reads; the edge collects them (UPD-016). */
export interface ReloadFacts {
  /** The build the hub serves now, when it differs from this page's build; `null` when it does not. */
  readonly offered: string | null;
  /** When the page was hidden, in milliseconds; `null` when it is in front. */
  readonly hiddenSince: number | null;
  readonly liveSessions: boolean;
  readonly unsavedText: boolean;
}

/** The page may reload by itself: a new build is offered, the page was hidden for 15 minutes, no session is live and no typed text is unsaved (UPD-016). */
export function mayReloadByItself(facts: ReloadFacts, now: number): boolean {
  if (facts.offered === null || facts.hiddenSince === null) return false;
  if (facts.liveSessions || facts.unsavedText) return false;
  return now - facts.hiddenSince >= HIDDEN_RELOAD_MS;
}

/** A hidden page asks the hub for its build every 15 minutes, counted from its last check or from when it was hidden (UPD-016, R-896). */
export function hiddenCheckDue(hiddenSince: number | null, lastCheckAt: number | null, now: number): boolean {
  if (hiddenSince === null) return false;
  return now - Math.max(hiddenSince, lastCheckAt ?? hiddenSince) >= HIDDEN_RELOAD_MS;
}

/** The build names differ, and the hub gave one (UPD-016). */
export function buildChanged(own: string, served: string | null): served is string {
  return served !== null && served !== '' && served !== own;
}

const RELEASE_VERSION = /^\d+\.\d+\.\d+$/u;

/** The notice names the release version; a build with another name (a branch build) has no version to name (UPD-016). */
export function noticeText(served: string): string {
  return RELEASE_VERSION.test(served) ? `Anima ${served} is available` : 'A new version of Anima is available';
}
