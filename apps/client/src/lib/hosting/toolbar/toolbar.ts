import { agoText } from '$lib/sources/health';

/** One pill of a toolbar (HSE-021): a choice of what the list shows, with the number of rows that it holds. */
export interface Pill<T extends string> {
  readonly value: T;
  readonly label: string;
  readonly count: number;
}

/** One choice of the sort of a list (HSE-021). */
export interface Choice<T extends string> {
  readonly value: T;
  readonly label: string;
}

export interface MachineChoice {
  readonly id: string;
  readonly name: string;
}

/** A field where the key `/` is text, not the key that opens the search. */
export function typesText(element: Element | null): boolean {
  if (element === null) return false;
  if (element instanceof HTMLElement && element.isContentEditable) return true;
  return ['INPUT', 'TEXTAREA', 'SELECT'].includes(element.tagName);
}

/** HSE-021: `/` opens the search of the list, unless the operator types in a field or holds a modifier. */
export function opensSearch(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'defaultPrevented'>, focused: Element | null): boolean {
  return event.key === '/' && !event.ctrlKey && !event.metaKey && !event.altKey && !event.defaultPrevented && !typesText(focused);
}

/** The time of the last read of a list in words, against `now`; both in milliseconds since the epoch. */
export function readWords(readAt: number | null, now: number): string {
  if (readAt === null) return 'Not read yet';
  return `Read ${agoText(new Date(readAt).toISOString(), new Date(Math.max(now, readAt)))}`;
}

/** The rows by `key`, the greatest first, and by name where two are equal; a row with no value goes last. */
export function byGreatest<T>(rows: readonly T[], key: (row: T) => number | null, name: (row: T) => string): T[] {
  return rows.toSorted((a, b) => {
    const [x, y] = [key(a), key(b)];
    if (x !== y) return y === null ? -1 : x === null ? 1 : y - x;
    return name(a).localeCompare(name(b));
  });
}

/** True when the words of the search are empty or in one of the texts, with no regard to case. */
export function matches(search: string, ...texts: readonly string[]): boolean {
  const words = search.trim().toLowerCase();
  return words === '' || texts.some((text) => text.toLowerCase().includes(words));
}

/** The sort that the operator chose for a list, as this computer keeps it; the first choice when none is kept. */
export function storedSort<T extends string>(storage: Pick<Storage, 'getItem'> | undefined, key: string, choices: readonly Choice<T>[]): T {
  const first = choices[0]?.value as T;
  try {
    const kept = storage?.getItem(key);
    return choices.find((choice) => choice.value === kept)?.value ?? first;
  } catch {
    return first;
  }
}

export function storeSort(storage: Pick<Storage, 'setItem'> | undefined, key: string, value: string): void {
  try {
    storage?.setItem(key, value);
  } catch {
    // The list keeps the sort for this visit only.
  }
}
