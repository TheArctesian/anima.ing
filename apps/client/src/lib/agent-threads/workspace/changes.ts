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

export interface VersionAction { readonly call: 'version' }
export interface WorkspaceChangesAction { readonly call: 'workspace_changes'; readonly thread: string; readonly scope: Scope }

const REFUSALS = ['no_worktree', 'unknown_checkpoint', 'records_held', 'expired', 'unavailable'] as const;
type Refusal = typeof REFUSALS[number];
export type WorkspaceChanges =
  | { readonly result: 'ready'; readonly turns: readonly number[]; readonly changes: Changes }
  | { readonly result: 'refused'; readonly why: Refusal };
export interface VersionOutcome { readonly outcome: 'version'; readonly workspaceChanges: boolean }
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
    ? { outcome: 'version', workspaceChanges: supported }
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
  const { files, additions, deletions, truncated } = changes;
  if (!Array.isArray(files) || !count(additions) || !count(deletions) || typeof truncated !== 'boolean') return null;
  const parsed = files.map(fileFrom);
  if (!parsed.every((file): file is ChangedFile => file !== null)) return null;
  return { outcome: 'workspace_changes', result: { result: 'ready', turns, changes: { files: parsed, additions, deletions, truncated } } };
}
