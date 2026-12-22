import { graphql } from '$lib/hub/generated';
import type {
  ApplicationApplyCancelRefusal,
  ApplicationApplyInput,
  ApplicationSourceInput,
  HostingSourceRepositoriesQuery,
  HostingApplyStatusQuery,
  HostingApplyTargetsQuery,
  HostingBackStatusQuery,
  HostingCheckComposeQuery,
  HostingComposeFromRunQuery,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import { historyApi } from '$lib/projects/history/api';

const QUEUE = graphql(`
  mutation HostingQueueApply($input: ApplicationApplyInput!) {
    queueApplicationApply(input: $input) { id applicationId deviceId state reason health queuedAt step cancellable cancel }
  }
`);
const STATUS = graphql(`
  query HostingApplyStatus($id: ID!) {
    applicationApply(id: $id) { id applicationId deviceId state reason health queuedAt step cancellable cancel }
  }
`);
const APPLIES = graphql(`
  query HostingApplies($deviceId: ID!) {
    applicationApplies(deviceId: $deviceId) { id applicationId deviceId state reason health queuedAt step cancellable cancel }
  }
`);
const LOG = graphql(`
  query HostingApplyLog($id: ID!) {
    applicationApply(id: $id) { id log }
  }
`);
const CANCEL = graphql(`
  mutation HostingCancelApply($id: ID!) {
    cancelApplicationApply(id: $id) { apply { id applicationId deviceId state reason health queuedAt step cancellable cancel } refusal }
  }
`);
const TARGETS = graphql(`
  query HostingApplyTargets {
    applicationApplyTargets { id name }
  }
`);
const FROM_REPOSITORY = graphql(`
  mutation HostingQueueApplyFromRepository($input: ApplicationSourceInput!) {
    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state reason health queuedAt step cancellable cancel }
  }
`);
const REPOSITORIES = graphql(`
  query HostingSourceRepositories($after: String) {
    projects(first: 100, after: $after) {
      edges { node { repositories { id fullName access gone leftOut } } }
      pageInfo { hasNextPage endCursor }
    }
  }
`);
const CHECK = graphql(`
  query HostingCheckCompose($file: String!) {
    composeFileCheck(file: $file) {
      syntaxValid
      problems { code severity line column serviceNumber key }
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
export interface RepositoryChoices {
  readonly choices: readonly SourceRepository[];
  readonly next: string | null;
}
export type ComposeFromRun = HostingComposeFromRunQuery['composeFromDockerRun'];
/** HOST-070: the apply after a cancel, and the refusal of the hub, if any. */
export interface ApplyCancel {
  readonly apply: ApplyStatus;
  readonly refusal: ApplicationApplyCancelRefusal | null;
}

export interface ApplyCalls {
  targets(): Promise<HubResult<readonly ApplyTarget[]>>;
  queue(input: ApplicationApplyInput): Promise<HubResult<ApplyStatus>>;
  status(id: string): Promise<HubResult<ApplyStatus | null>>;
  check(file: string): Promise<HubResult<ComposeCheck>>;
  /** HSE-025: the applies of a machine that run, or that ended in the last 15 minutes. */
  applies(deviceId: string): Promise<HubResult<readonly ApplyStatus[]>>;
  /** HSE-025: the step lines of one apply (K10 Section 7); empty for an unknown apply. */
  log(id: string): Promise<HubResult<string>>;
  /** HOST-070: cancels an apply that waits or pulls; null for an unknown apply. Absent in a fixture hides Cancel. */
  cancel?(id: string): Promise<HubResult<ApplyCancel | null>>;
  repositories(after?: string): Promise<HubResult<RepositoryChoices>>;
  sourceBranches?: ReturnType<typeof historyApi>['branches'];
  queueFromRepository(input: ApplicationSourceInput): Promise<HubResult<ApplyStatus>>;
  fromRun(command: string): Promise<HubResult<ComposeFromRun>>;
  /** The way back to the kept images after an update (HOST-032); absent in a fixture hides it. */
  back?: BackCalls;
}

export function composeApplyApi(hub: Pick<Hub, 'request'>): ApplyCalls {
  return {
    back: backApi(hub),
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
    cancel: async (id) => {
      const result = await hub.request(CANCEL, { id });
      return result.ok ? { ok: true, value: result.value.cancelApplicationApply ?? null } : result;
    },
    check: async (file) => {
      const result = await hub.request(CHECK, { file });
      return result.ok ? { ok: true, value: result.value.composeFileCheck } : result;
    },
    repositories: async (after) => {
      const result = await hub.request(REPOSITORIES, { after });
      if (!result.ok) return result;
      const { pageInfo } = result.value.projects;
      return { ok: true, value: { choices: readable(result.value), next: pageInfo.hasNextPage ? pageInfo.endCursor : null } };
    },
    sourceBranches: historyApi(hub).branches,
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

const BACK = graphql(`
  mutation HostingQueueBack($applicationId: ID!) {
    queueApplicationBack(applicationId: $applicationId) { id applicationId deviceId state reason health dataNotRestored }
  }
`);
const BACK_STATUS = graphql(`
  query HostingBackStatus($id: ID!) {
    applicationBack(id: $id) { id applicationId deviceId state reason health dataNotRestored }
  }
`);

/** The way back of an application to the images of its kept version (HOST-032, task H19). */
export type BackStatus = NonNullable<HostingBackStatusQuery['applicationBack']>;

export interface BackCalls {
  queue(applicationId: string): Promise<HubResult<BackStatus>>;
  status(id: string): Promise<HubResult<BackStatus | null>>;
}

export function backApi(hub: Pick<Hub, 'request'>): BackCalls {
  return {
    queue: async (applicationId) => {
      const result = await hub.request(BACK, { applicationId });
      return result.ok ? { ok: true, value: result.value.queueApplicationBack } : result;
    },
    status: async (id) => {
      const result = await hub.request(BACK_STATUS, { id });
      return result.ok ? { ok: true, value: result.value.applicationBack ?? null } : result;
    },
  };
}

export function backEnded(back: BackStatus): boolean {
  return back.state === 'done' || back.state === 'failed' || back.state === 'stopped' || back.state === 'refused';
}

/** What the operator reads about a way back; the result always says that data does not come back. */
export function backMessage(back: BackStatus): string {
  switch (back.state) {
    case 'queued': return 'Queued for the device.';
    case 'claimed':
    case 'preparing': return 'Preparing the earlier version.';
    case 'running': return 'Starting the earlier images on the device.';
    case 'finishing': return 'Checking application health.';
    case 'stopped': return 'The way back stopped.';
    case 'refused':
    case 'failed': return backFailure(back.reason);
    case 'done': return `${backHealth(back.health)} ${back.dataNotRestored === true ? 'The data in its volumes was not brought back.' : 'Data was not brought back.'}`;
    default: return 'Waiting for an update from the hub.';
  }
}

function backHealth(health: BackStatus['health']): string {
  if (health === 'healthy') return 'Back on the earlier images. The application is healthy.';
  if (health === 'unhealthy') return 'Back on the earlier images. The application reported an unhealthy service.';
  return health === 'no_check' ? 'Back on the earlier images. No health checks are configured.' : 'Back on the earlier images. Health is unconfirmed.';
}

function backFailure(cause: BackStatus['reason']): string {
  switch (cause) {
    case 'nothing_kept': return 'No earlier version is kept. Only an update that keeps the previous version can be undone, once.';
    case 'busy': return 'The device is busy with a container change. Try again when it is ready.';
    case 'orphan': return 'The device could not confirm the result. Check the application before you try again.';
    default: return cause == null ? 'The way back failed.' : `The way back failed (${cause.replaceAll('_', ' ')}).`;
  }
}
