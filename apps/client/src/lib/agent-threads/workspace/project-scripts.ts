import type { TerminalSize } from './terminal';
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

function scriptFrom(value: unknown): ProjectScript | null {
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
