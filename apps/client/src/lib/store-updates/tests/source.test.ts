import { describe, expect, it } from 'vitest';
import { ANDROID_APK_URL, TESTFLIGHT_URL, feedUrl, feedVersionFrom } from '../feed';
import { listingFor } from '../source';

const store = { version: '1.2.0', pageUrl: 'https://apps.apple.com/app/id1' };

describe('UPD-017, RLS-006, R-896: the version feed of a phone target', () => {
  it('is one file for each phone target on the release host', () => {
    expect(feedUrl('ios')).toBe('https://releases.anima.ing/ios/latest.json');
    expect(feedUrl('android')).toBe('https://releases.anima.ing/android/latest.json');
  });

  it('reads the version and nothing else', () => {
    expect(feedVersionFrom({ version: '0.8.41' })).toBe('0.8.41');
    expect(feedVersionFrom({ version: 41 })).toBeNull();
    expect(feedVersionFrom(null)).toBeNull();
    expect(feedVersionFrom('0.8.41')).toBeNull();
  });
});

describe('UPD-017, R-896: which source gives the version', () => {
  it('iOS with an App Store listing uses the store, even when the feed names a version', () => {
    expect(listingFor('ios', { storeListing: store, feedVersion: '1.3.0' })).toEqual(store);
  });

  it('R-899: iOS with no listing uses the feed, and "Update" opens the TestFlight application with an itms-beta link of the public code', () => {
    expect(TESTFLIGHT_URL).toBe('itms-beta://testflight.apple.com/join/SwDsVg4Z');
    expect(listingFor('ios', { storeListing: null, feedVersion: '1.3.0' })).toEqual({ version: '1.3.0', pageUrl: TESTFLIGHT_URL });
  });

  it('Android uses the feed, and "Update" opens the stable APK of the release host', () => {
    expect(listingFor('android', { storeListing: null, feedVersion: '1.3.0' })).toEqual({ version: '1.3.0', pageUrl: ANDROID_APK_URL });
    expect(ANDROID_APK_URL).toBe('https://releases.anima.ing/android/Anima.apk');
  });

  it('Android ignores an App Store answer', () => {
    expect(listingFor('android', { storeListing: store, feedVersion: null })).toBeNull();
  });

  it('gives nothing when no source answers', () => {
    expect(listingFor('ios', { storeListing: null, feedVersion: null })).toBeNull();
    expect(listingFor('android', { storeListing: null, feedVersion: null })).toBeNull();
  });
});
