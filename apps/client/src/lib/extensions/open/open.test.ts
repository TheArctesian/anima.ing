import { describe, expect, it } from 'vitest';
import { phonePages } from './open';

const links = (shown: Parameters<typeof phonePages>[0]) => phonePages(shown).map((page) => `${page.href}${page.hash}`);

describe('the pages a phone opens from Extensions (MOB-010)', () => {
  it('lists the pages of the extensions that are on, then the VPN, then the logs', () => {
    expect(links({ projects: true, library: true, vpn: true })).toEqual(['/projects', '/library', '/settings#settings-vpn', '/logs']);
  });

  it('EXT-002, R-222: leaves out an extension that is off and the VPN of a hosted hub, and keeps the logs', () => {
    expect(links({ projects: false, library: false, vpn: false })).toEqual(['/logs']);
  });
});
