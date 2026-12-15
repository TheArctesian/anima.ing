import { SvelteMap } from 'svelte/reactivity';
import type { Hub } from '$lib/hub/hub';
import type { ReadDeviceMapQuery } from '$lib/hub/generated/graphql';
import { EditDeviceGroup, ReadDeviceMap } from '../api';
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

  watch(): () => void {
    const refresh = (): void => {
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

  reports(nameOf: (id: string) => string): Placements {
    return Object.fromEntries(this.entries.flatMap(({ deviceId, latitude, longitude, observedAt, accuracy }) => {
      if (observedAt === null || latitude === null || longitude === null || accuracy === null) return [];
      const age = this.now - Date.parse(observedAt);
      if (!(age >= -60_000 && age < 300_000)) return [];
      const fix = placement(nameOf(deviceId).slice(0, 80), latitude, longitude);
      return fix ? [[deviceId, fix] as const] : [];
    }));
  }
}
