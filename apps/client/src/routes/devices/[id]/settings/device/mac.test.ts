import { describe, expect, it } from 'vitest';
import { macAbout } from './mac';

describe('macAbout (RA-075)', () => {
  it('RA-075: says that the daemon reported the address', () => {
    expect(macAbout('REPORTED')).toBe("Reported by this device's daemon. Used to wake the device.");
  });

  it('RA-075: says that the operator typed the address', () => {
    expect(macAbout('TYPED')).toBe('Typed in these settings. Used to wake the device.');
  });

  it('RA-031: with no address, the setting is optional', () => {
    expect(macAbout(null)).toBe('Optional. Used to wake the device.');
    expect(macAbout(undefined)).toBe('Optional. Used to wake the device.');
  });
});
