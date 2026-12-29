import { graphql } from '$lib/hub/generated';

// Ask only for the release number. A mixed-version hub may lack other fields of MachineUpdates.
export const VERSION = graphql(`
  query CompatibilityVersion {
    updates {
      hubVersion
    }
  }
`);
