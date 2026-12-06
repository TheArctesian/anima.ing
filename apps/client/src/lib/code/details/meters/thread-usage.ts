import type { RunUsage } from '$lib/agent-threads/live/details';
import type { RunRow } from '$lib/agent-threads/live/run';

export interface CountedUsage {
  readonly tokens: bigint;
  readonly measured: number;
  readonly visible: number;
}

export interface ThreadUsage {
  readonly own: CountedUsage;
  readonly branch: CountedUsage;
  readonly ownCostUsd: number | null;
  readonly reported?: RunUsage;
}

export function ownUsage(row: RunRow | undefined): CountedUsage {
  const usage = row?.usage;
  if ((row?.program !== 'codex' && row?.program !== 'claude_code') || row.lineage != null || row.session === null || usage?.sessionTotal !== true) {
    return { tokens: 0n, measured: 0, visible: 1 };
  }
  return { tokens: BigInt(usage.input) + BigInt(usage.output), measured: 1, visible: 1 };
}

export function addUsage(one: CountedUsage, other: CountedUsage): CountedUsage {
  return { tokens: one.tokens + other.tokens, measured: one.measured + other.measured, visible: one.visible + other.visible };
}

export function threadUsage(row: RunRow, related: readonly { readonly branchUsage?: CountedUsage }[]): ThreadUsage | undefined {
  const own = ownUsage(row);
  const branch = related.reduce((total, child) => child.branchUsage === undefined ? total : addUsage(total, child.branchUsage), own);
  const ownCostUsd = row.program === 'claude_code' && own.measured > 0 ? row.usage?.costUsd ?? null : null;
  if (own.measured === 0 && related.length === 0) return undefined;
  return { own, branch, ownCostUsd, ...(own.measured > 0 && row.usage ? { reported: row.usage } : {}) };
}
