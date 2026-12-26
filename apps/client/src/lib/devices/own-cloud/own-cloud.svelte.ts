import type { HubError } from '$lib/hub/hub';
import type { Account, CloudApi, Server } from './api';
import { isPending } from './offer';

const joined = (servers: readonly Server[]): number => servers.filter((server) => server.state === 'JOINED').length;

/** The person's own cloud accounts and the servers in them, as Devices and Settings > Integrations show them (CVM-030). */
export class OwnCloudState {
  /** Null until the first read. */
  accounts = $state.raw<readonly Account[] | null>(null);
  servers = $state.raw<readonly Server[]>([]);
  problem = $state.raw<HubError | null>(null);
  readonly pending = $derived(this.servers.some(isPending));

  constructor(readonly api: CloudApi) {}

  /** True when a server became a device since the last read. */
  async loadServers(): Promise<boolean> {
    const answer = await this.api.servers();
    if (!answer.ok) {
      this.problem = answer.error;
      return false;
    }
    const more = joined(answer.value) > joined(this.servers) && this.accounts !== null;
    this.servers = answer.value;
    this.problem = null;
    return more;
  }

  async load(): Promise<boolean> {
    const more = await this.loadServers();
    const answer = await this.api.accounts();
    if (answer.ok) this.accounts = answer.value;
    else this.problem = answer.error;
    return more;
  }
}
