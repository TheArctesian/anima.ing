import type { IconName } from '$lib/icons/icons';
import type { DeviceSystem, UsageSums } from '../api';
import type { BatteryBar } from '$lib/metrics/battery/battery';
import { totalTokens } from '../view/shape';
import { COUNT_WORDS, NAME_WORDS, type SortColumn, type SortValue } from './sorting';

/** One line of a table of shares: a program and model, or a device. */
export interface ShareRow {
  readonly key: string;
  readonly name: string;
  /** A second, quieter part of the name: the model. */
  readonly detail?: string;
  /** The state of a device's daemon, in words; `reads` is the working state. */
  readonly state?: { readonly words: string; readonly reads: boolean };
  /** The battery of a device that has one (MET-032). */
  readonly battery?: BatteryBar | null;
  /** The counts; null for a device that sends none. */
  readonly sums: UsageSums | null;
  /** The mark of a program: it stands for the name, and the model is the one line beside it (AU-12). */
  readonly icon?: IconName;
  /** The system of a device, for its logo (UI-015). */
  readonly system?: DeviceSystem;
  /** Stays first and is not sorted: the line of all the lines (AU-14). */
  readonly pinned?: boolean;
  /** The whole name, as the tooltip of a name that the table cuts short. */
  readonly full?: string;
  /** A line that cannot be picked: the use that the hub's filter cannot ask for alone. */
  readonly fixed?: boolean;
}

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
