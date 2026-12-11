import { describe, expect, it } from 'vitest';
import type { AccountLimit, AgentAccount } from '$lib/agent-usage/api';
import { nearestLimit, nearestWords } from './limits';

function limit(window: string, usedPercent: number | null, reached = false): AccountLimit {
  return { window, usedPercent, resetsAt: null, reached };
}

function account(key: string, limits: readonly AccountLimit[]): AgentAccount {
  return { key, shortKey: key.slice(0, 8), source: 'CLAUDE_CODE', profile: null, plan: null, reportedAt: '2026-12-07T10:00:00Z', devices: [], limits };
}

describe('the nearest limit of the tool row (TH180)', () => {
  it('takes the most used limit over all accounts', () => {
    const nearest = nearestLimit([account('a', [limit('5_hour', 40), limit('weekly', 12)]), account('b', [limit('5_hour', 82)])]);
    expect(nearest?.account.key).toBe('b');
    expect(nearestWords(nearest?.limit ?? limit('x', 0))).toBe('82 %');
  });

  it('puts a reached limit before a used one, and says so', () => {
    const nearest = nearestLimit([account('a', [limit('5_hour', 90)]), account('b', [limit('weekly', null, true)])]);
    expect(nearest?.account.key).toBe('b');
    expect(nearestWords(nearest?.limit ?? limit('x', 0))).toBe('Limit reached');
  });

  it('has none when no account reports a limit', () => {
    expect(nearestLimit([account('a', [])])).toBeNull();
  });
});
