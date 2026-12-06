import type { TerminalSize } from '../terminal';
import { terminalIdentifier } from './terminal-id';

export interface ScriptDraft {
  readonly id: string;
  readonly name: string;
  readonly command: string;
}

export interface ProjectScript extends ScriptDraft {
  readonly revision: string;
}

type ScriptAction =
  | { readonly kind: 'list' }
  | { readonly kind: 'save'; readonly draft: ScriptDraft; readonly previous?: string }
  | { readonly kind: 'remove'; readonly id: string; readonly revision: string }
  | { readonly kind: 'prepare'; readonly id: string; readonly revision: string }
  | { readonly kind: 'status'; readonly session: string }
  | ({ readonly kind: 'run'; readonly id: string; readonly revision: string; readonly session: string } & TerminalSize);

export interface ProjectScriptsRequest {
  readonly kind: 'project_scripts';
  readonly thread: string;
  readonly worktree: string;
  readonly action: ScriptAction;
}

export interface ProjectScriptsReply {
  readonly kind: 'project_scripts';
  readonly project: string;
  readonly worktree: string;
  readonly scripts: readonly ProjectScript[];
}

export interface ScriptPreparedReply {
  readonly kind: 'script_prepared';
  readonly session: string;
}

export type ScriptRunStatus =
  | { readonly kind: 'submitted' | 'closed' | 'revoked' | 'unconfirmed' }
  | { readonly kind: 'exited'; readonly code: number };

export interface ScriptStatusReply {
  readonly kind: 'script_status';
  readonly session: string;
  readonly status: ScriptRunStatus;
}

export function scriptFrom(value: unknown): ProjectScript | null {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return null;
  const { id, name, command, revision } = value as Record<string, unknown>;
  if (!terminalIdentifier(id) || !terminalIdentifier(revision) || typeof name !== 'string' || typeof command !== 'string') return null;
  if (name.trim() === '' || name.length > 320 || command.trim() === '' || command.length > 4096) return null;
  return { id, name, command, revision };
}

export function projectScriptsFrom(record: Record<string, unknown>): ProjectScriptsReply | null {
  const { project, worktree, scripts } = record;
  if (typeof project !== 'string' || typeof worktree !== 'string' || project === '' || worktree === '' || !Array.isArray(scripts) || scripts.length > 32) return null;
  const read: ProjectScript[] = [];
  const ids = new Set<string>();
  for (const item of scripts as unknown[]) {
    const script = scriptFrom(item);
    if (script === null || ids.has(script.id)) return null;
    ids.add(script.id);
    read.push(script);
  }
  return { kind: 'project_scripts', project, worktree, scripts: read };
}

export function scriptPreparedFrom(record: Record<string, unknown>): ScriptPreparedReply | null {
  return terminalIdentifier(record.session) ? { kind: 'script_prepared', session: record.session } : null;
}

export function scriptStatusFrom(record: Record<string, unknown>): ScriptStatusReply | null {
  const { session, status } = record;
  if (!terminalIdentifier(session) || status === null || typeof status !== 'object' || Array.isArray(status)) return null;
  const { kind, code } = status as Record<string, unknown>;
  if (kind === 'submitted' || kind === 'closed' || kind === 'revoked' || kind === 'unconfirmed') return { kind: 'script_status', session, status: { kind } };
  if (kind === 'exited' && typeof code === 'number' && Number.isInteger(code) && code >= 0 && code <= 255) {
    return { kind: 'script_status', session, status: { kind, code } };
  }
  return null;
}
