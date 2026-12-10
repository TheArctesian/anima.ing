import type { AgentUsageView, SessionRow, UsageSums } from '../api';
import { repositoryName } from './sessions';
import { lastUseWords, repositoryLines } from './shape';
import type { ShareRow } from './ShareTable.svelte';

// AU-14. Pure: the same view gives the same rows and the same sessions.

/** The three ways that the page splits the use under the chart. */
export type Facet = 'model' | 'device' | 'repository';

export const FACETS: readonly { readonly id: Facet; readonly label: string }[] = [
  { id: 'model', label: 'Model' },
  { id: 'device', label: 'Device' },
  { id: 'repository', label: 'Repository' },
];

/** The key of the first line of the repositories: all of them. */
export const ALL_REPOSITORIES = '*';

/** The key of a model line: the program and the model, whose empty text is no model. */
export function modelKey(row: { readonly source: string | null; readonly model: string | null }): string {
  return `${row.source ?? ''}\n${row.model ?? ''}`;
}

/** The sessions that belong to one line of a table, newest first as the hub sends them. */
export function sessionsOf(facet: Facet, key: string, sessions: readonly SessionRow[]): SessionRow[] {
  switch (facet) {
    case 'model':
      return sessions.filter((session) => modelKey(session) === key);
    case 'device':
      return sessions.filter((session) => session.device.id === key);
    case 'repository':
      if (key === ALL_REPOSITORIES) return [...sessions];
      return sessions.filter((session) => (session.repository ?? '') === key);
  }
}

/**
 * The lines of the repositories: "All repositories" first and fixed, then each repository with its last use, then the
 * use that has no repository, which the hub's filter cannot ask for alone (AIS-020).
 */
export function repositoryRows(view: Pick<AgentUsageView, 'repositories' | 'newest' | 'everything'>, days: number, today: string, host: string): ShareRow[] {
  const sums = new Map<string | null, UsageSums>(view.repositories.map((row) => [row.repository, row]));
  const lines = repositoryLines(view).map((line): ShareRow => ({
    key: line.repository ?? '',
    name: repositoryName(line.repository, host),
    ...(line.repository === null ? {} : { full: line.repository }),
    detail: lastUseWords(line.lastDay, today),
    sums: sums.get(line.repository) ?? null,
    ...(line.repository === null ? { fixed: true } : {}),
  }));
  return [{ key: ALL_REPOSITORIES, name: 'All repositories', detail: `${String(days)} days`, sums: view.everything, pinned: true }, ...lines];
}
