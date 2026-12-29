import { expect, it } from 'vitest';
import { healthCounts } from './health';

it('RA-020: counts each device once, and unencrypted VNC alone is not a warning', () => {
  expect(healthCounts([
    { status: 'UP', accessWarnings: [] },
    { status: 'UP', accessWarnings: ['UNENCRYPTED_VNC'] },
    { status: 'UP', accessWarnings: ['UNENCRYPTED_VNC', 'RDP_SECURITY'] },
    { status: 'DEGRADED', accessWarnings: [] },
    { status: 'DOWN', accessWarnings: ['UNENCRYPTED_VNC'] },
  ])).toEqual([
    { health: 'up', count: 2, label: '2 up' },
    { health: 'warning', count: 2, label: '2 warning' },
    { health: 'down', count: 1, label: '1 down' },
  ]);
  expect(healthCounts([{ status: 'UP', accessWarnings: [] }])).toEqual([{ health: 'up', count: 1, label: '1 up' }]);
});
