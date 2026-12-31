import { describe, expect, it } from 'vitest';
import type { DeviceDetail } from './api';
import { devicesApi } from './client';
import { fakeHub } from './hub.fixture';

const DETAIL: DeviceDetail = {
  id: 'd1',
  name: 'nas',
  host: 'nas.lan',
  ip: '10.0.0.5',
  kind: 'server',
  os: 'LINUX',
  distribution: null,
  tags: ['lab'],
  maintenance: false,
  status: 'UP',
  expectedOfflineUntil: null,
  site: { id: 's1', name: 'Home' },
  ssh: {
    enabled: true,
    port: 22,
    username: 'root',
    auth: 'PASSWORD',
    credentialStored: true,
    hostKey: { algorithm: 'ssh-ed25519', fingerprintSha256: 'SHA256:abc', firstSeenAt: '2026-11-04T10:00:00Z' },
  },
  macAddress: null,
  macAddressSource: null,
  webInterfaces: [],
  webInterfaceSuggestions: [],
  metricsSource: 'NONE',
  metricsStale: false,
  daemonVersion: null,
  daemonBuild: null,
  daemonNeed: null,
  update: null,
  sessionLimit: null,
  accessWarnings: [],
  rdp: {
    enabled: false,
    port: 3389,
    username: '',
    domain: null,
    security: 'ANY',
    ignoreCertificate: false,
    resizeMethod: 'DISPLAY_UPDATE',
    audioOut: true,
    microphone: false,
    sharedDrive: false,
    credentialStored: false,
    serverCertificate: null,
  },
  vnc: { serverCertificate: null, enabled: false, port: 5900, username: null, credentialStored: false, credentialSource: null },
  transfer: { upload: true, download: true, copy: true, paste: true },
  day: 0.999,
  week: 0.99,
  month: null,
};

describe('devicesApi: device detail and form (API-008, CQ-045, DEV-010)', () => {
  it('DEV-020: get sends the ID and returns the device with its uptimes', async () => {
    const fake = fakeHub({ Device: { device: DETAIL } });
    expect(await devicesApi(fake.hub).get('d1')).toEqual({ ok: true, value: DETAIL });
    expect(fake.requests).toEqual([{ operation: 'Device', variables: { id: 'd1' } }]);
  });

  it('DEV-010: create sends the input unchanged and returns the new device', async () => {
    const fake = fakeHub({ CreateDevice: { createDevice: DETAIL } });
    const input = { siteId: 's1', name: 'nas', host: 'nas.lan', addDefaultCheck: true };
    expect(await devicesApi(fake.hub).create(input)).toEqual({ ok: true, value: DETAIL });
    expect(fake.requests).toEqual([{ operation: 'CreateDevice', variables: { input } }]);
  });

  it('DEV-011: setSshCredential sends the credential and returns whether one is stored', async () => {
    const fake = fakeHub({ SetSshCredential: { setSshCredential: { credentialStored: true } } });
    const credential = { privateKey: { key: '-----BEGIN OPENSSH PRIVATE KEY-----', passphrase: 'pw' } };
    expect(await devicesApi(fake.hub).setSshCredential('d1', credential)).toEqual({ ok: true, value: { credentialStored: true } });
    expect(fake.requests).toEqual([{ operation: 'SetSshCredential', variables: { deviceId: 'd1', credential } }]);
  });
});
