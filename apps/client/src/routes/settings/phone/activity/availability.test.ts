import { expect, it } from 'vitest';
import { availabilityHint } from './availability';

const report = {
  schemaVersion: 1, platform: 'ios', simulated: false, osVersion: '26', observedAt: '', charging: 'full',
  thermal: 'nominal', lowPowerMode: false, foreground: true, logicalCPUCount: 6, activeCPUCount: 6, physicalMemoryBytes: 1,
} as const;

it('M6-7 explains the observed iOS restriction without guessing', () => {
  expect(availabilityHint({ ...report, foreground: false })).toContain('foreground');
  expect(availabilityHint({ ...report, lowPowerMode: true })).toContain('Low Power Mode');
  expect(availabilityHint({ ...report, thermal: 'serious' })).toContain('cool down');
  expect(availabilityHint(report)).not.toContain('Low Power Mode');
  expect(availabilityHint()).toContain('paired hub');
});
