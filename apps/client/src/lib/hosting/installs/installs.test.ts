import { describe, expect, it } from 'vitest';
import { APPLY_PROGRESS, container } from '$lib/containers/containers.fixture';
import type { ApplyStatus } from '../compose/api';
import { composeName, elapsed, installRows, installStep } from './installs';

const apply = (state: string, reason: string | null = null, change: Partial<ApplyStatus> = {}): ApplyStatus => ({ id: `apply-${state}`, applicationId: `app-${state}`, deviceId: 'm-pop', state, reason, health: null, ...APPLY_PROGRESS, ...change });

describe('HSE-025: the row of an install that runs', () => {
  it('words each state of the apply as Waiting, Pulling, Starting or Failed', () => {
    expect(['queued', 'claimed', 'preparing', 'running', 'finishing', 'done', 'failed', 'stopped'].map((state) => installStep(apply(state)))).toEqual(['Waiting', 'Waiting', 'Waiting', 'Pulling', 'Starting', 'Starting', 'Failed', 'Failed']);
  });

  it('keeps the row on its machine until a container of the machine carries the application, and gives the reason of a failure', () => {
    const installs = [{ apply: apply('running'), name: 'tracks' }, { apply: apply('failed', 'name_taken'), name: 'wiki' }];
    expect(installRows(installs, 'm-nas', [])).toEqual([]);
    const rows = installRows(installs, 'm-pop', [container({ managedApplicationId: 'app-running' })]);
    expect(rows.map((row) => [row.name, row.step, row.tone, row.reason])).toEqual([['wiki', 'Failed', 'down', 'The Compose project belongs to another folder on this device.']]);
  });

  it('HOST-071: words the last step that the machine sent, and the time since the install was queued', () => {
    const steps = ['fetch_files', 'stage', 'pull_and_start', 'start', 'check_health', 'later_step'];
    expect(steps.map((step) => installStep(apply('running', null, { step })))).toEqual(['Getting files', 'Checking files', 'Pulling', 'Starting', 'Checking health', 'Pulling']);
    expect(installStep(apply('failed', 'busy', { step: 'stage' }))).toBe('Failed');
    const queued = Date.parse(APPLY_PROGRESS.queuedAt);
    expect([0, 59_999, 65_000, 3_725_000].map((after) => elapsed(APPLY_PROGRESS.queuedAt, queued + after))).toEqual(['0 s', '59 s', '1 min 5 s', '1 h 2 min']);
  });

  it('HOST-070: a cancelled install ends with nothing changed, and an asked or refused cancel is said on its row', () => {
    const installs = [
      { apply: apply('stopped', 'cancelled', { cancel: 'CANCELLED' }), name: 'tracks' },
      { apply: apply('running', null, { cancel: 'ASKED', step: 'pull_and_start' }), name: 'wiki' },
      { apply: apply('finishing', null, { cancel: 'REFUSED', step: 'start' }), name: 'notes' },
      { apply: apply('queued', null, { cancellable: true }), name: 'feeds' },
    ];
    const rows = installRows(installs, 'm-pop', []);
    expect(rows.map((row) => [row.name, row.step, row.ended, row.cancellable, row.reason])).toEqual([
      ['tracks', 'Cancelled', true, false, 'Cancelled. Nothing changed on the machine.'],
      ['wiki', 'Pulling', false, false, 'Cancelling…'],
      ['notes', 'Starting', false, false, 'Too late to cancel: the new version is starting.'],
      ['feeds', 'Waiting', false, true, ''],
    ]);
  });

  it('names the install by the top-level name of its Compose file', () => {
    expect(composeName('services:\n  app:\n    image: x\nname: "tracks"\n')).toBe('tracks');
    expect(composeName('services:\n  app:\n    name: inner\n')).toBe('New application');
  });
});
