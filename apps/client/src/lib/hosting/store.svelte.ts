import { SvelteMap } from 'svelte/reactivity';
import type { AdoptedAttempt } from './adopted/attempt.svelte';
import type { AndroidInventory } from './remote/inventory.svelte';
import type { ContainerActionCalls } from '$lib/containers/action/api';
import type { ContainerCalls, ImageUpdate } from '$lib/containers/api';
import type { UpdateMark } from '$lib/containers/rows';
import { ContainersStore } from '$lib/containers/store.svelte';
import type { HostingCalls, Machine } from './api';
import { ended, type ApplyStatus } from './compose/api';
import { matchesApply } from './compose/deployment/receipt';
import type { Install } from './installs/installs';
import { APPLICATION_SORTS, type Place, type Show, type View } from './list';
import { refusalCode } from './readiness/observations';
import { CatalogueUpdates } from './catalogue-updates/updates.svelte';
import { ignored, restored } from './skips/skips';
import { KeptSort } from './toolbar/sort.svelte';

export type ReadStatus = 'idle' | 'loading' | 'ready' | 'failed';

/** HSE-002: each machine is read on its own, so one that does not answer holds no other back; nothing reads again unless the operator asks. */
export class HostingStore {
  status = $state<ReadStatus>('idle');
  problem = $state('');
  olderHub = $state(false);
  places = $state.raw<readonly Place[]>([]);

  search = $state('');
  machine = $state('');
  show = $state<Show>('all');
  /** HOST-034: the applications, or each container of each machine. */
  view = $state<View>('applications');
  open = $state.raw<readonly string[]>([]);
  /** In-memory retries survive switching inspectors and full detail. */
  readonly adoptedAttempts = new SvelteMap<string, AdoptedAttempt>();
  usageVisible = $state(false);
  usageReading = $state(false);
  /** HSE-021: the sort of the rows of each machine, kept on this computer; a read leaves it as it is. */
  readonly sort = new KeptSort('anima.hosting.applications.sort', APPLICATION_SORTS);
  /** When the machines last loaded, in milliseconds since the epoch (HSE-021). */
  readAt = $state<number | null>(null);

  /** HSE-008: the one machine of a device page; the list then reads no other machine. Null on the page Hosting. */
  only = $state.raw<Machine | null>(null);

  /** HOST-001 and HOST-017: the container whose log or details are open below the list, and the store that reads them. */
  pane = $state.raw<{ readonly machineId: string; readonly containerId: string; readonly name: string; readonly store: ContainersStore } | null>(null);

  /** HOST-021: idle until the operator asks; the hub then asks public registries for each machine. */
  updatesStatus = $state<ReadStatus>('idle');
  updatesProblem = $state('');

  /** HSE-025: the installs started from this client, each a row of its machine until the machine reports it. */
  installs = $state.raw<readonly Install[]>([]);
  /** HSE-025: the step lines of each install whose log the operator opened, by apply ID. */
  logs = $state.raw<Readonly<Record<string, string>>>({});

  #generation = 0;
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the timers of the installs are not shown, so they need no reactivity
  readonly #followers = new Map<string, ReturnType<typeof setTimeout>>();

  /** Tasks H317 and H320: what the catalogue offers each application installed from it, read when the containers answer. */
  readonly catalogue: CatalogueUpdates;

  constructor(private readonly calls: HostingCalls, readonly android?: AndroidInventory) {
    this.catalogue = new CatalogueUpdates(calls.catalogueUpdates);
  }

  get actions(): ContainerActionCalls {
    return this.calls.actions;
  }

  get apply(): HostingCalls['apply'] {
    return this.calls.apply;
  }

  get removal(): HostingCalls['removal'] {
    return this.calls.removal;
  }

  get history(): HostingCalls['history'] {
    return this.calls.history;
  }

  get source(): HostingCalls['source'] {
    return this.calls.source;
  }

  get configuration(): HostingCalls['configuration'] {
    return this.calls.configuration;
  }

  get adopted(): HostingCalls['adopted'] {
    return this.calls.adopted;
  }

  /** HSE-026: the volumes of one machine, read again for each removal, so the dialog names the volumes of now. */
  storage(machineId: string): ReturnType<HostingCalls['storage']> {
    return this.calls.storage(machineId);
  }

  networks(machineId: string): ReturnType<ContainerCalls['networks']> {
    return this.calls.machine(machineId).networks();
  }

  applied(id: string): void {
    if (this.places.some((place) => place.id === id)) void this.refreshMachine(id);
  }

  /** HSE-025: follows a queued install until it ends; when it is done, the machine is read again so that its row appears. */
  follow(apply: ApplyStatus, name: string): void {
    this.installs = [...this.installs.filter((each) => each.apply.id !== apply.id), { apply, name }];
    this.#followLater(apply);
  }

  /** Opens or closes the step lines of an install; each opening reads them again. */
  async toggleLog(applyId: string): Promise<void> {
    if (applyId in this.logs) {
      this.logs = Object.fromEntries(Object.entries(this.logs).filter(([id]) => id !== applyId));
      return;
    }
    const answer = await this.calls.apply.log(applyId);
    this.logs = { ...this.logs, [applyId]: answer.ok ? answer.value : answer.error.message };
  }

  /** Removes the row of a failed install. */
  dismiss(applyId: string): void {
    clearTimeout(this.#followers.get(applyId));
    this.#followers.delete(applyId);
    this.installs = this.installs.filter((each) => each.apply.id !== applyId);
  }

  /** Stops reading the installs, when the list closes. */
  stopFollowing(): void {
    for (const timer of this.#followers.values()) clearTimeout(timer);
    this.#followers.clear();
  }

  #followLater(apply: ApplyStatus): void {
    clearTimeout(this.#followers.get(apply.id));
    if (ended(apply)) {
      this.#followers.delete(apply.id);
      if (apply.state === 'done') this.applied(apply.deviceId);
      return;
    }
    this.#followers.set(apply.id, setTimeout(() => void this.#readInstall(apply.id), 2500));
  }

  /** HSE-025: the installs of the machine that the hub holds, so that a reload or a second client shows them too. */
  async #readInstalls(machineId: string, generation: number): Promise<void> {
    const answer = await this.calls.apply.applies(machineId);
    if (!answer.ok || generation !== this.#generation) return;
    const known = this.installs.map((each) => each.apply.id);
    const found = answer.value.filter((apply) => apply.state !== 'done' && !known.includes(apply.id));
    if (found.length === 0) return;
    this.installs = [...this.installs, ...found.map((apply) => ({ apply, name: `Install ${apply.applicationId.slice(0, 8)}` }))];
    for (const apply of found) this.#followLater(apply);
  }

  async #readInstall(applyId: string): Promise<void> {
    const answer = await this.calls.apply.status(applyId);
    const install = this.installs.find((each) => each.apply.id === applyId);
    if (install === undefined || !this.#followers.has(applyId)) return;
    const apply = answer.ok && answer.value !== null && matchesApply(answer.value, applyId, install.apply)
      ? answer.value
      : install.apply;
    this.installs = this.installs.map((each) => (each.apply.id === applyId ? { ...each, apply } : each));
    this.#followLater(apply);
  }

  async refreshMachine(id: string): Promise<Awaited<ReturnType<HostingCalls['containers']>> | null> {
    return this.#readContainers(id, this.#generation);
  }

  /** Reads the machines, then the containers of each at the same time. An answer to an earlier read is dropped. */
  async load(readContainers: HostingCalls['containers'] = (id, includeUsage) => this.calls.containers(id, includeUsage)): Promise<void> {
    const generation = ++this.#generation;
    this.status = 'loading';
    this.updatesStatus = 'idle';
    const machines = this.only === null ? await (this.android ? this.calls.machines(false, true) : this.calls.machines()) : { ok: true as const, value: [this.only] };
    if (generation !== this.#generation) return;
    this.olderHub = !machines.ok && machines.error.code === 'unserved';
    if (!machines.ok) {
      this.problem = machines.error.message;
      this.status = 'failed';
      return;
    }
    this.problem = '';
    this.status = 'ready';
    this.readAt = Date.now();
    const mobile = this.android?.load(machines.value);
    const docker = machines.value.filter((machine) => !machine.androidNode);
    this.places = docker.map((machine) => ({ ...machine, status: 'loading', problem: '', containers: [], updates: [] }));
    if (this.machine !== '' && !machines.value.some((machine) => machine.id === this.machine)) this.machine = '';
    await Promise.all([mobile, ...docker.map((machine) => this.#readContainers(machine.id, generation, readContainers))]);
  }

  /** HOST-021: asks the hub for newer images on each machine that answered. Anima updates nothing. */
  async checkUpdates(): Promise<void> {
    if (this.updatesStatus === 'loading') return;
    const generation = this.#generation;
    const selected = this.machine;
    this.updatesStatus = 'loading';
    const ready = this.places.filter((place) => place.status === 'ready' && (selected === '' || place.id === selected));
    const answers = await Promise.all(ready.map(async (place) => ({ id: place.id, result: await this.calls.updates(place.id) })));
    if (generation !== this.#generation) return;
    // An old answer beside a failure would read as the answer of this try, so a machine that failed loses its marks.
    for (const { id, result } of answers) this.#change(id, { updates: result.ok ? result.value : [] });
    const failed = answers.find(({ result }) => !result.ok)?.result;
    this.updatesProblem = failed !== undefined && !failed.ok ? failed.error.message : '';
    this.updatesStatus = failed === undefined ? 'ready' : 'failed';
  }

  /** HOST-056: whether the hub of this client takes the skip of an update. */
  get canIgnore(): boolean {
    return this.calls.skips !== undefined;
  }

  /** HOST-056: ignore one newer image until the registry gives another; the problem, or '' when the hub took it. */
  async ignoreUpdate(machineId: string, mark: UpdateMark): Promise<string> {
    const digest = mark.digest;
    if (this.calls.skips === undefined || digest === null) return '';
    const result = await this.calls.skips.skip(machineId, mark.image, digest);
    if (!result.ok) return result.error.message;
    this.#answers(machineId, (updates) => ignored(updates, mark.image, digest));
    return '';
  }

  /** HOST-056: list the ignored newer image again. */
  async restoreUpdate(machineId: string, mark: UpdateMark): Promise<string> {
    if (this.calls.skips === undefined) return '';
    const result = await this.calls.skips.unskip(machineId, mark.image);
    if (!result.ok) return result.error.message;
    this.#answers(machineId, (updates) => restored(updates, mark.image));
    return '';
  }

  #answers(id: string, change: (updates: readonly ImageUpdate[]) => readonly ImageUpdate[]): void {
    const place = this.places.find((candidate) => candidate.id === id);
    if (place !== undefined) this.#change(id, { updates: change(place.updates) });
  }

  async toggleUsage(readInventory: () => Promise<void>): Promise<void> {
    if (this.usageVisible) {
      this.usageVisible = false;
      return;
    }
    if (this.usageReading) return;
    this.usageVisible = true;
    this.usageReading = true;
    try {
      await readInventory();
    } finally {
      this.usageReading = false;
    }
  }

  toggle(key: string): void {
    this.open = this.open.includes(key) ? this.open.filter((each) => each !== key) : [...this.open, key];
  }

  async openLog(machineId: string, containerId: string, name: string): Promise<void> {
    await this.#open(machineId, containerId, name).select(containerId);
  }

  async openDetail(machineId: string, containerId: string, name: string): Promise<void> {
    await this.#open(machineId, containerId, name).inspect(containerId);
  }

  #open(machineId: string, containerId: string, name: string): ContainersStore {
    const same = this.pane !== null && this.pane.machineId === machineId;
    const store = same && this.pane !== null ? this.pane.store : new ContainersStore(this.calls.machine(machineId));
    if (!same) this.pane?.store.close();
    this.pane = { machineId, containerId, name, store };
    return store;
  }

  async #readContainers(id: string, generation: number, readContainers: HostingCalls['containers'] = (device, includeUsage) => this.calls.containers(device, includeUsage)): Promise<Awaited<ReturnType<HostingCalls['containers']>> | null> {
    const result = await readContainers(id, this.usageVisible);
    if (generation !== this.#generation) return null;
    this.#change(id, result.ok ? { status: 'ready', containers: result.value, problem: '', olderHub: false } : {
      status: 'failed', problem: result.error.message, problemCode: refusalCode(result.error), olderHub: result.error.code === 'unserved',
    });
    if (result.ok) await Promise.all([this.#readInstalls(id, generation), this.catalogue.read(id)]);
    if (generation !== this.#generation) return null;
    const pane = this.pane;
    if (pane !== null && pane.machineId === id && (!result.ok || !result.value.some((container) => container.id === pane.containerId))) {
      pane.store.close();
      this.pane = null;
    }
    return result;
  }

  #change(id: string, change: Partial<Place>): void {
    this.places = this.places.map((place) => (place.id === id ? { ...place, ...change } : place));
  }
}
