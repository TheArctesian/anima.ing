import { expect, it } from 'vitest';
import { healthCounts } from './health';

it('counts each device once and omits empty health groups', () => {
  expect(healthCounts([
    { status: 'UP', accessWarnings: [] },
    { status: 'UP', accessWarnings: ['UNENCRYPTED_VNC'] },
    { status: 'DEGRADED', accessWarnings: [] },
    { status: 'DOWN', accessWarnings: ['UNENCRYPTED_VNC'] },
  ])).toEqual([
    { health: 'up', count: 1, label: '1 up' },
    { health: 'warning', count: 2, label: '2 warning' },
    { health: 'down', count: 1, label: '1 down' },
  ]);
  expect(healthCounts([{ status: 'UP', accessWarnings: [] }])).toEqual([{ health: 'up', count: 1, label: '1 up' }]);
});
