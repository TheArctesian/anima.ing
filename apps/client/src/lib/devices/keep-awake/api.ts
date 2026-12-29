import { graphql } from '$lib/hub/generated';
import type { KeepAwakeMode, KeepAwakeSettingQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

export type KeepAwake = NonNullable<KeepAwakeSettingQuery['device']>['keepAwake'];

// Its own document, so a hub that does not serve the setting still gives the device (R-790).
const KeepAwakeSetting = graphql(`
  query KeepAwakeSetting($id: ID!) {
    device(id: $id) {
      keepAwake {
        effective
        state
      }
    }
  }
`);

const SetDeviceKeepAwake = graphql(`
  mutation SetDeviceKeepAwake($deviceId: ID!, $mode: KeepAwakeMode) {
    setDeviceKeepAwake(deviceId: $deviceId, mode: $mode) {
      effective
      state
    }
  }
`);

export interface KeepAwakeCalls {
  /** `null` when the device is gone. */
  readonly read: () => Promise<HubResult<KeepAwake | null>>;
  readonly choose: (mode: KeepAwakeMode) => Promise<HubResult<KeepAwake>>;
}

/** The setting "Keep awake" of one device (K8 Section 15). */
export function keepAwakeCalls(hub: Hub, deviceId: string): KeepAwakeCalls {
  return {
    read: async () => {
      const result = await hub.request(KeepAwakeSetting, { id: deviceId });
      return result.ok ? { ok: true, value: result.value.device?.keepAwake ?? null } : result;
    },
    choose: async (mode) => {
      const result = await hub.request(SetDeviceKeepAwake, { deviceId, mode });
      return result.ok ? { ok: true, value: result.value.setDeviceKeepAwake } : result;
    },
  };
}
