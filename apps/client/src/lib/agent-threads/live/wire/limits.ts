/** The soft limits of the runner (THR-114). */
export interface Limits {
  readonly depth: number;
  readonly children: number;
  readonly running: number;
}

export interface LimitsOutcome {
  readonly outcome: 'limits';
  readonly limits: Limits;
}

export function limitsFrom(value: unknown): LimitsOutcome | null {
  if (typeof value !== 'object' || value === null) return null;
  const limits = value as Record<string, unknown>;
  if (typeof limits.depth !== 'number' || typeof limits.children !== 'number' || typeof limits.running !== 'number') return null;
  return { outcome: 'limits', limits: { depth: limits.depth, children: limits.children, running: limits.running } };
}
