import { reconcile } from './reconcile';
import { untrack } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import { addBeat, beatOf, latestBeats, type Beat } from '$lib/checks/heartbeats';
import type { Hub, HubError } from '$lib/hub/hub';
import type { ReadingsChange, StatusChange } from '../api';
import { devicesApi } from '../client';
import { appendPage, applyExpectedOffline, applyReadings, applyStatus, applyVncEnabled, fromPage, type DeviceList } from '../list';
import { DEFAULT_QUERY, listVariables, type ListQuery } from '../query';
import { coalesced } from '../live/coalesce';
import { watchLive } from '../live/live';
import { LiveCharges } from '$lib/metrics/battery/charges.svelte';
import { LiveMemory } from '$lib/metrics/container/memory.svelte';
import { isHubDevice } from '../actions/actions';
import { browserClock, skeletonGate, type LoadingClock, type SkeletonGate } from '$lib/motion/loading/loading';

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

  readonly #hub: Hub;
  readonly #devices;
  readonly #gate: SkeletonGate;
  readonly #refresh = coalesced(
    () => this.#loadFirst(true, true),
    () => this.#stopped,
  );
  #stopLive: (() => void) | undefined;
  #query: ListQuery = DEFAULT_QUERY;
  #loadedKey: string | undefined;
  #generation = 0;
  #stopped = false;

  constructor(hub: Hub, clock: LoadingClock = browserClock) {
    this.#hub = hub;
    this.#devices = devicesApi(hub);
    this.#gate = skeletonGate(clock, (visible) => {
      this.skeleton = visible;
    });
  }

  /** The same hub variables do not load again, so a view change is free. */
  load(next: ListQuery, version = 0): Promise<void> {
    const key = JSON.stringify([version, listVariables(next)]);
    const sameQuery = JSON.stringify(listVariables(this.#query)) === JSON.stringify(listVariables(next));
    this.#query = next;
    if (key === this.#loadedKey) return Promise.resolve();
    this.#loadedKey = key;
    return this.#loadFirst(sameQuery);
  }

  retry(): Promise<void> {
    return this.#loadFirst(true);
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

  start(): void {
    this.#stopped = false;
    this.charges.start(this.#hub);
    this.#watchHubDevice();
    this.#stopLive = watchLive(this.#hub, {
      onStatus: (change) => {
        this.#onStatus(change);
      },
      onReadings: (change) => {
        this.#onReadings(change);
      },
      onBeat: (added) => {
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

  async #loadFirst(preservePages: boolean, silent = false): Promise<void> {
    const mine = ++this.#generation;
    const before = this.list;
    const query = this.#query;
    this.loadingMore = false;
    if (before === null) this.#gate.begin();

    // A configuration change should not collapse a list expanded with Load more.
    const target = preservePages && before ? before.devices.length : 0;
    let next: DeviceList | null = null;
    do {
      const after: string | null = next?.endCursor ?? null;
      const result = await this.#devices.list(listVariables(query, after));
      if (mine !== this.#generation) return;
      if (!result.ok) {
        this.#gate.end();
        if (!silent) this.error = result.error;
        return;
      }
      next = next === null ? fromPage(result.value) : appendPage(next, result.value);
      if (!next.hasNextPage || !next.endCursor || next.endCursor === after) break;
    } while (next.devices.length < target);

    this.#gate.end();
    this.error = null;
    this.moreError = null;
    this.#show(reconcile(next, this.list, before, this.beats));
  }

  /** A listed device with no metrics source has gained one: the first page loads again (MET-007). */
  #onReadings(change: ReadingsChange): void {
    if (this.list === null) return;
    const listed = this.list.devices.find((device) => device.id === change.deviceId);
    this.list = applyReadings(this.list, change);
    if (listed?.metricsSource === 'NONE') void this.#refresh();
  }

  #onStatus(change: StatusChange): void {
    if (this.list === null) return;
    if (this.list.devices.some((device) => device.id === change.deviceId)) {
      this.list = applyStatus(this.list, change, this.#query);
      void this.#readExpectedOffline(change.deviceId);
    } else if (this.#query.statuses.length > 0) {
      void this.#refresh();
    }
  }

  /** The hub serves `expectedOfflineUntil` only once the device is silent (MW-005), so a status change reads it again. */
  async #readExpectedOffline(id: string): Promise<void> {
    const mine = this.#generation;
    const result = await this.#devices.expectedOfflineUntil(id);
    if (mine !== this.#generation || this.list === null) return;
    if (result.ok) this.list = applyExpectedOffline(this.list, id, result.value);
    else this.liveError = result.error;
  }
}
