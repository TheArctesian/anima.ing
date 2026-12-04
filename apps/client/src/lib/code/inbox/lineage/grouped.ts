import { needsYou } from '$lib/agent-threads/state';
import { shownTitle } from '$lib/agent-threads/thread';
import type { InboxParts, InboxRow } from '../inbox';
import type { Forest } from './forest';

type Part = keyof InboxParts;

export interface InboxLineage {
  readonly depth: number;
  readonly parentTitle?: string | undefined;
  readonly waiting: number;
  readonly expanded?: boolean | undefined;
  readonly shelf: 'list' | 'settled' | 'snoozed';
}

function shelf(part: Part): InboxLineage['shelf'] {
  return part === 'settled' || part === 'snoozed' ? part : 'list';
}

function countsAsWaiting(item: InboxRow, forest: Forest): boolean {
  return needsYou(item.state) || (forest.waiting.get(item.row.id) ?? 0) > 0;
}

function rootOrder(a: InboxRow, b: InboxRow, forest: Forest): number {
  const priority = Number(countsAsWaiting(b, forest)) - Number(countsAsWaiting(a, forest));
  return priority || (b.since?.getTime() ?? 0) - (a.since?.getTime() ?? 0);
}

function branch(root: InboxRow, forest: Forest, collapsed: ReadonlySet<string>, parts: ReadonlyMap<string, Part>): readonly InboxRow[] {
  const shown: InboxRow[] = [];
  const stack: { id: string; depth: number }[] = [{ id: root.row.id, depth: 0 }];
  while (stack.length > 0) {
    const step = stack.pop();
    if (step === undefined) continue;
    const { id, depth } = step;
    const item = forest.items.get(id);
    if (item === undefined) continue;
    const children = forest.children.get(id) ?? [];
    if (depth === 0 && children.length === 0) {
      shown.push(item);
      continue;
    }
    const parent = forest.items.get(forest.parents.get(id) ?? '');
    const waiting = forest.waiting.get(id) ?? 0;
    const expanded = children.length === 0 ? undefined : !collapsed.has(id);
    shown.push({ ...item, recedes: item.recedes && waiting === 0, lineage: { depth, parentTitle: parent === undefined ? undefined : shownTitle(parent.row), waiting, expanded, shelf: shelf(parts.get(id) ?? 'active') } });
    if (expanded === true) {
      for (const child of children.toReversed()) stack.push({ id: child, depth: depth + 1 });
    }
  }
  return shown;
}

/** Each branch takes its root’s shelf. A waiting child brings an unpinned root into the active list. */
export function grouped(parts: InboxParts, forest: Forest, collapsed: ReadonlySet<string>): InboxParts {
  if (forest.parents.size === 0) return parts;
  const roots: Record<Part, InboxRow[]> = { pinned: [], active: [], working: [], snoozed: [], settled: [] };
  const locations = new Map<string, Part>();
  for (const key of Object.keys(parts) as Part[]) {
    for (const item of parts[key]) {
      const id = item.row.id;
      locations.set(id, key);
      if (forest.parents.has(id)) continue;
      const raised = key !== 'pinned' && (forest.waiting.get(id) ?? 0) > 0;
      roots[raised ? 'active' : key].push(item);
    }
  }
  roots.active.sort((a, b) => rootOrder(a, b, forest));
  for (const key of Object.keys(roots) as Part[]) roots[key] = roots[key].flatMap((item) => branch(item, forest, collapsed, locations));
  return roots;
}
