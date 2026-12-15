import { graphql } from '$lib/hub/generated';
import type { CheckDefaultsInput, CheckDefaultsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// Own documents (WP-50 F-3): the K1 default fields are @pending, so a hub without them fails these two documents only.
const CheckDefaultsDocument = graphql(`
  query CheckDefaults {
    checkDefaults {
      intervalSeconds
      retries
      retryIntervalSeconds
      degradedThresholdMs
    }
  }
`);

const SetCheckDefaultsDocument = graphql(`
  mutation SetCheckDefaults($input: CheckDefaultsInput!) {
    setCheckDefaults(input: $input) {
      intervalSeconds
      retries
      retryIntervalSeconds
      degradedThresholdMs
    }
  }
`);

/** D-26. */
export type CheckDefaults = CheckDefaultsQuery['checkDefaults'];

/** D-26. */
export function checkDefaultsApi(hub: Hub) {
  return {
    get: async (): Promise<HubResult<CheckDefaults>> => {
      const result = await hub.request(CheckDefaultsDocument, {});
      return result.ok ? { ok: true, value: result.value.checkDefaults } : result;
    },
    set: async (input: CheckDefaultsInput): Promise<HubResult<CheckDefaults>> => {
      const result = await hub.request(SetCheckDefaultsDocument, { input });
      return result.ok ? { ok: true, value: result.value.setCheckDefaults } : result;
    },
  };
}
