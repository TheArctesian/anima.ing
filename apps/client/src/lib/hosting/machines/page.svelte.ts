import type { RouteCalls } from '$lib/application-routes/api';
import { RoutesStore } from '$lib/application-routes/store.svelte';
import type { CatalogueCalls } from '$lib/catalogue/api';
import type { CatalogueMachine } from '$lib/catalogue/runs';
import { CatalogueStore } from '$lib/catalogue/store.svelte';
import type { HubResult } from '$lib/hub/hub';
import type { DeviceMetricsView, MetricRange } from '$lib/metrics/api';
import type { CopyCalls } from '$lib/model-copies/api';
import { CopiesStore } from '$lib/model-copies/store.svelte';
import type { HostingCalls, Machine } from '../api';
import type { ApplyTarget } from '../compose/api';
import type { ToolProbe, VersionReport } from '../readiness/api';
import { setupBlockCode, setupProblem } from '../readiness/observations';
import { VolumeStore } from '../storage/store.svelte';
import { HostingStore, type ReadStatus } from '../store.svelte';
import { metricSpan, metricTiles, type HourTile } from './hour';
import type { TimeWindow } from '$lib/charts/scales';

/** What the page of one machine asks of the hub: the calls of the sections of Hosting, and the metrics of the device page. */
export interface MachinePageCalls {
  readonly android?: import('../remote/inventory.svelte').AndroidInventory;
  readonly hosting: HostingCalls;
  readonly metrics: { series(deviceId: string, range: MetricRange): Promise<HubResult<DeviceMetricsView | null>> };
  readonly copies: CopyCalls;
  readonly routes: RouteCalls;
  readonly catalogue: CatalogueCalls;
  readonly version?: (id: string) => Promise<HubResult<VersionReport>>;
  readonly tools?: (id: string) => Promise<HubResult<ToolProbe | null>>;
}

/** The words when the machine is not among the machines that can host. */
export const NOT_A_MACHINE = 'This device is unavailable in the Hub inventory.';

/**
 * HSE-018: the Hosting page of one machine. The machine comes from the list of Machines; its charts from
 * its selected device metrics range; its applications, models, volumes and routes from the stores of their sections, narrowed to it.
 */
export class MachinePageStore {
  status = $state<ReadStatus>('idle');
  problem = $state('');
  machine = $state.raw<Machine | null>(null);
  /** When the machine last loaded, in milliseconds since the epoch. */
  readAt = $state<number | null>(null);
  targets = $state.raw<HubResult<readonly ApplyTarget[]> | null>(null);
  version = $state.raw<HubResult<VersionReport> | null>(null);
  tools = $state.raw<HubResult<ToolProbe | null> | null>(null);
  dockerSetupProblem = $derived(setupProblem(this.machine?.setup));
  /** HSE-022: the machines of Install here. Before Docker is read, this machine with why, and with the code of an SSH block so that its fit names the setup step (H224). */
  pickerMachines = $derived.by((): readonly CatalogueMachine[] => {
    if (this.applications.places.length > 0 || this.machine === null) return this.applications.places;
    const problem = this.dockerSetupProblem ?? 'Docker inventory is unavailable.';
    return [{ ...this.machine, status: 'failed', problem, problemCode: setupBlockCode(this.machine.setup) ?? undefined, containers: [] }];
  });
  metricsStatus = $state<ReadStatus>('idle');
  metricsProblem = $state('');
  metricsRange = $state<MetricRange>('HOUR');
  tiles = $state.raw<readonly HourTile[]>([]);
  additional = $state.raw<readonly HourTile[]>([]);
  span = $state.raw<TimeWindow>({ start: 0, end: 0 });

  readonly applications: HostingStore;
  readonly volumes: VolumeStore;
  readonly models: CopiesStore;
  readonly routes: RoutesStore;
  /** HSE-022: the picker of Install here. */
  readonly catalogue: CatalogueStore;

  #generation = 0;
  #metricsGeneration = 0;

  constructor(
    readonly id: string,
    private readonly calls: MachinePageCalls,
    hosted: boolean,
    private readonly clock: () => number = Date.now,
  ) {
    const only = () => Promise.resolve({ ok: true as const, value: this.machine === null ? [] : [this.machine] });
    this.applications = new HostingStore(calls.hosting, calls.android);
    this.volumes = new VolumeStore({ ...calls.hosting, machines: only });
    this.models = new CopiesStore({ ...calls.copies, list: () => ofMachine(calls.copies.list(), (copy) => copy.place.id === id) });
    this.routes = new RoutesStore(
      {
        ...calls.routes,
        list: async () => {
          const result = await calls.routes.list();
          return result.ok ? { ok: true, value: { ...result.value, routes: result.value.routes.filter((route) => route.deviceId === id) } } : result;
        },
      },
      hosted,
    );
    this.catalogue = new CatalogueStore(calls.catalogue);
  }

  /** Reads the machine, then its metrics and its sections at the same time. An answer to an earlier read is dropped. */
  async load(): Promise<void> {
    const generation = ++this.#generation;
    this.status = 'loading';
    this.targets = null;
    this.tools = null;
    this.version = null;
    const result = await this.calls.hosting.machines(true);
    if (generation !== this.#generation) return;
    const machine = result.ok ? (result.value.find((each) => each.id === this.id) ?? null) : null;
    if (machine === null) {
      this.problem = result.ok ? NOT_A_MACHINE : result.error.message;
      this.status = 'failed';
      return;
    }
    this.machine = machine;
    this.applications.only = machine;
    this.problem = '';
    this.status = 'ready';
    this.readAt = this.clock();
    if (machine.androidNode) {
      await Promise.all([this.readMetrics(this.metricsRange), this.#readTools(generation), this.calls.android?.load([machine])]);
      return;
    }
    await Promise.all([this.readMetrics(this.metricsRange), this.#readTargets(generation), this.#readTools(generation), this.#readVersion(generation),
      this.models.load(), this.routes.load(), this.readDocker()]);
  }

  async readDocker(): Promise<void> {
    const machine = this.machine;
    if (machine === null || machine.androidNode || setupProblem(machine.setup) !== null) return;
    // Both panels consume one observation from this refresh of the exact machine.
    const observed = this.calls.hosting.containers(machine.id, this.applications.usageVisible);
    await Promise.all([this.applications.load(() => observed), this.volumes.load(() => observed)]);
  }

  async #readTargets(generation: number): Promise<void> {
    const result = await this.calls.hosting.apply.targets();
    if (generation === this.#generation) this.targets = result;
  }

  async #readVersion(generation: number): Promise<void> {
    if (this.calls.version === undefined) return;
    const result = await this.calls.version(this.id);
    if (generation === this.#generation) this.version = result;
  }

  async #readTools(generation: number): Promise<void> {
    if (this.calls.tools === undefined) return;
    const result = await this.calls.tools(this.id);
    if (generation === this.#generation) this.tools = result;
  }

  async readMetrics(range: MetricRange): Promise<void> {
    const machineRead = this.#generation;
    const generation = ++this.#metricsGeneration;
    this.metricsRange = range;
    this.metricsStatus = 'loading';
    const result = await this.calls.metrics.series(this.id, range);
    if (generation !== this.#metricsGeneration || machineRead !== this.#generation) return;
    if (!result.ok) {
      this.metricsProblem = result.error.message;
      this.metricsStatus = 'failed';
      return;
    }
    const { primary, additional } = result.value === null ? { primary: [], additional: [] } : metricTiles(result.value, this.machine?.androidNode);
    this.tiles = primary;
    this.additional = additional;
    this.span = metricSpan([...primary, ...additional], range, this.clock());
    this.metricsProblem = '';
    this.metricsStatus = 'ready';
  }
}

async function ofMachine<T>(read: Promise<HubResult<readonly T[]>>, keep: (each: T) => boolean): Promise<HubResult<readonly T[]>> {
  const result = await read;
  return result.ok ? { ok: true, value: result.value.filter(keep) } : result;
}
