import { describe, expect, it, vi } from 'vitest';
import type { CloudDevice } from '$lib/desktop/cloud/device';
import type { ThisMachine } from '$lib/desktop/this-machine';
import { enrolComputerOnOwnHub, type OwnHubComputerParts } from './own-hub-computer';

const LINK_ORIGIN = 'http://127.0.0.1:47100';
const LINK_HOST = 'fd41:4e49:4d41::7';
const ok = <T,>(value: T) => ({ ok: true as const, value });

function setup(machine: ThisMachine | null, device: CloudDevice | null) {
  return {
    machine: () => Promise.resolve(machine),
    device: () => Promise.resolve(device),
    link: async () => ok({ joined: true, state: 'up' as const, port: 47100, publicKey: 'nodekey:own' }),
    linkDevices: async () => ok([{ key: 'nodekey:own', address: LINK_HOST }]),
    hosts: async () => ok([]),
    sites: async () => ok([{ id: 'vpn', name: 'VPN', subnet: '100.64.0.0/10' }, { id: 'link', name: 'Link', subnet: 'fd41:4e49:4d41::/48' }]),
    createSite: async () => ok({ id: 'new-site' }),
    createDevice: vi.fn<OwnHubComputerParts['createDevice']>().mockResolvedValue(ok({ id: 'computer' })),
  } satisfies OwnHubComputerParts;
}

describe('adding this computer to a hub of the person (R-382)', () => {
  it('at its VPN address, in the site VPN, with the name and system that the VPN client gives', async () => {
    const parts = setup({ name: ' laptop ', user: 'me', os: 'LINUX', vpnAddress: '100.64.0.7', sshListening: true }, null);
    expect(await enrolComputerOnOwnHub('https://hub.example.net', parts)).toBe('added');
    expect(parts.createDevice).toHaveBeenCalledExactlyOnceWith({ siteId: 'vpn', name: 'laptop', host: '100.64.0.7', kind: 'workstation', os: 'LINUX', tags: [] });
  });

  it('behind the link, at its link address, with the name and system of the computer and no check the hub cannot run', async () => {
    const parts = setup(null, { name: 'node-7', computer: 'Studio Mac', os: 'MACOS' });
    expect(await enrolComputerOnOwnHub(LINK_ORIGIN, parts)).toBe('added');
    expect(parts.createDevice).toHaveBeenCalledExactlyOnceWith({
      siteId: 'link', name: 'Studio Mac', host: LINK_HOST, kind: 'workstation', os: 'MACOS', tags: [], metricsSource: 'NONE', addDefaultCheck: false,
    });
  });

  it('adds nothing when the computer is on neither the VPN nor the link of this hub', async () => {
    const parts = setup(null, null);
    expect(await enrolComputerOnOwnHub('https://hub.example.net', parts)).toBe('not-linked');
    expect(parts.createDevice).not.toHaveBeenCalled();
  });
});
