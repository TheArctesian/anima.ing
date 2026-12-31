import { reconcileRows } from '$lib/page/workspace/rows';
import type { AndroidInventory } from '../remote/inventory.svelte';
import type { CopyCalls } from '$lib/model-copies/api';
import type { HubResult } from '$lib/hub/hub';
import type { HostingCalls, Machine } from '../api';
import type { ApplyTarget } from '../compose/api';
import { setupProblem } from '../readiness/observations';
import type { ReadStatus } from '../store.svelte';
import { KeptSort } from '../toolbar/sort.svelte';
import { MACHINE_SORTS, type MachineShow } from './shown';
import { OFFLINE, READING, applicationCount, modelCounts, type Tallies, type Tally } from './tallies';

/**
 * The places where things can run (HSE-016), with the numbers of each (HSE-017): the devices of the hub with SSH on,
 * whose Docker the hub can read. Each machine is read on its own; nothing reads again by itself: the operator asks.
 */
export class MachineStore {
  status = $state<ReadStatus>('idle');
  /** Why the machines did not load, in the hub's words. */
  problem = $state('');
  machines = $state.raw<readonly Machine[]>([]);
  /** HSE-017: the numbers of each machine, by its identifier. */
  tallies = $state.raw<Readonly<Record<string, Tallies>>>({});
  /** When the machines last loaded, in milliseconds since the epoch: the time against which the age of each reading is said. */
  readAt = $state<number | null>(null);
  targets = $state.raw<HubResult<readonly ApplyTarget[]> | null>(null);
  search = $state('');
  show = $state<MachineShow>('all');
  /** HSE-021: kept on this computer; a read leaves it as it is. */
  readonly sort = new KeptSort('anima.hosting.machines.sort', MACHINE_SORTS);

  #generation = 0;

  constructor(
    private readonly calls: Pick<HostingCalls, 'machines' | 'containers' | 'storage' | 'apply'>,
    private readonly copies: Pick<CopyCalls, 'list'>,
    private readonly clock: () => number = Date.now,
    private readonly android?: AndroidInventory,
  ) {}

  /** Reads the machines, then their numbers; an answer to an earlier read is dropped. The last list stays on screen while the next one loads. */
  async load(): Promise<void> {
    const generation = ++this.#generation;
    this.status = 'loading';
    const result = await this.calls.machines(true);
    if (generation !== this.#generation) return;
    if (!result.ok) {
      this.problem = result.error.message;
      this.status = 'failed';
      return;
    }
    this.machines = reconcileRows(this.machines, [...result.value].sort((a, b) => a.name.localeCompare(b.name)), (row) => row.id);
    this.problem = '';
    this.status = 'ready';
    this.readAt = this.clock();
    this.targets = null;
    this.tallies = Object.fromEntries(this.machines.map((machine) => [machine.id, { applications: READING, models: READING, volumes: READING }]));
    await Promise.all([this.#readAndroid(generation), this.#readTargets(generation), this.#readModels(generation), ...this.machines.map((machine) => this.#readMachine(machine, generation))]);
  }

  async #readAndroid(generation: number) {
    if (!this.android) return;
    await this.android.load(this.machines);
    if (generation !== this.#generation) return;
    for (const host of this.android.hosts) {
      this.#set(host.machine.id, { applications: host.status
        ? { kind: 'counted', count: host.apps.length }
        : { kind: 'unknown', reason: 'Check Remote deployments on the phone.' } });
    }
  }

  async #readTargets(generation: number): Promise<void> {
    const result = await this.calls.apply.targets();
    if (generation === this.#generation) this.targets = result;
  }

  async #readModels(generation: number): Promise<void> {
    const result = await this.copies.list();
    if (generation !== this.#generation) return;
    const counts = result.ok ? modelCounts(result.value) : null;
    for (const machine of this.machines) this.#set(machine.id, { models: counts === null ? unknown(result) : { kind: 'counted', count: counts.get(machine.id) ?? 0 } });
  }

  /** The containers and the volumes of one machine, through SSH; a machine that is down is not asked. */
  async #readMachine(machine: Machine, generation: number): Promise<void> {
    if (machine.androidNode && this.android) return;
    const reason = setupProblem(machine.setup);
    if (reason !== null) {
      const blocked = { kind: 'unknown' as const, reason };
      this.#set(machine.id, { applications: blocked, volumes: blocked });
      return;
    }
    if (machine.state === 'DOWN') {
      this.#set(machine.id, { applications: OFFLINE, volumes: OFFLINE });
      return;
    }
    const [containers, storage] = await Promise.all([this.calls.containers(machine.id), this.calls.storage(machine.id)]);
    if (generation !== this.#generation) return;
    this.#set(machine.id, {
      applications: containers.ok ? { kind: 'counted', count: applicationCount(containers.value) } : unknown(containers),
      volumes: storage.ok ? { kind: 'counted', count: storage.value.volumes.length } : unknown(storage),
    });
  }

  #set(id: string, change: Partial<Tallies>): void {
    const now = this.tallies[id];
    if (now !== undefined) this.tallies = { ...this.tallies, [id]: { ...now, ...change } };
  }
}

function unknown(result: HubResult<unknown>): Tally {
  return { kind: 'unknown', reason: result.ok ? '' : result.error.message };
}
