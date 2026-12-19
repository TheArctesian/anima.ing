import { invoke, isTauri } from '@tauri-apps/api/core';
import { isMobile } from '$lib/platform/mobile';
import type { CloudNeeds, CloudPage } from '$lib/catalogue/cloud/places';

/** HOST-061: only the desktop app reads cloud places, with the sign-in of the account that its shell holds. */
export function readsCloudPlaces(): boolean {
  return isTauri() && !isMobile(navigator);
}

/** The offers of the workload `app` for these needs; the shell fixes the workload and the address. */
export function cloudPlaces(needs: CloudNeeds): Promise<CloudPage> {
  return invoke<CloudPage>('cloud_hub_apps', { needs });
}
