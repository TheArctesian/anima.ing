import type { RunRow } from '$lib/agent-threads/live/run';
import type { LiveThread } from '$lib/agent-threads/live/timeline';
import { needsYou } from '$lib/agent-threads/state';
import type { InboxParts, InboxRow } from '../inbox';

export interface Forest {
  readonly items: ReadonlyMap<string, InboxRow>;
  readonly parents: ReadonlyMap<string, string>;
  readonly children: ReadonlyMap<string, readonly string[]>;
  readonly waiting: ReadonlyMap<string, number>;
  readonly run: (id: string) => RunRow | undefined;
}

/** Drop each edge in a cycle. Children of an old, hidden, or missing parent start a new branch. */
function removeCycles(parents: Map<string, string>): void {
  const checked = new Set<string>();
  for (const id of parents.keys()) {
    const path = new Set<string>();
    let at: string | undefined = id;
    while (at !== undefined && !checked.has(at) && !path.has(at)) {
      path.add(at);
      at = parents.get(at);
    }
    if (at !== undefined && path.has(at)) {
      let inCycle = false;
      for (const member of path) {
        inCycle ||= member === at;
        if (inCycle) parents.delete(member);
      }
    }
    for (const member of path) checked.add(member);
  }
}

function waitingBelow(items: ReadonlyMap<string, InboxRow>, parents: ReadonlyMap<string, string>, children: ReadonlyMap<string, readonly string[]>): ReadonlyMap<string, number> {
  const scan = [...items.keys()].filter((id) => !parents.has(id));
  for (const id of scan) scan.push(...(children.get(id) ?? []));
  const counts = new Map<string, number>();
  for (const id of scan.reverse()) {
    const parent = parents.get(id);
    const item = items.get(id);
    if (parent === undefined || item === undefined) continue;
    const count = (counts.get(id) ?? 0) + Number(needsYou(item.state));
    if (count > 0) counts.set(parent, (counts.get(parent) ?? 0) + count);
  }
  return counts;
}

/** Lineage is applied to the rows already admitted to the local Code inbox. */
export function forestOf(parts: InboxParts, live: ReadonlyMap<string, LiveThread> | undefined): Forest {
  const items = new Map(Object.values(parts).flatMap((rows: readonly InboxRow[]) => rows.map((item) => [item.row.id, item] as const)));
  const parents = new Map<string, string>();
  for (const id of items.keys()) {
    const run = live?.get(id)?.row;
    const parent = run?.lineage?.parent ?? run?.delegatedFrom;
    if (parent !== undefined && parent !== id && items.has(parent)) parents.set(id, parent);
  }
  removeCycles(parents);
  const children = new Map<string, string[]>();
  for (const [id, parent] of parents) {
    const siblings = children.get(parent);
    if (siblings === undefined) children.set(parent, [id]);
    else siblings.push(id);
  }
  return { items, parents, children, waiting: waitingBelow(items, parents, children), run: (id) => live?.get(id)?.row };
}

export function ancestorsOf(forest: Forest, thread: string | null): readonly InboxRow[] {
  if (thread === null) return [];
  const result: InboxRow[] = [];
  for (let id = forest.parents.get(thread); id !== undefined; id = forest.parents.get(id)) {
    const item = forest.items.get(id);
    if (item !== undefined) result.push(item);
  }
  return result.reverse();
}
