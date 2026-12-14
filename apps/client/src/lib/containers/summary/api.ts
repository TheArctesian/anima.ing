import { graphql } from '$lib/hub/generated';
import type { ContainerInventorySummaryQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const Inventory = graphql(`
  query ContainerInventorySummary($deviceId: ID!) {
    containers(deviceId: $deviceId) {
      containerId: id
      name
      image
      observedState: state
      observedHealth: health
      ports
      createdAt
      managedApplicationId
    }
  }
`);

export type InventorySummary = ContainerInventorySummaryQuery['containers'][number];

export function inventoryApi(hub: Pick<Hub, 'request'>) {
  return (deviceId: string) => hub.request(Inventory, { deviceId });
}

export function inventoryIdentity(deviceId: string, containerId: string): boolean {
  return /^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/iu.test(deviceId) && /^[\da-f]{64}$/iu.test(containerId);
}
