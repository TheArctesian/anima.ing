import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';

// Its own documents, so a hub without `Device.work` still answers each other device operation (F-3).
const MachineWorkQuery = graphql(`
  query MachineWork($id: ID!) {
    device(id: $id) {
      work {
        onAtMachine
        onInHub
        heldOffUntil
        excluded
      }
    }
  }
`);

const SetMachineWork = graphql(`
  mutation SetMachineWork($id: ID!, $on: Boolean!) {
    setDeviceWork(deviceId: $id, on: $on)
  }
`);

const SetMachineWorkExcluded = graphql(`
  mutation SetMachineWorkExcluded($id: ID!, $excluded: Boolean!) {
    setDeviceWorkExcluded(deviceId: $id, excluded: $excluded)
  }
`);

/** What the hub holds of one machine's switch "takes work" (USE-004, ROU-006). */
export interface MachineWork {
  readonly onAtMachine: boolean;
  readonly onInHub: boolean;
  readonly heldOffUntil?: string | null;
  readonly excluded: boolean;
}

const NOT_FOUND: HubResult<never> = { ok: false, error: { code: 'NOT_FOUND', message: 'No such device' } };

/** `null` work: the machine never asked this hub for work and its switch was never set here. */
export function machineWorkApi(hub: Hub) {
  return {
    read: async (deviceId: string): Promise<HubResult<MachineWork | null>> => {
      const result = await hub.request(MachineWorkQuery, { id: deviceId });
      if (!result.ok) return result;
      return result.value.device === null ? NOT_FOUND : { ok: true, value: result.value.device.work ?? null };
    },
    setOn: async (deviceId: string, on: boolean): Promise<HubResult<boolean>> => {
      const result = await hub.request(SetMachineWork, { id: deviceId, on });
      return result.ok ? { ok: true, value: result.value.setDeviceWork } : result;
    },
    setExcluded: async (deviceId: string, excluded: boolean): Promise<HubResult<boolean>> => {
      const result = await hub.request(SetMachineWorkExcluded, { id: deviceId, excluded });
      return result.ok ? { ok: true, value: result.value.setDeviceWorkExcluded } : result;
    },
  };
}

export type MachineWorkCalls = ReturnType<typeof machineWorkApi>;
