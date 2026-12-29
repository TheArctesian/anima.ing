import { graphql } from '$lib/hub/generated';
import type { DeviceMachineCheckQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

export type MachineCheck = NonNullable<NonNullable<DeviceMachineCheckQuery['device']>['machineCheck']>;

// Its own document, so a hub that does not serve the checks still gives the device (R-790).
const DeviceMachineCheck = graphql(`
  query DeviceMachineCheck($id: ID!) {
    device(id: $id) {
      machineCheck {
        checkedAt
        outOfDate
        checks {
          id
          title
          state
          help
        }
      }
    }
  }
`);

/** `null`: the device has sent no checks. */
export type ReadMachineCheck = (deviceId: string) => Promise<HubResult<MachineCheck | null>>;

/** "Check this machine" of one Anima OS device (AOS-048). */
export function machineCheckRead(hub: Hub): ReadMachineCheck {
  return async (id) => {
    const result = await hub.request(DeviceMachineCheck, { id });
    return result.ok ? { ok: true, value: result.value.device?.machineCheck ?? null } : result;
  };
}
