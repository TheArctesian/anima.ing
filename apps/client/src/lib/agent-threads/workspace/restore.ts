import { changesFrom, type Changes } from './changes';

export type RestoreRequest =
  | { readonly restore: 'preview'; readonly turn: number }
  | { readonly restore: 'apply'; readonly turn: number; readonly checkpoint: string; readonly preview: string }
  | { readonly restore: 'undo'; readonly receipt: string };

export type RestoreAction = { readonly call: 'git_v2'; readonly git: 'restore_files'; readonly thread: string; readonly repository: string } & RestoreRequest;

export type RestoreOutcome =
  | { readonly outcome: 'git'; readonly result: 'restore_preview'; readonly turn: number; readonly checkpoint: string; readonly preview?: string; readonly changes: Changes }
  | { readonly outcome: 'git'; readonly result: 'files_restored'; readonly receipt: string }
  | { readonly outcome: 'git'; readonly result: 'restore_undone' };

function oid(value: unknown): value is string {
  return typeof value === 'string' && /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(value);
}

export function restoreFrom(raw: Readonly<Record<string, unknown>>): RestoreOutcome | null {
  if (raw.outcome !== 'git') return null;
  if (raw.result === 'files_restored') return oid(raw.receipt) ? { outcome: 'git', result: 'files_restored', receipt: raw.receipt } : null;
  if (raw.result === 'restore_undone') return { outcome: 'git', result: 'restore_undone' };
  if (raw.result !== 'restore_preview' || typeof raw.turn !== 'number' || !Number.isSafeInteger(raw.turn) || raw.turn < 0 || !oid(raw.checkpoint)) return null;
  const changes = changesFrom(raw.changes);
  return changes === null ? null : { outcome: 'git', result: 'restore_preview', turn: raw.turn, checkpoint: raw.checkpoint, ...(oid(raw.preview) ? { preview: raw.preview } : {}), changes };
}
