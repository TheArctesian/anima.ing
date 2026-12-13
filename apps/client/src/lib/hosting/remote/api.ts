import { graphql } from '$lib/hub/generated';
import type { Hub } from '$lib/hub/hub';
import { linkApi } from '$lib/link/api';

const APPS = graphql(`
  mutation AndroidApplications($key: String!, $action: String!) {
    androidApplications(key: $key, action: $action) {
      active
      running
      alpineEnabled
      installed
      bundled
      paused
    }
  }
`);

export function remoteApps(hub: Pick<Hub, 'request'>) {
  return {
    devices: linkApi(hub).devices,
    command: async (key: string, action: string) => {
      const result = await hub.request(APPS, { key, action });
      return result.ok ? result.value.androidApplications : undefined;
    },
  };
}
