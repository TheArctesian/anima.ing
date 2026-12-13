import { installRows, type Install } from '../installs/installs';
import type { Place, View } from '../list';

/** Keep pending receipts even if an older Hub cannot provide the machine's inventory. */
export function fleetInventory(places: readonly Place[], installs: readonly Install[], view: View): readonly Place[] {
  return places.flatMap((place) => {
    if (place.status !== 'failed') return [place];
    const installing = view === 'applications' && installs.some(({ apply }) => apply.deviceId === place.id && apply.state !== 'done');
    if (place.olderHub && !installing) return [];
    return [{ ...place, containers: [], problem: place.olderHub ? 'Inventory unavailable' : place.problem }];
  });
}

/** A completed receipt cannot establish that the app is still starting when inventory is unavailable. */
export function visibleInstalls(installs: readonly Install[], places: readonly Place[], machine: string) {
  const place = places.find((entry) => entry.id === machine);
  const pending = place?.status === 'ready' ? installs : installs.filter(({ apply }) => apply.state !== 'done');
  return installRows(pending, machine, place?.containers ?? []);
}
