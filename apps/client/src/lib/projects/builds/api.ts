import { accessApi } from '$lib/access/api';
import { graphql } from '$lib/hub/generated';
import type {
  ProjectBuildListQuery, ProjectBuildPlacementQuery, ProjectRecipeBuildInput, SourceBuildInput,
} from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const QUEUE = graphql(`
  mutation QueueProjectSourceBuild($input: SourceBuildInput!) {
    queueSourceBuild(input: $input) { id state attempt reason }
  }
`);

const RECOVER = graphql(`
  query ProjectSourceBuildRecovery($input: SourceBuildInput!) {
    me { id }
    sourceBuildRecovery(input: $input) { id state attempt }
  }
`);

const STATUS = graphql(`
  query ProjectSourceBuildStatus($id: ID!) {
    me { id }
    sourceBuild(id: $id) { id state attempt reason }
  }
`);

const PLACEMENT = graphql(`
  query ProjectBuildPlacement($project: ID!) {
    projectBuildPlacement(project: $project) {
      pinned { id name target privateCheckout }
      candidates { id name target privateCheckout }
    }
  }
`);

const PIN = graphql(`
  mutation SetProjectBuildPin($project: ID!, $device: ID) {
    setProjectBuildPin(project: $project, device: $device) {
      pinned { id name target privateCheckout }
      candidates { id name target privateCheckout }
    }
  }
`);

const DESKTOP = graphql(`
  mutation QueueProjectDesktopBuild($input: ProjectRecipeBuildInput!) {
    queueProjectBuild(input: $input) { id state attempt deviceId placement reason createdAt build { recipe commit target version } }
  }
`);

const LIST = graphql(`
  query ProjectBuildList($project: ID!, $first: Int!, $after: String) {
    jobs(projectId: $project, first: $first, after: $after) {
      pageInfo { hasNextPage endCursor }
      nodes { id projectId repository type state attempt deviceId placement reason createdAt claimedAt endedAt build { recipe commit target version } }
    }
  }
`);

const LOG = graphql(`
  query ProjectBuildLog($id: ID!) {
    job(id: $id) { job { id projectId type attempt } log }
  }
`);

export type BuildInput = Omit<SourceBuildInput, 'request'> & { request: string };
export interface BuildReceipt { id: string; state: string; attempt: number; reason?: string | null }
export type BuildPlacement = ProjectBuildPlacementQuery['projectBuildPlacement'];
export type DesktopInput = Omit<ProjectRecipeBuildInput, 'request' | 'deviceId'> & { request: string };
export type ProjectBuild = ProjectBuildListQuery['jobs']['nodes'][number];

export function sourceBuildApi(hub: Hub) {
  return {
    origin: hub.address.origin,
    me: accessApi(hub).me,
    recover: (input: BuildInput) => hub.request(RECOVER, { input }),
    queue: (input: BuildInput) => hub.request(QUEUE, { input }),
    status: (id: string) => hub.request(STATUS, { id }),
    placement: (project: string) => hub.request(PLACEMENT, { project }),
    pin: (project: string, device: string | null) => hub.request(PIN, { project, device }),
    desktop: (input: DesktopInput) => hub.request(DESKTOP, { input }),
    list: (project: string, after?: string) => hub.request(LIST, { project, first: 20, after }),
    log: (id: string) => hub.request(LOG, { id }),
  };
}

export type SourceBuildApi = ReturnType<typeof sourceBuildApi>;
