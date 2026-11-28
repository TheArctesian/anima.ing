import { graphql } from '$lib/hub/generated';
import type {
  AccessWarning,
  CardReadingsFragment,
  DeviceQuery,
  DevicesQuery,
  SetSshCredentialMutation,
  SetUpScreenSharingMutation,
  SitesQuery,
} from '$lib/hub/generated/graphql';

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
          id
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

// The fragment is only read by codegen, which inlines it into the documents that spread it.
void graphql(`
  fragment DeviceDetailFields on Device {
    id
    name
    host
    ip
    kind
    os
    distribution
    tags
    maintenance
    status
    site {
      id
      name
    }
    ssh {
      enabled
      port
      username
      auth
      credentialStored
      hostKey {
        algorithm
        fingerprintSha256
        firstSeenAt
      }
    }
    macAddress
    metricsSource
    metricsStale
    daemonVersion
    daemonNeed
    sessionLimit
    accessWarnings
    rdp {
      enabled
      port
      username
      domain
      security
      ignoreCertificate
      resizeMethod
      audioOut
      microphone
      sharedDrive
      credentialStored
      serverCertificate {
        fingerprintSha256
        subject
        notAfter
        firstSeenAt
      }
    }
    vnc {
      enabled
      port
      username
      credentialStored
      credentialSource
      serverCertificate {
        fingerprintSha256
        subject
        notAfter
        firstSeenAt
      }
    }
    transfer {
      upload
      download
      copy
      paste
    }
    webInterfaces {
      ...WebInterfaceFields
    }
    webInterfaceSuggestions {
      ...WebInterfaceSuggestionFields
    }
    day: uptime(window: DAY)
    week: uptime(window: WEEK)
    month: uptime(window: MONTH)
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

export const Device = graphql(`
  query Device($id: ID!) {
    device(id: $id) {
      ...DeviceDetailFields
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

export const CreateDevice = graphql(`
  mutation CreateDevice($input: CreateDeviceInput!) {
    createDevice(input: $input) {
      ...DeviceDetailFields
    }
  }
`);

export const UpdateDevice = graphql(`
  mutation UpdateDevice($id: ID!, $input: UpdateDeviceInput!) {
    updateDevice(id: $id, input: $input) {
      ...DeviceDetailFields
    }
  }
`);

export const DeleteDevice = graphql(`
  mutation DeleteDevice($id: ID!) {
    deleteDevice(id: $id)
  }
`);

export const SetSshCredential = graphql(`
  mutation SetSshCredential($deviceId: ID!, $credential: SshCredentialInput!) {
    setSshCredential(deviceId: $deviceId, credential: $credential) {
      credentialStored
    }
  }
`);

export const ClearSshCredential = graphql(`
  mutation ClearSshCredential($deviceId: ID!) {
    clearSshCredential(deviceId: $deviceId) {
      credentialStored
    }
  }
`);

export const ClearRdpCredential = graphql(`
  mutation ClearRdpCredential($deviceId: ID!) {
    clearRdpCredential(deviceId: $deviceId) {
      credentialStored
    }
  }
`);

export const ClearVncCredential = graphql(`
  mutation ClearVncCredential($deviceId: ID!) {
    clearVncCredential(deviceId: $deviceId) {
      credentialStored
    }
  }
`);

// The daemon of a Linux device sets the VNC password (LVS-001, LVS-006).
export const SetUpScreenSharing = graphql(`
  mutation SetUpScreenSharing($deviceId: ID!) {
    setUpScreenSharing(deviceId: $deviceId) {
      state
      message
    }
  }
`);

export const ScreenSharingSetupOf = graphql(`
  query ScreenSharingSetupOf($id: ID!) {
    device(id: $id) {
      screenSharingSetup {
        state
        message
      }
    }
  }
`);

export type ScreenSharingSetup = SetUpScreenSharingMutation['setUpScreenSharing'];

export type DevicePage = DevicesQuery['devices'];

export type Readings = CardReadingsFragment;

export type { AccessWarning };

export type CardDevice = DevicePage['edges'][number]['node'];

export type DeviceDetail = NonNullable<DeviceQuery['device']>;

export type Site = SitesQuery['sites'][number];

export type StoredCredential = SetSshCredentialMutation['setSshCredential'];

export interface StatusChange {
  readonly deviceId: string;
  readonly status: CardDevice['status'];
  readonly at: string;
}

export interface ReadingsChange {
  readonly deviceId: string;
  readonly readings: Readings;
}
