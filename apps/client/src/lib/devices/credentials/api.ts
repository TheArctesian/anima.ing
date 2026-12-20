import { graphql } from '$lib/hub/generated';
import type { SetSshCredentialMutation } from '$lib/hub/generated/graphql';

// The stored credentials of a device's ways in: the hub keeps each one and gives back only whether one is stored (SEC-005).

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

export type StoredCredential = SetSshCredentialMutation['setSshCredential'];
