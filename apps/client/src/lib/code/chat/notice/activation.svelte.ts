import { untrack } from 'svelte';
import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { ThreadDraft } from '../../draft/thread-draft.svelte';

export class CodeDrafts {
  current = $state<ThreadDraft | null>(null);
  private parked = $state<ThreadDraft | null>(null);
  readonly available = $derived(this.current ?? this.parked);

  start(fresh: () => ThreadDraft): void {
    this.current = this.parked ?? fresh();
    this.parked = null;
  }

  addProject(fresh: () => ThreadDraft): void {
    if (this.current === null) this.start(fresh);
    this.current?.addProject();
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
    if (id === null || !page.active() || drafts.current?.sent != null || !page.known(id)) return;
    untrack(() => {
      current.notificationThread = null;
      drafts.park();
      void page.open(id);
    });
  });
}
