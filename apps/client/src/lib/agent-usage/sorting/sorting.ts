/** Which way a column sorts. */
export type SortWay = 'ascending' | 'descending';

/** The column that a table sorts by, and its way; null on a table is the order the page gives (AU-13). */
export interface SortOrder<Column extends string> {
  readonly column: Column;
  readonly way: SortWay;
}

/** A value to sort a row by; null stands last in either way. */
export type SortValue = number | string | null;

/** A heading that sorts: its words, the way it starts in, and the words of each way. */
export interface SortColumn<Column extends string> {
  readonly column: Column;
  readonly label: string;
  /** A number column stands at the end of its cell. */
  readonly numeric: boolean;
  /** A name starts from A, a count from the largest. */
  readonly first: SortWay;
  /** The words of the ascending and the descending way, as "smallest first". */
  readonly words: readonly [string, string];
}

/** The words of the two ways of a count, and of a name. */
export const COUNT_WORDS = ['smallest first', 'largest first'] as const;
export const NAME_WORDS = ['A to Z', 'Z to A'] as const;

const names = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });

/** The order after a click on a heading: the same column turns its way; a different one starts in its first way. */
export function nextOrder<Column extends string>(order: SortOrder<Column> | null, column: SortColumn<Column>): SortOrder<Column> {
  if (order?.column === column.column) return { column: column.column, way: order.way === 'ascending' ? 'descending' : 'ascending' };
  return { column: column.column, way: column.first };
}

function compare(one: number | string, other: number | string): number {
  return typeof one === 'number' && typeof other === 'number' ? one - other : names.compare(String(one), String(other));
}

/** The rows in the order; a row with no value stands last, and equal rows keep the order of the page. */
export function sortRows<Row, Column extends string>(
  rows: readonly Row[],
  order: SortOrder<Column> | null,
  valueOf: (row: Row, column: Column) => SortValue,
): readonly Row[] {
  if (order === null) return rows;
  const sign = order.way === 'ascending' ? 1 : -1;
  return rows.toSorted((first, second) => {
    const one = valueOf(first, order.column);
    const other = valueOf(second, order.column);
    if (one === null || other === null) return (one === null ? 1 : 0) - (other === null ? 1 : 0);
    return sign * compare(one, other);
  });
}

/** The value of `aria-sort` for a heading: only the heading that the table sorts by has one. */
export function ariaSort<Column extends string>(order: SortOrder<Column> | null, column: Column): SortWay | undefined {
  return order?.column === column ? order.way : undefined;
}

/** The order in words, as "by Cost, largest first"; null when the table has the order of the page. */
export function orderWords<Column extends string>(columns: readonly SortColumn<Column>[], order: SortOrder<Column> | null): string | null {
  const column = order === null ? undefined : columns.find((each) => each.column === order.column);
  if (order === null || column === undefined) return null;
  return `by ${column.label}, ${column.words[order.way === 'ascending' ? 0 : 1]}`;
}
