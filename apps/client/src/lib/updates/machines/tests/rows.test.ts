import { expect, it } from 'vitest';
import { machineRows, versionOf } from '../rows/rows';
import { machine } from './machines.fixture';

it('ROL-022: one row for each device with an update, by name, with its version and its state in words', () => {
  const rows = machineRows([machine('b', 'bravo', 'AVAILABLE'), { ...machine('x', 'plain', 'UP_TO_DATE'), update: null }, machine('a', 'alpha', 'UP_TO_DATE')]);
  expect(rows.map((row) => [row.name, row.version, row.state])).toEqual([
    ['alpha', '0.2.4', 'Up to date'],
    ['bravo', '0.2.4', 'Update available'],
  ]);
});

it('ROL-028: Hold becomes Release hold on a held machine; a machine of Anima OS takes no hold', () => {
  const [held, os, rolled] = machineRows([
    machine('h', 'h', 'HELD', {}, { held: true }),
    machine('o', 'o', 'UPDATED_WITH_ANIMA_OS'),
    machine('r', 'r', 'ROLLED_BACK', {}, { cause: 'NO_CHECK' }),
  ]);
  expect(held?.holdLabel).toBe('Release hold');
  expect(os?.holdLabel).toBeNull();
  expect(rolled?.holdLabel).toBe('Hold');
});

it('ROL-032: Try again shows for Rolled back and Refused only, with the cause in the state', () => {
  const rows = machineRows([machine('r', 'r', 'ROLLED_BACK', {}, { cause: 'START_FAILED' }), machine('f', 'f', 'REFUSED', {}, { cause: 'NO_SPACE' }), machine('u', 'u', 'UPDATING')]);
  expect(rows.map((row) => [row.name, row.canTryAgain, row.state])).toEqual([
    ['f', true, 'Refused: there is no space for the new file'],
    ['r', true, 'Rolled back: the new version did not start'],
    ['u', false, 'Updating'],
  ]);
});

it('ROL-051: a daemon built with no release version says so, never 0.1.0', () => {
  expect(versionOf({ daemonVersion: null, daemonBuild: { versionKnown: false, updater: 'UNIT' } })).toBe('Unknown version');
  expect(versionOf({ daemonVersion: null, daemonBuild: null })).toBe('Version not known');
});
