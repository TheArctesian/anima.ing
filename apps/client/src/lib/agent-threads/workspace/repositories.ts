export interface WorkspaceRepository {
  readonly name: string;
  readonly folder: string;
}

type RepositoryRead =
  | { readonly read: 'list' }
  | { readonly read: 'files'; readonly repository: string; readonly query: string; readonly most: number }
  | { readonly read: 'file'; readonly repository: string; readonly path: string }
  | { readonly read: 'changes'; readonly repository: string };

export type WorkspaceRepositoryAction = { readonly call: 'workspace_repository'; readonly thread: string } & RepositoryRead;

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
