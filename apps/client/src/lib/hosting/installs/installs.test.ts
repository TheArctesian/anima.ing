import { describe, expect, it } from 'vitest';
import { container } from '$lib/containers/containers.fixture';
import type { ApplyStatus } from '../compose/api';
import { composeName, installRows, installStep } from './installs';

const apply = (state: string, reason: string | null = null): ApplyStatus => ({ id: `apply-${state}`, applicationId: `app-${state}`, deviceId: 'm-pop', state, reason, health: null });

describe('HSE-025: the row of an install that runs', () => {
  it('words each state of the apply as Waiting, Pulling, Starting or Failed', () => {
    expect(['queued', 'claimed', 'preparing', 'running', 'finishing', 'done', 'failed', 'stopped'].map((state) => installStep(apply(state)))).toEqual(['Waiting', 'Waiting', 'Pulling', 'Starting', 'Starting', 'Starting', 'Failed', 'Failed']);
  });

  it('keeps the row on its machine until a container of the machine carries the application, and gives the reason of a failure', () => {
    const installs = [{ apply: apply('running'), name: 'tracks' }, { apply: apply('failed', 'name_taken'), name: 'wiki' }];
    expect(installRows(installs, 'm-nas', [])).toEqual([]);
    const rows = installRows(installs, 'm-pop', [container({ managedApplicationId: 'app-running' })]);
    expect(rows.map((row) => [row.name, row.step, row.tone, row.reason])).toEqual([['wiki', 'Failed', 'down', 'The Compose project belongs to another folder on this device.']]);
  });

  it('names the install by the top-level name of its Compose file', () => {
    expect(composeName('services:\n  app:\n    image: x\nname: "tracks"\n')).toBe('tracks');
    expect(composeName('services:\n  app:\n    name: inner\n')).toBe('New application');
  });
});
