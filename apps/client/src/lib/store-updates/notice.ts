/** A version that the store lists, with the page of the application in that store (UPD-017). */
export interface StoreListing {
  readonly version: string;
  readonly pageUrl: string;
}

/** The notice of UPD-004 in its store form: "Anima <version> is available" and the button "Update". */
export interface StoreNotice {
  readonly version: string;
  readonly pageUrl: string;
}

/** The store is asked at start and then at most every 4 hours, as the desktop feed (UPD-001). */
export const STORE_CHECK_INTERVAL_MS = 4 * 60 * 60 * 1000;

const DOTTED = /^\d+(\.\d+){0,3}$/;

function partsOf(version: string): number[] | null {
  return DOTTED.test(version) ? version.split('.').map(Number) : null;
}

/** True only when both are plain dotted numbers and `listed` is higher; a version that cannot be read gives no notice. */
export function isNewerVersion(listed: string, running: string): boolean {
  const next = partsOf(listed);
  const now = partsOf(running);
  if (next === null || now === null) return false;
  for (let place = 0; place < Math.max(next.length, now.length); place += 1) {
    const difference = (next[place] ?? 0) - (now[place] ?? 0);
    if (difference !== 0) return difference > 0;
  }
  return false;
}

/**
 * The notice to show, or `null`. After the store installed the listed version, `running` equals it and the notice is gone
 * (UPD-017); a version that the person closed does not come back until the next start.
 */
export function noticeFor(listing: StoreListing | null, running: string | null, closedVersion: string | null): StoreNotice | null {
  if (listing === null || running === null) return null;
  if (!isNewerVersion(listing.version, running)) return null;
  if (listing.version === closedVersion) return null;
  return { version: listing.version, pageUrl: listing.pageUrl };
}

/** Whether the store is asked now: never asked, or the interval has passed (UPD-017 asks no more often than UPD-001). */
export function isCheckDue(lastCheckAt: number | null, now: number): boolean {
  return lastCheckAt === null || now - lastCheckAt >= STORE_CHECK_INTERVAL_MS;
}

/** The ask to turn on the automatic updates of the store is made once in the life of the installation (UPD-017). */
export function shouldAskAutomaticUpdates(alreadyAsked: boolean): boolean {
  return !alreadyAsked;
}
