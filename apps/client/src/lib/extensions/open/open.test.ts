import { describe, expect, it } from 'vitest';
import { phonePages } from './open';

const links = (shown: Parameters<typeof phonePages>[0]) => phonePages(shown).map((page) => `${page.href}${page.hash}`);

describe('the pages a phone opens from Extensions (MOB-010)', () => {
  it('lists the pages of the extensions that are on, then the VPN', () => {
    expect(links({ projects: true, library: true, builds: true, systemVpn: true, hubVpn: true })).toEqual(['/projects', '/library', '/builds', '/vpn', '/settings#settings-vpn']);
  });

  it('EXT-002, R-222: leaves out what is off or not on this platform, and the VPN of a hosted hub', () => {
    expect(links({ projects: false, library: false, builds: false, systemVpn: false, hubVpn: false })).toEqual([]);
  });
});
