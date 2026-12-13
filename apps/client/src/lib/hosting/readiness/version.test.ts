import { expect, it } from 'vitest';
import type { VersionReport } from './api';
import { versionText } from './observations';

const device = { id: 'm1', metricsSource: 'DAEMON', metricsStale: false, daemonVersion: '1.2.3-rc.1+4' } as const;
const show = (value: VersionReport) => versionText({ ok: true, value });

it('H130 requires fresh daemon evidence before displaying a version', () => {
  expect(show(device)).toBe(device.daemonVersion);
  expect(show({ ...device, daemonVersion: null })).toBe('No report');
  for (const metricsSource of ['NONE', 'SSH'] as const) {
    expect(show({ ...device, metricsSource })).toContain('NON_DAEMON_SOURCE');
  }
  const stale = show({ ...device, metricsStale: true });
  expect(stale).toContain('DAEMON_STALE');
  expect(stale).not.toContain(device.daemonVersion);
  for (const value of ['v2', '1.2\n', '1'.repeat(65)]) {
    expect(show({ ...device, daemonVersion: value })).toContain('INVALID_VERSION');
  }
  expect(show({ ...device, daemonVersion: '1'.repeat(64) })).toBe('1'.repeat(64));
});

it('H130 keeps the refusal code and discards transport details', () => {
  expect(show(null)).toContain('NOT_FOUND');
  const result = versionText({ ok: false, error: { code: 'FORBIDDEN', message: 'private details' } });
  expect(result).toContain('FORBIDDEN');
  expect(result).not.toContain('private details');
});
