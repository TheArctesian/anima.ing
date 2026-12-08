import type { DockerPruneMember } from '$lib/hub/generated/graphql';
import type { ContainerStorage } from '$lib/containers/api';
import type { PruneStatus } from './api';

export interface Choice {
  member: DockerPruneMember;
  label: string;
  line: string;
  /** The `type` of the usage row of Docker that says what this choice can free. */
  usage: string | null;
}

/** K10 Section 6.4.10. There is no volume: a volume goes only with its application. */
export const CHOICES: readonly Choice[] = [
  { member: 'CONTAINERS', label: 'Stopped containers', line: 'The stopped containers of the applications that Anima installed.', usage: 'Containers' },
  { member: 'NETWORKS', label: 'Unused networks', line: 'The networks of an application that no container uses.', usage: null },
  { member: 'IMAGES', label: 'Unused images', line: 'The images pulled for an application that no container uses.', usage: 'Images' },
];

/** What Docker says a choice can free, or null when it gives no figure. Anima may free less: it keeps what is protected. */
export function freeable(storage: ContainerStorage | null, choice: Choice): string | null {
  if (storage === null || choice.usage === null) return null;
  return storage.usage.find((row) => row.type === choice.usage)?.reclaimable ?? null;
}

export function ended(prune: PruneStatus): boolean {
  return prune.state === 'done' || prune.state === 'failed' || prune.state === 'stopped';
}

export function pruneMessage(prune: PruneStatus): string {
  switch (prune.state) {
    case 'queued': return 'Queued for the machine.';
    case 'done': return 'Cleaned up.';
    case 'stopped': return 'The clean-up stopped.';
    case 'failed':
      if (prune.reason === 'busy') return 'The machine is busy with a container change. Try again when it is ready.';
      if (prune.reason === 'applications_off') return 'Manage applications is off on this machine.';
      return prune.reason == null ? 'The clean-up failed.' : `The clean-up failed (${prune.reason.replaceAll('_', ' ')}).`;
    default: return 'Cleaning up on the machine.';
  }
}

/** One line for each kind that the machine counted. */
export function removedLines(prune: PruneStatus): string[] {
  const removed = prune.removed;
  if (removed == null) return [];
  const lines: [string, { count: number } | null | undefined][] = [
    ['containers', removed.containers],
    ['networks', removed.networks],
    ['images', removed.images],
  ];
  return lines.flatMap(([word, part]) => (part == null ? [] : [`${part.count} ${word} removed`]));
}
