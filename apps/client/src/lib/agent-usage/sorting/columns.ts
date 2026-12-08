import type { SessionRow, UsageSums } from '../api';
import { sourceName } from '../report/words';
import type { ShareRow } from '../view/ShareTable.svelte';
import { repositoryName } from '../view/sessions';
import { totalTokens } from '../view/shape';
import { COUNT_WORDS, NAME_WORDS, type SortColumn, type SortValue } from './sorting';

/** The columns of a table of shares: by program and model, or by device. */
export type ShareColumn = 'name' | 'sessions' | 'prompts' | 'tokens' | 'cost';

/** The columns of the list of sessions. */
export type SessionColumn = 'repository' | 'program' | 'lastUse' | 'prompts' | 'tokens' | 'cost';

function counted<Column extends string>(column: Column, label: string): SortColumn<Column> {
  return { column, label, numeric: true, first: 'descending', words: COUNT_WORDS };
}

function named<Column extends string>(column: Column, label: string): SortColumn<Column> {
  return { column, label, numeric: false, first: 'ascending', words: NAME_WORDS };
}

/** The headings of a table of shares; `head` is the words of its first column. */
export function shareColumns(head: string): readonly SortColumn<ShareColumn>[] {
  return [named('name', head), counted('sessions', 'Sessions'), counted('prompts', 'Prompts'), counted('tokens', 'Tokens'), counted('cost', 'Cost')];
}

export const SESSION_COLUMNS: readonly SortColumn<SessionColumn>[] = [
  named('repository', 'Repository and model'),
  named('program', 'Program and device'),
  { column: 'lastUse', label: 'Last use', numeric: false, first: 'descending', words: ['oldest first', 'newest first'] },
  counted('prompts', 'Prompts'),
  counted('tokens', 'Tokens'),
  counted('cost', 'Cost'),
];

function countValue(sums: UsageSums, column: Exclude<ShareColumn, 'name'>): number | null {
  if (column === 'tokens') return totalTokens(sums);
  if (column === 'cost') return sums.estimatedCostUsd;
  return sums[column];
}

/** What a line of a table of shares sorts by; a device that sends no counts has no number. */
export function shareValue(row: ShareRow, column: ShareColumn): SortValue {
  if (column === 'name') return row.detail === undefined ? row.name : `${row.name} ${row.detail}`;
  return row.sums === null ? null : countValue(row.sums, column);
}

/** What a session sorts by; `host` is left out of a repository's name, as the list shows it. */
export function sessionValue(row: SessionRow, column: SessionColumn, host: string): SortValue {
  switch (column) {
    case 'repository':
      return `${repositoryName(row.repository, host)} ${row.model ?? ''}`;
    case 'program':
      return `${sourceName(row.source)} ${row.device.name}`;
    case 'lastUse':
      return Date.parse(row.lastUseAt);
    case 'prompts':
      return row.prompts;
    case 'tokens':
      return totalTokens({ ...row, sessions: 1 });
    case 'cost':
      return row.estimatedCostUsd;
  }
}
