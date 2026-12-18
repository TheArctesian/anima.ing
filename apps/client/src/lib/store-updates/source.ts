import { ANDROID_APK_URL, TESTFLIGHT_URL, type PhoneTarget } from './feed';
import type { StoreListing } from './notice';

/** What the two public sources said; `null` is "no answer" (not listed, not published, or not reachable). */
export interface SourceAnswers {
  readonly storeListing: StoreListing | null;
  readonly feedVersion: string | null;
}

/**
 * Picks the version to compare with (UPD-017, R-896). iOS uses the App Store when the application has a listing and else the
 * feed, whose "Update" opens TestFlight. Android uses the feed, whose "Update" opens the stable APK of the release host.
 */
export function listingFor(target: PhoneTarget, { storeListing, feedVersion }: SourceAnswers): StoreListing | null {
  if (target === 'ios') {
    if (storeListing !== null) return storeListing;
    return feedVersion === null ? null : { version: feedVersion, pageUrl: TESTFLIGHT_URL };
  }
  return feedVersion === null ? null : { version: feedVersion, pageUrl: ANDROID_APK_URL };
}
