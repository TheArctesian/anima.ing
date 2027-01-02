import type { HubError } from '$lib/hub/hub';
import type { Account, CloudApi, Server } from './api';
import { isPending } from './offer';

const joined = (servers: readonly Server[]): number => servers.filter((server) => server.state === 'JOINED').length;

/** The person's own cloud accounts and the servers in them, as Devices and Settings > Integrations show them (CVM-030). */
export class OwnCloudState {
  /** Null until the first read. */
  accounts = $state.raw<readonly Account[] | null>(null);
  servers = $state.raw<readonly Server[]>([]);
  #accountsProblem = $state.raw<HubError | null>(null);
  #serversProblem = $state.raw<HubError | null>(null);
  /** The two are read apart, so a good read of the servers does not hide that the accounts are missing. */
  readonly problem = $derived(this.#accountsProblem ?? this.#serversProblem);
  readonly pending = $derived(this.servers.some(isPending));
  /** The servers of the first read are not news. */
  #read = false;

  constructor(readonly api: CloudApi) {}

  /** True when a server became a device since the last read. */
  async loadServers(): Promise<boolean> {
    const answer = await this.api.servers();
    this.#serversProblem = answer.ok ? null : answer.error;
    if (!answer.ok) return false;
    const more = this.#read && joined(answer.value) > joined(this.servers);
    this.#read = true;
    this.servers = answer.value;
    return more;
  }

  async loadAccounts(): Promise<void> {
    const answer = await this.api.accounts();
    if (answer.ok) this.accounts = answer.value;
    this.#accountsProblem = answer.ok ? null : answer.error;
  }

  async load(): Promise<boolean> {
    const more = await this.loadServers();
    await this.loadAccounts();
    return more;
  }
}
