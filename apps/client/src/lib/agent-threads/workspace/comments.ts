import type { ViewScope } from './changes';

export type Side = 'old' | 'new';
type RoundState = 'queued' | 'received' | 'uncertain' | 'cancelled';

export interface ReviewComment {
  readonly id: string;
  readonly path: string;
  readonly side: Side;
  readonly original_line: number;
  readonly line: number | null;
  readonly text: string;
  readonly round: number | null;
  readonly state: RoundState | null;
  readonly handled: boolean;
}

export interface CommentAnchor {
  readonly id: string;
  readonly path: string;
  readonly proof: string;
  readonly patch: string;
  readonly side: Side;
  readonly line: number;
}

export type ReviewAction =
  | (CommentAnchor & { readonly kind: 'add'; readonly scope: ViewScope; readonly text: string })
  | { readonly kind: 'remove'; readonly id: string }
  | { readonly kind: 'set_handled'; readonly id: string; readonly handled: boolean }
  | { readonly kind: 'send'; readonly id: string; readonly scope: ViewScope; readonly message: string; readonly notes: readonly string[] };

export interface WorkspaceReviewAction {
  readonly call: 'workspace_review';
  readonly thread: string;
  readonly repository?: string;
  readonly review: ReviewAction;
}

const STATES = ['queued', 'received', 'uncertain', 'cancelled'] as const;

function positive(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0 && value <= 0xffff_ffff;
}

function reviewRound(round: unknown, state: unknown): Pick<ReviewComment, 'round' | 'state'> | null {
  if (round === null && state === null) return { round: null, state: null };
  const status = STATES.find((entry) => entry === state);
  return positive(round) && status !== undefined ? { round, state: status } : null;
}

function commentFrom(item: unknown): ReviewComment | null {
  if (typeof item !== 'object' || item === null || Array.isArray(item)) return null;
  const { id, path, side, original_line, line, text, round, state, handled } = item as Record<string, unknown>;
  if (typeof id !== 'string' || typeof path !== 'string' || (side !== 'old' && side !== 'new') || !positive(original_line)
    || (line !== null && !positive(line)) || typeof text !== 'string' || typeof handled !== 'boolean') return null;
  const delivery = reviewRound(round, state);
  return delivery === null ? null : { id, path, side, original_line, line, text, handled, ...delivery };
}

export function commentsFrom(value: unknown): ReviewComment[] {
  if (!Array.isArray(value)) return [];
  return (value as unknown[]).map(commentFrom).filter((entry): entry is ReviewComment => entry !== null);
}
