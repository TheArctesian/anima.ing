import type { StoreListing } from './notice';

/** The bundle identifier of the iOS application (`tauri.ios.conf.json`). */
export const IOS_BUNDLE_ID = 'ing.anima.mobile';

const STORE_PAGE = /^https:\/\/apps\.apple\.com\//;

/** The public lookup of the App Store: no key, no account and no hub field. */
export function lookupUrl(bundleId: string): string {
  return `https://itunes.apple.com/lookup?bundleId=${encodeURIComponent(bundleId)}`;
}

function textOf(row: Record<string, unknown>, key: string): string | null {
  const value = row[key];
  return typeof value === 'string' ? value : null;
}

/**
 * The listing in an answer of the lookup, or `null`: an application that is not in the App Store (a TestFlight build has no
 * listing) gives an empty list. The page must be an `apps.apple.com` address, because the shell opens it.
 */
export function listingFrom(answer: unknown, bundleId: string): StoreListing | null {
  if (typeof answer !== 'object' || answer === null || !('results' in answer) || !Array.isArray(answer.results)) return null;
  for (const row of answer.results as unknown[]) {
    if (typeof row !== 'object' || row === null) continue;
    const fields = row as Record<string, unknown>;
    const version = textOf(fields, 'version');
    const pageUrl = textOf(fields, 'trackViewUrl');
    if (textOf(fields, 'bundleId') !== bundleId || version === null || pageUrl === null) continue;
    if (STORE_PAGE.test(pageUrl)) return { version, pageUrl };
  }
  return null;
}
