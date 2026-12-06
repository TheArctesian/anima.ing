import type { ThreadState } from '$lib/agent-threads/state';
import { shownTitle } from '$lib/agent-threads/thread';
import type { Related, RelatedStatus } from '../../details/model';
import type { Forest } from './forest';
import { addUsage, ownUsage, type CountedUsage } from '../../details/meters/thread-usage';

const STATUS: Record<ThreadState, RelatedStatus> = {
  asks: 'waiting',
  may_wait: 'waiting',
  your_turn: 'waiting',
  starting: 'starting',
  working: 'running',
  done: 'done',
  stopped: 'stopped',
  idle: 'idle',
};

function usageBelow(forest: Forest, root: string): CountedUsage {
  let total = ownUsage(forest.run(root));
  const seen = new Set([root]);
  const branch = [...(forest.children.get(root) ?? [])];
  for (const id of branch) {
    if (seen.has(id)) continue;
    seen.add(id);
    total = addUsage(total, ownUsage(forest.run(id)));
    branch.push(...(forest.children.get(id) ?? []));
  }
  return total;
}

export function relatedOf(forest: Forest, thread: string | null): readonly Related[] {
  if (thread === null) return [];
  const children = forest.children.get(thread) ?? [];
  const parent = forest.parents.get(thread);
  const rows: Related[] = [];
  for (const id of parent === undefined ? children : [parent, ...children]) {
    const item = forest.items.get(id);
    if (item === undefined) continue;
    const childKind = forest.run(id)?.delegatedFrom === thread ? 'subagent' : 'side_chat';
    rows.push({
      id, kind: id === parent ? 'parent' : childKind, title: shownTitle(item.row), status: STATUS[item.state],
      ...(id === parent ? {} : { branchUsage: usageBelow(forest, id) }),
    });
  }
  return rows;
}
