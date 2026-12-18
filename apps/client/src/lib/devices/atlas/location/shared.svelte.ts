import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { Hub } from '$lib/hub/hub';
import { position, type Entry } from './evidence/position';
import type { CardDevice } from '../../api';
import { classify, type Category } from './category';
import type { Placement } from '../placements';
import { ClearDevicePins, EditDevicePlacement, EditDeviceGroup, ReadDeviceMap } from '../api';
import { placement, type Placements } from '../placements';
import { editRules, type Rules } from './groups';

export class SharedMap {
  rules = $state.raw<Rules>(new SvelteMap());
  entries = $state.raw<Entry[]>([]);
  byId = $derived(new SvelteMap(this.entries.map((row) => [row.deviceId, row])));
  loading = $state(true);
  unavailable = $state(false);
  now = $state(Date.now());
  #revision = 0;
  #expiry?: number;
  #watching = false;
  #writing = false;
  #hub: Hub;

  constructor(hub: Hub) { this.#hub = hub; }

  watch(): () => void {
    const refresh = (): void => {
      this.now = Date.now();
      if (!document.hidden) void this.refresh();
    };
    this.#watching = true;
    refresh();
    const timer = window.setInterval(refresh, 15_000);
    window.addEventListener('focus', refresh);
    document.addEventListener('visibilitychange', refresh);
    return () => {
      ++this.#revision;
      this.#watching = false;
      window.clearTimeout(this.#expiry);
      window.clearInterval(timer);
      window.removeEventListener('focus', refresh);
      document.removeEventListener('visibilitychange', refresh);
    };
  }

  #scheduleExpiry(): void {
    window.clearTimeout(this.#expiry);
    const next = this.entries.reduce((deadline, row) => {
      const at = Date.parse(row.expiresAt ?? '');
      return at > this.now ? Math.min(at, deadline) : deadline;
    }, Infinity);
    if (Number.isFinite(next)) this.#expiry = window.setTimeout(() => {
      this.now = Date.now();
      this.#scheduleExpiry();
    }, next - this.now);
  }

  async refresh(): Promise<void> {
    if (this.#writing) return;
    const revision = ++this.#revision;
    try {
      const result = await this.#hub.request(ReadDeviceMap, {});
      if (revision !== this.#revision) return;
      if (!result.ok) throw new Error();
      this.now = Date.now();
      this.entries = result.value.deviceMap;
      if (this.#watching) this.#scheduleExpiry();
      this.rules = new SvelteMap(this.entries.flatMap(({ deviceId, groupName }) =>
        groupName === null ? [] : [[deviceId, groupName] as const]));
      this.unavailable = false;
    } catch {
      if (revision === this.#revision) {
        this.unavailable = true;
        this.entries = [];
        this.rules = new SvelteMap();
      }
    } finally {
      if (revision === this.#revision) this.loading = false;
    }
  }

  async save(ids: string[], name?: string): Promise<boolean> {
    if (this.#writing) return false;
    this.#writing = true;
    ++this.#revision;
    try {
      const result = await this.#hub.request(EditDeviceGroup, { deviceIds: ids, name: name ?? null });
      if (!result.ok || !result.value.setDeviceGroup) return false;
      this.rules = editRules(this.rules, ids, name);
      return true;
    } catch {
      return false;
    } finally {
      this.#writing = false;
    }
  }

  overrides: Placements = $derived(Object.fromEntries(this.entries.flatMap(({ deviceId, pinName, pinLatitude, pinLongitude }) => {
    if (pinName == null || pinLatitude == null || pinLongitude == null) return [];
    const point = placement(pinName, pinLatitude, pinLongitude);
    return point ? [[deviceId, point] as const] : [];
  })));

  category(device: CardDevice): Category {
    const row = this.byId.get(device.id);
    return classify(device, row?.source, row?.category);
  }

  async consent(deviceId: string, input: { automaticLocation: boolean } | { shareLocation: boolean }): Promise<boolean> {
    if (this.#writing || this.loading || this.unavailable) return false;
    this.#writing = true;
    ++this.#revision;
    try {
      const result = await this.#hub.request(EditDevicePlacement, { deviceId, input });
      if (!result.ok || !result.value.setDevicePlacement) return false;
      // Opt-out also withdraws inherited positions on other devices.
      this.entries = this.entries.map((row) => {
        if (row.deviceId !== deviceId && row.inherited && !('shareLocation' in input ? input.shareLocation : input.automaticLocation)) {
          return withoutFix(row);
        }
        if (row.deviceId !== deviceId) return row;
        if ('shareLocation' in input) return { ...row, ...input };
        return { ...withoutFix(row), ...input, shareLocation: false, locationStatus: input.automaticLocation ? 'waiting' : 'disabled' };
      });
      return true;
    } finally {
      this.#writing = false;
      void this.refresh();
    }
  }

  canClear(id: string, now: number): boolean {
    const row = this.byId.get(id);
    return !!row?.pinName && row.locationStatus === 'current' && !!position(row, now, row.pinName);
  }

  async clear(ids: string[]): Promise<boolean> {
    const deviceIds = [...new SvelteSet(ids)];
    const now = Date.now();
    if (this.#writing || !deviceIds.length || !deviceIds.every((id) => this.canClear(id, now))) return false;
    this.#writing = true;
    ++this.#revision;
    try {
      const result = await this.#hub.request(ClearDevicePins, { deviceIds });
      if (!result.ok || !result.value.clearDevicePins) return false;
      this.entries = this.entries.map((row) => deviceIds.includes(row.deviceId)
        ? { ...row, pinName: null, pinLatitude: null, pinLongitude: null } : row);
      return true;
    } finally {
      this.#writing = false;
    }
  }

  async place(deviceId: string, point: Placement | null, category: string): Promise<boolean> {
    if (this.#writing || this.loading || this.unavailable || (!point && this.byId.get(deviceId)?.pinName)) return false;
    this.#writing = true;
    ++this.#revision;
    const input = pinInput(point, category);
    try {
      const result = await this.#hub.request(EditDevicePlacement, { deviceId, input });
      if (!result.ok || !result.value.setDevicePlacement) return false;
      const existing = this.byId.get(deviceId);
      this.entries = [...this.entries.filter((row) => row.deviceId !== deviceId),
        { deviceId, automaticLocation: true, groupName: null, source: null, observedAt: null, accuracy: null,
          latitude: null, longitude: null, locationStatus: 'unavailable', shareLocation: false,
          inherited: false, confidence: 'unknown', expiresAt: null, ...existing, ...input }];
      return true;
    } catch {
      return false;
    } finally {
      this.#writing = false;
    }
  }

  reports(nameOf: (id: string) => string): Placements {
    return Object.fromEntries(this.entries.flatMap((row) => {
      const fix = position(row, this.now, nameOf(row.deviceId));
      return fix ? [[row.deviceId, fix] as const] : [];
    }));
  }
}

function withoutFix(row: Entry): Entry {
  return { ...row, latitude: null, longitude: null, accuracy: null, source: null, observedAt: null,
    expiresAt: null, inherited: false, confidence: 'unknown', locationStatus: 'waiting' };
}

function pinInput(point: Placement | null, category: string) {
  return { pinName: point?.name ?? null, pinLatitude: point?.latitude ?? null,
    pinLongitude: point?.longitude ?? null, category: category || null };
}
