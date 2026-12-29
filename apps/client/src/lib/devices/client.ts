import type {
  ClearRdpCredentialMutation,
  ClearVncCredentialMutation,
  CreateDeviceInput,
  DevicesOnOlderHubQuery,
  DevicesQueryVariables,
  SshCredentialInput,
  UpdateDeviceInput,
} from '$lib/hub/generated/graphql';
import { needsNewerHub, type Hub, type HubResult, type Sink } from '$lib/hub/hub';
import {
  CardReadingsAdded,
  CreateSite,
  DeleteDevice,
  Devices,
  DevicesOnOlderHub,
  DeviceStatusChanged,
  Sites,
  Tags,
  type DeviceDetail,
  type DevicePage,
  type Site,
  type ReadingsChange,
  type StatusChange,
} from './api';
import { CreateDevice, CreateDeviceOnOlderHub, Device, DeviceOnOlderHub, UpdateDevice, UpdateDeviceOnOlderHub } from './detail/api';
import { ClearRdpCredential, ClearSshCredential, ClearVncCredential, SetSshCredential, type StoredCredential } from './credentials/api';
import { readHosts } from './address/api';
import { readExpectedOffline } from './status/api';
import { ScreenSharingSetupOf, SetUpScreenSharing, type ScreenSharingSetup } from './screen-sharing/api';

/** The hub refuses a subnet that overlaps another site's (VPN-001). */
async function createSite(hub: Hub, name: string, subnet: string): Promise<HubResult<Site>> {
  const result = await hub.request(CreateSite, { name, subnet });
  return result.ok ? { ok: true, value: result.value.createSite } : result;
}

/** RDP and VNC secrets are set through the sessions client. */
function credentialCalls(hub: Hub) {
  return {
    setSshCredential: async (deviceId: string, credential: SshCredentialInput): Promise<HubResult<StoredCredential>> => {
      const result = await hub.request(SetSshCredential, { deviceId, credential });
      return result.ok ? { ok: true, value: result.value.setSshCredential } : result;
    },
    clearSshCredential: async (deviceId: string): Promise<HubResult<StoredCredential>> => {
      const result = await hub.request(ClearSshCredential, { deviceId });
      return result.ok ? { ok: true, value: result.value.clearSshCredential } : result;
    },
    clearRdpCredential: async (deviceId: string): Promise<HubResult<ClearRdpCredentialMutation['clearRdpCredential']>> => {
      const result = await hub.request(ClearRdpCredential, { deviceId });
      return result.ok ? { ok: true, value: result.value.clearRdpCredential } : result;
    },
    clearVncCredential: async (deviceId: string): Promise<HubResult<ClearVncCredentialMutation['clearVncCredential']>> => {
      const result = await hub.request(ClearVncCredential, { deviceId });
      return result.ok ? { ok: true, value: result.value.clearVncCredential } : result;
    },
  };
}

/** The daemon of a Linux device sets its VNC password; the client never sees it (LVS-001, LVS-006). */
function sharingCalls(hub: Hub) {
  return {
    setUpScreenSharing: async (deviceId: string): Promise<HubResult<ScreenSharingSetup>> => {
      const result = await hub.request(SetUpScreenSharing, { deviceId });
      return result.ok ? { ok: true, value: result.value.setUpScreenSharing } : result;
    },
    /** `null` when the device is gone or no setup was asked for. */
    screenSharingSetup: async (id: string): Promise<HubResult<ScreenSharingSetup | null>> => {
      const result = await hub.request(ScreenSharingSetupOf, { id });
      return result.ok ? { ok: true, value: result.value.device?.screenSharingSetup ?? null } : result;
    },
  };
}

function liveCalls(hub: Hub) {
  return {
    watchStatus: (sink: Sink<StatusChange>): (() => void) =>
      hub.subscribe(DeviceStatusChanged, {}, {
        ...sink,
        next: (value) => {
          sink.next(value.deviceStatusChanged);
        },
      }),
    /** Read again at each status change: the hub serves it only once the device is silent (MW-005, MET-018). */
    expectedOfflineUntil: (id: string): Promise<HubResult<string | null>> => readExpectedOffline(hub, id),
    /** MET-004. */
    watchReadings: (sink: Sink<ReadingsChange>): (() => void) =>
      hub.subscribe(CardReadingsAdded, {}, {
        ...sink,
        next: (value) => {
          sink.next(value.metricsAdded);
        },
      }),
  };
}

/** The newer members as a hub older than this client gives them: not given (R-790; the note on `Devices` in `./api`). */
const NOT_GIVEN: Pick<DeviceDetail, 'expectedOfflineUntil' | 'macAddressSource' | 'daemonBuild' | 'update'> = {
  expectedOfflineUntil: null,
  macAddressSource: null,
  daemonBuild: null,
  update: null,
};

/**
 * Sends `newer`, then `older` if the hub does not know a member that `newer` asks for (R-790). The hub refuses such a
 * request before it runs it, so a create or an update runs once.
 */
async function onOlderHub<T>(newer: () => Promise<HubResult<T>>, older: () => Promise<HubResult<T>>): Promise<HubResult<T>> {
  const result = await newer();
  return !result.ok && needsNewerHub(result.error) ? older() : result;
}

function mapValue<T, U>(result: HubResult<T>, pick: (value: T) => U): HubResult<U> {
  return result.ok ? { ok: true, value: pick(result.value) } : result;
}

/** A page from an older hub: no listed device has a restart notice (MW-005). */
function withoutNotices(page: DevicesOnOlderHubQuery['devices']): DevicePage {
  return { ...page, edges: page.edges.map((edge) => ({ node: { ...edge.node, expectedOfflineUntil: null } })) };
}

/** CQ-045. */
export function devicesApi(hub: Hub) {
  return {
    list: (variables: DevicesQueryVariables): Promise<HubResult<DevicePage>> =>
      onOlderHub(
        async () => mapValue(await hub.request(Devices, variables), (value) => value.devices),
        async () => mapValue(await hub.request(DevicesOnOlderHub, variables), (value) => withoutNotices(value.devices)),
      ),
    /** Every device's host (R-060: is this computer already a device?). */
    hosts: async (): Promise<HubResult<readonly string[]>> => {
      const result = await readHosts(hub);
      return result.ok ? { ok: true, value: result.value.map((device) => device.host) } : result;
    },
    deviceHosts: () => readHosts(hub),
    tags: async (): Promise<HubResult<readonly string[]>> => {
      const result = await hub.request(Tags, {});
      return result.ok ? { ok: true, value: result.value.tags } : result;
    },
    /** One device by ID; `null` when the hub has none (DEV-020). */
    get: (id: string): Promise<HubResult<DeviceDetail | null>> =>
      onOlderHub(
        async () => mapValue(await hub.request(Device, { id }), (value) => value.device ?? null),
        async () => mapValue(await hub.request(DeviceOnOlderHub, { id }), (value) => (value.device ? { ...value.device, ...NOT_GIVEN } : null)),
      ),
    sites: async (): Promise<HubResult<readonly Site[]>> => {
      const result = await hub.request(Sites, {});
      return result.ok ? { ok: true, value: result.value.sites } : result;
    },
    createSite: (name: string, subnet: string): Promise<HubResult<Site>> => createSite(hub, name, subnet),
    create: (input: CreateDeviceInput): Promise<HubResult<DeviceDetail>> =>
      onOlderHub(
        async () => mapValue(await hub.request(CreateDevice, { input }), (value) => value.createDevice),
        async () => mapValue(await hub.request(CreateDeviceOnOlderHub, { input }), (value) => ({ ...value.createDevice, ...NOT_GIVEN })),
      ),
    update: (id: string, input: UpdateDeviceInput): Promise<HubResult<DeviceDetail>> =>
      onOlderHub(
        async () => mapValue(await hub.request(UpdateDevice, { id, input }), (value) => value.updateDevice),
        async () => mapValue(await hub.request(UpdateDeviceOnOlderHub, { id, input }), (value) => ({ ...value.updateDevice, ...NOT_GIVEN })),
      ),
    /** Deletes the device with its credentials, checks and history (DEV-015). */
    delete: async (id: string): Promise<HubResult<string>> => {
      const result = await hub.request(DeleteDevice, { id });
      return result.ok ? { ok: true, value: result.value.deleteDevice } : result;
    },
    ...credentialCalls(hub),
    ...sharingCalls(hub),
    ...liveCalls(hub),
  };
}
