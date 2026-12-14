import { describe, expect, it } from 'vitest';
import type { ContainerUsage } from '$lib/containers/api';
import { cpuText, usageOf } from './observations';

const at = '2026-12-11T20:00:00Z';

function sample(cpuPercent: number | null, memoryBytes: number, time = at): { usage: ContainerUsage } {
  return { usage: { cpuPercent, memoryBytes, memoryLimitBytes: 2048, at: time } };
}

describe('H57 application usage', () => {
  it('sums all members of one capture with no guessed group capacity', () => {
    const result = usageOf([sample(127.5, 512), sample(0, 512)]);
    expect(result).toMatchObject({
      at, members: 2, mixed: false, cpu: { observed: 2, value: 127.5 },
      memory: { observed: 2, value: 1024 }, memoryLimit: null,
    });
    expect(cpuText(0)).toBe('0 %');
    expect(cpuText(127.5)).toBe('127.5 %');
  });

  it('keeps zero memory and reports missing CPU separately', () => {
    const result = usageOf([sample(null, 0)]);
    expect(result).toMatchObject({
      at, cpu: { observed: 0, value: null }, memory: { observed: 1, value: 0 }, memoryLimit: 2048,
    });
  });

  it('withholds incomplete, mixed and unsafe totals', () => {
    expect(usageOf([sample(10, 512), { usage: null }])).toMatchObject({
      members: 2, cpu: { observed: 1, value: null }, memory: { observed: 1, value: null },
    });
    expect(usageOf([sample(10, 512), sample(20, 1024, '2026-12-11T20:00:30Z')])).toMatchObject({
      at: null, mixed: true, cpu: { observed: 2, value: null }, memory: { observed: 2, value: null },
    });
    expect(usageOf([sample(10, Number.MAX_SAFE_INTEGER), sample(0, 1)]).memory).toEqual({ observed: 2, value: null });
    expect(usageOf([])).toMatchObject({ at: null, members: 0, cpu: { value: null }, memory: { value: null } });
  });
});
