import type { RemovalStatus } from './api';

/** What the operator asks a removal to take beside the containers and the networks (K10 Section 6.4.8). */
export interface Choice {
  readonly volumes: boolean;
  readonly images: boolean;
}

/** One line of what a removal loses or keeps (HSE-026). `gone` marks data that cannot come back. */
export interface Loss {
  readonly label: 'Goes' | 'Stays';
  readonly text: string;
  readonly gone: boolean;
}

const plural = (n: number, word: string): string => `${String(n)} ${word}${n === 1 ? '' : 's'}`;

/** The volumes that Compose made for the project: Compose names each `<project>_<volume>`. */
export function projectVolumes(project: string, volumes: readonly { readonly name: string }[]): readonly string[] {
  return volumes.map((volume) => volume.name).filter((name) => name.startsWith(`${project}_`)).sort();
}

/**
 * HSE-026: what goes and what stays, with the containers and the volumes by name. `volumes` is null while the
 * volumes of the machine are not read.
 */
export function losses(containers: readonly string[], volumes: readonly string[] | null, choice: Choice): readonly Loss[] {
  const lines: Loss[] = [
    { label: 'Goes', text: `${plural(containers.length, 'container')}: ${containers.join(', ')}. The networks of the project.`, gone: false },
  ];
  const named = volumes === null ? 'The volumes of the project' : volumes.length === 0 ? 'No volume of the project' : `Volumes: ${volumes.join(', ')}`;
  if (choice.volumes) lines.push({ label: 'Goes', text: `${named}, with their data. The bind folders of the application.`, gone: true });
  else lines.push({ label: 'Stays', text: `${named}, with their data.`, gone: false });
  lines.push(choice.images
    ? { label: 'Goes', text: 'The images pulled for it that no other container uses.', gone: false }
    : { label: 'Stays', text: 'The images, which a later install can use again.', gone: false });
  return lines;
}

/** The operator typed the name of the application, as it is shown. */
export function confirmed(typed: string, name: string): boolean {
  return typed.trim() === name;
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
  if (removed == null) return 'Removed.';
  const parts = [plural(removed.containers.count, 'container'), plural(removed.networks.count, 'network')];
  if (removed.volumes != null) parts.push(plural(removed.volumes.count, 'volume'));
  if (removed.images != null) parts.push(plural(removed.images.count, 'image'));
  return `Removed ${parts.join(', ')}.`;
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
