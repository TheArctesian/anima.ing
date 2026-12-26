import { expect, it } from 'vitest';
import { composeTargets } from './targets';

const atlas = { id: 'atlas', name: 'Atlas' };
const birch = { id: 'birch', name: 'Birch' };
const cedar = { id: 'cedar', name: 'Cedar' };
const selected = { onlyId: null, preferredId: birch.id, target: atlas.id, applicationId: 'existing' };
const otherMachines = { ok: true, value: [birch, cedar] } as const;

it('H85 waits for the original machine on a refresh, even when a preferred device exists', () => {
  const blocked = composeTargets(otherMachines, selected);
  expect(blocked.targets).toEqual([]);
  expect(blocked.target).toBe(atlas.id);
  expect(blocked.problem).toContain('original device');
  const returned = [birch, atlas];
  expect(composeTargets({ ok: true, value: returned }, selected)).toEqual({ targets: returned, target: atlas.id, problem: '' });
});

it('H85 preserves the preferred and sole-device defaults on a new deployment', () => {
  const draft = { ...selected, target: '', applicationId: '' };
  expect(composeTargets(otherMachines, draft).target).toBe(birch.id);
  expect(composeTargets(otherMachines, { ...draft, onlyId: cedar.id }).target).toBe(cedar.id);
  expect(composeTargets(otherMachines, { ...draft, onlyId: atlas.id }).target).toBe('');
});
