import { needsYou } from '$lib/agent-threads/state';
import type { InboxRow } from '../inbox';
import type { InboxView } from '../view.svelte';

function nextNeedsYou(rows: readonly InboxRow[], chosen: string | null): string | null {
  // The first runner list can give all rows the same observation time. Their starts break that tie.
  const started = ({ row }: InboxRow): number => row.started?.getTime() ?? 0;
  const last = (item: InboxRow): number => item.since?.getTime() ?? started(item);
  const ordered = rows.filter((item) => needsYou(item.state))
    .toSorted((left, right) => last(right) - last(left) || started(right) - started(left));
  const selected = ordered.findIndex((item) => item.row.id === chosen);
  const next = (ordered[selected + 1] ?? ordered[0])?.row.id;
  return next === chosen ? null : next ?? null;
}

interface AttentionSelection {
  readonly view: InboxView;
  readonly id: string | null;
  readonly revision: number;
  readonly ready: boolean;
}

export function threadAttention(
  selection: () => AttentionSelection,
  follow: (id: string, from: EventTarget | null) => Promise<void>,
  say: (words: string) => void,
) {
  function next(from: EventTarget | null = null, settled = false): void {
    const current = selection();
    if (!current.ready) return;
    const id = nextNeedsYou(current.view.attentionCandidates(), current.id);
    if (id !== null) void follow(id, from);
    else say(settled ? 'Chat settled. No other Code chat needs your attention.' : 'No other Code chat needs your attention.');
  }

  async function done(from: EventTarget | null = null): Promise<void> {
    const { view, id, ready, revision } = selection();
    if (!ready || id === null || !view.canSettleCompleted(id)) return;
    const problem = await view.settleCompleted(id);
    const current = selection();
    if (!current.ready || current.view !== view || current.id !== id || current.revision !== revision) return;
    if (problem === null) next(from, true);
    else say(problem);
  }

  function commands() {
    const { view, id, ready } = selection();
    return {
      nextNeedsYou: ready ? next : undefined,
      doneNextNeedsYou: ready && view.canSettleCompleted(id) ? () => void done() : undefined,
    };
  }

  function key(kind: string, from: EventTarget | null): boolean {
    if (kind === 'nextNeedsYou') next(from);
    else if (kind === 'doneNextNeedsYou') void done(from);
    else return false;
    return true;
  }

  return { commands, key };
}
