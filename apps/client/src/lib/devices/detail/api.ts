import { graphql } from '$lib/hub/generated';

// The documents of one device, with their twins for an older hub (R-790; the note on `Devices` in `../api`).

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

// Members that a hub older than this client may not serve (R-790); see the note on `Devices`.
void graphql(`
  fragment NewerDeviceFields on Device {
    expectedOfflineUntil
    macAddressSource
    daemonBuild {
      versionKnown
      commit
      architecture
      updater
    }
    update {
      state
    }
  }
`);

export const Device = graphql(`
  query Device($id: ID!) {
    device(id: $id) {
      ...DeviceDetailFields
      ...NewerDeviceFields
    }
  }
`);

export const DeviceOnOlderHub = graphql(`
  query DeviceOnOlderHub($id: ID!) {
    device(id: $id) {
      ...DeviceDetailFields
    }
  }
`);

export const CreateDevice = graphql(`
  mutation CreateDevice($input: CreateDeviceInput!) {
    createDevice(input: $input) {
      ...DeviceDetailFields
      ...NewerDeviceFields
    }
  }
`);

export const CreateDeviceOnOlderHub = graphql(`
  mutation CreateDeviceOnOlderHub($input: CreateDeviceInput!) {
    createDevice(input: $input) {
      ...DeviceDetailFields
    }
  }
`);

export const UpdateDevice = graphql(`
  mutation UpdateDevice($id: ID!, $input: UpdateDeviceInput!) {
    updateDevice(id: $id, input: $input) {
      ...DeviceDetailFields
      ...NewerDeviceFields
    }
  }
`);

export const UpdateDeviceOnOlderHub = graphql(`
  mutation UpdateDeviceOnOlderHub($id: ID!, $input: UpdateDeviceInput!) {
    updateDevice(id: $id, input: $input) {
      ...DeviceDetailFields
    }
  }
`);
