import { SvelteMap } from 'svelte/reactivity';
import type { Hub } from '$lib/hub/hub';
import type { ReadDeviceMapQuery } from '$lib/hub/generated/graphql';
import type { CardDevice } from '../../api';
import { classify, type Category } from './category';
import type { Placement } from '../placements';
import { EditDevicePlacement, EditDeviceGroup, ReadDeviceMap } from '../api';
import { placement, type Placements } from '../placements';
import { editRules, type Rules } from './groups';

export class SharedMap {
  rules = $state.raw<Rules>(new SvelteMap());
  entries = $state.raw<ReadDeviceMapQuery['deviceMap']>([]);
  unavailable = $state(false);
  now = $state(Date.now());
  #revision = 0;
  #writing = false;
  #hub: Hub;

  constructor(hub: Hub) { this.#hub = hub; }

  watch(active: () => boolean = () => true): () => void {
    const refresh = (): void => {
      if (!active()) return;
      this.now = Date.now();
      if (!document.hidden) void this.refresh();
    };
    refresh();
    const timer = window.setInterval(refresh, 15_000);
    window.addEventListener('focus', refresh);
    document.addEventListener('visibilitychange', refresh);
    return () => {
      ++this.#revision;
      window.clearInterval(timer);
      window.removeEventListener('focus', refresh);
      document.removeEventListener('visibilitychange', refresh);
    };
  }

  async refresh(): Promise<void> {
    if (this.#writing) return;
    const revision = ++this.#revision;
    try {
      const result = await this.#hub.request(ReadDeviceMap, {});
      if (revision !== this.#revision) return;
      if (!result.ok) throw new Error();
      this.entries = result.value.deviceMap;
      this.rules = new SvelteMap(this.entries.flatMap(({ deviceId, groupName }) =>
        groupName === null ? [] : [[deviceId, groupName] as const]));
      this.unavailable = false;
    } catch {
      if (revision === this.#revision) {
        this.unavailable = true;
        this.entries = [];
      }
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

  get overrides(): Placements {
    return Object.fromEntries(this.entries.flatMap(({ deviceId, pinName, pinLatitude, pinLongitude }) => {
      if (pinName == null || pinLatitude == null || pinLongitude == null) return [];
      const point = placement(pinName, pinLatitude, pinLongitude);
      return point ? [[deviceId, point] as const] : [];
    }));
  }

  category(device: CardDevice): Category {
    const row = this.entries.find((item) => item.deviceId === device.id);
    return classify(device, row?.source, row?.category);
  }

  async automatic(deviceId: string, automaticLocation: boolean): Promise<boolean> {
    if (this.#writing) return false;
    this.#writing = true;
    ++this.#revision;
    try {
      const result = await this.#hub.request(EditDevicePlacement, { deviceId, input: { automaticLocation } });
      if (!result.ok || !result.value.setDevicePlacement) return false;
      const existing = this.entries.find((row) => row.deviceId === deviceId);
      const remove = !automaticLocation && (existing?.source === 'network' || existing?.source === 'cloud');
      const empty = { latitude: null, longitude: null, accuracy: null, source: null, observedAt: null };
      this.entries = [...this.entries.filter((row) => row.deviceId !== deviceId),
        { deviceId, groupName: null, pinName: null, pinLatitude: null, pinLongitude: null, category: null,
          ...empty, ...existing, ...(remove ? empty : {}), automaticLocation }];
      return true;
    } catch {
      return false;
    } finally {
      this.#writing = false;
    }
  }

  async place(deviceId: string, point: Placement | null, category: string): Promise<boolean> {
    if (this.#writing) return false;
    this.#writing = true;
    ++this.#revision;
    const input = { pinName: point?.name ?? null, pinLatitude: point?.latitude ?? null,
      pinLongitude: point?.longitude ?? null, category: category || null };
    try {
      const result = await this.#hub.request(EditDevicePlacement, { deviceId, input });
      if (!result.ok || !result.value.setDevicePlacement) return false;
      const existing = this.entries.find((row) => row.deviceId === deviceId);
      this.entries = [...this.entries.filter((row) => row.deviceId !== deviceId),
        { deviceId, automaticLocation: true, groupName: null, source: null, observedAt: null, accuracy: null,
          latitude: null, longitude: null, ...existing, ...input }];
      return true;
    } catch {
      return false;
    } finally {
      this.#writing = false;
    }
  }

  reports(nameOf: (id: string) => string): Placements {
    return Object.fromEntries(this.entries.flatMap(({ deviceId, latitude, longitude, observedAt, accuracy, source }) => {
      if (observedAt === null || latitude === null || longitude === null || accuracy === null) return [];
      const age = this.now - Date.parse(observedAt);
      if (!(age >= -60_000 && age < 300_000)) return [];
      const fix = placement(nameOf(deviceId).slice(0, 80), latitude, longitude);
      const approximate = source === 'cloud' || source === 'network' || accuracy > 1000;
      return fix ? [[deviceId, { ...fix, accuracy, approximate }] as const] : [];
    }));
  }
}
