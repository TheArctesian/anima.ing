import { graphql } from '$lib/hub/generated';
import type {
  ApplicationApplyInput,
  ApplicationSourceInput,
  HostingSourceRepositoriesQuery,
  HostingApplyStatusQuery,
  HostingApplyTargetsQuery,
  HostingCheckComposeQuery,
  HostingComposeFromRunQuery,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const QUEUE = graphql(`
  mutation HostingQueueApply($input: ApplicationApplyInput!) {
    queueApplicationApply(input: $input) { id applicationId deviceId state reason health }
  }
`);
const STATUS = graphql(`
  query HostingApplyStatus($id: ID!) {
    applicationApply(id: $id) { id applicationId deviceId state reason health }
  }
`);
const APPLIES = graphql(`
  query HostingApplies($deviceId: ID!) {
    applicationApplies(deviceId: $deviceId) { id applicationId deviceId state reason health }
  }
`);
const LOG = graphql(`
  query HostingApplyLog($id: ID!) {
    applicationApply(id: $id) { id log }
  }
`);
const TARGETS = graphql(`
  query HostingApplyTargets {
    applicationApplyTargets { id name }
  }
`);
const FROM_REPOSITORY = graphql(`
  mutation HostingQueueApplyFromRepository($input: ApplicationSourceInput!) {
    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state reason health }
  }
`);
const REPOSITORIES = graphql(`
  query HostingSourceRepositories {
    projects(first: 100) {
      edges { node { repositories { id fullName access gone leftOut } } }
    }
  }
`);
const CHECK = graphql(`
  query HostingCheckCompose($file: String!) {
    composeFileCheck(file: $file) {
      syntaxValid
      problems { code severity line column }
      cut
    }
  }
`);
const FROM_RUN = graphql(`
  query HostingComposeFromRun($command: String!) {
    composeFromDockerRun(command: $command) { composeFile refusal refusedAt notes notConverted }
  }
`);

export type ApplyStatus = NonNullable<HostingApplyStatusQuery['applicationApply']>;
export type ApplyTarget = HostingApplyTargetsQuery['applicationApplyTargets'][number];
export type ComposeCheck = HostingCheckComposeQuery['composeFileCheck'];
type ListedRepository = HostingSourceRepositoriesQuery['projects']['edges'][number]['node']['repositories'][number];
export type SourceRepository = Pick<ListedRepository, 'id' | 'fullName'>;
export type ComposeFromRun = HostingComposeFromRunQuery['composeFromDockerRun'];

export interface ApplyCalls {
  targets(): Promise<HubResult<readonly ApplyTarget[]>>;
  queue(input: ApplicationApplyInput): Promise<HubResult<ApplyStatus>>;
  status(id: string): Promise<HubResult<ApplyStatus | null>>;
  check(file: string): Promise<HubResult<ComposeCheck>>;
  /** HSE-025: the applies of a machine that run, or that ended in the last 15 minutes. */
  applies(deviceId: string): Promise<HubResult<readonly ApplyStatus[]>>;
  /** HSE-025: the step lines of one apply (K10 Section 7); empty for an unknown apply. */
  log(id: string): Promise<HubResult<string>>;
  repositories(): Promise<HubResult<readonly SourceRepository[]>>;
  queueFromRepository(input: ApplicationSourceInput): Promise<HubResult<ApplyStatus>>;
  fromRun(command: string): Promise<HubResult<ComposeFromRun>>;
}

export function composeApplyApi(hub: Pick<Hub, 'request'>): ApplyCalls {
  return {
    targets: async () => {
      const result = await hub.request(TARGETS, {});
      return result.ok ? { ok: true, value: result.value.applicationApplyTargets } : result;
    },
    queue: async (input) => {
      const result = await hub.request(QUEUE, { input });
      return result.ok ? { ok: true, value: result.value.queueApplicationApply } : result;
    },
    status: async (id) => {
      const result = await hub.request(STATUS, { id });
      return result.ok ? { ok: true, value: result.value.applicationApply ?? null } : result;
    },
    applies: async (deviceId) => {
      const result = await hub.request(APPLIES, { deviceId });
      return result.ok ? { ok: true, value: result.value.applicationApplies } : result;
    },
    log: async (id) => {
      const result = await hub.request(LOG, { id });
      return result.ok ? { ok: true, value: result.value.applicationApply?.log ?? '' } : result;
    },
    check: async (file) => {
      const result = await hub.request(CHECK, { file });
      return result.ok ? { ok: true, value: result.value.composeFileCheck } : result;
    },
    repositories: async () => {
      const result = await hub.request(REPOSITORIES, {});
      return result.ok ? { ok: true, value: readable(result.value) } : result;
    },
    queueFromRepository: async (input) => {
      const result = await hub.request(FROM_REPOSITORY, { input });
      return result.ok ? { ok: true, value: result.value.queueApplicationApplyFromRepository } : result;
    },
    fromRun: async (command) => {
      const result = await hub.request(FROM_RUN, { command });
      return result.ok ? { ok: true, value: result.value.composeFromDockerRun } : result;
    },
  };
}

/** A commit of 40 hexadecimal digits; anything else is a branch name to the hub. */
export function isCommit(ref: string): boolean {
  return /^[0-9a-fA-F]{40}$/.test(ref);
}

/** The repositories that Anima can read now, by name (HOST-039). */
function readable(answer: HostingSourceRepositoriesQuery): SourceRepository[] {
  return answer.projects.edges
    .flatMap((edge) => edge.node.repositories)
    .filter((repository) => repository.access === 'READY' && !repository.gone && !repository.leftOut)
    .map(({ id, fullName }) => ({ id, fullName }))
    .sort((a, b) => a.fullName.localeCompare(b.fullName));
}

export function ended(apply: ApplyStatus): boolean {
  return apply.state === 'done' || apply.state === 'failed' || apply.state === 'stopped';
}

export function statusMessage(apply: ApplyStatus): string {
  switch (apply.state) {
    case 'queued': return 'Queued for the device.';
    case 'claimed':
    case 'preparing': return 'Preparing the deployment.';
    case 'running': return 'Applying Compose on the device.';
    case 'finishing': return 'Checking application health.';
    case 'stopped': return 'The apply stopped.';
    case 'failed': return failureMessage(apply.reason);
    case 'done':
      if (apply.health === 'healthy') return 'Applied. The application is healthy.';
      if (apply.health === 'unhealthy') return 'Applied. The application reported an unhealthy service.';
      return apply.health === 'no_check' ? 'Applied. No health checks are configured.' : 'Applied. Health is unconfirmed.';
    default: return 'Waiting for an update from the hub.';
  }
}

export function failureMessage(cause: ApplyStatus['reason']): string {
  switch (cause) {
    case 'secret_failed': return 'The device did not receive both files. Submit a fresh apply with the Compose file and any environment file.';
    case 'file_not_permitted': return 'The Compose or environment file failed validation on the device.';
    case 'name_taken': return 'The Compose project belongs to another folder on this device.';
    case 'busy': return 'The device is busy with a container change or local maintenance. Submit a fresh apply when it is ready.';
    case 'migration_held': return 'Finish the local Podman cutover checks on this device, then submit a fresh apply.';
    case 'no_digest': return 'An image digest is unavailable for this application.';
    case 'orphan': return 'The device could not confirm the apply result. Check the application before submitting another apply.';
    default: return cause == null ? 'The apply failed.' : `The apply failed (${cause.replaceAll('_', ' ')}).`;
  }
}
