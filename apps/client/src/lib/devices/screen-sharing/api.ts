import { graphql } from '$lib/hub/generated';
import type { SetUpScreenSharingMutation } from '$lib/hub/generated/graphql';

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
