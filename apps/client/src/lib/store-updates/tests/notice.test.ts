import { describe, expect, it } from 'vitest';
import { isCheckDue, isNewerVersion, noticeFor, shouldAskAutomaticUpdates, STORE_CHECK_INTERVAL_MS } from '../notice';

const listing = { version: '0.9.0', pageUrl: 'https://apps.apple.com/app/id1' };

describe('UPD-017: when the store has a newer version', () => {
  it('compares dotted numbers place by place, not as text', () => {
    expect(isNewerVersion('0.10.0', '0.9.9')).toBe(true);
    expect(isNewerVersion('1.0', '1.0.0')).toBe(false);
    expect(isNewerVersion('0.8.40', '0.8.41')).toBe(false);
  });

  it('gives no notice for a version that cannot be read', () => {
    expect(isNewerVersion('1.0-beta', '0.9.0')).toBe(false);
    expect(isNewerVersion('1.0.0', '')).toBe(false);
  });

  it('shows the notice with the version and the page of the store', () => {
    expect(noticeFor(listing, '0.8.40', null)).toEqual({ version: '0.9.0', pageUrl: listing.pageUrl });
  });

  it('shows nothing once the store installed the listed version (the notice is gone on the next start)', () => {
    expect(noticeFor(listing, '0.9.0', null)).toBeNull();
    expect(noticeFor(listing, '0.9.1', null)).toBeNull();
  });

  it('shows nothing when the store lists no version, as for a TestFlight build, or the running version is unknown', () => {
    expect(noticeFor(null, '0.8.40', null)).toBeNull();
    expect(noticeFor(listing, null, null)).toBeNull();
  });

  it('keeps a closed version closed, and shows a still newer one', () => {
    expect(noticeFor(listing, '0.8.40', '0.9.0')).toBeNull();
    expect(noticeFor({ ...listing, version: '0.9.1' }, '0.8.40', '0.9.0')?.version).toBe('0.9.1');
  });
});

describe('UPD-017: how often the store is asked', () => {
  it('asks at the first call and then only after the interval', () => {
    expect(isCheckDue(null, 1000)).toBe(true);
    expect(isCheckDue(1000, 1000 + STORE_CHECK_INTERVAL_MS - 1)).toBe(false);
    expect(isCheckDue(1000, 1000 + STORE_CHECK_INTERVAL_MS)).toBe(true);
  });

  it('asks for the automatic updates of the store once, never again', () => {
    expect(shouldAskAutomaticUpdates(false)).toBe(true);
    expect(shouldAskAutomaticUpdates(true)).toBe(false);
  });
});
