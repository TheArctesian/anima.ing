import { graphql } from '$lib/hub/generated';
import type { DeviceOpenQuery } from '$lib/hub/generated/graphql';

/** The detail page's first read: the device, its checks and the VPN picture in one request. */
export const DeviceOpen = graphql(`
  query DeviceOpen($id: ID!) {
    device(id: $id) {
      ...DeviceDetailFields
      checks {
        ...CheckFields
      }
    }
    vpn {
      ...VpnPictureFields
    }
  }
`);

export type DeviceOpened = NonNullable<DeviceOpenQuery['device']>;
