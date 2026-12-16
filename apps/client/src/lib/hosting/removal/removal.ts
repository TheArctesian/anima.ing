import type { HubError } from '$lib/hub/hub';
import type { RemovalStatus } from './api';

const plural = (n: number, word: string): string => `${String(n)} ${word}${n === 1 ? '' : 's'}`;

/** The operator typed the name of the application, as it is shown. */
export function confirmed(typed: string, name: string): boolean {
  return typed.trim() === name;
}

/** Only an explicit refusal establishes that another attempt cannot duplicate a queued job. */
export function uncertainRemoval(code: HubError['code']): boolean {
  return !['CONFLICT', 'FORBIDDEN', 'NOT_FOUND', 'UNAUTHENTICATED', 'VALIDATION', 'unserved'].includes(code);
}

export function ended(status: RemovalStatus): boolean {
  return ['done', 'failed', 'stopped', 'refused'].includes(status.state);
}

export function removalMessage(status: RemovalStatus): string {
  switch (status.state) {
    case 'queued': return 'Queued for the machine.';
    case 'claimed':
    case 'preparing': return 'The machine checks the removal.';
    case 'running':
    case 'finishing': return 'Removing.';
    case 'stopped': return 'The removal stopped. Check the application before you try again.';
    case 'done': return removedMessage(status.removed);
    default: return failureMessage(status.reason);
  }
}

function removedMessage(removed: RemovalStatus['removed']): string {
  if (removed == null) return 'Removal completed. The machine did not report the removed resources.';
  const parts = [plural(removed.containers.count, 'container'), plural(removed.networks.count, 'network')];
  if (removed.images != null) parts.push(plural(removed.images.count, 'image'));
  return `Removed ${parts.join(', ')}.`;
}

export function storageMessage(status: RemovalStatus): string | null {
  if (status.state !== 'done') return null;
  if (!status.volumes) return 'Removal used the retain-data option for managed volumes, bind data and retained copies. This does not preserve private application files such as stored Compose revisions.';
  const count = status.removed?.volumes?.count;
  const observed = count === undefined
    ? 'The machine returned no volume count.'
    : `The machine reported a volume count of ${String(count)}.`;
  return `${observed} Check the machine to confirm which named volumes and bind data remain.`;
}

function failureMessage(reason: string | null | undefined): string {
  switch (reason) {
    case 'not_at_machine': return 'The machine does not let the hub delete volumes. Turn on "The hub may delete volumes" on the machine, or remove the application without its volumes.';
    case 'busy': return 'The machine is busy with a container change or local maintenance. Try again when it is ready.';
    case 'migration_held': return 'Finish the local Podman cutover checks on this machine, then try again.';
    case 'applications_off': return '"Manage applications" is off on this machine.';
    case 'orphan': return 'The machine could not confirm the removal. Check the application before you try again.';
    default: return reason == null ? 'The removal failed.' : `The removal failed (${reason.replaceAll('_', ' ')}).`;
  }
}
