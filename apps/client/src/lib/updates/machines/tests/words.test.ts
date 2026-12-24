import { expect, it } from 'vitest';
import type { DeviceUpdateState } from '$lib/hub/generated/graphql';
import { compareVersions, releaseHostLines, stateLine, versionsSentence } from '../words';

it('ROL-022, K8 8.4: each of the 12 states and the one of Anima OS has the words of the plan, in the order of the tests', () => {
  const states: readonly DeviceUpdateState[] = ['ENROL_AGAIN', 'UPDATED_WITH_ANIMA_OS', 'MANUAL_INSTALLATION', 'SET_OFF', 'HELD', 'REFUSED', 'ROLLED_BACK', 'NOT_CONNECTED', 'UPDATING', 'CHECKING', 'WAITING_FOR_STEP', 'AVAILABLE', 'UP_TO_DATE'];
  const words = states.map((state) => stateLine(state, null));
  expect(words).toEqual([
    'Enrol again',
    'Updated with Anima OS',
    'Needs a manual installation',
    'Set off at the machine',
    'Held',
    'Refused',
    'Rolled back',
    'Waiting: not connected',
    'Updating',
    'Checking',
    'Waiting for its step',
    'Update available',
    'Up to date',
  ]);
});

it('ROL-031, ROL-011: Rolled back and Refused give their cause in words, never a code', () => {
  expect(stateLine('ROLLED_BACK', 'START_FAILED')).toBe('Rolled back: the new version did not start');
  expect(stateLine('REFUSED', 'FILE_MISMATCH')).toBe('Refused: the file is not the one in the record');
  expect(stateLine('REFUSED', 'FAILED')).not.toMatch(/[A-Z]_[A-Z]/u);
});

it('ROL-051: the versions in use are one sentence, and a machine with no known version is counted apart', () => {
  expect(versionsSentence([{ version: '0.2.4', machines: 5 }, { version: '0.2.3', machines: 2 }])).toBe('5 machines have 0.2.4. 2 machines have 0.2.3.');
  expect(versionsSentence([{ version: '0.2.4', machines: 1 }, { version: null, machines: 2 }])).toBe('1 machine has 0.2.4. 2 machines have an unknown version.');
  expect(versionsSentence([])).toBe('No machine reports a version.');
});

it('ROL-006, R-908 item 3: a fault of the release host is a fixed sentence, and each missing release is named', () => {
  expect(releaseHostLines(null)).toEqual([]);
  expect(releaseHostLines({ at: 'x', fault: null, missing: [] })).toEqual([]);
  expect(releaseHostLines({ at: 'x', fault: 'UNREACHABLE', missing: [{ version: '0.8.38', target: 'linux-x86_64' }] })).toEqual([
    'The release host did not answer.',
    '0.8.38 for linux-x86_64 is not on the release host.',
  ]);
});

it('ROL-012: versions compare by their numbers, and a pre-release is lower than its release', () => {
  expect(compareVersions('0.10.0', '0.9.9')).toBeGreaterThan(0);
  expect(compareVersions('0.2.4', '0.2.4')).toBe(0);
  expect(compareVersions('0.3.0-nightly', '0.3.0')).toBeLessThan(0);
  expect(compareVersions('0.3', '0.3.0')).toBe(0);
});
