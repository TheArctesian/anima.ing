import { expect, it } from 'vitest';
import type { VersionReport } from './api';
import { versionDetail } from './observations';

const device = { id: 'm1', metricsSource: 'DAEMON', metricsStale: false, daemonVersion: '1.2.3-rc.1+4' } as const;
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
