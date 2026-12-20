import { graphql } from '$lib/hub/generated';
import type {
  AccessWarning,
  CardReadingsFragment,
  DeviceQuery,
  DevicesQuery,
  SitesQuery,
} from '$lib/hub/generated/graphql';

/**
 * R-790: a nightly client often talks to a stable hub, and a hub rejects a whole request that asks for one member it
 * does not know. So each document of the devices that asks for a newer member has a twin, `…OnOlderHub`, that does
 * not (here and in `./detail/api`); the client sends the twin when the hub answers that a member is unknown
 * (`./client.ts`).
 */
export const Devices = graphql(`
  query Devices($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {
    devices(filter: $filter, sort: $sort, first: $first, after: $after) {
      totalCount
      pageInfo {
        hasNextPage
        endCursor
      }
      edges {
        node {
          ...CardDeviceFields
          expectedOfflineUntil
        }
      }
    }
  }
`);

export const DevicesOnOlderHub = graphql(`
  query DevicesOnOlderHub($filter: DeviceFilter, $sort: DeviceSort, $first: Int, $after: String) {
    devices(filter: $filter, sort: $sort, first: $first, after: $after) {
      totalCount
      pageInfo {
        hasNextPage
        endCursor
      }
      edges {
        node {
          ...CardDeviceFields
        }
      }
    }
  }
`);

// The fragment is only read by codegen, which inlines it into the documents that spread it.
void graphql(`
  fragment CardDeviceFields on Device {
    id
    site { id name }
    name
    host
    ip
    kind
    tags
    maintenance
    status
    uptime(window: DAY)
    os
    distribution
    macAddress
    metricsSource
    readings {
      ...CardReadings
    }
    batteries {
      name
      state
    }
    accessWarnings
    webInterfaces {
      ...WebInterfaceFields
    }
    rdp {
      enabled
    }
    vnc {
      enabled
      username
    }
    ssh {
      enabled
      hostKey {
        fingerprintSha256
      }
    }
    checks {
      id
      name
      status
      paused
      heartbeats(first: 50) {
        edges {
          node {
            at
            status
            responseTimeMs
            message
          }
        }
      }
    }
  }
`);

export const Tags = graphql(`
  query Tags {
    tags
  }
`);

export const DeviceStatusChanged = graphql(`
  subscription DeviceStatusChanged {
    deviceStatusChanged(deviceId: null) {
      deviceId
      status
      at
    }
  }
`);

export const CardReadingsAdded = graphql(`
  subscription CardReadingsAdded {
    metricsAdded(deviceId: null) {
      deviceId
      readings {
        ...CardReadings
      }
    }
  }
`);

// The latest readings a card shows (MET-004). Codegen inlines it.
void graphql(`
  fragment CardReadings on Readings {
    at
    cpuPercent
    memoryPercent
    diskPercent
    diskMount
    otherDrives
    vramPercent
    vramGpu {
      index
      name
      vendor
      hasVram
    }
  }
`);

export const Sites = graphql(`
  query Sites {
    sites {
      id
      name
      subnet
    }
  }
`);

export const CreateSite = graphql(`
  mutation CreateSite($name: String!, $subnet: Cidr!) {
    createSite(name: $name, subnet: $subnet) {
      id
      name
      subnet
    }
  }
`);

export const DeleteDevice = graphql(`
  mutation DeleteDevice($id: ID!) {
    deleteDevice(id: $id)
  }
`);

export type DevicePage = DevicesQuery['devices'];

export type Readings = CardReadingsFragment;

export type { AccessWarning };

export type CardDevice = DevicePage['edges'][number]['node'];

export type DeviceDetail = NonNullable<DeviceQuery['device']>;

export type Site = SitesQuery['sites'][number];

export interface StatusChange {
  readonly deviceId: string;
  readonly status: CardDevice['status'];
  readonly at: string;
}

export interface ReadingsChange {
  readonly deviceId: string;
  readonly readings: Readings;
}
