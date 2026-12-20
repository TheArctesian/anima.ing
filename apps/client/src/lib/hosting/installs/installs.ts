import type { Container } from '$lib/containers/api';
import type { Tone } from '$lib/containers/rows';
import { failureMessage, type ApplyStatus } from '../compose/api';

/** HSE-025, HOST-071: the step of an install that runs, as its row words it. */
export type InstallStep = 'Waiting' | 'Getting files' | 'Checking files' | 'Pulling' | 'Starting' | 'Checking health' | 'Cancelled' | 'Failed';

/** One install that the operator started from this client, with the name that its row shows. */
export interface Install {
  readonly apply: ApplyStatus;
  readonly name: string;
  /** HOST-070: why the hub refused a cancel of the install, in words; absent when none was refused. */
  readonly refused?: string;
}

/** The row of an install at the top of its machine group (HSE-025). */
export interface InstallRow {
  readonly key: string;
  readonly applyId: string;
  readonly name: string;
  readonly step: InstallStep;
  readonly tone: Tone;
  /** The install ended: its row shows Dismiss. */
  readonly ended: boolean;
  /** The reason of a failure or of a cancel in words; empty while the install runs as asked. */
  readonly reason: string;
  /** HOST-071: when the operator queued the install, for the time since then. */
  readonly queuedAt: string;
  /** HOST-070: Cancel would cancel the install now. */
  readonly cancellable: boolean;
}

/** HOST-071: the steps that a machine writes to the log of an install (K10 Section 7), as a row words them. */
const STEPS: Readonly<Record<string, InstallStep>> = {
  fetch_files: 'Getting files',
  stage: 'Checking files',
  pull_and_start: 'Pulling',
  start: 'Starting',
  check_health: 'Checking health',
};

/**
 * HSE-025, R-825, HOST-071: the step of the install. The last step of its log names it; before the first, the state
 * does. While it prepares, the machine fetches the files; while it runs, the applications program pulls the images and
 * then starts the project; while it finishes, it waits for health. A done apply stays Starting until the machine reports
 * the application.
 */
export function installStep(apply: ApplyStatus): InstallStep {
  switch (apply.state) {
    case 'failed': return 'Failed';
    case 'stopped': return apply.reason === 'cancelled' ? 'Cancelled' : 'Failed';
    case 'done': return 'Starting';
    default: break;
  }
  const step = apply.step == null ? undefined : STEPS[apply.step];
  if (step !== undefined) return step;
  switch (apply.state) {
    case 'queued':
    case 'claimed':
    case 'preparing': return 'Waiting';
    case 'running': return 'Pulling';
    default: return 'Starting';
  }
}

/** The rows of the installs of one machine, until its containers carry the application of the install. */
export function installRows(installs: readonly Install[], machineId: string, containers: readonly Container[]): readonly InstallRow[] {
  const reported = new Set(containers.map((container) => container.managedApplicationId).filter((id) => id != null));
  return installs
    .filter(({ apply }) => apply.deviceId === machineId && !reported.has(apply.applicationId))
    .map(({ apply, name, refused }) => {
      const step = installStep(apply);
      const ended = step === 'Failed' || step === 'Cancelled';
      return {
        key: `${machineId}/install/${apply.id}`,
        applyId: apply.id,
        name,
        step,
        tone: step === 'Failed' ? 'down' : 'unknown',
        ended,
        reason: ended ? endWords(apply, step) : cancelWords(apply, refused),
        queuedAt: apply.queuedAt,
        cancellable: apply.cancellable,
      };
    });
}

function endWords(apply: ApplyStatus, step: InstallStep): string {
  if (step === 'Cancelled') return 'Cancelled. Nothing changed on the machine.';
  return apply.state === 'stopped' ? 'The install stopped before the application started.' : failureMessage(apply.reason);
}

/** HOST-070: what became of a cancel that the operator asked. */
function cancelWords(apply: ApplyStatus, refused: string | undefined): string {
  if (apply.cancel === 'ASKED') return 'Cancelling…';
  if (apply.cancel === 'REFUSED') return 'Too late to cancel: the new version is starting.';
  return refused ?? '';
}

/** HOST-070: the words of a refusal of the hub. */
export function refusalWords(refusal: string): string {
  if (refusal === 'PROJECT_STOPPED') return 'Too late to cancel: the new version is starting.';
  if (refusal === 'NOT_CANCELLABLE') return 'Not cancelled: update Anima on this machine to cancel a started install.';
  return 'Not cancelled: the install has ended.';
}

/** HOST-071: the time since the install was queued, in whole seconds, minutes and hours. */
export function elapsed(queuedAt: string, now: number): string {
  const seconds = Math.max(0, Math.floor((now - Date.parse(queuedAt)) / 1000));
  if (Number.isNaN(seconds)) return '';
  if (seconds < 60) return `${seconds} s`;
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} min ${seconds % 60} s`;
  return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}

/** The name of the project from the top-level `name:` of a Compose file, else a plain name for a new application. */
export function composeName(file: string): string {
  const line = /^name:\s*["']?([\w.-]+)["']?\s*$/m.exec(file);
  return line?.[1] ?? 'New application';
}
