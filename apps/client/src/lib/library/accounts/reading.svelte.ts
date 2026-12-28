import type { LibraryConnectionInput } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import { connection, connections } from '../imports/api';
import type { ReadingAccount } from './providers';

/** The accounts of the person at book and film services, which the hub reads for Library. */
export class ReadingAccounts {
  /** Null until the hub gave them. */
  list = $state.raw<readonly ReadingAccount[] | null>(null);
  problem = $state<string | null>(null);
  busy = $state(false);
  /** The code to enter at the service, for the account that waits for it. The hub gives it one time. */
  approval = $state.raw<{ readonly id: string; readonly code: string } | null>(null);

  constructor(private readonly hub: Pick<Hub, 'request'>) {}

  async load(): Promise<void> {
    const answer = await this.hub.request(connections, {});
    if (answer.ok) this.list = answer.value.libraryConnections;
    this.problem = answer.ok ? null : answer.error.message;
  }

  /** Connect, refresh or disconnect. The value of `input` can be a private address: it is kept nowhere here. */
  async manage(input: LibraryConnectionInput): Promise<HubResult<unknown>> {
    this.busy = true;
    const answer = await this.hub.request(connection, { input }, 25_000);
    if (answer.ok) {
      const { id, code } = answer.value.manageLibraryConnection;
      if (code != null) this.approval = { id, code };
      else if (this.approval?.id === id) this.approval = null;
      await this.load();
    }
    this.busy = false;
    return answer;
  }
}
