import { expect, it, vi } from 'vitest';
import { enrolledComputer } from '$lib/desktop/daemon/location/native';
import { fakeHub } from '../hub.fixture';
import { currentComputerHost, currentComputerId } from './current-computer';

vi.mock('$lib/desktop/daemon/location/native', () => ({ enrolledComputer: vi.fn() }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ daemonLocation: true }) }));

it('keeps the enrolled computer selected when addresses move or overlap', async () => {
  const { hub } = fakeHub({});
  vi.mocked(enrolledComputer).mockResolvedValue('local');
  const identity = await currentComputerHost(hub);
  expect(enrolledComputer).toHaveBeenCalledWith(hub.address.origin);
  const devices = [{ id: 'remote', host: '100.64.0.1' }, { id: 'local', host: '100.64.0.1' }];
  expect(currentComputerId(devices, identity)).toBe('local');
  expect(currentComputerId(devices.slice(0, 1), identity)).toBeNull();
  expect(currentComputerId(devices, '100.64.0.1')).toBeNull();
});
