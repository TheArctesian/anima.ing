import type { RunUsage } from '$lib/agent-threads/live/details';
import type { RunRow } from '$lib/agent-threads/live/run';

interface SessionUsage {
  readonly tokens: bigint;
  readonly usage: RunUsage;
  readonly costUsd: number | null;
}

export interface CountedUsage {
  readonly visible: number;
  readonly sessions: ReadonlyMap<string, SessionUsage>;
}

export interface ThreadUsage {
  readonly own: CountedUsage;
  readonly branch: CountedUsage;
}

export interface ReportedCount {
  readonly total: bigint;
  readonly measured: number;
}

type Metric = 'tokens' | 'uncached' | 'read' | 'write' | 'output';

export function ownUsage(row: RunRow | undefined): CountedUsage {
  const usage = row?.usage;
  const sessions = new Map<string, SessionUsage>();
  if ((row?.program === 'codex' || row?.program === 'claude_code') && row.lineage == null && row.session !== null && usage?.sessionTotal === true) {
    sessions.set(JSON.stringify([row.program, row.session]), {
      tokens: BigInt(usage.input) + BigInt(usage.output),
      usage,
      costUsd: row.program === 'claude_code' && usage.costUsd !== null && usage.costUsd >= 0 ? usage.costUsd : null,
    });
  }
  return { visible: 1, sessions };
}

export function combinedUsage(contributions: Iterable<CountedUsage>): CountedUsage {
  let visible = 0;
  const sessions = new Map<string, SessionUsage>();
  for (const next of contributions) {
    visible += next.visible;
    for (const [id, sample] of next.sessions) {
      const seen = sessions.get(id);
      // A replay of older cumulative provider counts must not reduce the session total.
      if (seen === undefined || sample.tokens > seen.tokens) sessions.set(id, sample);
    }
  }
  return { visible, sessions };
}

function units(sample: SessionUsage, metric: Metric): bigint | undefined {
  const { cachedInput, cacheWriteInput, input, output } = sample.usage;
  switch (metric) {
    case 'tokens':
      return sample.tokens;
    case 'uncached':
      return cachedInput === undefined || cacheWriteInput === undefined ? undefined : BigInt(input - cachedInput - cacheWriteInput);
    case 'read':
      return cachedInput === undefined ? undefined : BigInt(cachedInput);
    case 'write':
      return cacheWriteInput === undefined ? undefined : BigInt(cacheWriteInput);
    case 'output':
      return BigInt(output);
  }
}

export function reportedCount(counts: CountedUsage, metric: Metric): ReportedCount {
  let total = 0n;
  let measured = 0;
  for (const sample of counts.sessions.values()) {
    const found = units(sample, metric);
    if (found === undefined) continue;
    total += found;
    measured += 1;
  }
  return { total, measured };
}

export function reportedCost(counts: CountedUsage): { readonly total: number; readonly measured: number } {
  let total = 0;
  let measured = 0;
  for (const { costUsd } of counts.sessions.values()) {
    if (costUsd === null) continue;
    total += costUsd;
    measured += 1;
  }
  return Number.isFinite(total) ? { total, measured } : { total: 0, measured: 0 };
}

export function threadUsage(row: RunRow, related: readonly { readonly branchUsage?: CountedUsage }[]): ThreadUsage | undefined {
  const own = ownUsage(row);
  if (own.sessions.size === 0 && related.length === 0) return undefined;
  const branch = combinedUsage([own, ...related.flatMap((child) => child.branchUsage ?? [])]);
  return { own, branch };
}
