import { commentsFrom, type ReviewComment } from './comments';

export type ChangeKind = 'added' | 'deleted' | 'modified' | 'renamed';

export interface ChangedFile {
  path: string;
  old_path?: string;
  kind: ChangeKind;
  additions: number;
  deletions: number;
  binary?: boolean;
  patch?: string;
}

export interface Changes {
  files: readonly ChangedFile[];
  additions: number;
  deletions: number;
  /** The patches were over the limit: the counts are whole, the patches are left out. */
  truncated: boolean;
  /** For the uncommitted changes: the snapshot these changes show. A commit names it as `reviewed`, so that it holds what the person saw and no later edit. */
  snapshot?: string;
}

/** Which changes the panel shows. */
export type Scope = { scope: 'uncommitted' } | { scope: 'thread' } | { scope: 'turn'; turn: number };

export type ViewScope = Exclude<Scope, { scope: 'uncommitted' }>;
export type ViewState = 'unviewed' | 'viewed' | 'changed';
export interface Viewable { readonly path: string; readonly state: ViewState; readonly proof: string }
export interface WorkspaceViewedAction {
  readonly call: 'workspace_viewed';
  readonly thread: string;
  readonly scope: ViewScope;
  readonly path: string;
  readonly proof: string;
  readonly viewed: boolean;
}

export interface VersionAction { readonly call: 'version' }
export interface Checkpoint { readonly turn: number; readonly commit: string; readonly turnEnd?: number }
export interface WorkspaceChangesAction { readonly call: 'workspace_changes'; readonly thread: string; readonly scope: Scope; readonly turn_end?: number }

const REFUSALS = ['no_worktree', 'unknown_checkpoint', 'records_held', 'expired', 'unavailable'] as const;
type Refusal = typeof REFUSALS[number];
export type WorkspaceChanges =
  | { readonly result: 'ready'; readonly turns: readonly number[]; readonly changes: Changes; readonly checkpoint?: Checkpoint; readonly viewed?: readonly Viewable[]; readonly comments?: readonly ReviewComment[]; readonly commentable?: true }
  | { readonly result: 'refused'; readonly why: Refusal };
export interface VersionOutcome {
  readonly outcome: 'version';
  readonly workspaceChanges: boolean;
  readonly workspaceStart?: true;
  readonly workflowRuns?: true;
  readonly executionReceipts?: true;
}
export interface WorkspaceChangesOutcome { readonly outcome: 'workspace_changes'; readonly result: WorkspaceChanges }

const KINDS = ['added', 'deleted', 'modified', 'renamed'] as const;

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function count(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 0xffff_ffff;
}

function fileFrom(file: unknown): ChangedFile | null {
  if (!record(file)) return null;
  const { path, old_path, kind, additions, deletions, binary, patch } = file;
  const known = KINDS.find((entry) => entry === kind);
  if (typeof path !== 'string' || known === undefined || !count(additions) || !count(deletions) || typeof binary !== 'boolean') return null;
  if (old_path !== undefined && typeof old_path !== 'string') return null;
  if (patch !== undefined && typeof patch !== 'string') return null;
  return {
    path, kind: known, additions, deletions, binary,
    ...(old_path === undefined ? {} : { old_path }),
    ...(patch === undefined ? {} : { patch }),
  };
}

function versionFrom(frame: Readonly<Record<string, unknown>>): VersionOutcome | null {
  const supported = frame.workspace_changes ?? false;
  return typeof frame.version === 'string' && typeof supported === 'boolean'
    ? { outcome: 'version', workspaceChanges: supported,
      ...(frame.workspace_start === true ? { workspaceStart: true } : {}),
      ...(frame.workflow_runs === true ? { workflowRuns: true } : {}),
      ...(frame.execution_receipts === true ? { executionReceipts: true } : {}),
    }
    : null;
}

export function workspaceChangesFrom(frame: Readonly<Record<string, unknown>>): WorkspaceChangesOutcome | VersionOutcome | null {
  if (frame.outcome === 'version') return versionFrom(frame);
  const value = frame.result;
  if (frame.outcome !== 'workspace_changes' || !record(value)) return null;
  if (value.result === 'refused') {
    const why = REFUSALS.find((entry) => entry === value.why);
    return why === undefined ? null : { outcome: 'workspace_changes', result: { result: 'refused', why } };
  }
  return readyFrom(value);
}

function readyFrom(value: Record<string, unknown>): WorkspaceChangesOutcome | null {
  const { turns, changes } = value;
  if (value.result !== 'ready' || !Array.isArray(turns) || !turns.every(count) || !record(changes)) return null;
  const parsed = changesFrom(changes);
  if (parsed === null) return null;
  const marks = parsed.truncated ? [] : viewsFrom(value.viewed, parsed.files);
  const checkpoint = checkpointFrom(value.checkpoint);
  return { outcome: 'workspace_changes', result: { result: 'ready', turns, ...(checkpoint === undefined ? {} : { checkpoint }), changes: parsed, ...(marks.length === 0 ? {} : { viewed: marks }), ...reviewFrom(value, parsed.truncated) } };
}

export function changesFrom(raw: unknown): Changes | null {
  if (!record(raw)) return null;
  const { files, additions, deletions, truncated } = raw;
  if (!Array.isArray(files) || !count(additions) || !count(deletions) || typeof truncated !== 'boolean') return null;
  const parsed = files.map(fileFrom);
  if (!parsed.every((file): file is ChangedFile => file !== null)) return null;
  const snapshot = raw.snapshot;
  return { files: parsed, additions, deletions, truncated,
    ...(typeof snapshot === 'string' && /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(snapshot) ? { snapshot } : {}) };

}

function checkpointFrom(raw: unknown): Checkpoint | undefined {
  if (!record(raw) || !count(raw.turn) || raw.turn === 0 || typeof raw.commit !== 'string' || !/^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(raw.commit)) return undefined;
  const end = raw.turn_end;
  return { turn: raw.turn, commit: raw.commit, ...(typeof end === 'number' && Number.isSafeInteger(end) && end > 0 ? { turnEnd: end } : {}) };
}

function reviewFrom(value: Record<string, unknown>, truncated: boolean): { readonly commentable?: true; readonly comments?: readonly ReviewComment[] } {
  return !truncated && value.commentable === true ? { commentable: true, comments: commentsFrom(value.comments) } : {};
}

function viewsFrom(value: unknown, files: readonly ChangedFile[]): Viewable[] {
  if (!Array.isArray(value)) return [];
  const complete = new Set(files.filter((file) => file.binary !== true && file.patch !== undefined && file.patch !== '').map((file) => file.path));
  const states = ['unviewed', 'viewed', 'changed'] as const;
  const views: Viewable[] = [];
  for (const entry of value as unknown[]) {
    if (!record(entry)) continue;
    const { path, state, proof } = entry;
    const known = states.find((each) => each === state);
    if (typeof path !== 'string' || known === undefined || typeof proof !== 'string' || !/^[A-Za-z0-9_-]{86}$/.test(proof) || !complete.delete(path)) continue;
    views.push({ path, state: known, proof });
  }
  return views;
}
