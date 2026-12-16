import { NodeDraft } from './selection.svelte';

export class Conversations {
  private readonly drafts = new Map<string, NodeDraft>();

  forThread(device: string, workspace: string, generation: number, thread: string | null): NodeDraft {
    const key = JSON.stringify([device, workspace, generation, thread]);
    const saved = this.drafts.get(key);
    if (saved) return saved;
    const draft = new NodeDraft();
    this.drafts.set(key, draft);
    return draft;
  }
  clear() {
    for (const draft of this.drafts.values()) {
      draft.text = '';
      draft.files.clear();
    }
    this.drafts.clear();
  }
}
