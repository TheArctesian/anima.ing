import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { devicesApi } from '$lib/devices/client';
import { keepAwakeCalls } from '$lib/devices/keep-awake/api';
import { screenSharingCalls } from '$lib/devices/screen-sharing/calls';
import type { Hub, HubResult } from '$lib/hub/hub';
import type { usePage } from '$lib/page/workspace/context';
import { sessionsApi } from '$lib/sessions/api';
import { webInterfacesApi } from '$lib/web-interfaces/api';
import type { Detail } from '../detail.svelte';
import { settingsCalls, type SettingsCalls } from '../settings/calls';

/** The connection test and the confirmed delete (DEV-014). */
export interface DetailCalls {
  readonly settings: SettingsCalls;
  readonly onTest: ReturnType<typeof sessionsApi>['testConnection'];
  readonly onDelete: () => Promise<HubResult<unknown>>;
}

export function detailCalls(hub: Hub, detail: Detail, onDeleted: () => void): DetailCalls {
  const connections = sessionsApi(hub);
  const settingsHub = { devices: devicesApi(hub), sessions: connections, webInterfaces: webInterfacesApi(hub), screenSharing: screenSharingCalls(hub), keepAwake: keepAwakeCalls(hub, detail.id) };
  return {
    settings: settingsCalls(detail.id, settingsHub, detail),
    onTest: connections.testConnection,
    onDelete: () => detail.deleteDevice(onDeleted),
  };
}

/** Drops the page of a deleted device; only a page in view also moves the reader to the list. */
export function leaveDeleted(page: ReturnType<typeof usePage>): void {
  if (page.active) void goto(resolve('/devices'));
  page.discard?.();
}
