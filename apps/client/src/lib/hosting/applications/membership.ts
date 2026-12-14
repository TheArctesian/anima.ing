import type { Container } from '$lib/containers/api';

/** H78. Identity comes from the managed report before the Compose label. */
export interface Membership {
  readonly key: string;
  readonly selectionId: string;
  readonly kind: 'managed' | 'project' | 'container';
  readonly members: readonly Container[];
}

function identity(container: Container): Omit<Membership, 'members'> {
  if (container.managedApplicationId !== null) {
    const id = container.managedApplicationId;
    return { kind: 'managed', key: `application/${id}`, selectionId: id };
  }
  if (container.composeProject !== null) {
    const name = container.composeProject;
    const encoded = new URLSearchParams([['project', name]]).toString().slice('project='.length);
    return { kind: 'project', key: `project/${name}`, selectionId: `project:${encoded}` };
  }
  return { kind: 'container', key: `container/${container.id}`, selectionId: `container:${container.id}` };
}

export function memberships(containers: readonly Container[]): readonly Membership[] {
  const groups = new Map<string, Omit<Membership, 'members'> & { members: Container[] }>();
  for (const container of containers) {
    const keys = identity(container);
    const group = groups.get(keys.key);
    if (group === undefined) groups.set(keys.key, { ...keys, members: [container] });
    else group.members.push(container);
  }
  return [...groups.values()];
}

export function runningMembers(members: readonly Container[]): number {
  return members.filter((member) => member.state === 'RUNNING').length;
}

/** Compose's reported state can cover containers outside a managed selection. */
export function observedState(members: readonly Container[], running: number): NonNullable<Container['composeProjectState']> {
  if (members.some((member) => member.state === 'RESTARTING' || member.state === 'DEAD')) return 'FAILING';
  if (members.some((member) => member.state === 'UNKNOWN')) return 'UNKNOWN';
  if (running === 0) return members.some((member) => member.state === 'PAUSED') ? 'PAUSED' : 'STOPPED';
  if (running < members.length) return 'PARTLY_RUNNING';
  return members.some((member) => member.health === 'UNHEALTHY') ? 'UNHEALTHY' : 'RUNNING';
}
