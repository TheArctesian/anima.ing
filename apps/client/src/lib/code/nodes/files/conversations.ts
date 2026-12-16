import { untrack } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import type { Receipt } from '../receipts';
import { NodeDraft } from './selection.svelte';

export class Conversations {
  readonly drafts = new SvelteMap<string, NodeDraft>();

  native(thread: string): NodeDraft {
    return this.getOrCreate(JSON.stringify(['native', thread]));
  }
  forThread(device: string, workspace: string, generation: number, thread: string | null): NodeDraft {
    const key = JSON.stringify([device, workspace, generation, thread]);
    return this.getOrCreate(key);
  }
  private getOrCreate(key: string) {
    const saved = this.drafts.get(key);
    if (saved) return saved;
    const draft = new NodeDraft();
    untrack(() => this.drafts.set(key, draft));
    return draft;
  }
  settle(receipts: Record<string, Receipt>) {
    for (const draft of this.drafts.values()) {
      if (!draft.held) continue;
      const result = receipts[draft.held.request]?.result;
      if (result?.outcome === 'started' || result?.outcome === 'ok') draft.held = null;
    }
  }
  clear() {
    for (const draft of this.drafts.values()) {
      draft.held = null;
      draft.text = '';
      draft.files.clear();
    }
    this.drafts.clear();
  }
}
