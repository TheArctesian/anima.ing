import { runningApps, canStart } from './running';
import { comparable } from '$lib/hosted/this-computer';
import type { Machine } from '../api';
import type { JobInput, remoteApps } from './api';

type Remote = ReturnType<typeof remoteApps>;
type Api = Omit<Remote, 'jobs'> & Partial<Pick<Remote, 'jobs'>>;
type Status = Awaited<ReturnType<Api['command']>>;

export class AndroidHost {
  status = $state.raw<Status>();
  pending = $state('');
  message = $state('');
  get busy() { return this.pending !== ''; }
  fingerprint = $state('');
  #key = '';
  #refreshing = false;
  #revision = 0;

  constructor(readonly machine: Machine, private readonly api: Api) {}

  async connect(key: string, fingerprint: string) {
    this.#key = key;
    this.fingerprint = fingerprint;
    await this.run('status');
  }

  async jobs(action: string, input?: JobInput) {
    if (!this.#key || !this.acceptsJobs) return;
    return this.api.jobs?.(this.#key, action, input);
  }

  async refreshStatus() {
    if (!this.status || this.busy || this.#refreshing || this.message) return;
    const revision = this.#revision;
    this.#refreshing = true;
    try {
      const next = await this.#request('status');
      if (revision === this.#revision) this.status = next;
    } finally {
      this.#refreshing = false;
    }
  }

  async run(action: string) {
    if (this.busy || !this.#key) return;
    this.#revision++;
    this.pending = action;
    this.message = '';
    try {
      const result = await this.#request(action);
      if (action === 'status') {
        this.status = result;
        return;
      }
      // A lost reply does not mean a failed command. Only repeat the read.
      const recipe = action.slice(action.indexOf('-') + 1);
      const starting = !action.startsWith('stop-');
      const confirmed = (state: Status) => state && (recipe === 'alpine'
        ? state.alpineEnabled === starting
        : runningApps(state).includes(recipe) === starting);
      this.status = confirmed(result) ? result : await this.#request('status');
      if (this.status && !confirmed(this.status)) {
        this.message = starting ? 'Start not confirmed. Check the current service before trying again.'
          : 'Stop not confirmed. The device still reports this service running.';
      }
    } finally {
      this.pending = '';
    }
  }

  async #request(action: string) {
    try {
      return await this.api.command(this.#key, action);
    } catch {
      return undefined;
    }
  }

  get acceptsJobs() {
    return this.machine.iosNode ? this.status?.active === 'ios' : !!this.status?.alpineEnabled;
  }

  get canStart() { return canStart(this.status); }

  get apps() {
    if (this.machine.iosNode) return this.acceptsJobs ? [{ id: 'ios', name: 'Foreground jobs', active: true }] : [];
    return (this.status?.installed ?? []).map((id) => ({
      id, name: id === 'valkey' ? 'Valkey' : id === 'caddy' ? 'Caddy' : id, active: runningApps(this.status).includes(id),
    }));
  }

  get rows() {
    const rows = this.apps;
    if (this.status?.alpineEnabled != null) {
      rows.push({ id: 'alpine', name: 'Alpine jobs', active: this.status.alpineEnabled });
    }
    return rows;
  }

  filtered(search: string) {
    const query = search.trim().toLowerCase();
    return this.rows.filter((app) => [app.name, this.machine.name, this.machine.id].some((text) => text.toLowerCase().includes(query)))
      .sort((a, b) => a.name.localeCompare(b.name));
  }

  get attention() {
    return !this.status || this.status.paused;
  }
}

/** Join by the address recorded at enrollment. Display names and short fingerprints are not identities. */
export class AndroidInventory {
  hosts = $state.raw<readonly AndroidHost[]>([]);
  reading = $state(false);
  get changing() { return this.hosts.some((host) => host.busy && host.pending !== 'status'); }

  constructor(private readonly api: Api) {}

  async load(machines: readonly Machine[]) {
    if (this.changing) return;
    const hosts = machines.filter((machine) => (machine.androidNode || machine.iosNode)).map((machine) => new AndroidHost(machine, this.api));
    this.hosts = hosts;
    this.reading = hosts.length > 0;
    if (!this.reading) return;
    try {
      const links = await this.api.devices();
      if (!links.ok || this.hosts !== hosts) return;
      await Promise.all(hosts.map(async (host) => {
        const address = host.machine.linkAddress;
        const matches = links.value.filter((link) => address && comparable(link.address) === comparable(address));
        const owners = hosts.filter((other) => address && comparable(other.machine.linkAddress ?? '') === comparable(address));
        if (owners.length === 1 && matches.length === 1 && matches[0]) await host.connect(matches[0].key, matches[0].fingerprint);
      }));
    } catch {
      // A refused or interrupted link listing leaves every new host unconfirmed.
      return;
    } finally {
      if (this.hosts === hosts) this.reading = false;
    }
  }
}
