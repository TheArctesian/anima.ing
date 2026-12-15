import { untrack } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import { addBeat, beatOf, latestBeats, type Beat } from '$lib/checks/heartbeats';
import type { Hub, HubError } from '$lib/hub/hub';
import type { ReadingsChange, StatusChange } from '../api';
import { devicesApi } from '../client';
import { appendPage, applyBeat, applyReadings, applyStatus, applyVncEnabled, entersPage, fromPage, type DeviceList } from '../list';
import { DEFAULT_QUERY, listVariables, type ListQuery } from '../query';
import { coalesced } from '../live/coalesce';
import { watchLive } from '../live/live';
import type { DeviceWrite } from '../live/api';
import { changesFilters, changesList } from '../live/writes';
import { LiveCharges } from '$lib/metrics/battery/charges.svelte';
import { LiveMemory } from '$lib/metrics/container/memory.svelte';
import { isHubDevice } from '../actions/actions';
import { browserClock, skeletonGate, type LoadingClock, type SkeletonGate } from '$lib/motion/loading/loading';

/** Changes when a held read may be old: after a write of this client, and after a copy was shown in place of answers (FND-007). */
export function freshness(hub: Hub): string {
  return untrack(() => `${String(hub.writes())} ${String(hub.status.current.copyEnds ?? 0)}`);
}

export class Listing {
  list = $state.raw<DeviceList | null>(null);
  error = $state.raw<HubError | null>(null);
  moreError = $state.raw<HubError | null>(null);
  liveError = $state.raw<HubError | null>(null);
  loadingMore = $state(false);
  skeleton = $state(false);
  readonly beats = new SvelteMap<string, readonly Beat[]>();
  /** The latest charge of each battery of each device (MET-032). */
  readonly charges = new LiveCharges();
  /** The memory in use of the hub's own device (HMD-073). */
  readonly memory = new LiveMemory();
  /** Set while the screen shows the list: a write by any client then reads the list again at once. */
  shown = false;
  /** Counts the writes by any client that can change the tags or the sites. */
  filterWrites = 0;

  readonly #hub: Hub;
  readonly #devices;
  readonly #gate: SkeletonGate;
  readonly #refresh = coalesced(
    () => this.#refreshOnce(),
    () => this.#stopped,
  );
  #stopLive: (() => void) | undefined;
  #stopReopen: (() => void) | undefined;
  #query: ListQuery = DEFAULT_QUERY;
  #loadedKey: string | undefined;
  /** The `freshness` of the hub when the shown page was asked for. */
  #loadedFreshness: string | undefined;
  #generation = 0;
  #stopped = false;

  constructor(hub: Hub, clock: LoadingClock = browserClock) {
    this.#hub = hub;
    this.#devices = devicesApi(hub);
    this.#gate = skeletonGate(clock, (visible) => {
      this.skeleton = visible;
    });
  }

  /** The same hub variables load again only when `freshness` changed, so a view change and a return to the screen are free. */
  load(next: ListQuery): Promise<void> {
    const key = JSON.stringify(listVariables(next));
    this.#query = next;
    if (key === this.#loadedKey && this.#loadedFreshness === freshness(this.#hub)) return Promise.resolve();
    this.#loadedKey = key;
    return this.#loadFirst();
  }

  retry(): Promise<void> {
    return this.#loadFirst();
  }

  async loadMore(): Promise<void> {
    const current = this.list;
    if (current === null || !current.hasNextPage || this.loadingMore) return;
    this.loadingMore = true;
    const mine = this.#generation;
    const result = await this.#devices.list(listVariables(this.#query, current.endCursor));
    if (mine !== this.#generation || this.list === null) {
      this.loadingMore = false;
      return;
    }
    this.loadingMore = false;
    if (result.ok) {
      this.moreError = null;
      this.#show(appendPage(this.list, result.value));
    } else {
      this.moreError = result.error;
    }
  }

  /** Shows device `id` with VNC on, without loading the list again (R-079). */
  enableVnc(id: string): void {
    if (this.list !== null) this.list = applyVncEnabled(this.list, id);
  }

  /** A return to the screen reads the page again behind the held rows: a trust decision (`acceptHostKey`) writes no event. */
  returned(): void {
    this.#loadedFreshness = undefined;
  }

  /** The hub refused the session: nothing of it stays on the screen or here (FND-007). */
  forget(): void {
    this.stop();
    this.list = null;
    this.error = null;
    this.beats.clear();
  }

  /** Once: the list then stays live until `stop`, also while no screen shows it. */
  start(): void {
    if (this.#stopLive !== undefined) return;
    this.#stopped = false;
    this.#subscribe();
    this.#stopReopen = $effect.root(() => {
      let seen = false;
      let dropped = false;
      $effect(() => {
        const connected = this.#hub.status.current.connection === 'connected';
        // A new socket does not carry the old subscriptions, and what changed while it was down was not pushed.
        if (connected && dropped) untrack(() => this.#reopen());
        seen ||= connected;
        dropped = seen && !connected;
      });
    });
  }

  #reopen(): void {
    this.#stopLive?.();
    this.charges.stop();
    this.memory.stop();
    this.liveError = null;
    this.#subscribe();
    if (this.list !== null) void this.#refresh();
  }

  #subscribe(): void {
    this.charges.start(this.#hub);
    this.#watchHubDevice();
    this.#stopLive = watchLive(this.#hub, {
      onStatus: (change) => {
        this.#onStatus(change);
      },
      onReadings: (change) => {
        this.#onReadings(change);
      },
      onWrite: (write) => {
        this.#onWrite(write);
      },
      onBeat: (added) => {
        if (this.list !== null) this.list = applyBeat(this.list, added);
        const known = this.beats.get(added.deviceId);
        if (known === undefined) return;
        const next = addBeat(known, beatOf(added));
        if (next !== known) this.beats.set(added.deviceId, next);
      },
      onError: (failure) => {
        this.liveError = failure;
      },
    });
  }

  stop(): void {
    this.#stopped = true;
    this.#stopReopen?.();
    this.#stopReopen = undefined;
    this.#stopLive?.();
    this.#stopLive = undefined;
    this.charges.stop();
    this.memory.stop();
    this.#gate.stop();
    this.#generation += 1;
    this.#loadedKey = undefined;
    this.loadingMore = false;
  }

  #show(next: DeviceList): void {
    this.list = next;
    for (const device of next.devices) {
      if (!this.beats.has(device.id)) this.beats.set(device.id, latestBeats(device.checks));
    }
    this.#watchHubDevice();
  }

  /** `start` runs in an effect: the list is read untracked, so a new list does not restart the live updates. */
  #watchHubDevice(): void {
    const hubDevice = untrack(() => this.list)?.devices.find(isHubDevice);
    if (hubDevice !== undefined && !this.#stopped) this.memory.watch(this.#hub, hubDevice.id);
  }

  async #loadFirst(): Promise<void> {
    this.#generation += 1;
    const mine = this.#generation;
    this.#loadedFreshness = freshness(this.#hub);
    this.loadingMore = false;
    // The skeleton stands in for a list that is not there; a list on screen stays while the next one loads.
    if (this.list === null) this.#gate.begin();
    const result = await this.#devices.list(listVariables(this.#query));
    if (mine !== this.#generation) return;
    this.#gate.end();
    if (result.ok) {
      this.error = null;
      this.moreError = null;
      this.beats.clear();
      this.#show(fromPage(result.value));
    } else {
      this.error = result.error;
    }
  }

  /** No skeleton: a device entered the filter (DEV-003). */
  async #refreshOnce(): Promise<void> {
    this.#generation += 1;
    const mine = this.#generation;
    this.#loadedFreshness = freshness(this.#hub);
    this.loadingMore = false;
    const result = await this.#devices.list(listVariables(this.#query));
    if (mine !== this.#generation) return;
    this.#gate.end();
    if (result.ok) {
      this.beats.clear();
      this.#show(fromPage(result.value));
    }
  }

  /** A listed device with no metrics source has gained one: the first page loads again (MET-007). */
  #onReadings(change: ReadingsChange): void {
    if (this.list === null) return;
    const listed = this.list.devices.find((device) => device.id === change.deviceId);
    this.list = applyReadings(this.list, change);
    if (listed?.metricsSource === 'NONE') void this.#refresh();
  }

  /** Away from the screen only the count moves: the return reads the page again anyway (`returned`). */
  #onWrite(write: DeviceWrite): void {
    if (changesFilters(write)) this.filterWrites += 1;
    if (this.shown && this.list !== null && changesList(write)) void this.#refresh();
  }

  #onStatus(change: StatusChange): void {
    if (this.list === null) return;
    if (this.list.devices.some((device) => device.id === change.deviceId)) {
      this.list = applyStatus(this.list, change, this.#query);
    } else if (this.#query.statuses.length > 0 || entersPage(this.list, change, this.#query)) {
      void this.#refresh();
    }
  }
}
