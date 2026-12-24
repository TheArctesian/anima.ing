import { inventoryChanged } from '$lib/devices/workspace/inventory';
import { checksApi, type DeviceCheck, type HeartbeatPage, type NewHeartbeat } from '$lib/checks/api';
import type { DeviceDetail, StatusChange } from '$lib/devices/api';
import { devicesApi } from '$lib/devices/client';
import { watchLive } from '$lib/devices/live/live';
import { DEFAULT_LOG_FILTER } from '$lib/events/log';
import { LogFeed } from '$lib/events/panel/feed.svelte';
import type { Hub, HubError, HubResult } from '$lib/hub/hub';
import type { CheckFormValues } from '$lib/checks/form/model/values';
import { addBeat, beatOf, type Beat } from '$lib/checks/heartbeats';
import type { MetricRange } from '$lib/metrics/api';
import { sessionsApi } from '$lib/sessions/api';
import type { DeviceId } from './device-id';
import { DeviceMetrics } from './overview/metrics.svelte';
import { Pages } from './pages.svelte';
import { deviceBeats } from '$lib/devices/phone/api';
import { saveCheck } from './save';
import type { DeviceSession } from './sessions/sessions';
import type { TabName } from './tabs/tabs';

export type HistoryBeat = NonNullable<HeartbeatPage>['edges'][number]['node'];

export interface OpenHistory {
  readonly checkId: string;
  readonly pages: Pages<HistoryBeat>;
}

/** Heartbeats per history page (D-10). */
export const HISTORY_PAGE = 100;

const SESSION_PAGE = 50;

/** Heartbeats have no ID; one check records at most one per instant. */
function sameBeat(a: HistoryBeat, b: HistoryBeat): boolean {
  return Date.parse(a.at) === Date.parse(b.at);
}

/** A late beat does not overwrite the row. */
function newer(beat: HistoryBeat, last: HistoryBeat | null | undefined): boolean {
  return last == null || !(Date.parse(beat.at) < Date.parse(last.at));
}

/** The device of the detail page and its hub calls (D-5, D-9, D-10, D-11, D-14). */
export class Detail {
  device = $state.raw<DeviceDetail | null>(null);
  /** The hub has no such device, or the ID is malformed. */
  missing = $state(false);
  error = $state.raw<HubError | null>(null);
  checks = $state.raw<readonly DeviceCheck[] | null>(null);
  checksError = $state.raw<HubError | null>(null);
  liveError = $state.raw<HubError | null>(null);
  history = $state.raw<OpenHistory | null>(null);
  /** `null` until `loadBeats` has them. */
  beats = $state.raw<readonly Beat[] | null>(null);

  readonly id: DeviceId;
  readonly metrics: DeviceMetrics;
  readonly sessionPages: Pages<DeviceSession>;
  readonly feed: LogFeed;
  readonly #hub: Hub;
  readonly #devices;
  readonly #checks;
  readonly #started: TabName[] = [];
  #stopLive: (() => void) | undefined;
  #checksAsked = false;
  #metricsKey = '';
  #stopped = false;

  constructor(hub: Hub, id: DeviceId, now: () => Date) {
    this.#hub = hub;
    this.#devices = devicesApi(hub);
    this.#checks = checksApi(hub);
    this.id = id;
    const connections = sessionsApi(hub);
    this.metrics = new DeviceMetrics(hub, id, now);
    this.sessionPages = new Pages<DeviceSession>((after) => connections.history(id, SESSION_PAGE, after));
    this.feed = new LogFeed(hub, now);
    this.feed.filter = { ...DEFAULT_LOG_FILTER, since: 'all', deviceId: id };
  }

  start(): void {
    this.#stopped = false;
    void this.load();
    this.#stopLive = watchLive(this.#hub, {
      onStatus: (change) => {
        this.#onStatus(change);
      },
      onBeat: (added) => {
        this.#onBeat(added);
      },
      onError: (failure) => {
        this.liveError = failure;
      },
    });
  }

  /** Answers still on their way are dropped (D-11). */
  stop(): void {
    this.#stopped = true;
    this.#stopLive?.();
    this.#stopLive = undefined;
    this.history?.pages.stop();
    this.metrics.stop();
    this.sessionPages.stop();
    this.feed.stop();
  }

  /** D-9: a panel's data loads the first time its tab shows. */
  showTab(tab: TabName): void {
    if (this.#started.includes(tab)) return;
    this.#started.push(tab);
    if (tab === 'overview' || tab === 'checks') void this.loadChecks();
    else if (tab === 'sessions') void this.sessionPages.load();
    else if (tab === 'logs') this.feed.start();
  }

  /** D-5: the Overview's metrics load when it shows and when the range or source changes; leaving it stops the live points. */
  showMetrics(tab: TabName, range: MetricRange): void {
    const source = this.device?.metricsSource ?? null;
    const key = `${range}:${source ?? ''}`;
    if (tab !== 'overview' && tab !== 'storage') {
      if (this.#metricsKey !== '') this.metrics.stop();
      this.#metricsKey = '';
      return;
    }
    if (source === null || key === this.#metricsKey) return;
    this.#metricsKey = key;
    void this.metrics.load(range, source);
  }

  async load(): Promise<void> {
    const result = await this.#devices.get(this.id);
    if (this.#stopped) return;
    this.error = result.ok ? null : result.error;
    if (!result.ok) return;
    this.device = result.value;
    this.missing = result.value === null;
  }

  async loadChecks(): Promise<void> {
    if (this.#checksAsked && this.checksError === null) return;
    this.#checksAsked = true;
    const result = await this.#checks.forDevice(this.id);
    if (this.#stopped) return;
    this.checksError = result.ok ? null : result.error;
    if (result.ok) this.checks = result.value ?? [];
  }

  /** A failure leaves the bar empty; the checks show the hub's error (D-6). */
  async loadBeats(): Promise<void> {
    if (this.beats !== null) return;
    const result = await deviceBeats(this.#hub, this.id);
    if (this.#stopped || !result.ok) return;
    this.beats = result.value;
  }

  setDevice(next: DeviceDetail): void {
    this.device = next;
    inventoryChanged(this.#hub);
  }

  /** The hub deletes the rest of the device (DEV-014, DEV-015). */
  async deleteDevice(onDeleted: () => void): Promise<HubResult<unknown>> {
    const result = await this.#devices.delete(this.id);
    if (result.ok) {
      inventoryChanged(this.#hub);
      onDeleted();
    }
    return result;
  }

  async applyCheck(pending: Promise<HubResult<DeviceCheck>>): Promise<HubResult<unknown>> {
    const result = await pending;
    if (result.ok) this.putCheck(result.value);
    return result;
  }

  pauseCheck(check: DeviceCheck, paused: boolean): Promise<HubResult<unknown>> {
    return this.applyCheck(this.#checks.setPaused(check.id, paused));
  }

  saveCheckValues(check: DeviceCheck | null, values: CheckFormValues): Promise<HubResult<unknown>> {
    return this.applyCheck(saveCheck(this.id, check, values, this.#checks));
  }

  async deleteCheck(check: DeviceCheck): Promise<HubResult<unknown>> {
    const result = await this.#checks.delete(check.id);
    if (result.ok) this.dropCheck(check.id);
    return result;
  }

  putCheck(check: DeviceCheck): void {
    inventoryChanged(this.#hub);
    const known = this.checks ?? [];
    this.checks = known.some((other) => other.id === check.id)
      ? known.map((other) => (other.id === check.id ? check : other))
      : [...known, check];
  }

  dropCheck(id: string): void {
    inventoryChanged(this.#hub);
    this.checks = (this.checks ?? []).filter((check) => check.id !== id);
    if (this.history?.checkId === id) this.closeHistory();
  }

  openHistory(checkId: string): void {
    if (this.history?.checkId === checkId) return;
    this.history?.pages.stop();
    const pages = new Pages<HistoryBeat>((after) => this.#checks.heartbeats(checkId, HISTORY_PAGE, after));
    this.history = { checkId, pages };
    void pages.load();
  }

  closeHistory(): void {
    this.history?.pages.stop();
    this.history = null;
  }

  #onStatus(change: StatusChange): void {
    if (change.deviceId !== this.id || this.device === null) return;
    this.device = { ...this.device, status: change.status };
    void this.#readExpectedOffline();
  }

  /** The hub serves `expectedOfflineUntil` only once the device is silent (MW-005), so a status change reads it again. */
  async #readExpectedOffline(): Promise<void> {
    const result = await this.#devices.expectedOfflineUntil(this.id);
    if (this.#stopped || this.device === null) return;
    if (result.ok) this.device = { ...this.device, expectedOfflineUntil: result.value };
    else this.liveError = result.error;
  }

  #onBeat(added: NewHeartbeat): void {
    if (added.deviceId !== this.id) return;
    if (this.beats !== null) this.beats = addBeat(this.beats, beatOf(added));
    const beat: HistoryBeat = { ...added.heartbeat, message: null };
    if (this.checks !== null) {
      this.checks = this.checks.map((check) =>
        check.id === added.checkId && newer(beat, check.lastHeartbeat) ? { ...check, status: beat.status, lastHeartbeat: beat } : check,
      );
    }
    // A beat older than the top of the history is left out: the list stays newest first.
    const history = this.history?.checkId === added.checkId ? this.history.pages : null;
    if (history !== null && newer(beat, history.items?.[0])) history.prepend(beat, sameBeat);
  }
}
