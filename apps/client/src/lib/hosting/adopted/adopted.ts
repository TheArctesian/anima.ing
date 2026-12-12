import type { AdoptedApplyInput } from '$lib/hub/generated/graphql';
import type { AdoptedStatus } from './api';

/**
 * HOST-031: what the machine reports of a Compose project that Anima did not install. `unknown` when the machine
 * has not said; the actions are then offered and the machine refuses a project that is not adopted (`not_adopted`).
 */
export type Adoption = 'adopted' | 'not-adopted' | 'unknown';

/** The four actions of an adopted project; Update is an up that gets the newest images first (R-232). */
export type AdoptedChoice = 'start' | 'stop' | 'restart' | 'update';

export const CHOICES: readonly { readonly choice: AdoptedChoice; readonly label: string }[] = [
  { choice: 'start', label: 'Start' },
  { choice: 'stop', label: 'Stop' },
  { choice: 'restart', label: 'Restart' },
  { choice: 'update', label: 'Update' },
];

/** K10 Section 6.4.7: what the operator reads before a Start or an Update of an adopted project (R-232, R-235). */
export const CONFIRM_SENTENCES: readonly string[] = [
  'Anima can start, stop and update this stack. Anima starts this file as it is at that moment, and does not check if it changed. An update gets the newest images that the stack names and starts them. Anima does not check what those images do, and this stack runs with the rights that its file gives it.',
  'Anima starts this stack with no variable of your shell and with no registry login of yours.',
];

export const ADOPT_AT_MACHINE = 'Adopt it at the machine';
export const ADOPT_EXPLAINED = 'The owner adopts a project in the applications program of the machine. Anima can then start, stop and update it in place; Anima never changes its file.';

/** Null for a project that Anima installed: its own controls apply, not these. */
export function adoption(project: { readonly managedApplicationId: string | null; readonly adopted: boolean | null }): Adoption | null {
  if (project.managedApplicationId !== null) return null;
  if (project.adopted === null) return 'unknown';
  return project.adopted ? 'adopted' : 'not-adopted';
}

/** A project that the machine reports not adopted has no action. */
export function offersActions(state: Adoption): boolean {
  return state !== 'not-adopted';
}

/** "Adopt it at the machine" shows when the machine reports the project not adopted, or refused it as not adopted. */
export function asksAdoption(state: Adoption, status: AdoptedStatus | null): boolean {
  return state === 'not-adopted' || status?.reason === 'not_adopted';
}

/** Start and Update start the file as it is now, so the operator confirms them first. */
export function confirms(choice: AdoptedChoice): boolean {
  return choice === 'start' || choice === 'update';
}

/** The hub takes pull only with UP. */
export function adoptedInput(deviceId: string, project: string, choice: AdoptedChoice): AdoptedApplyInput {
  switch (choice) {
    case 'start': return { deviceId, project, action: 'UP', pull: false };
    case 'update': return { deviceId, project, action: 'UP', pull: true };
    case 'stop': return { deviceId, project, action: 'STOP', pull: false };
    case 'restart': return { deviceId, project, action: 'RESTART', pull: false };
  }
}

/** A receipt follows the original target and action even when the next read fails. */
export function isForAction(receipt: AdoptedStatus, action: AdoptedApplyInput): boolean {
  return receipt.deviceId === action.deviceId && receipt.project === action.project
    && receipt.action === action.action && receipt.pull === (action.pull ?? false);
}

export function ended(status: AdoptedStatus): boolean {
  return ['done', 'failed', 'stopped', 'refused'].includes(status.state);
}

export function adoptedMessage(status: AdoptedStatus): string {
  switch (status.state) {
    case 'queued': return 'Queued for the machine.';
    case 'claimed':
    case 'preparing': return 'The machine checks the project.';
    case 'running': return status.pull ? 'Getting the newest images and starting the stack.' : 'The machine runs Compose.';
    case 'finishing': return status.action === 'STOP'
      ? 'Confirming that the stack stopped.'
      : 'Waiting for the stack to be healthy.';
    case 'stopped': return 'The action stopped. Check the project before you try again.';
    case 'done': return `${DONE[status.pull ? 'update' : status.action]} ${healthMessage(status.health)}`;
    default: return refusalMessage(status.reason);
  }
}

const DONE: Readonly<Record<AdoptedStatus['action'] | 'update', string>> = { UP: 'Started.', STOP: 'Stopped.', RESTART: 'Restarted.', update: 'Updated.' };

function healthMessage(health: string | null): string {
  switch (health) {
    case 'healthy': return 'The stack is healthy.';
    case 'unhealthy': return 'A service of the stack is not healthy.';
    case 'no_check': return 'The stack has no health check.';
    case 'not_waited': return 'Anima did not wait for its health.';
    default: return 'Its health is not known.';
  }
}

export function refusalMessage(reason: string | null): string {
  switch (reason) {
    case 'not_adopted': return 'The machine did not adopt this project. Adopt it at the machine, then try again.';
    case 'protected': return 'The owner protected this project at the machine, so Anima does not change it.';
    case 'busy': return 'The machine is busy with a container change or local maintenance. Try again when it is ready.';
    case 'applications_off': return '"Manage applications" is off on this machine.';
    case 'migration_held': return 'Finish the local Podman cutover checks on this machine, then try again.';
    case 'limit_disk': return 'The machine has too little free disk for this action.';
    case 'orphan': return 'The machine could not confirm the result. Check the project before you try again.';
    default: return reason === null ? 'The action failed.' : `The action failed (${reason.replaceAll('_', ' ')}).`;
  }
}
