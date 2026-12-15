import { beforeEach, expect, it, vi } from 'vitest';
import type { Hub } from '$lib/hub/hub';
import { changeRole, mobileDevice } from './mobile-role';

const api = vi.hoisted(() => ({
  deviceHosts: vi.fn(), get: vi.fn(), update: vi.fn(), reporter: vi.fn(), enable: vi.fn(),
}));
vi.mock('$lib/devices/client', () => ({ devicesApi: () => api }));
vi.mock('$lib/desktop/metrics/mobile', () => ({ hasMobileReporter: api.reporter }));
vi.mock('$lib/metrics/mobile/report', () => ({ currentMobileHost: async () => 'fd00::1', enableMobileMetrics: api.enable }));

const hub = { address: { origin: 'http://127.0.0.1:5555' } } as Hub;
const device = { id: 'ipad', host: 'fd00::1', kind: 'workstation', os: 'IPADOS', ssh: { enabled: false }, tags: ['personal'] };
beforeEach(() => {
  vi.clearAllMocks();
  api.deviceHosts.mockResolvedValue({ ok: true, value: [device] });
  api.get.mockResolvedValue({ ok: true, value: device });
  api.enable.mockResolvedValue(true);
  api.reporter.mockResolvedValue(true);
  api.update.mockImplementation(async (_id, input) => ({ ok: true, value: { ...device, ...input } }));
});

it('changes only this enrolled device and preserves unrelated tags and settings', async () => {
  expect(await changeRole(hub, false, device.id, true)).toBe(true);
  expect(api.update).toHaveBeenCalledWith('ipad', { kind: 'local-server' });
  expect(await changeRole(hub, false, device.id, false)).toBe(true);
  expect(api.update).toHaveBeenLastCalledWith('ipad', { kind: 'workstation' });
});

it('refuses duplicate link addresses, an unexpected reporter and a stale selection', async () => {
  api.deviceHosts.mockResolvedValueOnce({ ok: true, value: [device, device] });
  expect(await mobileDevice(hub, false)).toBeUndefined();
  api.reporter.mockResolvedValue(false);
  expect(await changeRole(hub, false, 'ipad', true)).toBe(false);
  expect(await changeRole(hub, false, 'other', true)).toBe(false);
  expect(api.update).not.toHaveBeenCalled();
});
