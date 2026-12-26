import type { HubSignIn } from '../api';
import type { BotsState } from '../bots.svelte';
import { refusalWords } from '../bots.svelte';

/** The copies of agent sign-ins that the hub keeps (THR-264, K8 Section 14). It holds who and when, never a sign-in. */
export class HubSignIns {
  /** Null until the first read. */
  list = $state.raw<readonly HubSignIn[] | null>(null);
  problem = $state<string | null>(null);

  constructor(private readonly bots: BotsState) {}

  async load(): Promise<void> {
    const read = await this.bots.api.signIns();
    if (read.ok) this.list = read.value;
    this.problem = read.ok ? null : refusalWords(read);
  }
}
