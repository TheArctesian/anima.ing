import { expect, it } from 'vitest';
import { runRowFrom } from '$lib/agent-threads/live/run';
import { combinedUsage, ownUsage, reportedCost, reportedCount } from './thread-usage';

function sample(session: string, patch: Record<string, unknown>) {
  return ownUsage(runRowFrom({
    id: session, session, program: 'codex', state: 'idle', folder: '/fixture', title: 'Usage fixture',
    mode: 'ask', started: '2026-12-05T08:00:00Z', open: [],
    usage: { input: 150, output: 50, session_total: true, cached_input: 0, cache_write_input: 10 },
    ...patch,
  }) ?? undefined);
}

it('counts each session once and keeps missing cache and cost measurements visible', () => {
  const branch = combinedUsage([
    sample('codex-run', {}),
    sample('codex-run', { usage: { input: 90, output: 15, session_total: true } }),
    sample('claude-run', { program: 'claude_code', usage: { input: 50, output: 25, session_total: true, cached_input: 20, cost_usd: 0.001 } }),
    sample('unknown-run', { usage: null }),
  ]);
  expect(branch.visible).toBe(4);
  expect(reportedCount(branch, 'tokens')).toEqual({ total: 275n, measured: 2 });
  expect(reportedCount(branch, 'read')).toEqual({ total: 20n, measured: 2 });
  expect(reportedCount(branch, 'write')).toEqual({ total: 10n, measured: 1 });
  expect(reportedCount(branch, 'uncached')).toEqual({ total: 140n, measured: 1 });
  expect(reportedCount(branch, 'output')).toEqual({ total: 75n, measured: 2 });
  expect(reportedCost(branch)).toEqual({ total: 0.001, measured: 1 });
});
