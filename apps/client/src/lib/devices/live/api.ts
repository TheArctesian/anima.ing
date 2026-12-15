import { graphql } from '$lib/hub/generated';
import type { DeviceWritesSubscription } from '$lib/hub/generated/graphql';

/** Every event of the hub: each write of a device, a site, a check or a maintenance window writes one (LOG-012). */
export const DeviceWrites = graphql(`
  subscription DeviceWrites {
    eventAdded(minSeverity: INFO) {
      source
      actorKind
    }
  }
`);

export type DeviceWrite = DeviceWritesSubscription['eventAdded'];
