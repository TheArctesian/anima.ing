import type { RolloutState } from '$lib/hub/generated/graphql';
import type { Machine, Rollout, UpdateSetting } from '../api';
import { windowOpen } from '../automatic/window';
import { plural, stateLine } from '../words';

const MINUTE = 60_000;
/** The wait after a good step (ROL-026) and after the first step of an automatic rollout (ROL-047). */
const AFTER_STEP = 10 * MINUTE;
const AFTER_FIRST_STEP_AUTOMATIC = 60 * MINUTE;

const STATE_WORDS: Readonly<Record<RolloutState, string>> = {
  RUNNING: 'Running',
  PAUSED: 'Paused',
  STOPPED: 'Stopped',
  ROLLED_BACK: 'Rolled back',
  FINISHED: 'Done',
};

export const rolloutStateWords = (state: RolloutState): string => STATE_WORDS[state];

export const startedBy = (rollout: Rollout): string => (rollout.automatic ? 'Started by the hub' : 'Started by a person');

export interface StepView {
  readonly number: number;
  /** The words of the step, never a colour only. */
  readonly status: string;
  readonly machines: readonly { readonly id: string; readonly name: string; readonly state: string }[];
}

/** The steps in order, each with its machines by name and the update state of each machine in words (ROL-023). */
export function stepViews(rollout: Rollout, machines: readonly Machine[]): readonly StepView[] {
  const byId = new Map(machines.map((machine) => [machine.id, machine]));
  return rollout.steps.map((step, at) => ({
    number: at + 1,
    status: step.goodAt != null ? 'Passed its check' : step.startedAt != null ? 'In progress' : 'Not started',
    machines: step.devices.map((id) => {
      const machine = byId.get(id);
      const update = machine?.update;
      return { id, name: machine?.name ?? 'A machine that is not in the list', state: update == null ? 'No update state' : stateLine(update.state, update.cause) };
    }),
  }));
}

function inTime(milliseconds: number): string {
  const minutes = Math.ceil(milliseconds / MINUTE);
  if (minutes < 1) return 'in less than a minute';
  if (minutes < 60) return `in ${plural(minutes, 'minute', 'minutes')}`;
  const rest = minutes % 60;
  return `in ${plural(Math.floor(minutes / 60), 'hour', 'hours')}${rest === 0 ? '' : ` ${plural(rest, 'minute', 'minutes')}`}`;
}

/** The line of an automatic rollout that "Off" holds: its started step ends, and it goes on when the setting is on again (OD-W74). */
export const HELD_BY_OFF_LINE = 'No new step starts while "Update automatically" is Off. The rollout goes on when it is on again.';

/**
 * When the next step starts: 10 minutes after a good step, 1 hour after the first step of an automatic rollout (ROL-026, ROL-047);
 * an automatic rollout starts a step only while "Update automatically" is on (OD-W74) and in its window (ROL-048). Null when no step
 * waits.
 */
export function nextStepLine(rollout: Rollout, now: Date, setting: UpdateSetting): string | null {
  if (rollout.state === 'PAUSED') return 'Paused. The next step starts after Continue.';
  if (rollout.state !== 'RUNNING') return null;
  const next = rollout.steps.findIndex((step) => step.startedAt == null);
  if (next < 0) return null;
  if (rollout.automatic && setting.automatically === 'OFF') return HELD_BY_OFF_LINE;
  const before = rollout.steps[next - 1];
  if (before === undefined) return 'The first step starts now.';
  if (before.goodAt == null) return 'The next step starts after the step before it passes its check.';
  const wait = rollout.automatic && next === 1 ? AFTER_FIRST_STEP_AUTOMATIC : AFTER_STEP;
  const at = new Date(Date.parse(before.goodAt) + wait);
  const start = at > now ? at : now;
  if (rollout.automatic && !windowOpen(setting.window, start)) return 'The next step waits for the window of automatic updates.';
  return at > now ? `The next step starts ${inTime(at.getTime() - now.getTime())}.` : 'The next step starts now.';
}

/** The machine that stopped the rollout, and why, in the words of its update state (ROL-027). */
export function stoppedLine(rollout: Rollout, machines: readonly Machine[]): string | null {
  if (rollout.state !== 'STOPPED' || rollout.stoppedFor == null) return null;
  const machine = machines.find((each) => each.id === rollout.stoppedFor);
  if (machine === undefined) return 'The rollout stopped for a machine that is not in the list.';
  const update = machine.update;
  return `The rollout stopped for ${machine.name}. ${update == null ? 'It has no update state.' : `${stateLine(update.state, update.cause)}.`}`;
}

/**
 * The buttons that a rollout state allows (ROL-022, ROL-027). A rollout that stopped for a machine is still open at the hub, so
 * "Stop" ends it and keeps the machines that updated (OD-ROL-11).
 */
export function allowed(rollout: Rollout): { readonly pause: boolean; readonly continues: boolean; readonly stop: boolean; readonly rollBack: boolean } {
  const { state, stoppedFor } = rollout;
  const halted = state === 'STOPPED' && stoppedFor != null;
  return {
    pause: state === 'RUNNING',
    continues: state === 'PAUSED' || halted,
    stop: state === 'RUNNING' || state === 'PAUSED' || halted,
    rollBack: state === 'RUNNING' || state === 'PAUSED' || state === 'STOPPED',
  };
}

/**
 * The rollout that this view saw last, kept after the hub answers null for it. If it was open, it ended in the state that the
 * hub last returned, or finished when none was returned after a stop or a roll back.
 */
export function afterEnd(last: Rollout): Rollout {
  return last.state === 'RUNNING' || last.state === 'PAUSED' ? { ...last, state: 'FINISHED' } : last;
}

/** One line for an ended rollout, for example "Done. 2 machines wait." (ROL-039). */
export function summaryLine(rollout: Rollout, machines: readonly Machine[]): string {
  if (rollout.state === 'ROLLED_BACK') return `Rolled back. Each updated machine went back to its previous version.`;
  if (rollout.state === 'STOPPED') return `Stopped. The machines that have ${rollout.version} keep it.`;
  const waiting = machines.filter((machine) => machine.update?.state === 'NOT_CONNECTED').length;
  return waiting === 0 ? `Done. ${rollout.version} is on each machine that took part.` : `Done. ${plural(waiting, 'machine waits', 'machines wait')}.`;
}

