import type { Container } from '$lib/containers/api';
import type { Tone } from '$lib/containers/rows';
import { failureMessage, type ApplyStatus } from '../compose/api';

/** HSE-025: the step of an install that runs, as its row words it. */
export type InstallStep = 'Waiting' | 'Pulling' | 'Starting' | 'Failed';

/** One install that the operator started from this client, with the name that its row shows. */
export interface Install {
  readonly apply: ApplyStatus;
  readonly name: string;
}

/** The row of an install at the top of its machine group (HSE-025). */
export interface InstallRow {
  readonly key: string;
  readonly applyId: string;
  readonly name: string;
  readonly step: InstallStep;
  readonly tone: Tone;
  /** The reason of a failure in words; empty while the install runs. */
  readonly reason: string;
}

/**
 * HSE-025, R-NEW-h58k1: the step from the state of the apply. While it prepares, the machine fetches the files; while it
 * runs, the applications program pulls the images and then starts the project; while it finishes, it waits for health. A
 * done apply stays Starting until the machine reports the application.
 */
export function installStep(apply: ApplyStatus): InstallStep {
  switch (apply.state) {
    case 'queued':
    case 'claimed':
    case 'preparing': return 'Waiting';
    case 'running': return 'Pulling';
    case 'failed':
    case 'stopped': return 'Failed';
    default: return 'Starting';
  }
}

/** The rows of the installs of one machine, until its containers carry the application of the install. */
export function installRows(installs: readonly Install[], machineId: string, containers: readonly Container[]): readonly InstallRow[] {
  const reported = new Set(containers.map((container) => container.managedApplicationId).filter((id) => id != null));
  return installs
    .filter(({ apply }) => apply.deviceId === machineId && !reported.has(apply.applicationId))
    .map(({ apply, name }) => {
      const step = installStep(apply);
      return {
        key: `${machineId}/install/${apply.id}`,
        applyId: apply.id,
        name,
        step,
        tone: step === 'Failed' ? 'down' : 'unknown',
        reason: step === 'Failed' ? stoppedOrFailed(apply) : '',
      };
    });
}

function stoppedOrFailed(apply: ApplyStatus): string {
  return apply.state === 'stopped' ? 'The install stopped before the application started.' : failureMessage(apply.reason);
}

/** The name of the project from the top-level `name:` of a Compose file, else a plain name for a new application. */
export function composeName(file: string): string {
  const line = /^name:\s*["']?([\w.-]+)["']?\s*$/m.exec(file);
  return line?.[1] ?? 'New application';
}
