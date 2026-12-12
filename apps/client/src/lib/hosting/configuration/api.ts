import { graphql } from '$lib/hub/generated';
import type { HostingApplicationConfigurationQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const CONFIGURATION = graphql(`
  query HostingApplicationConfiguration($applicationId: ID!, $deviceId: ID!) {
    managedApplicationConfig(applicationId: $applicationId, deviceId: $deviceId) {
      applicationId deviceId state
      recorded {
        version recordedAt
        services { service restartPolicy { mode failureLimit } }
      }
    }
  }
`);

export type Configuration = NonNullable<HostingApplicationConfigurationQuery['managedApplicationConfig']>;

export interface ConfigurationCalls {
  read(applicationId: string, deviceId: string): Promise<HubResult<Configuration | null>>;
}

export function configurationApi(hub: Pick<Hub, 'request'>): ConfigurationCalls {
  return {
    read: async (applicationId, deviceId) => {
      const result = await hub.request(CONFIGURATION, { applicationId, deviceId });
      return result.ok ? { ok: true, value: result.value.managedApplicationConfig } : result;
    },
  };
}
