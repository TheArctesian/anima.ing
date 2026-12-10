import { graphql } from '$lib/hub/generated';
import type { HardwareProfilesQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

/** AOS-051: the GPU hardware profiles of Anima OS, read only. */
const HARDWARE_PROFILES = graphql(`
  query HardwareProfiles {
    hardwareProfiles {
      name
      vendor
      pciVendor
      firmware
      graphicsPackages
      reviewed
      notice
    }
  }
`);

export type HardwareProfile = HardwareProfilesQuery['hardwareProfiles'][number];

export interface HardwareProfileCalls {
  profiles(): Promise<HubResult<readonly HardwareProfile[]>>;
}

export function hardwareProfilesApi(hub: Pick<Hub, 'request'>): HardwareProfileCalls {
  return {
    profiles: async () => {
      const result = await hub.request(HARDWARE_PROFILES, {});
      return result.ok ? { ok: true, value: result.value.hardwareProfiles } : result;
    },
  };
}
