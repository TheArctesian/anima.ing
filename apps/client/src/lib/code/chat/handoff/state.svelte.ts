import { SvelteSet } from 'svelte/reactivity';
import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { ThreadDraft } from '../../draft/thread-draft.svelte';
import { checkHandoff, fitsHandoff, NO_SCOPE, ownsHandoff, UNCONFIRMED, type LocalHandoff } from './local';

export class HandoffState {
  selection = $state.raw<LocalHandoff>();
  readonly #unconfirmed = new SvelteSet<string>();

  constructor(private readonly live: () => LiveThreads | null, private readonly chosen: () => string | null) {}

  offer(selection: LocalHandoff): void {
    if (this.available(selection)) this.selection = selection;
  }

  available(selection = this.selection): boolean {
    return selection !== undefined && this.chosen() === selection.source && ownsHandoff(this.live(), selection);
  }

  problem(): string | undefined {
    if (this.selection !== undefined && this.#unconfirmed.has(this.selection.source)) return UNCONFIRMED;
    return this.available() ? undefined : NO_SCOPE;
  }

  prepare(): ThreadDraft | null {
    const selection = this.selection;
    if (selection === undefined || this.problem() !== undefined || !fitsHandoff(selection.text)) return null;
    this.selection = undefined;
    const verify = async (): Promise<boolean> => this.available(selection) && await checkHandoff(this.live, selection) && this.available(selection);
    return new ThreadDraft(selection.worktree, { selection, verify, uncertain: () => { this.#unconfirmed.add(selection.source); } });
  }
}
