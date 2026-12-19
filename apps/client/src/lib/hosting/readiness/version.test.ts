import { expect, it } from 'vitest';
import type { VersionReport } from './api';
import { staleNeedLine, versionDetail } from './observations';

const device = { id: 'm1', metricsSource: 'DAEMON', metricsStale: false, daemonVersion: '1.2.3-rc.1+4', daemonNeed: null } as const;
const show = (value: VersionReport) => versionDetail({ ok: true, value });

it('H130 requires fresh daemon evidence before displaying a version', () => {
  expect(show(device).text).toBe(device.daemonVersion);
  expect(show({ ...device, daemonVersion: null }).text).toBe('No version reported');
  for (const metricsSource of ['NONE', 'SSH'] as const) {
    expect(show({ ...device, metricsSource }).code).toBe('NON_DAEMON_SOURCE');
  }
  const stale = show({ ...device, metricsStale: true });
  expect(stale.code).toBe('DAEMON_STALE');
  expect(stale.text).not.toContain(device.daemonVersion);
  for (const value of ['v2', '1.2\n', '1'.repeat(65)]) {
    expect(show({ ...device, daemonVersion: value }).code).toBe('INVALID_VERSION');
  }
  expect(show({ ...device, daemonVersion: '1'.repeat(64) }).text).toBe('1'.repeat(64));
});

it('H130 keeps the refusal code and discards transport details', () => {
  expect(show(null).code).toBe('NOT_FOUND');
  const result = versionDetail({ ok: false, error: { code: 'FORBIDDEN', message: 'private details' } });
  expect(result.code).toBe('FORBIDDEN');
  expect(result.text).not.toContain('private details');
});

it('H223 gives the R-364 words beside a stale version whose daemon waits in the Keychain', () => {
  const waits = { ok: true, value: { ...device, metricsStale: true, daemonNeed: 'KEYCHAIN' } } as const;
  expect(staleNeedLine(waits, 'studio-mac', null)).toBe(
    'The daemon of studio-mac needs you: on that Mac, macOS asks whether it may read its key in the Keychain. Allow it there.',
  );
  expect(staleNeedLine(waits, 'studio-mac', 'm1')).toContain('The daemon of this computer needs you');
  expect(staleNeedLine(waits, 'studio-mac', 'm2')).toContain('The daemon of studio-mac needs you');
});

it('H223 shows no need beside a fresh, missing or refused version', () => {
  const need = { ...device, daemonNeed: 'KEYCHAIN' } as const;
  expect(staleNeedLine({ ok: true, value: need }, 'studio-mac', null)).toBeNull();
  expect(staleNeedLine({ ok: true, value: { ...device, metricsStale: true, daemonNeed: null } }, 'studio-mac', null)).toBeNull();
  expect(staleNeedLine({ ok: true, value: { ...need, metricsStale: true, metricsSource: 'SSH' } }, 'studio-mac', null)).toBeNull();
  expect(staleNeedLine({ ok: false, error: { code: 'FORBIDDEN', message: 'private details' } }, 'studio-mac', null)).toBeNull();
  expect(staleNeedLine(null, 'studio-mac', null)).toBeNull();
});
