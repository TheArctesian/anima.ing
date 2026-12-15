import type {
  ClearRdpCredentialMutation,
  ClearVncCredentialMutation,
  CreateDeviceInput,
  DevicesQueryVariables,
  SshCredentialInput,
  UpdateDeviceInput,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult, Sink } from '$lib/hub/hub';
import {
  ClearRdpCredential,
  ClearSshCredential,
  ClearVncCredential,
  CardReadingsAdded,
  CreateDevice,
  CreateSite,
  DeleteDevice,
  Device,
  Devices,
  DeviceStatusChanged,
  Sites,
  SetSshCredential,
  Tags,
  UpdateDevice,
  type DeviceDetail,
  type DevicePage,
  type Site,
  type ReadingsChange,
  type StatusChange,
  type StoredCredential,
} from './api';
import type { VpnPicture } from '$lib/vpn/api';
import { DeviceOpen, type DeviceOpened } from './open/api';
import { readHosts } from './address/api';
import { DeviceWrites, type DeviceWrite } from './live/api';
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
    /** Each event of the hub, so that a write by a different client reaches a held list. */
    watchWrites: (sink: Sink<DeviceWrite>): (() => void) =>
      hub.subscribe(DeviceWrites, {}, {
        ...sink,
        next: (value) => {
          sink.next(value.eventAdded);
        },
      }),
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

/** CQ-045. */
export function devicesApi(hub: Hub) {
  return {
    list: async (variables: DevicesQueryVariables): Promise<HubResult<DevicePage>> => {
      const result = await hub.request(Devices, variables);
      return result.ok ? { ok: true, value: result.value.devices } : result;
    },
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
    get: async (id: string): Promise<HubResult<DeviceDetail | null>> => {
      const result = await hub.request(Device, { id });
      return result.ok ? { ok: true, value: result.value.device ?? null } : result;
    },
    /** The device with its checks, and the VPN picture, in one request; `device` is `null` when the hub has none. */
    open: async (id: string): Promise<HubResult<{ device: DeviceOpened | null; vpn: VpnPicture | null }>> => {
      const result = await hub.request(DeviceOpen, { id });
      return result.ok ? { ok: true, value: { device: result.value.device ?? null, vpn: result.value.vpn ?? null } } : result;
    },
    sites: async (): Promise<HubResult<readonly Site[]>> => {
      const result = await hub.request(Sites, {});
      return result.ok ? { ok: true, value: result.value.sites } : result;
    },
    createSite: (name: string, subnet: string): Promise<HubResult<Site>> => createSite(hub, name, subnet),
    create: async (input: CreateDeviceInput): Promise<HubResult<DeviceDetail>> => {
      const result = await hub.request(CreateDevice, { input });
      return result.ok ? { ok: true, value: result.value.createDevice } : result;
    },
    update: async (id: string, input: UpdateDeviceInput): Promise<HubResult<DeviceDetail>> => {
      const result = await hub.request(UpdateDevice, { id, input });
      return result.ok ? { ok: true, value: result.value.updateDevice } : result;
    },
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
