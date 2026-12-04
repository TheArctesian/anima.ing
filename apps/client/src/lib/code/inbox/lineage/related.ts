import type { ThreadState } from '$lib/agent-threads/state';
import { shownTitle } from '$lib/agent-threads/thread';
import type { Related, RelatedStatus } from '../../details/model';
import type { Forest } from './forest';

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

export function relatedOf(forest: Forest, thread: string | null): readonly Related[] {
  if (thread === null) return [];
  const children = forest.children.get(thread) ?? [];
  const parent = forest.parents.get(thread);
  const rows: Related[] = [];
  for (const id of parent === undefined ? children : [parent, ...children]) {
    const item = forest.items.get(id);
    if (item !== undefined) rows.push({ id, kind: id === parent ? 'parent' : 'side_chat', title: shownTitle(item.row), status: STATUS[item.state] });
  }
  return rows;
}
