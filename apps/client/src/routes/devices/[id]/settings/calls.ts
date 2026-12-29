import type { DeviceDetail } from '$lib/devices/api';
import type { devicesApi } from '$lib/devices/client';
import type { WebInterfaceCalls } from '$lib/devices/form/web/WebInterfaces.svelte';
import type { DeviceFormValues } from '$lib/devices/form/values';
import { askDaemon, type DaemonAnswer, type DaemonWatch } from '$lib/devices/screen-sharing/daemon';
import type { ScreenSharingCalls } from '$lib/devices/screen-sharing/setup';
import type { KeepAwakeCalls } from '$lib/devices/keep-awake/api';
import type { HubResult } from '$lib/hub/hub';
import type { RemoteProtocol, SessionsApi } from '$lib/sessions/api';
import type { webInterfacesApi } from '$lib/web-interfaces/api';
import { saveDevice, type DeviceSaveCalls } from '../save';
import {
  withoutSuggestion,
  withoutWebInterface,
  withRdpStored,
  withServerCertificate,
  withVncStored,
  withWebInterface,
} from './changes';

export interface SettingsHub {
  readonly devices: Pick<
    ReturnType<typeof devicesApi>,
    'update' | 'setSshCredential' | 'clearSshCredential' | 'clearRdpCredential' | 'clearVncCredential'
  >;
  readonly sessions: Pick<SessionsApi, 'acceptHostKey' | 'acceptServerCertificate' | 'setCredential'>;
  readonly webInterfaces: ReturnType<typeof webInterfacesApi>;
  readonly keepAwake: KeepAwakeCalls;
  readonly screenSharing: Pick<ScreenSharingCalls, 'setUp' | 'setupOf' | 'device' | 'after' | 'intervalMs'>;
}

/** Read again when each answer arrives, so a late answer changes the latest device. */
export interface ShownDevice {
  readonly device: DeviceDetail | null;
  setDevice: (next: DeviceDetail) => void;
}

export interface SettingsCalls {
  onSave: (values: DeviceFormValues) => Promise<HubResult<unknown>>;
  onAcceptHostKey: (fingerprint: string) => Promise<HubResult<unknown>>;
  onAcceptServerCertificate: (fingerprint: string, protocol?: RemoteProtocol) => Promise<HubResult<unknown>>;
  onClearCredential: () => Promise<HubResult<unknown>>;
  onClearRdpCredential: () => Promise<HubResult<unknown>>;
  onClearVncCredential: () => Promise<HubResult<unknown>>;
  /** Asks the device's daemon for a new VNC password, then shows the device the hub stored (LVS-006). */
  onNewVncPassword: (watch: DaemonWatch) => Promise<DaemonAnswer>;
  keepAwake: KeepAwakeCalls;
  webInterfaces: WebInterfaceCalls;
}

/** The RDP and VNC passwords go through the sessions client, whose errors never quote the password (DEV-011, LOG-007). */
function saveCalls(hub: SettingsHub): DeviceSaveCalls {
  return {
    update: hub.devices.update,
    setSshCredential: hub.devices.setSshCredential,
    setRdpCredential: (id, credential) => hub.sessions.setCredential('RDP', id, credential.password),
    setVncCredential: (id, credential) => hub.sessions.setCredential('VNC', id, credential.password),
  };
}

/** WEB-001, WEB-002, DEV-011, SEC-007, D17: a save, even a half-failed one, puts what the hub stored into the shown device. */
export function settingsCalls(id: string, hub: SettingsHub, shown: ShownDevice): SettingsCalls {
  async function patched<T>(pending: Promise<HubResult<T>>, change: (device: DeviceDetail, value: T) => DeviceDetail): Promise<HubResult<T>> {
    const result = await pending;
    if (result.ok && shown.device !== null) shown.setDevice(change(shown.device, result.value));
    return result;
  }

  return {
    onSave: async (values) => {
      if (shown.device === null) return { ok: true, value: undefined };
      const saved = await saveDevice(shown.device, values, saveCalls(hub));
      shown.setDevice(saved.device);
      return saved.result;
    },
    onAcceptHostKey: (fingerprint) =>
      patched(hub.sessions.acceptHostKey(id, fingerprint), (device, hostKey) => ({ ...device, ssh: { ...device.ssh, hostKey } })),
    onAcceptServerCertificate: (fingerprint, protocol = 'RDP') =>
      patched(hub.sessions.acceptServerCertificate(id, fingerprint, protocol), (device, certificate) => withServerCertificate(device, certificate, protocol)),
    onClearCredential: () =>
      patched(hub.devices.clearSshCredential(id), (device, stored) => ({
        ...device,
        ssh: { ...device.ssh, credentialStored: stored.credentialStored },
      })),
    onClearRdpCredential: () => patched(hub.devices.clearRdpCredential(id), (device, stored) => withRdpStored(device, stored.credentialStored)),
    onClearVncCredential: () => patched(hub.devices.clearVncCredential(id), (device, stored) => withVncStored(device, stored.credentialStored)),
    onNewVncPassword: async (watch) => {
      const answer = await askDaemon(hub.screenSharing, id, watch);
      if (answer.kind !== 'set') return answer;
      const read = await hub.screenSharing.device(id);
      if (read.ok && read.value !== null && watch.current()) shown.setDevice(read.value);
      return answer;
    },
    keepAwake: hub.keepAwake,
    webInterfaces: {
      onCreate: (input) => patched(hub.webInterfaces.create(id, input), withWebInterface),
      onUpdate: (webId, input) => patched(hub.webInterfaces.update(webId, input), withWebInterface),
      onDelete: (webId) => patched(hub.webInterfaces.delete(webId), withoutWebInterface),
      onAcceptSuggestion: (checkId) =>
        patched(hub.webInterfaces.acceptSuggestion(checkId), (device, web) => withWebInterface(withoutSuggestion(device, checkId), web)),
      onDismissSuggestion: (checkId) => patched(hub.webInterfaces.dismissSuggestion(checkId), withoutSuggestion),
    },
  };
}
