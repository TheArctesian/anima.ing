import type { Hub } from '$lib/hub/hub';
import type { CardDevice } from '../../api';
import { AssignSite, AtlasPlaces, CreateAtlasPlace, sitePositions, type Places } from '../api';
import { placement, type Placement, type Placements } from '../placements';

export class SiteLocations {
  records = $state.raw<Places>([]);
  positions = $derived(sitePositions(this.records));
  message = $state('');
  busy = $state(false);
  #hub: Hub;

  constructor(hub: Hub) {
    this.#hub = hub;
  }

  async refresh(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const result = await this.#hub.request(AtlasPlaces, {});
      if (!result.ok) throw new Error();
      this.records = result.value.places;
      this.message = '';
    } catch {
      this.message = 'Could not refresh site locations.';
    } finally {
      this.busy = false;
    }
  }

  async create(point: Placement): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const result = await this.#hub.request(CreateAtlasPlace, {
        input: { ...point, category: 'site', icon: 'pin', radiusM: 100 },
      });
      if (!result.ok) throw new Error();
      this.records = [...this.records, result.value.createPlace];
      this.message = 'Place created. Choose it above and update the site to link its devices.';
    } catch {
      this.message = 'Could not create the place on the hub.';
    } finally {
      this.busy = false;
    }
  }

  async assign(site: string, place: string): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const result = await this.#hub.request(AssignSite, { site, place: place || null });
      if (!result.ok) throw new Error();
      this.records = this.records.map((record) => ({
        ...record, siteIds: [...record.siteIds.filter((id) => id !== site), ...(record.id === place ? [site] : [])],
      }));
      this.message = 'Site updated on the hub.';
    } catch {
      this.message = 'Could not update the site on the hub.';
    } finally {
      this.busy = false;
    }
  }

  inherited(devices: readonly CardDevice[]): Placements {
    const result: Record<string, Placement> = {};
    for (const device of devices) {
      const point = this.positions.get(device.site.id);
      if (point) result[device.id] = point;
    }
    return result;
  }
}

export function followComputer(report: (point: Placement | null, message: string) => void): () => void {
  const geo = navigator.geolocation;
  let active = true;
  let watch: number | undefined;
  let expiry: ReturnType<typeof setTimeout> | undefined;
  const clear = (): void => {
    active = false;
    clearTimeout(expiry);
    if (watch !== undefined) geo.clearWatch(watch);
  };
  const fail = (): void => {
    if (active) report(null, 'Location unavailable. Check system permissions or set a position manually.');
    clear();
  };
  try {
    watch = geo.watchPosition(({ coords }) => {
      if (!active) return;
      const point = placement('This computer', coords.latitude, coords.longitude);
      if (!point) return fail();
      report(point, 'System location within ' + Math.ceil(coords.accuracy) + ' m');
      clearTimeout(expiry);
      expiry = setTimeout(fail, 300_000);
    }, fail, { enableHighAccuracy: true, maximumAge: 30_000, timeout: 25_000 });
  } catch {
    fail();
  }
  return clear;
}
