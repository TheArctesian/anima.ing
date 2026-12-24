import type { DeviceUpdateState, ReleaseHostFault, UpdateCause } from '$lib/hub/generated/graphql';
import type { Updates } from './api';

/** The words of each state of K8 Section 8.4, as the plan names them; a state is never shown by colour alone (UI-003). */
const STATE_WORDS: Readonly<Record<DeviceUpdateState, string>> = {
  ENROL_AGAIN: 'Enrol again',
  UPDATED_WITH_ANIMA_OS: 'Updated with Anima OS',
  MANUAL_INSTALLATION: 'Needs a manual installation',
  SET_OFF: 'Set off at the machine',
  HELD: 'Held',
  REFUSED: 'Refused',
  ROLLED_BACK: 'Rolled back',
  NOT_CONNECTED: 'Waiting: not connected',
  UPDATING: 'Updating',
  CHECKING: 'Checking',
  WAITING_FOR_STEP: 'Waiting for its step',
  AVAILABLE: 'Update available',
  UP_TO_DATE: 'Up to date',
};

/** The fixed codes of K8 Section 8.1, in words; the machine's own text is never shown (LOG-007). */
const CAUSE_WORDS: Readonly<Record<UpdateCause, string>> = {
  RECORD_SIGNATURE: 'the signature of the release record is not good',
  RECORD_MISMATCH: 'the record names a different version or program',
  FILE_MISMATCH: 'the file is not the one in the record',
  LOWER_VERSION: 'the version is lower than the one it runs',
  NOT_REPLACEABLE: 'the release cannot replace its version',
  FETCH_FAILED: 'the file did not arrive whole',
  NO_SPACE: 'there is no space for the new file',
  START_FAILED: 'the new version did not start',
  NO_CHECK: 'the new version passed no check in 3 minutes',
  ASKED: 'the hub asked for the previous version',
  FAILED: 'a cause that this version does not know',
};

const FAULT_WORDS: Readonly<Record<ReleaseHostFault, string>> = {
  ADDRESS: 'The address of the release host is not valid.',
  UNREACHABLE: 'The release host did not answer.',
  STATUS: 'The release host answered with an error.',
  REFUSED: 'The hub refused what the release host sent.',
  DISK: 'The hub could not keep the release on its disk.',
  LATE: 'The release host answered too late.',
};

/** "Rolled back: the new version did not start"; the cause shows only for the two states that have one. */
export function stateLine(state: DeviceUpdateState, cause: UpdateCause | null | undefined): string {
  const words = STATE_WORDS[state];
  return cause == null ? words : `${words}: ${CAUSE_WORDS[cause]}`;
}

export const stateWords = (state: DeviceUpdateState): string => STATE_WORDS[state];

export const causeWords = (cause: UpdateCause): string => CAUSE_WORDS[cause];

export const plural = (count: number, one: string, many: string): string => `${String(count)} ${count === 1 ? one : many}`;

/** "5 machines have 0.2.4. 2 machines have 0.2.3."; a machine whose version is not known is counted apart. */
export function versionsSentence(counts: Updates['versionsInUse']): string {
  if (counts.length === 0) return 'No machine reports a version.';
  return counts
    .map(({ version, machines }) => `${plural(machines, 'machine has', 'machines have')} ${version ?? 'an unknown version'}.`)
    .join(' ');
}

/** The newest read of the release host, in words; the host's own text never reaches the page (LOG-007). */
export function releaseHostLines(host: Updates['releaseHost']): readonly string[] {
  if (host == null) return [];
  const fault = host.fault == null ? [] : [FAULT_WORDS[host.fault]];
  return [...fault, ...host.missing.map(({ version, target }) => `${version} for ${target} is not on the release host.`)];
}

/** The numbers of a version, with a pre-release lower than its release; null when it has none (a version the hub does not name so). */
function parts(version: string): { numbers: readonly number[]; pre: boolean } | null {
  const [core = '', pre] = version.split('-', 2);
  const numbers = core.split('.').map(Number);
  return numbers.every(Number.isInteger) ? { numbers, pre: pre !== undefined } : null;
}

/** Negative when `a` is lower than `b`; zero when they are the same or not versions. */
export function compareVersions(a: string, b: string): number {
  const left = parts(a);
  const right = parts(b);
  if (left === null || right === null) return 0;
  for (let at = 0; at < Math.max(left.numbers.length, right.numbers.length); at += 1) {
    const difference = (left.numbers[at] ?? 0) - (right.numbers[at] ?? 0);
    if (difference !== 0) return difference;
  }
  return Number(right.pre) - Number(left.pre);
}
