import { describe, expect, it } from 'vitest';
import { IOS_BUNDLE_ID, listingFrom, lookupUrl } from '../app-store';

const row = { bundleId: IOS_BUNDLE_ID, version: '0.9.0', trackViewUrl: 'https://apps.apple.com/us/app/anima/id1?uo=4' };

describe('UPD-017: the public App Store lookup', () => {
  it('asks by the bundle identifier, with no key', () => {
    expect(lookupUrl(IOS_BUNDLE_ID)).toBe('https://itunes.apple.com/lookup?bundleId=ing.anima.mobile');
  });

  it('reads the version and the page of the application', () => {
    expect(listingFrom({ resultCount: 1, results: [row] }, IOS_BUNDLE_ID)).toEqual({ version: '0.9.0', pageUrl: row.trackViewUrl });
  });

  it('gives no listing when the application is not in the store', () => {
    expect(listingFrom({ resultCount: 0, results: [] }, IOS_BUNDLE_ID)).toBeNull();
  });

  it('ignores another application and an answer of the wrong shape', () => {
    expect(listingFrom({ results: [{ ...row, bundleId: 'com.other' }] }, IOS_BUNDLE_ID)).toBeNull();
    expect(listingFrom('nope', IOS_BUNDLE_ID)).toBeNull();
    expect(listingFrom({ results: [null, 3, { bundleId: IOS_BUNDLE_ID }] }, IOS_BUNDLE_ID)).toBeNull();
  });

  it('refuses a page that is not on apps.apple.com, because the shell opens it', () => {
    expect(listingFrom({ results: [{ ...row, trackViewUrl: 'https://evil.example/app' }] }, IOS_BUNDLE_ID)).toBeNull();
    expect(listingFrom({ results: [{ ...row, trackViewUrl: 'itms-apps://apps.apple.com/x' }] }, IOS_BUNDLE_ID)).toBeNull();
  });
});
