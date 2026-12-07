import type { Scope, WorkspaceViewedAction } from './changes';

export interface WorkspaceRepository {
  readonly name: string;
  readonly folder: string;
}

type RepositoryRead =
  | { readonly read: 'list' }
  | { readonly read: 'status'; readonly repository: string }
  | { readonly read: 'files'; readonly repository: string; readonly query: string; readonly most: number }
  | { readonly read: 'file'; readonly repository: string; readonly path: string }
  | { readonly read: 'changes'; readonly repository: string; readonly scope?: Scope; readonly turn_end?: number }
  | { readonly read: 'search'; readonly repository: string; readonly query: string };

export type WorkspaceRepositoryAction = { readonly call: 'workspace_repository'; readonly thread: string } & RepositoryRead;

export interface WorkspaceRepositoryViewedAction {
  readonly call: 'workspace_repository_viewed';
  readonly repository: string;
  readonly view: Omit<WorkspaceViewedAction, 'call'>;
}

export interface WorkspaceRepositoriesOutcome {
  readonly outcome: 'workspace_repositories';
  readonly repositories: readonly WorkspaceRepository[];
}

export function repositoriesFrom(raw: unknown): WorkspaceRepositoriesOutcome | null {
  if (!Array.isArray(raw)) return null;
  const repositories: WorkspaceRepository[] = [];
  const names = new Set<string>();
  for (const entry of raw as unknown[]) {
    if (typeof entry !== 'object' || entry === null || !('name' in entry) || !('folder' in entry)) return null;
    const { name, folder } = entry;
    if (typeof name !== 'string' || name === '' || names.has(name) || typeof folder !== 'string' || !folder.startsWith('/')) return null;
    names.add(name);
    repositories.push({ name, folder });
  }
  return { outcome: 'workspace_repositories', repositories };
}

export interface WorkspaceSearchHit {
  readonly path: string;
  readonly line: number;
  readonly excerpt: string;
}

export interface WorkspaceSearchOutcome {
  readonly outcome: 'workspace_search';
  readonly hits: readonly WorkspaceSearchHit[];
  readonly limited: boolean;
}

export function workspaceSearchFrom(raw: unknown, limited: unknown): WorkspaceSearchOutcome | null {
  if (!Array.isArray(raw) || raw.length > 40 || typeof limited !== 'boolean') return null;
  const hits: WorkspaceSearchHit[] = [];
  const seen = new Set<string>();
  for (const entry of raw as unknown[]) {
    const hit = searchHitFrom(entry);
    if (hit === null) return null;
    const key = JSON.stringify([hit.path, hit.line]);
    if (seen.has(key)) return null;
    seen.add(key);
    hits.push(hit);
  }
  return { outcome: 'workspace_search', hits, limited };
}

function searchHitFrom(entry: unknown): WorkspaceSearchHit | null {
  if (typeof entry !== 'object' || entry === null || !('path' in entry) || !('line' in entry) || !('excerpt' in entry)) return null;
  const { path, line, excerpt } = entry;
  if (!searchPath(path) || typeof line !== 'number' || !Number.isSafeInteger(line) || line < 1) return null;
  return typeof excerpt !== 'string' || excerpt.length > 244 ? null : { path, line, excerpt };
}

function searchPath(path: unknown): path is string {
  return typeof path === 'string' && path.length <= 4096 && !path.includes('\\')
    && !path.split('/').some((part) => part === '' || part === '.' || part === '..');
}
