import { untrack } from 'svelte';
import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { HandoffState } from '../handoff/state.svelte';
import type { ThreadDraft } from '../../draft/thread-draft.svelte';

export class CodeDrafts {
  current = $state<ThreadDraft | null>(null);
  private parked = $state<ThreadDraft | null>(null);
  readonly available = $derived([this.current, this.parked].filter((draft) => draft !== null));

  start(fresh: () => ThreadDraft): void {
    this.current = this.parked ?? fresh();
    this.parked = null;
  }

  addProject(fresh: () => ThreadDraft): void {
    if (this.current === null) this.start(fresh);
    this.current?.addProject();
  }

  get canPark(): boolean {
    return this.current === null || (this.parked === null && this.current.sent === null && this.current.handoff === undefined);
  }

  startHandoff(handoff: HandoffState): boolean {
    const prepared = handoff.prepare();
    if (prepared === null) return false;
    this.current = prepared;
    return true;
  }

  park(): void {
    if (this.current !== null) this.parked = this.current;
  }
}

export function followNotification(store: () => ThreadsStore, drafts: CodeDrafts, page: {
  active: () => boolean;
  known: (id: string) => boolean;
  open: (id: string) => Promise<void>;
}): void {
  $effect(() => {
    const current = store();
    current.viewingLocalThread = page.active() && drafts.current === null;
    return () => { current.viewingLocalThread = false; };
  });
  $effect(() => {
    const current = store();
    const id = current.notificationThread;
    if (id === null || !page.active() || !drafts.canPark || !page.known(id)) return;
    untrack(() => {
      current.notificationThread = null;
      drafts.park();
      void page.open(id);
    });
  });
}
