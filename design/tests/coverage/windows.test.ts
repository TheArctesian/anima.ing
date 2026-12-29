import { expect, test } from 'bun:test';
import { windows, windowKey } from '../../src/program/windows.ts';

test('one owner across schedules and no repeats in a completed window', () => {
  const jobs = windows(':memory:');
  try {
    const job = jobs.claim('recovery', 0);
    expect(job.claimed).toBe(true);
    expect(jobs.claim('drift', 9000000).claimed).toBe(false);
    expect(() => jobs.finish('wrong', 'lost')).toThrow();
    if (!job.token) throw new Error('Missing token');
    expect(() => jobs.finish(job.token, ' ')).toThrow();
    jobs.finish(job.token, 'reviewed');
    expect(jobs.history()).toHaveLength(1);
    expect(jobs.claim('recovery', 1).claimed).toBe(false);
    expect(jobs.claim('recovery', 1800000).claimed).toBe(true);
  } finally {
    jobs.close();
  }
});

test('Monday begins a weekly window at Hong Kong midnight', () => {
  const monday = Date.parse('2026-12-28T00:00:00+08:00');
  expect(windowKey('weekly', monday - 1)).not.toBe(windowKey('weekly', monday));
  expect(windowKey('weekly', monday)).toBe(windowKey('weekly', monday + 86400000));
});
