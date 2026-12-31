import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { checksApi } from '$lib/checks/api';
import { agentTermsApi, type AgentTermsApi } from '$lib/code/terms/api';
import { devicesApi } from '$lib/devices/client';
import { keepAwakeCalls } from '$lib/devices/keep-awake/api';
import { machineCheckRead, type ReadMachineCheck } from '$lib/devices/machine-check/api';
import { machineWorkApi, type MachineWorkCalls } from '$lib/devices/work/api';
import { screenSharingCalls } from '$lib/devices/screen-sharing/calls';
import type { Hub, HubResult } from '$lib/hub/hub';
import type { usePage } from '$lib/page/workspace/context';
import { sessionsApi } from '$lib/sessions/api';
import { webInterfacesApi } from '$lib/web-interfaces/api';
import type { Detail } from '../detail.svelte';
import { readDownSince } from '../overview/facts/down-since';
import { settingsCalls, type SettingsCalls } from '../settings/calls';

/** The connection test, the confirmed delete (DEV-014) and the start of a failure. */
export interface DetailCalls {
  readonly settings: SettingsCalls;
  readonly onTest: ReturnType<typeof sessionsApi>['testConnection'];
  readonly onDelete: () => Promise<HubResult<unknown>>;
  readonly work: MachineWorkCalls;
  readonly agentTerms: AgentTermsApi;
  readonly readMachineCheck: ReadMachineCheck;
  readonly downSince: (checkIds: readonly string[]) => ReturnType<typeof readDownSince>;
}

export function detailCalls(hub: Hub, detail: Detail, onDeleted: () => void): DetailCalls {
  const connections = sessionsApi(hub);
  const checks = checksApi(hub);
  const settingsHub = { devices: devicesApi(hub), sessions: connections, webInterfaces: webInterfacesApi(hub), screenSharing: screenSharingCalls(hub), keepAwake: keepAwakeCalls(hub, detail.id) };
  return {
    settings: settingsCalls(detail.id, settingsHub, detail),
    onTest: connections.testConnection,
    onDelete: () => detail.deleteDevice(onDeleted),
    work: machineWorkApi(hub),
    agentTerms: agentTermsApi(hub),
    readMachineCheck: machineCheckRead(hub),
    downSince: (checkIds) => readDownSince(checks.heartbeats, checkIds),
  };
}

/** Drops the page of a deleted device; only a page in view also moves the reader to the list. */
export function leaveDeleted(page: ReturnType<typeof usePage>): void {
  if (page.active) void goto(resolve('/devices'));
  page.discard?.();
}
