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

const JOBS = graphql(`
  mutation AndroidJobs($key: String!, $action: String!, $job: AlpineJobInput) {
    androidApplications(key: $key, action: $action, job: $job) {
      jobs { id steps state completed output }
    }
  }
`);

export interface JobInput { id: string; steps: string[]; input: string }

export function remoteApps(hub: Pick<Hub, 'request'>) {
  return {
    devices: linkApi(hub).devices,
    jobs: async (key: string, action: string, job?: JobInput) => {
      const result = await hub.request(JOBS, { key, action, job });
      return result.ok ? result.value.androidApplications.jobs : undefined;
    },
    command: async (key: string, action: string) => {
      const result = await hub.request(APPS, { key, action });
      return result.ok ? result.value.androidApplications : undefined;
    },
  };
}
