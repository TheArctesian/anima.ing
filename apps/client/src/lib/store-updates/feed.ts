export type PhoneTarget = 'ios' | 'android';

/** The release host that serves the feeds of the desktop and of the phones (RLS-006). */
const RELEASE_HOST = 'https://releases.anima.ing';

/** The version feed of a phone target: a version and no file, written by the release workflow (UPD-017, R-896). */
export function feedUrl(target: PhoneTarget): string {
  return `${RELEASE_HOST}/${target}/latest.json`;
}

/** The stable APK of the release host: the page that "Update" opens on Android until a Google Play listing exists (UPD-017). */
export const ANDROID_APK_URL = `${RELEASE_HOST}/android/Anima.apk`;

/** The code of the public TestFlight link `https://testflight.apple.com/join/<code>` (`deploy/testflight/groups.mjs`). */
const TESTFLIGHT_JOIN_CODE = 'SwDsVg4Z';

/**
 * TestFlight delivers the iOS build before the application has an App Store listing (OD-REL-3). The same code as the web
 * link, in the scheme that opens the TestFlight application itself (R-899).
 */
export const TESTFLIGHT_URL = `itms-beta://testflight.apple.com/join/${TESTFLIGHT_JOIN_CODE}`;

/** The version in an answer of the feed, or `null` for an answer of another shape. */
export function feedVersionFrom(answer: unknown): string | null {
  if (typeof answer !== 'object' || answer === null || !('version' in answer)) return null;
  return typeof answer.version === 'string' ? answer.version : null;
}
