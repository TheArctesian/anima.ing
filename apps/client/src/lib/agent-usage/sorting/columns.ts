import type { UsageSums } from '../api';
import type { ShareRow } from '../view/ShareTable.svelte';
import { totalTokens } from '../view/shape';
import { COUNT_WORDS, NAME_WORDS, type SortColumn, type SortValue } from './sorting';

/** The columns of a table of shares: by model, by device or by repository. */
export type ShareColumn = 'name' | 'sessions' | 'prompts' | 'tokens' | 'cost';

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
