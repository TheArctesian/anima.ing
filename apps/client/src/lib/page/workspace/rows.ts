/** Reuse unchanged GraphQL rows even when sorting or pagination moves them. */
export function reconcileRows<T>(previous: readonly T[], incoming: readonly T[], key: (row: T) => string): readonly T[] {
  if (previous === incoming || !previous.length) return incoming;
  const known = new Map(previous.map((row) => [key(row), row]));
  const next = incoming.map((row) => {
    const prior = known.get(key(row));
    return prior !== undefined && JSON.stringify(prior) === JSON.stringify(row) ? prior : row;
  });
  return next.length === previous.length && next.every((row, i) => row === previous[i]) ? previous : next;
}
