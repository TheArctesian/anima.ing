/** FAS-014: a pair is a clone when it shares this share of the smaller file and this many fingerprints. */
export const MIN_OVERLAP = 0.3;
export const MIN_SHARED = 20;

export interface ClonePair {
  /** The path that sorts first. */
  a: string;
  b: string;
  shared: number;
  overlap: number;
}

function ownersOf(paths: string[], prints: ReadonlyMap<string, ReadonlySet<number>>): number[][] {
  const owners = new Map<number, number[]>();
  paths.forEach((path, index) => {
    for (const print of prints.get(path) ?? []) {
      const list = owners.get(print);
      if (list) list.push(index);
      else owners.set(print, [index]);
    }
  });
  return [...owners.values()];
}

/** How many fingerprints each pair of path indexes shares, under the key `first * count + second`. */
function sharedCounts(owners: number[][], count: number, touched: boolean[] | undefined): Map<number, number> {
  const sharedBy = new Map<number, number>();
  const isTouched = (index: number): boolean => touched === undefined || touched[index] === true;
  for (const list of owners) {
    if (!list.some(isTouched)) continue;
    for (let first = 0; first < list.length; first++) {
      for (let second = first + 1; second < list.length; second++) {
        const [one, two] = [list[first] ?? 0, list[second] ?? 0];
        if (!isTouched(one) && !isTouched(two)) continue;
        sharedBy.set(one * count + two, (sharedBy.get(one * count + two) ?? 0) + 1);
      }
    }
  }
  return sharedBy;
}

/**
 * Each pair of files that share enough fingerprints, sorted by path. Pure: the result does not depend on the order of the map.
 * With `touching`, only the pairs that hold one of those paths: a pair of two files that did not change is the same at the base.
 */
export function findClonePairs(prints: ReadonlyMap<string, ReadonlySet<number>>, touching?: ReadonlySet<string>): ClonePair[] {
  // A file with fewer fingerprints than MIN_SHARED cannot share MIN_SHARED of them.
  const paths = [...prints.keys()].filter((path) => (prints.get(path)?.size ?? 0) >= MIN_SHARED).sort();
  const touched = touching ? paths.map((path) => touching.has(path)) : undefined;
  const pairs: ClonePair[] = [];
  for (const [key, shared] of sharedCounts(ownersOf(paths, prints), paths.length, touched)) {
    const a = paths[Math.floor(key / paths.length)] ?? "";
    const b = paths[key % paths.length] ?? "";
    const overlap = shared / Math.min(prints.get(a)?.size ?? 0, prints.get(b)?.size ?? 0);
    if (shared >= MIN_SHARED && overlap >= MIN_OVERLAP) pairs.push({ a, b, shared, overlap });
  }
  return pairs.sort((x, y) => (x.a === y.a ? x.b.localeCompare(y.b) : x.a.localeCompare(y.a)));
}
