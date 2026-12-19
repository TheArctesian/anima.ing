import type { RolloutPlanRefusal } from '$lib/hub/generated/graphql';
import type { RolloutPlan } from '../api';
import { notConnectedLine } from './offer';

/** What the confirmation shows of the steps that the hub plans for the press (OD-W72 of daemon-and-hub-update-plan.md). */
export interface PlanView {
  /** The first machine by name, or null when the hub would refuse the start. */
  readonly first: string | null;
  /** The remaining steps, numbered from 2. */
  readonly steps: readonly { readonly number: number; readonly names: string }[];
  /** The machines of the steps that are not connected, as the hub reads them (ROL-039, ROL-040). */
  readonly away: string | null;
  readonly refusal: string | null;
}

const REFUSAL_WORDS: Readonly<Record<RolloutPlanRefusal, string>> = {
  NO_RELEASE: 'The hub holds no checked release of this version.',
  NO_MACHINE: 'No machine can take this release now.',
  FIRST_MACHINE: 'This machine cannot go first. Choose another one, or let the hub choose.',
  IN_PROGRESS: 'A rollout is in progress.',
};

type PlannedMachine = RolloutPlan['steps'][number]['machines'][number];

/** The hub's own computer goes alone in the last step and is never first (R-908 item 2). */
const named = (machine: PlannedMachine): string => (machine.hubComputer ? `${machine.deviceName}, the hub's own computer` : machine.deviceName);

const names = (machines: readonly PlannedMachine[]): string => machines.map(named).join(', ');

export function planView(plan: RolloutPlan): PlanView {
  const [first, ...rest] = plan.steps;
  const away = plan.steps.flatMap((step) => step.machines).filter((machine) => !machine.connected).length;
  return {
    first: first === undefined ? null : `${names(first.machines)} updates first.`,
    steps: rest.map((step, at) => ({ number: at + 2, names: names(step.machines) })),
    away: notConnectedLine(away),
    refusal: plan.refusal == null ? null : REFUSAL_WORDS[plan.refusal],
  };
}

/** The pace of a rollout that a person starts (ROL-026), before the remaining steps. */
export const THEN_LINE = 'Then, each step starts 10 minutes after the step before it passes its check:';

export const READING_LINE = 'Reading the planned steps from the hub.';

/** A fixed sentence: the start does not wait for the plan, and the hub plans the steps again when it starts. */
export const PLAN_FAILED_LINE = 'Could not read the planned steps. The hub plans them when the rollout starts.';
