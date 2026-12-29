import type { Container } from '$lib/containers/api';
import { memberships, observedState, runningMembers, type Membership } from '$lib/hosting/applications/membership';
import { MOST, type App, type Apps, type AppState } from '../home';

type ProjectState = NonNullable<Container['composeProjectState']>;

const STATES: Readonly<Record<ProjectState, AppState>> = {
  RUNNING: 'running',
  UNHEALTHY: 'unhealthy',
  PARTLY_RUNNING: 'partly-running',
  FAILING: 'failing',
  PAUSED: 'paused',
  STOPPED: 'stopped',
  UNKNOWN: 'unknown',
};

const URGENCY: readonly AppState[] = ['failing', 'unhealthy', 'partly-running', 'unknown', 'paused', 'stopped', 'running'];

/** The applications of the Hosting list of one machine (HOST-034), the ones in trouble first. */
export function apps(containers: readonly Container[]): Apps {
  const items = memberships(containers).map((group) => app(group, containers))
    .sort((a, b) => URGENCY.indexOf(a.state) - URGENCY.indexOf(b.state) || a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
  const count = (...states: readonly AppState[]): number => items.filter((item) => states.includes(item.state)).length;
  return {
    running: count('running'),
    stopped: count('stopped', 'paused'),
    unhealthy: count('unhealthy', 'partly-running', 'failing'),
    unknown: count('unknown'),
    items: items.slice(0, MOST.apps),
    more: Math.max(0, items.length - MOST.apps),
  };
}

function app(group: Membership, containers: readonly Container[]): App {
  const { members } = group;
  const projects = members.flatMap((member) => member.composeProject ?? []).sort();
  const names = members.map((member) => member.name).sort();
  return { id: group.selectionId, name: projects[0] ?? names[0] ?? group.selectionId, state: STATES[projectState(members, containers)] };
}

/** Compose's own state (HOST-019) counts only when the application is the whole project. */
function projectState(members: readonly Container[], containers: readonly Container[]): ProjectState {
  const observed = observedState(members, runningMembers(members));
  const project = members[0]?.composeProject ?? null;
  if (project === null) return observed;
  const whole = members.every((member) => member.composeProject === project)
    && containers.filter((container) => container.composeProject === project).length === members.length;
  return whole ? members[0]?.composeProjectState ?? observed : observed;
}
