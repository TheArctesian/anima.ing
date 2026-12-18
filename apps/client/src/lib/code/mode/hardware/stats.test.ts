import { afterEach, expect, it, vi } from 'vitest';
import { codeStats, ReplyClock } from './stats';

afterEach(() => { vi.restoreAllMocks(); });

it('times the first nonempty text and estimates overall reply speed independently of chunk size', () => {
  const now = vi.spyOn(performance, 'now').mockReturnValue(100);
  const clock = new ReplyClock();
  clock.receive('');
  now.mockReturnValue(400);
  clock.receive('Test');
  now.mockReturnValue(2100);
  clock.receive(' 123');
  expect(clock.finish('Test 123', { context: 512, capabilities: [] })).toEqual({
    timing: 'First text in 300 ms · 2.00 s total · Estimated 1.0 tok/s overall',
    details: 'Estimated 2 output tokens at 4 characters per token · 512 token window',
  });
});

it('does not invent rates when the clock or runner supplies insufficient data', () => {
  vi.spyOn(performance, 'now').mockReturnValue(100);
  expect(new ReplyClock().finish('ok', undefined).timing).toBe('0 ms total');
  expect(codeStats(undefined, undefined)).toBe('');
});

it('prefers the reported runner window and distinguishes snapshots from session totals', () => {
  const usage = { input: 100, output: 25, context: 75, window: 256, costUsd: null };
  expect(codeStats(usage, { capabilities: [], context: 512, residentBytes: 2 ** 31, vram: 2 ** 30 })).toBe(
    'Runner report · 100 input tokens · 25 output tokens · 75 in context · 256 token window · At model refresh · 1.0 GiB RAM outside VRAM · 1.0 GiB VRAM in use',
  );
  expect(codeStats({ ...usage, sessionTotal: true }, undefined)).toMatch(/^Session/);
});
